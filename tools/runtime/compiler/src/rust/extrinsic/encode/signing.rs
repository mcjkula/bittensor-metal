//! Source of the generated extrinsic signers.

use crate::header::Target;
use crate::header::function::Declaration;
use crate::header::layout::{FieldType, Struct};
use crate::model::operation::ImplicitVersion;
use crate::names;
use crate::rust::dynamic::{Dynamic, InputKind, native};
use crate::rust::extrinsic::{self, Extrinsic, encode};
use crate::rust::import::Root;
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, export};

/// The signing message and argument admission shared by the three generated signers.
pub(crate) const SOURCE: &str = "use core::ptr::NonNull;

use c::crypto::ecdsa::EcdsaPrivateKey;
use c::crypto::ed25519::Ed25519Seed;
use c::crypto::sr25519::{Sr25519Keypair, Sr25519SigningEntropy};
use c::range::{self, Extent, Lending};
use c::runtime::signers;
use c::slice::{self, MutSlice};
use c::status::Status;
use crypto::{hash, ss58};
use runtime::extrinsic::message::{self, ExtensionValues};
use runtime::extrinsic::signed::{MultiSignature, PartsError, Signer};
use runtime::extrinsic::{self, SigningScheme};
use runtime_interface::input::{self, EncodeError};
use zeroize::Zeroizing;

use crate::extrinsic::call::{self, Encoder};
use crate::extrinsic::signed::{self, TransactionExtensions};

/// The C buffers a generated signer reads.
#[derive(Debug)]
struct Inputs<Secret> {
    /// The transaction extensions.
    extensions: Option<NonNull<TransactionExtensions>>,
    /// The pointer to the outer call.
    call: Option<NonNull<u8>>,
    /// The signing key.
    secret: Option<NonNull<Secret>>,
    /// The entropy for an sr25519 signature.
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
}
/// The admitted encoding of the transaction extensions and lengths of the payload.
struct Payload<'bytes> {
    /// The transaction's explicit and implicit extensions.
    extensions: ExtensionValues<'bytes>,
    /// The measured length of the call encoding.
    call_len: usize,
    /// The total length of the call and the extensions.
    len: usize,
}
/// Checks and signs the selected call and extensions, then publishes the extrinsic.
///
/// # Safety
///
/// The caller lends the selected fields, every object they reference, the key and entropy, and
/// the writable buffers for the call.
unsafe fn sign<
    const N: usize,
    Secret,
    I: FnOnce(&Secret, Option<&Sr25519SigningEntropy>, &[u8], &mut [u8; ss58::ACCOUNT_ID_BYTES], &mut [u8; N]) -> Result<(), Status>,
    S: for<'bytes> FnOnce(&'bytes [u8; N]) -> MultiSignature<'bytes>,
