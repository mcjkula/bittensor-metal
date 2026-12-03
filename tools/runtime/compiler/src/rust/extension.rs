//! Transaction-extension encoders and their shared C output boundary.

use scale::primitive::Primitive as _;

use crate::growth;
use crate::header::Target;
use crate::model::Model;
use crate::model::operation::{ImplicitVersion, Operation, OperationDefinition};
use crate::rust::dynamic::{Dynamic, InputKind, InputOperation};
use crate::rust::import::{Reference, Root};
use crate::rust::source::{Module, Package, Source};
use crate::rust::{self, RenderError, export, naming};
/// The family of the generated transaction extensions.
pub(crate) const EXTENSIONS: &str = "extensions";
/// The generated routine that writes both lengths and any implicit bytes.
const ENCODE: &str = "encode_empty";
/// An extension with no caller inputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyExtension {
    /// The extension identifier.
    name: String,
    /// The module of the extension.
    module: Vec<String>,
    /// The frozen encoder export.
    function: String,
    /// The encoded implicit version, when the extension binds one.
    implicit: Option<[u8; size_of::<u32>()]>,
}
impl EmptyExtension {
    /// Returns the C export function name.
    pub(crate) fn function(&self) -> &str {
        &self.function
    }
}
/// Returns the extensions whose C encoder takes no input struct.
pub fn lower(model: &Model<'_>, target: &Target<'_>) -> Result<Vec<EmptyExtension>, RenderError> {
    let mut extensions = Vec::new();
    // reason: the C target names the operations of the same model in order.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let OperationDefinition::Extension { parameters: _, implicit_version } =
            operation.definition
        else {
            continue;
        };
        let input = names.input.as_ref().ok_or(RenderError::Malformed)?;
        if !input.fields.is_empty() {
            continue;
        }
        let name = naming::text(operation.name.operation);
        let module = module_path(operation)?;
        let implicit = match implicit_version {
            Some(ImplicitVersion::SpecVersion) => Some(model.identity.spec_version.to_wire()),
            Some(ImplicitVersion::TransactionVersion) => {
                Some(model.identity.transaction_version.to_wire())
            }
            None => None,
        };
        let extension = EmptyExtension { name, module, function: input.function.clone(), implicit };
        growth::push(&mut extensions, extension, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(extensions)
}
/// Returns the generated module for `operation`.
pub(crate) fn module_path(operation: &Operation<'_>) -> Result<Vec<String>, RenderError> {
    Ok(vec![String::from(EXTENSIONS), naming::module_name(operation.name.operation)?])
}
/// Writes the native encodings of extensions without inputs.
pub fn write_interface(
    package: &mut Package,
    extensions: &[EmptyExtension],
    dynamic: &Dynamic,
) -> Result<(), RenderError> {
    let typed = dynamic.has_extensions();
    let era = dynamic.uses_era();
    if extensions.is_empty() && !typed && !era {
        return Ok(());
    }
    let family = family(package)?;
    if era {
        family.items.text(ERA_NATIVE)?;
    }
    for extension in extensions {
        let module = package.module(&extension.module)?;
        module.doc = format!("The transaction extension `{}`.", extension.name);
        let _: bool = module.locals.insert(String::from("IMPLICIT"));
        let writer = &mut module.items;
        writer.doc(
            "",
            "///",
            "The encoded implicit value. The explicit value encodes to no bytes.",
        )?;
        writer.text("pub const IMPLICIT: &[u8] = &[")?;
        for byte in extension.implicit.iter().flatten() {
            writer.line(format_args!("0x{byte:02X}, "))?;
        }
        writer.text("];\n")?;
    }
    Ok(())
}
/// Writes the C encoders of extensions and their shared output admission.
pub fn write_exports(
    package: &mut Package,
    extensions: &[EmptyExtension],
    dynamic: &Dynamic,
) -> Result<(), RenderError> {
    let typed = dynamic.has_extensions();
    let era = dynamic.uses_era();
    if extensions.is_empty() && !typed && !era {
        return Ok(());
    }
    let parent = family(package)?;
    if era {
        parent.items.text("use core::fmt;\n")?;
    }
    parent.items.text(OUTPUT_IMPORTS)?;
    if era {
        parent.items.text("use runtime::extrinsic::era::{Era, MortalEra};\n")?;
    }
    if typed {
        parent.items.text("use runtime_interface::input::EncodeError;\n")?;
    }
    parent.items.text("\n")?;
    let _: bool = parent.locals.insert(String::from(ENCODE));
    let _: bool = parent.locals.insert(String::from("encode_typed"));
    let _: bool = parent.locals.insert(String::from("EraBytes"));
    parent.items.text(&SUPPORT.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    if !extensions.is_empty() {
        parent.items.text(&EMPTY.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if typed {
        parent.items.text(&TYPED.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if era {
        parent.items.text(&ERA_C.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    for extension in extensions {
        let module = package.module(&extension.module)?;
        module.doc = format!("The C encoder of `{}`.", extension.name);
        let _: bool = module.locals.insert(extension.function.clone());
        write_export(&mut module.items, extension)?;
    }
    Ok(())
}
/// Writes the family module and its documentation.
fn family(package: &mut Package) -> Result<&mut Module, RenderError> {
    let module = package.module(&[String::from(EXTENSIONS)])?;
    module.doc = String::from("The encodings of transaction extensions.");
    Ok(module)
}
/// Writes one C encoder and binds its encoded implicit value.
fn write_export(writer: &mut Source, extension: &EmptyExtension) -> Result<(), RenderError> {
    writer.doc("", "///", &format!(
        "Encodes the values of `{}` and reports both lengths. Returns the lengths on insufficient capacity.\n\n# Safety\n\nEach non-null output is writable for its length, each non-null length pointer is writable for one `usize`, and no other access takes place during the call.",
        extension.name,
    ))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(",
        extension.function
    ))?;
    write_outputs(writer)?;
    writer.text(" {\n")?;
    export::write_safety(
        writer,
        &[" the caller lends the outputs and lengths under the function contract."],
    )?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[EXTENSIONS, ENCODE]))?;
    writer.text(
        "(&[output_value, output_implicit], [output_value_written, output_implicit_written], ",
    )?;
    let mut path = extension.module.clone();
    path.push(String::from("IMPLICIT"));
    writer.name(Reference { root: Root::Interface, path })?;
    writer.text(") })\n}\n")
}
/// Writes the C export for an extension with typed inputs.
pub(crate) fn write_typed_export(
    package: &mut Package,
    operation: &InputOperation,
) -> Result<(), RenderError> {
    let InputKind::Extension([value, implicit]) = operation.kind else {
        return Err(RenderError::Malformed);
    };
    operation.document(package)?;
    let module = package.module(&operation.module)?;
    let _: bool = module.locals.insert(operation.c_function.clone());
    let writer = &mut module.items;
    writer.doc("", "///", &format!(
        "Encodes the values of `{}` and reports both lengths. Returns the lengths on insufficient capacity.\n\n# Safety\n\nThe input, when non-null, is readable as one `Input` with its selected fields initialized. Each non-null output is writable for its length, each non-null length pointer is writable for one `usize`, and no other access takes place during the call.",
        operation.source,
    ))?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(inputs: ",
        operation.c_function
    ))?;
    let mut input = Source::EMPTY;
    input.text("Input")?;
    export::write_pointer(writer, &input)?;
    writer.text(", ")?;
    write_outputs(writer)?;
    writer.text(" {\n")?;
    export::write_safety(
        writer,
        &[" the caller lends all five buffers under the function contract."],
    )?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { ")?;
    writer.name(Reference::new(Root::Local, &[EXTENSIONS, "encode_typed"]))?;
    writer.line(format_args!("::<{value}, {implicit}, _>(inputs, &[output_value, output_implicit], [output_value_written, output_implicit_written]) }})\n}}\n"))
}
/// Writes the output parameters common to every extension export.
fn write_outputs(writer: &mut Source) -> Result<(), RenderError> {
    let bytes = Reference::new(Root::CInterface, &["slice", "MutSlice"]);
    let mut length = Source::EMPTY;
    length.text("usize")?;
    writer.text("output_value: ")?;
    writer.name(bytes.clone())?;
    writer.text(", output_value_written: ")?;
    export::write_pointer(writer, &length)?;
    writer.text(", output_implicit: ")?;
    writer.name(bytes)?;
    writer.text(", output_implicit_written: ")?;
    export::write_pointer(writer, &length)?;
    writer.text(") -> ")?;
    writer.name(export::status())
}
/// The C imports common to the extension encoders.
const OUTPUT_IMPORTS: &str = "use core::ptr::{self, NonNull};

use c::range::{self, Extent};
use c::slice::{self, MutSlice};
use c::status::Status;
";
/// Output admission and publication shared by the extension encoders.
const SUPPORT: &str =
    "/// The two outputs and length destinations of an admitted extension encoder.
#[derive(Debug)]
struct Outputs {
    /// The two output buffers.
    buffers: [MutSlice; 2],
    /// The corresponding writable length destinations.
    lengths: [NonNull<usize>; 2],
}
impl Outputs {
    /// Admits both C output ranges and their length destinations against the input.
    fn admit(
        buffers: &[MutSlice; 2],
        lengths: [Option<NonNull<usize>>; 2],
        input: Extent,
    ) -> Result<Self, Status> {
        let [value, implicit] = buffers;
        let [value_written, implicit_written] = lengths;
        let value_written = slice::unaligned(value_written).map_err(Status::pointer)?;
        let implicit_written = slice::unaligned(implicit_written).map_err(Status::pointer)?;
        let _: range::Separated = range::admit(
            [
                value.extent(),
                Extent::pointee(Some(value_written)),
                implicit.extent(),
                Extent::pointee(Some(implicit_written)),
            ],
            [input],
        ).map_err(Status::ranges)?;
        Ok(Self { buffers: *buffers, lengths: [value_written, implicit_written] })
    }
    /// Copies both encodings if both fit, and reports both lengths in either case.
    ///
    /// # Safety
    ///
    /// The admitted output ranges and length destinations are writable and exclusive.
    unsafe fn publish(self, encoded: &[&[u8]; 2]) -> Result<(), Status> {
        let [value, implicit] = self.buffers;
        let [value_bytes, implicit_bytes] = encoded;
        let fits = value.len >= value_bytes.len() && implicit.len >= implicit_bytes.len();
        // reason: the encoder has exactly two parts and exactly two output buffers.
        for (target, bytes) in self.buffers.into_iter().zip(encoded) {
            if !fits || bytes.is_empty() {
                continue;
            }
            // SOUNDNESS: the output is disjoint, non-null for this prefix, and has
            // capacity for the encoded bytes.
            unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), target.ptr, bytes.len()) };
        }
        // reason: there is one length destination for each of the two encodings.
        for (written, bytes) in self.lengths.into_iter().zip(encoded) {
            // SOUNDNESS: the length destinations are admitted and the caller lends the writes.
            unsafe { written.write_unaligned(bytes.len()) };
        }
        if fits { Ok(()) } else { Err(Status::OutputTooSmall) }
    }
}
";
/// The shared entry point of extensions without inputs.
const EMPTY: &str = "
/// Reports both lengths and writes the implicit encoding when it fits.
///
/// # Safety
///
/// The caller lends both writable byte ranges and both length destinations.
unsafe fn encode_empty(
    buffers: &[MutSlice; 2],
    lengths: [Option<NonNull<usize>>; 2],
    implicit: &[u8],
) -> Result<(), Status> {
    let outputs = Outputs::admit(buffers, lengths, Extent::pointee(None::<NonNull<u8>>))?;
    // SOUNDNESS: admission established disjointness and the caller guarantees the writes.
    unsafe { outputs.publish(&[&[], implicit]) }
}
";
/// The shared entry point of extensions with bounded, by-value inputs.
const TYPED: &str = "
/// The C input of an extension, with its explicit and implicit encoding bounds.
pub(crate) trait EncodeExtension<const VALUE: usize, const IMPLICIT: usize> {
    /// Encodes an admitted input into local scratch and returns both lengths.
    ///
    /// # Safety
    ///
    /// The C caller initializes every field selected by the input.
    unsafe fn encode(
        &self,
        value_output: &mut [u8; VALUE],
        implicit_output: &mut [u8; IMPLICIT],
    ) -> Result<[usize; 2], EncodeError>;
}
/// Reads an admitted extension input, encodes both parts to local buffers, then publishes them.
///
/// # Safety
///
/// The caller lends the input, both writable byte ranges and both length destinations.
unsafe fn encode_typed<const VALUE: usize, const IMPLICIT: usize, T: EncodeExtension<VALUE, IMPLICIT>>(
    input: Option<NonNull<T>>,
    buffers: &[MutSlice; 2],
    lengths: [Option<NonNull<usize>>; 2],
) -> Result<(), Status> {
    let input = slice::aligned(input).map_err(|_failure| Status::InvalidArgument)?;
    let outputs = Outputs::admit(buffers, lengths, Extent::pointee(Some(input)))?;
    let mut value = [0; VALUE];
    let mut implicit = [0; IMPLICIT];
    // SOUNDNESS: the input is admitted and readable under the caller contract.
    let input = unsafe { input.as_ref() };
    // SOUNDNESS: the caller initializes each field selected by the input.
    let [value_len, implicit_len] = unsafe { input.encode(&mut value, &mut implicit) }
        .map_err(crate::input::status)?;
    let (Some(value), Some(implicit)) = (value.get(..value_len), implicit.get(..implicit_len)) else {
        return Err(Status::RuntimeEncodeMismatch);
    };
    // SOUNDNESS: admission established disjointness and the caller guarantees the writes.
    unsafe { outputs.publish(&[value, implicit]) }
}
";
/// The generated inline C carrier of the tagged Era bytes.
const ERA_C: &str = r#"
/// The C Era: one kind byte and one union payload byte for mortal eras.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EraBytes {
    /// The kind and, for mortal eras, the low byte of the word.
    kind: u8,
    /// The high byte of the mortal word, present when the kind is nonzero.
    payload: EraPayload,
}
/// The high byte selected by a nonzero Era kind.
#[derive(Clone, Copy)]
#[repr(C)]
union EraPayload {
    /// The mortal word's high byte.
    mortal: u8,
    /// The immortal variant leaves the payload uninitialized.
    immortal: (),
}
const _: () = assert!(
    size_of::<EraPayload>() == 1 && align_of::<EraPayload>() == 1,
    "the C Era payload holds one byte",
);
impl fmt::Debug for EraPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EraPayload")
    }
}
const _: () = assert!(size_of::<EraBytes>() == 2, "the C Era holds two bytes");
const _: () = assert!(align_of::<EraBytes>() == 1, "the C Era is byte aligned");
impl EraBytes {
    /// Returns the Era represented by the C carrier.
    ///
    /// # Safety
    ///
    /// The C caller initializes the mortal payload when the kind is nonzero.
    pub(crate) unsafe fn era(self) -> Era {
        if self.kind == 0 {
            Era::Immortal
        } else {
            // SOUNDNESS: a nonzero kind selects the initialized one-byte mortal payload.
            let high = unsafe { self.payload.mortal };
            Era::Mortal(MortalEra::from_encoded(u16::from_le_bytes([self.kind, high])))
        }
    }
}
"#;
/// The native write of the Era bytes supplied by the runtime owner.
const ERA_NATIVE: &str = "use runtime::extrinsic::era::Era;

use crate::input::{self, EncodeError};

/// Writes an Era and returns the tail of the output.
pub(crate) fn write_era(era: Era, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
    let (wire, len) = era.to_wire();
    let bytes = wire.get(..len).ok_or(EncodeError::OutputTooSmall)?;
    input::write_bytes(bytes, output)
}
";
