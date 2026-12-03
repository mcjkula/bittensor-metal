//! Source of the generated C `MultiAddress::Raw` signed extrinsic encoders.

use crate::model;
use crate::rust::source::{Package, Source};
use crate::rust::{RenderError, export, extrinsic};

/// The C admission and framing shared by all three `MultiAddress::Raw` signature schemes.
const SOURCE: &str = "use core::ptr::NonNull;

use c::crypto::ecdsa::EcdsaSignature;
use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::range::{self, Extent, Lending};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime::extrinsic;
use runtime::extrinsic::signed::{Address, AddressSigner, MultiSignature};

use crate::extrinsic::call::{self, Encoder};
use crate::extrinsic::signed::{self, TransactionExtensions};

/// The C buffers read by a generated raw-address extrinsic encoder.
#[derive(Debug)]
struct Inputs {
    /// The transaction extensions.
    extensions: Option<NonNull<TransactionExtensions>>,
    /// The opaque pointer to the outer call.
    call: Option<NonNull<u8>>,
    /// The raw address payload bytes.
    raw_address: Slice,
}

/// Measures, admits and encodes one signed extrinsic carrying `MultiAddress::Raw`.
///
/// # Safety
///
/// The caller lends the selected input fields, the raw address bytes, the output capacity and
/// the length destination.
unsafe fn encode<Signature: Copy>(
    inputs: &Inputs,
    signature: Option<NonNull<Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    tags: [u8; 2],
    as_signature: for<'bytes> fn(&'bytes Signature) -> MultiSignature<'bytes>,
) -> Result<(), Status> {
    let extensions = if size_of::<TransactionExtensions>() == 0 {
        NonNull::dangling()
    } else {
        slice::unaligned(inputs.extensions).map_err(Status::pointer)?
    };
    let signature = slice::unaligned(signature).map_err(Status::pointer)?;
    let call = slice::unaligned(inputs.call).map_err(Status::pointer)?;
    let written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let length = Extent::pointee(Some(written));
    let output_extent = output.extent();
    let call_extent = Extent::elements(call.as_ptr().cast_const(), call::CALL_BYTES);
    let separated = range::admit(
        [output_extent, length],
        [
            Extent::pointee(Some(extensions)),
            inputs.raw_address.extent(),
            Extent::pointee(Some(signature)),
            call_extent,
        ],
    )
    .map_err(Status::ranges)?;
    // SOUNDNESS: the caller lends the raw address bytes and `range::admit` validated its extent.
    let raw_bytes = unsafe { inputs.raw_address.bytes() }.map_err(Status::extent)?;
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let mut lending =
        Lending::new(&[output_extent, empty], &[length, empty]).map_err(Status::extent)?;
    let mut measurer = Encoder::measuring(&mut lending);
    // SOUNDNESS: the call and its selected objects are lent for reads.
    unsafe { call::visit(call.as_ptr(), &mut measurer) }.map_err(signed::encode_status)?;
    let call_len = measurer.len();
    let mut staging = [0; signed::EXTENSION_BYTES];
    // SOUNDNESS: the caller initializes the explicit extension fields.
    let extension_len = unsafe { signed::encode_extensions(extensions.as_ptr(), &mut staging) }
        .map_err(signed::encode_status)?;
    let extension = staging.get_mut(..extension_len).ok_or(Status::RuntimeEncodeMismatch)?;
    // SOUNDNESS: the fixed signature carrier is admitted and the caller initializes it.
    let signature = unsafe { signature.read_unaligned() };
    let [address_tag, signature_tag] = tags;
    let signer = AddressSigner {
        address_tag,
        address: Address::Raw(raw_bytes),
        signature_tag,
        signature: as_signature(&signature),
    };
    let required = extrinsic::signed::encoded_len_with_raw_address(
        raw_bytes.len(),
        signer.signature.scheme(),
        extension_len,
        call_len,
    )
    .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        // SOUNDNESS: the length pointer is admitted and disjoint from all inputs.
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let target = MutSlice { ptr: output.ptr, len: required };
    // SOUNDNESS: both checks establish disjointness for the written prefix.
    let target_bytes =
        unsafe { target.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    // SOUNDNESS: the call inputs remain immutable and were admitted during measurement.
    unsafe { signed::publish_address(&signer, extension, call.as_ptr(), call_len, target_bytes) }?;
    // SOUNDNESS: the length slot was admitted and does not overlap the written bytes.
    unsafe { written.write_unaligned(required) };
    Ok(())
}
";

/// Emits the three C `MultiAddress::Raw` extrinsic encoders.
pub(crate) fn write(
    package: &mut Package,
    raw_tag: u8,
    signature_tags: [u8; model::SIGNATURE_SCHEMES],
    functions: &[String; model::SIGNATURE_SCHEMES],
) -> Result<(), RenderError> {
    let module = package.module(&[
        String::from(extrinsic::EXTRINSIC),
        String::from("signed"),
        String::from("raw_address"),
    ])?;
    module.doc = String::from("The C encoders of signed extrinsics carrying `MultiAddress::Raw`.");
    let writer = &mut module.items;
    writer.text(&SOURCE.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    let schemes = ["Ed25519", "Sr25519", "Ecdsa"];
    // reason: one name, tag and export per signature scheme.
    for ((scheme, tag), function) in schemes.into_iter().zip(signature_tags).zip(functions) {
        write_export(writer, scheme, [raw_tag, tag], function)?;
    }
    Ok(())
}

/// Writes one signature scheme's C `MultiAddress::Raw` wrapper and tags.
fn write_export(
    writer: &mut Source,
    scheme: &str,
    tags: [u8; 2],
    name: &str,
) -> Result<(), RenderError> {
    let helper = scheme.to_ascii_lowercase();
    writer.line(format_args!(
        "\n/// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided {scheme} signature.\n///\n\
         /// # Safety\n/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {name}(\n\
         extensions: Option<NonNull<TransactionExtensions>>, raw_address: Slice,\n\
         signature: Option<NonNull<{scheme}Signature>>, call: Option<NonNull<u8>>,\n\
         output: MutSlice, output_written: Option<NonNull<usize>>,\n) -> Status {{\n\
         // {} the C caller lends the buffers under the function contract.\n\
         crate::status::from_result(unsafe {{ encode_{helper}(extensions, raw_address, signature, call, output, output_written) }})\n}}\n\n\
         /// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided {scheme} signature.\n///\n\
         /// # Safety\n/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.\n\
         unsafe fn encode_{helper}(\n\
         extensions: Option<NonNull<TransactionExtensions>>, raw_address: Slice,\n\
         signature: Option<NonNull<{scheme}Signature>>, call: Option<NonNull<u8>>,\n\
         output: MutSlice, output_written: Option<NonNull<usize>>,\n) -> Result<(), Status> {{\n\
         let inputs = Inputs {{ extensions, call, raw_address }};\n\
         // {} the C caller lends the buffers under the function contract.\n\
         unsafe {{ encode(&inputs, signature, output, output_written, {tags:?}, |value| MultiSignature::{scheme}(&value.bytes)) }}\n}}\n",
        export::SAFETY_TAG,
        export::SAFETY_TAG,
    ))
}