>(
    inputs: &Inputs<Secret>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    scheme: SigningScheme,
    tags: [u8; 2],
    identity: I,
    signature: S,
) -> Result<(), Status> {
    let extensions = if size_of::<TransactionExtensions>() == 0 {
        NonNull::dangling()
    } else {
        slice::unaligned(inputs.extensions).map_err(Status::pointer)?
    };
    let call = slice::unaligned(inputs.call).map_err(Status::pointer)?;
    let secret = slice::unaligned(inputs.secret).map_err(Status::pointer)?;
    let entropy = admit_entropy(scheme, inputs.entropy)?;
    let output_extent = output.extent();
    let _: Option<_> = output_extent.range().map_err(Status::extent)?;
    let written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let length = Extent::pointee(Some(written));
    let separated = range::admit(
        [output_extent, length],
        [
            Extent::pointee(Some(extensions)),
            Extent::elements(call.as_ptr().cast_const(), call::CALL_BYTES),
            Extent::pointee(Some(secret)),
            Extent::pointee(entropy),
        ],
    )
    .map_err(Status::ranges)?;
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let mut lending =
        Lending::new(&[output_extent, empty], &[length, empty]).map_err(Status::extent)?;
    // SOUNDNESS: the C input and all selected objects are lent for reads.
    let call_len = unsafe { call_encoded_len(call.as_ptr(), &mut lending) }?;
    let mut explicit_storage = Zeroizing::new([0; signed::EXTENSION_BYTES]);
    let mut implicit_storage = Zeroizing::new([0; IMPLICIT_BYTES]);
    // SOUNDNESS: the caller initializes the explicit extension values.
    let explicit_len = unsafe { signed::encode_extensions(extensions.as_ptr(), &mut explicit_storage) }
        .map_err(signed::encode_status)?;
    // SOUNDNESS: the caller initializes the implicit extension values.
    let implicit_len = unsafe { encode_implicit(extensions.as_ptr(), &mut implicit_storage) }
        .map_err(signed::encode_status)?;
    let len = message::payload_len(call_len, explicit_len, implicit_len)
        .ok_or(Status::InvalidArgument)?;
    let required = extrinsic::signed::encoded_len(scheme, explicit_len, call_len)
        .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        // SOUNDNESS: the length pointer is admitted and separated from each input.
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let explicit = explicit_storage.get(..explicit_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let implicit = implicit_storage.get(..implicit_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let payload = Payload { extensions: ExtensionValues { explicit, implicit }, call_len, len };
    let mut direct = Zeroizing::new([0; extrinsic::MAX_SIGNING_MESSAGE_BYTES]);
    let mut digest = Zeroizing::new([0; hash::BLAKE2_256_BYTES]);
    // SOUNDNESS: the measured call is still immutable and every read is admitted.
    let message = unsafe { message(call.as_ptr(), &payload, &mut direct, &mut digest) }?;
    let mut account = Zeroizing::new([0; ss58::ACCOUNT_ID_BYTES]);
    let mut bytes = Zeroizing::new([0; N]);
    // SOUNDNESS: the private callers use only the three admitted byte-aligned key types.
    let key = unsafe { secret.as_ref() };
    // SOUNDNESS: admitted entropy is initialized, byte-aligned, and remains lent.
    let random = entropy.map(|pointer| unsafe { pointer.as_ref() });
    identity(key, random, message, &mut account, &mut bytes)?;
    let [address_tag, signature_tag] = tags;
    let signer = Signer {
        address_tag,
        account_id: &account,
        signature_tag,
        signature: signature(&bytes),
    };
    // SOUNDNESS: admission and the nested input thresholds separate the written prefix.
    let target_bytes = unsafe {
        MutSlice { ptr: output.ptr, len: required }.zeroed_prefix(required, separated)
    }
    .map_err(Status::extent)?;
    let explicit_mut = explicit_storage.get_mut(..explicit_len).ok_or(Status::RuntimeEncodeMismatch)?;
    // SOUNDNESS: the measured call and all its references are still lent.
    unsafe { write_signed(&signer, explicit_mut, call_len, len, call.as_ptr(), message, target_bytes) }?;
    // SOUNDNESS: admission separated the length slot from all buffers.
    unsafe { written.write_unaligned(required) };
    Ok(())
}
/// Writes the signed framing and the checked call into the admitted output.
///
/// # Safety
///
/// The call remains lent in its measured state. The direct signing message, when used,
/// starts with the exact encoded call.
unsafe fn write_signed(
    signer: &Signer<'_>,
    explicit: &mut [u8],
    call_len: usize,
    len: usize,
    call: *const u8,
    message: &[u8],
    output: &mut [u8],
) -> Result<(), Status> {
    if !message::is_direct(len) {
        // SOUNDNESS: measurement checked the call's fields, extents, and exact encoded length.
        return unsafe { signed::publish(signer, explicit, call, call_len, output) };
    }
    let encoded = message.get(..call_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let _: usize = extrinsic::signed::write_parts(signer, explicit, encoded, output)
        .map_err(parts_status)?;
    Ok(())
}
/// Measures the checked call and admits the extents it borrows.
///
/// # Safety
///
/// The caller lends the call, its initialized fields and the objects they reference.
unsafe fn call_encoded_len(call: *const u8, lending: &mut Lending) -> Result<usize, Status> {
    let mut measurer = Encoder::measuring(lending);
    // SOUNDNESS: the selected fields and their references are lent for reads.
    unsafe { call::visit(call, &mut measurer) }.map_err(signed::encode_status)?;
    Ok(measurer.len())
}
/// Writes the direct signing message or hashes the exact encoding of the payload.
///
/// # Safety
///
/// The call remains lent with the extent and exact encoded length already measured.
unsafe fn message<'output>(
    call: *const u8,
    payload: &Payload<'_>,
    direct: &'output mut [u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES],
    digest: &'output mut [u8; hash::BLAKE2_256_BYTES],
) -> Result<&'output [u8], Status> {
    if !message::is_direct(payload.len) {
        let mut hash = Zeroizing::new(hash::blake2b::Blake2b::EMPTY);
        let mut encoder = Encoder::hash(&mut hash);
        // SOUNDNESS: admission and measurement checked the call and all its references.
        unsafe { call::visit(call, &mut encoder) }.map_err(signed::encode_status)?;
        payload.extensions.digest(&mut hash, digest);
        return Ok(digest);
    }
    let message = direct.get_mut(..payload.len).ok_or(Status::RuntimeEncodeMismatch)?;
    let (call_output, rest) = message.split_at_mut_checked(payload.call_len)
        .ok_or(Status::RuntimeEncodeMismatch)?;
    let mut encoder = Encoder::write(call_output);
    // SOUNDNESS: admission and measurement checked the call and all its references.
    unsafe { call::visit(call, &mut encoder) }.map_err(signed::encode_status)?;
    let _: usize = payload.extensions.write(rest)
        .ok_or(Status::RuntimeEncodeMismatch)?;
    Ok(message)
}
/// Admits signing entropy when the signing scheme requires it.
fn admit_entropy(
    scheme: SigningScheme,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
) -> Result<Option<NonNull<Sr25519SigningEntropy>>, Status> {
    if scheme == SigningScheme::Sr25519 {
        Ok(Some(slice::unaligned(entropy).map_err(Status::pointer)?))
    } else {
        Ok(None)
    }
}
/// Maps a failed framing operation to its C status.
const fn parts_status(error: PartsError) -> Status {
    match error {
        PartsError::TooLarge => Status::InvalidArgument,
        PartsError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}
";

/// Emits the signers and the implicit extensions they encode, in metadata order.
pub(crate) fn write(
    package: &mut Package,
    target: &Target<'_>,
    dynamic: &Dynamic,
    extrinsic: &Extrinsic,
) -> Result<(), RenderError> {
    let module = package.module(&[
        String::from(extrinsic::EXTRINSIC),
        String::from("signed"),
        String::from("signing"),
    ])?;
    module.doc = String::from("The generated C extrinsic signers.");
    let writer = &mut module.items;
    writer.text(&SOURCE.replace("SOUNDNESS:", export::SAFETY_TAG))?;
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
    write_implicit(writer, declaration, dynamic, extrinsic)?;
    let schemes = [
        ("Ed25519", "Ed25519Seed", "seed"),
        ("Sr25519", "Sr25519Keypair", "keypair"),
        ("Ecdsa", "EcdsaPrivateKey", "private_key"),
    ];
    // reason: all three operands have one value per supported signature scheme.
    for (((scheme, carrier, secret), tag), name) in
        schemes.into_iter().zip(extrinsic.tags.signatures).zip(&target.extrinsic.sign_functions)
    {
        write_export(writer, scheme, carrier, secret, [extrinsic.tags.address, tag], name)?;
    }
    Ok(())
}

/// Writes the staged implicit values, including versions whose values the runtime owns.
fn write_implicit(
    writer: &mut Source,
    declaration: &Struct,
    dynamic: &Dynamic,
    extrinsic: &Extrinsic,
) -> Result<(), RenderError> {
    let mut writes = Source::EMPTY;
    let mut capacity: u32 = 0;
    for extension in &extrinsic.extensions {
        if let Some(version) = extension.implicit_version {
            let version = match version {
                ImplicitVersion::SpecVersion => "SPEC_VERSION",
                ImplicitVersion::TransactionVersion => "TRANSACTION_VERSION",
            };
            writes.line(format_args!(
                "    rest = input::write_bytes(&runtime_interface::runtime::{version}.to_le_bytes(), rest)?;\n"
            ))?;
            capacity = capacity.checked_add(4).ok_or(RenderError::SizeOverflow)?;
            continue;
        }
        let c_name_field =
            names::c_field_identifier(extension.name.as_bytes()).map_err(RenderError::Name)?;
        let Some(field) = declaration.fields.iter().find(|field| field.name == c_name_field) else {
            continue;
        };
        let FieldType::Named(c_name) = &field.ty else { return Err(RenderError::Malformed) };
        let (operation, _, root) = encode::extension_input(dynamic, c_name)?;
        let InputKind::Extension([_, bound]) = operation.kind else {
            return Err(RenderError::Malformed);
        };
        if bound == 0 {
            continue;
        }
        let rust_field = encode::extension_field_name(field)?;
        write_part(&mut writes, dynamic, &rust_field, bound, root)?;
        capacity = capacity.checked_add(bound).ok_or(RenderError::SizeOverflow)?;
    }
    writer.line(format_args!(
        "\n/// The maximum encoded size of the implicit extensions.\nconst IMPLICIT_BYTES: usize = {capacity};\n"
    ))?;
    let ignored = if capacity == 0 { "_" } else { "" };
    writer.line(format_args!(
        "\n/// Encodes only the implicit extension values.\n///\n/// # Safety\n\
         /// The caller initializes the implicit values and lends every object they reference.\n\
         unsafe fn encode_implicit({ignored}input: *const TransactionExtensions, {ignored}output: &mut [u8; IMPLICIT_BYTES]) -> Result<usize, EncodeError> {{\n"
    ))?;
    if capacity == 0 {
        return writer.text("    Ok(0)\n}\n");
    }
    writer.text("    let mut rest = output.as_mut_slice();\n")?;
    writer.append(&writes)?;
    writer.text("    Ok(IMPLICIT_BYTES.saturating_sub(rest.len()))\n}\n")
}

/// Writes one metadata-owned implicit value from its C field.
fn write_part(
    writer: &mut Source,
    dynamic: &Dynamic,
    field: &str,
    bound: u32,
    root: usize,
) -> Result<(), RenderError> {
    writer.line(format_args!(
        "    rest = {{\n    let mut part = [0; {bound}];\n\
         // {} the caller initializes the implicit extension carrier.\n\
         let field = unsafe {{ &raw const (*input).{field} }};\n\
         // {} the selected value is initialized and its objects are lent.\n\
         let len = unsafe {{ ",
        export::SAFETY_TAG,
        export::SAFETY_TAG
    ))?;
    let reference = native::reference(dynamic, root, Root::Local)?;
    writer.line(format_args!("crate::{}", reference.path.join("::")))?;
    writer.text(
        "::encode_implicit(field, &mut part) }?;\n\
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;\n\
        input::write_bytes(bytes, rest)?\n    };\n",
    )
}

/// Writes one C signing export and its scheme's concrete identity and wire tag.
fn write_export(
    writer: &mut Source,
    scheme: &str,
    carrier: &str,
    secret: &str,
    tags: [u8; 2],
    name: &str,
) -> Result<(), RenderError> {
    let identity = scheme.to_ascii_lowercase();
    let [entropy_parameter, entropy_arg, entropy, random, binding] = if scheme == "Sr25519" {
        [
            "entropy: Option<NonNull<Sr25519SigningEntropy>>,",
            "entropy, ",
            "entropy",
            "randomness.ok_or(Status::InvalidArgument)?, ",
            "randomness",
        ]
    } else {
        ["", "", "entropy: None", "", "_entropy"]
    };
    writer.line(format_args!(
        "\n/// Signs the extrinsic using {scheme}.\n///\n\
         /// # Safety\n/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {name}(\n\
         extensions: Option<NonNull<TransactionExtensions>>, call: Option<NonNull<u8>>,\n\
         {secret}: Option<NonNull<{carrier}>>, {entropy_parameter}\n\
         output: MutSlice, output_written: Option<NonNull<usize>>,\n) -> Status {{\n\
         // {} the C caller lends the buffers under the function contract.\n\
         crate::status::from_result(unsafe {{ sign_{identity}(extensions, call, {secret}, {entropy_arg}output, output_written) }})\n}}\n\n\
         /// Signs the extrinsic using {scheme}.\n///\n\
         /// # Safety\n/// The caller lends the selected inputs, their objects, the key and entropy, and both outputs.\n\
         unsafe fn sign_{identity}(\n\
         extensions: Option<NonNull<TransactionExtensions>>, call: Option<NonNull<u8>>,\n\
         {secret}: Option<NonNull<{carrier}>>, {entropy_parameter}\n\
         output: MutSlice, output_written: Option<NonNull<usize>>,\n) -> Result<(), Status> {{\n\
         let inputs = Inputs {{ extensions, call, secret: {secret}, {entropy} }};\n\
         // {} the C caller lends the buffers under the function contract.\n\
         unsafe {{ sign(&inputs, output, output_written, SigningScheme::{scheme}, {tags:?},\n\
         |key, {binding}, message, account, signature| signers::{identity}_identity(key, {random}message, account, signature),\n\
         |bytes| MultiSignature::{scheme}(bytes)) }}\n}}\n",
        export::SAFETY_TAG,
        export::SAFETY_TAG,
    ))
}
