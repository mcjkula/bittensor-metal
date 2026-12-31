//! Runtime extrinsic cursor, signed encoders, and zeroizing signers.

use crate::support::{self, DecodeError, EncodeError, ExtrinsicCursor, ExtrinsicCursorState, Sink};
use crate::types::{BtSubtensorRuntimeCall, BtSubtensorTransactionExtensions};
use bittensor_c::admission;
use bittensor_c::crypto::account_ids::AccountId32;
use bittensor_c::crypto::ecdsa::{EcdsaPrivateKey, EcdsaSignature};
use bittensor_c::crypto::ed25519::{Ed25519Seed, Ed25519Signature};
use bittensor_c::crypto::sr25519::{Sr25519Keypair, Sr25519Signature, Sr25519SigningEntropy};
use bittensor_c::range::{self, Extent, Lending};
use bittensor_c::runtime::signers;
use bittensor_c::runtime::walk::{
    EXTRINSIC_PART_ADDRESS, EXTRINSIC_PART_CALL, EXTRINSIC_PART_EXTENSION,
    EXTRINSIC_PART_SIGNATURE, ExtrinsicPart,
};
use bittensor_c::slice::{self, MutSlice, Slice};
use bittensor_c::status::Status;
use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::{hash, ss58};
use bittensor_metadata::depth::Depth;
use bittensor_runtime::cursor::{self, ExtrinsicCursor as CoreCursor};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::message;
use bittensor_runtime::signed::{self, Address, AddressSigner, MultiSignature};
use bittensor_scale::sequence;
use core::ptr::{self, NonNull};
use zeroize::Zeroizing;

const CURSOR_TAG: u32 = 0x5358_5443;
const VERSION_MASK: u8 = 0x3F;
const KIND_MASK: u8 = 0xC0;
const BARE: u8 = 0x00;
const GENERAL: u8 = 0x40;
const SIGNED: u8 = 0x80;
const SIGNED_VERSION: u8 = 4;
const VERSION_5: u8 = 5;
const GENERAL_EXT_VERSION: u8 = 0;
const STAGE_ADDRESS: u32 = 0;
const STAGE_SIGNATURE: u32 = 1;
const STAGE_EXTENSION: u32 = 2;
const STAGE_CALL: u32 = 3;
const STAGE_DONE: u32 = 4;
const SUPPORTED_VERSIONS: &[u8] = &[0x04, 0x05];
const EXTENSION_COUNT: u32 = 14;
const ADDRESS_TAG: u8 = 0;
const RAW_ADDRESS_TAG: u8 = 2;
const SIG_TAGS: [u8; 3] = [0, 1, 2];

fn skip_extension(index: u32, input: &[u8]) -> Result<(&'static [u8], u32, &[u8]), Status> {
    let _ = input;
    match index {
        0 => Ok((
            &[
                0x43, 0x68, 0x65, 0x63, 0x6B, 0x4E, 0x6F, 0x6E, 0x5A, 0x65, 0x72, 0x6F, 0x53, 0x65,
                0x6E, 0x64, 0x65, 0x72,
            ],
            451,
            crate::skip::skip_type_451(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        1 => Ok((
            &[
                0x43, 0x68, 0x65, 0x63, 0x6B, 0x53, 0x70, 0x65, 0x63, 0x56, 0x65, 0x72, 0x73, 0x69,
                0x6F, 0x6E,
            ],
            452,
            crate::skip::skip_type_452(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        2 => Ok((
            &[0x43, 0x68, 0x65, 0x63, 0x6B, 0x54, 0x78, 0x56, 0x65, 0x72, 0x73, 0x69, 0x6F, 0x6E],
            453,
            crate::skip::skip_type_453(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        3 => Ok((
            &[0x43, 0x68, 0x65, 0x63, 0x6B, 0x47, 0x65, 0x6E, 0x65, 0x73, 0x69, 0x73],
            454,
            crate::skip::skip_type_454(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        4 => Ok((
            &[0x43, 0x68, 0x65, 0x63, 0x6B, 0x4D, 0x6F, 0x72, 0x74, 0x61, 0x6C, 0x69, 0x74, 0x79],
            455,
            crate::skip::skip_type_455(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        5 => Ok((
            &[0x43, 0x68, 0x65, 0x63, 0x6B, 0x4E, 0x6F, 0x6E, 0x63, 0x65],
            457,
            crate::skip::skip_type_457(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        6 => Ok((
            &[0x43, 0x68, 0x65, 0x63, 0x6B, 0x57, 0x65, 0x69, 0x67, 0x68, 0x74],
            458,
            crate::skip::skip_type_458(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        7 => Ok((
            &[
                0x43, 0x68, 0x61, 0x72, 0x67, 0x65, 0x54, 0x72, 0x61, 0x6E, 0x73, 0x61, 0x63, 0x74,
                0x69, 0x6F, 0x6E, 0x50, 0x61, 0x79, 0x6D, 0x65, 0x6E, 0x74,
            ],
            461,
            crate::skip::skip_type_461(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        8 => Ok((
            &[
                0x53, 0x75, 0x64, 0x6F, 0x54, 0x72, 0x61, 0x6E, 0x73, 0x61, 0x63, 0x74, 0x69, 0x6F,
                0x6E, 0x45, 0x78, 0x74, 0x65, 0x6E, 0x73, 0x69, 0x6F, 0x6E,
            ],
            462,
            crate::skip::skip_type_462(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        9 => Ok((
            &[
                0x43, 0x68, 0x65, 0x63, 0x6B, 0x53, 0x68, 0x69, 0x65, 0x6C, 0x64, 0x65, 0x64, 0x54,
                0x78, 0x56, 0x61, 0x6C, 0x69, 0x64, 0x69, 0x74, 0x79,
            ],
            463,
            crate::skip::skip_type_463(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        10 => Ok((
            &[
                0x53, 0x75, 0x62, 0x74, 0x65, 0x6E, 0x73, 0x6F, 0x72, 0x54, 0x72, 0x61, 0x6E, 0x73,
                0x61, 0x63, 0x74, 0x69, 0x6F, 0x6E, 0x45, 0x78, 0x74, 0x65, 0x6E, 0x73, 0x69, 0x6F,
                0x6E,
            ],
            464,
            crate::skip::skip_type_464(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        11 => Ok((
            &[0x44, 0x72, 0x61, 0x6E, 0x64, 0x50, 0x72, 0x69, 0x6F, 0x72, 0x69, 0x74, 0x79],
            465,
            crate::skip::skip_type_465(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        12 => Ok((
            &[0x43, 0x68, 0x65, 0x63, 0x6B, 0x50, 0x71, 0x42, 0x69, 0x6E, 0x64, 0x69, 0x6E, 0x67],
            466,
            crate::skip::skip_type_466(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        13 => Ok((
            &[
                0x43, 0x68, 0x65, 0x63, 0x6B, 0x4D, 0x65, 0x74, 0x61, 0x64, 0x61, 0x74, 0x61, 0x48,
                0x61, 0x73, 0x68,
            ],
            467,
            crate::skip::skip_type_467(input, Depth::ROOT).map_err(DecodeError::to_status)?,
        )),
        _ => Err(Status::RuntimeDecodeMalformed),
    }
}

fn open_core(encoded: &[u8]) -> Result<CoreCursor, Status> {
    let (inner_len, input) =
        sequence::decode_length(encoded).map_err(|_| Status::RuntimeDecodeMalformed)?;
    if input.len() != inner_len {
        return Err(Status::RuntimeDecodeMalformed);
    }
    let [version_byte, rest @ ..] = input else { return Err(Status::RuntimeDecodeMalformed) };
    let version = version_byte & VERSION_MASK;
    let kind = version_byte & KIND_MASK;
    if !SUPPORTED_VERSIONS.contains(&version) {
        return Err(Status::RuntimeUnsupportedExtrinsicVersion);
    }
    let (body, ext_count, stage) = match kind {
        BARE if version == SIGNED_VERSION || version == VERSION_5 => (rest, 0, STAGE_CALL),
        GENERAL if version == VERSION_5 => {
            let [ext_ver, after @ ..] = rest else { return Err(Status::RuntimeDecodeMalformed) };
            if *ext_ver != GENERAL_EXT_VERSION {
                return Err(Status::RuntimeUnsupportedExtrinsicVersion);
            }
            (after, EXTENSION_COUNT, STAGE_EXTENSION)
        }
        SIGNED if version == SIGNED_VERSION => (rest, EXTENSION_COUNT, STAGE_ADDRESS),
        _ => return Err(Status::RuntimeUnsupportedExtrinsicVersion),
    };
    let remaining = u32::try_from(body.len()).map_err(|_| Status::RuntimeDecodeMalformed)?;
    Ok(CoreCursor { remaining, extension_count: ext_count, extension_index: 0, stage })
}

fn core_valid(state: CoreCursor, encoded_len: usize) -> bool {
    let Some(available) = encoded_len.checked_sub(cursor::MIN_EXTRINSIC_BYTES) else {
        return false;
    };
    let Ok(remaining) = usize::try_from(state.remaining) else { return false };
    if remaining > available {
        return false;
    }
    match state.stage {
        STAGE_ADDRESS | STAGE_SIGNATURE => {
            state.extension_count == EXTENSION_COUNT && state.extension_index == 0
        }
        STAGE_EXTENSION => {
            state.extension_count == EXTENSION_COUNT
                && state.extension_index <= state.extension_count
        }
        STAGE_CALL => state.extension_count == 0 && state.extension_index == 0,
        STAGE_DONE => {
            let counted = state.extension_count == 0 || state.extension_count == EXTENSION_COUNT;
            state.remaining == 0 && state.extension_index == state.extension_count && counted
        }
        _ => false,
    }
}

fn commit_part(
    state: &mut CoreCursor,
    encoded: &[u8],
    rest: &[u8],
    type_id: u32,
    kind: u8,
    ident: &'static [u8],
) -> Result<Option<ExtrinsicPart>, Status> {
    let consumed = encoded.len().saturating_sub(rest.len());
    let consumed_u32 = u32::try_from(consumed).map_err(|_| Status::RuntimeDecodeMalformed)?;
    state.remaining =
        state.remaining.checked_sub(consumed_u32).ok_or(Status::RuntimeDecodeMalformed)?;
    let slice = encoded.get(..consumed).ok_or(Status::RuntimeDecodeMalformed)?;
    Ok(Some(ExtrinsicPart {
        encoded: support::slice_from_bytes(slice),
        extension_identifier: support::slice_from_bytes(ident),
        type_id,
        kind,
        tail: [0; 3],
    }))
}

fn step_core(state: &mut CoreCursor, input: &[u8]) -> Result<Option<ExtrinsicPart>, Status> {
    if !core_valid(*state, input.len()) {
        return Err(Status::InvalidArgument);
    }
    let remaining = usize::try_from(state.remaining).map_err(|_| Status::InvalidArgument)?;
    let start = input.len().checked_sub(remaining).ok_or(Status::InvalidArgument)?;
    let encoded = input.get(start..).ok_or(Status::InvalidArgument)?;
    loop {
        match state.stage {
            STAGE_ADDRESS => {
                state.stage = STAGE_SIGNATURE;
                let rest = crate::skip::skip_type_180(encoded, Depth::ROOT)
                    .map_err(DecodeError::to_status)?;
                return commit_part(state, encoded, rest, 180, EXTRINSIC_PART_ADDRESS, &[]);
            }
            STAGE_SIGNATURE => {
                state.stage = STAGE_EXTENSION;
                let rest = crate::skip::skip_type_398(encoded, Depth::ROOT)
                    .map_err(DecodeError::to_status)?;
                return commit_part(state, encoded, rest, 398, EXTRINSIC_PART_SIGNATURE, &[]);
            }
            STAGE_EXTENSION => {
                if state.extension_index >= state.extension_count {
                    state.stage = STAGE_CALL;
                    continue;
                }
                let (ident, ty_id, rest) = skip_extension(state.extension_index, encoded)?;
                state.extension_index = state.extension_index.saturating_add(1);
                return commit_part(state, encoded, rest, ty_id, EXTRINSIC_PART_EXTENSION, ident);
            }
            STAGE_CALL => {
                state.stage = STAGE_DONE;
                let rest = crate::skip::skip_type_162(encoded, Depth::ROOT)
                    .map_err(DecodeError::to_status)?;
                if !rest.is_empty() {
                    return Err(Status::RuntimeDecodeMalformed);
                }
                return commit_part(state, encoded, rest, 162, EXTRINSIC_PART_CALL, &[]);
            }
            STAGE_DONE => return Ok(None),
            _ => return Err(Status::InvalidArgument),
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_decode(
    encoded: Slice,
    out_cursor: Option<NonNull<ExtrinsicCursor>>,
) -> Status {
    support::status((|| -> Result<(), Status> {
        let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
        let output = admission::admitted_struct(out_cursor)?;
        let _ = range::admit([Extent::pointee(Some(output))], [encoded.extent()])
            .map_err(Status::ranges)?;
        let mut core = open_core(input)?;
        core.stage = core.stage.to_le();
        let cursor = ExtrinsicCursor {
            state: ExtrinsicCursorState {
                tag: CURSOR_TAG,
                reserved: [0; align_of::<usize>() - size_of::<u32>()],
                encoded,
                core,
            },
            tail: [0; 48 - size_of::<ExtrinsicCursorState>()],
        };
        unsafe { output.write_unaligned(cursor) };
        Ok(())
    })())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_cursor_next(
    cursor: Option<NonNull<ExtrinsicCursor>>,
    out_part: Option<NonNull<ExtrinsicPart>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    support::status((|| -> Result<(), Status> {
        let carrier = admission::admitted_struct(cursor)?;
        let part_out = admission::admitted_struct(out_part)?;
        let flag = admission::admitted(out_has_value)?;
        let mut stored = unsafe { carrier.read_unaligned() };
        if stored.state.tag != CURSOR_TAG
            || stored.state.reserved != [0; align_of::<usize>() - size_of::<u32>()]
            || stored.tail != [0; 48 - size_of::<ExtrinsicCursorState>()]
            || stored.state.encoded.len < cursor::MIN_EXTRINSIC_BYTES
        {
            return Err(Status::InvalidArgument);
        }
        let _ = stored.state.encoded.extent().range().map_err(Status::extent)?;
        let _ = range::admit(
            [
                Extent::pointee(Some(carrier)),
                Extent::pointee(Some(part_out)),
                Extent::pointee(Some(flag)),
            ],
            [stored.state.encoded.extent()],
        )
        .map_err(Status::ranges)?;
        let input = unsafe { stored.state.encoded.bytes() }.map_err(Status::extent)?;
        let mut staged = stored.state.core;
        staged.stage = u32::from_le(staged.stage);
        let next_part = step_core(&mut staged, input)?;
        staged.stage = staged.stage.to_le();
        stored.state.core = staged;
        let present = u8::from(next_part.is_some());
        let part = match next_part {
            Some(p) => p,
            None => ExtrinsicPart::ZERO,
        };
        unsafe { carrier.write_unaligned(stored) };
        unsafe { part_out.write_unaligned(part) };
        unsafe { flag.write_unaligned(present) };
        Ok(())
    })())
}

unsafe fn write_signed_frame(
    signer: &AddressSigner<'_>,
    ext: *const BtSubtensorTransactionExtensions,
    ext_len: usize,
    call: *const BtSubtensorRuntimeCall,
    call_len: usize,
    output: &mut [u8],
) -> Result<(), Status> {
    let addr_len = signer.address.encoded_len().ok_or(Status::InvalidArgument)?;
    let sig_len =
        1usize.checked_add(signer.signature.bytes().len()).ok_or(Status::InvalidArgument)?;
    let inner_len = 1usize
        .checked_add(addr_len)
        .and_then(|v| v.checked_add(sig_len))
        .and_then(|v| v.checked_add(ext_len))
        .and_then(|v| v.checked_add(call_len))
        .ok_or(Status::InvalidArgument)?;
    let inner_u32 = u32::try_from(inner_len).map_err(|_| Status::InvalidArgument)?;
    let mut sink = Sink::write(output);
    sink.write_compact(u128::from(inner_u32)).map_err(EncodeError::to_status)?;
    sink.write_byte(0x80u8 | SIGNED_VERSION).map_err(EncodeError::to_status)?;
    sink.write_byte(signer.address_tag).map_err(EncodeError::to_status)?;
    match signer.address {
        Address::Id(id) => sink.write_bytes(id).map_err(EncodeError::to_status)?,
        Address::Raw(raw) => {
            let raw_u32 = u32::try_from(raw.len()).map_err(|_| Status::InvalidArgument)?;
            sink.write_compact(u128::from(raw_u32)).map_err(EncodeError::to_status)?;
            sink.write_bytes(raw).map_err(EncodeError::to_status)?;
        }
    }
    sink.write_byte(signer.signature_tag).map_err(EncodeError::to_status)?;
    sink.write_bytes(signer.signature.bytes()).map_err(EncodeError::to_status)?;
    unsafe { crate::extensions::encode_all_explicit(ext, &mut sink) }
        .map_err(EncodeError::to_status)?;
    unsafe { crate::encode::encode_type_162(call, Depth::ROOT, &mut sink) }
        .map_err(EncodeError::to_status)?;
    if sink.position() != output.len() {
        return Err(Status::RuntimeEncodeMismatch);
    }
    Ok(())
}

unsafe fn encode_signed_account<S: Copy>(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<S>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
    sig_tag: u8,
    to_sig: for<'b> fn(&'b S) -> MultiSignature<'b>,
) -> Result<(), Status> {
    let ext_ptr = if size_of::<BtSubtensorTransactionExtensions>() == 0 {
        NonNull::dangling()
    } else {
        admission::admitted_struct(extensions)?
    };
    let acc_ptr = slice::unaligned(account_id).map_err(Status::pointer)?;
    let sig_ptr = slice::unaligned(signature).map_err(Status::pointer)?;
    let call_ptr = admission::admitted_struct(call)?;
    let written = admission::admitted(out_written)?;
    let out_ext = output.extent();
    let _ = out_ext.range().map_err(Status::extent)?;
    let len_ext = Extent::pointee(Some(written));
    let ext_in = if size_of::<BtSubtensorTransactionExtensions>() == 0 {
        Extent::elements(ptr::null::<u8>(), 0)
    } else {
        Extent::pointee(Some(ext_ptr))
    };
    let separated = range::admit(
        [out_ext, len_ext],
        [
            ext_in,
            Extent::pointee(Some(acc_ptr)),
            Extent::pointee(Some(sig_ptr)),
            Extent::pointee(Some(call_ptr)),
        ],
    )
    .map_err(Status::ranges)?;
    let empty = Extent::elements(ptr::null::<u8>(), 0);
    let mut lending = Lending::new(&[out_ext, empty], &[len_ext, empty]).map_err(Status::extent)?;
    let mut m_call = Sink::measure(&mut lending);
    unsafe {
        crate::encode::encode_type_162(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut m_call)
    }
    .map_err(EncodeError::to_status)?;
    let call_len = m_call.position();
    let mut m_ext = Sink::measure(&mut lending);
    unsafe { crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut m_ext) }
        .map_err(EncodeError::to_status)?;
    let ext_len = m_ext.position();
    let acc = unsafe { acc_ptr.read_unaligned() };
    let sig = unsafe { sig_ptr.read_unaligned() };
    let signer = AddressSigner {
        address_tag: ADDRESS_TAG,
        address: Address::Id(&acc.bytes),
        signature_tag: sig_tag,
        signature: to_sig(&sig),
    };
    let required = signed::encoded_len(signer.signature.scheme(), ext_len, call_len)
        .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let target = unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    unsafe {
        write_signed_frame(
            &signer,
            ext_ptr.as_ptr().cast_const(),
            ext_len,
            call_ptr.as_ptr().cast_const(),
            call_len,
            target,
        )
    }?;
    unsafe { written.write_unaligned(required) };
    Ok(())
}

unsafe fn encode_signed_raw<S: Copy>(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<S>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
    sig_tag: u8,
    to_sig: for<'b> fn(&'b S) -> MultiSignature<'b>,
) -> Result<(), Status> {
    let ext_ptr = if size_of::<BtSubtensorTransactionExtensions>() == 0 {
        NonNull::dangling()
    } else {
        admission::admitted_struct(extensions)?
    };
    let raw_bytes = unsafe { raw_address.bytes() }.map_err(Status::extent)?;
    let sig_ptr = slice::unaligned(signature).map_err(Status::pointer)?;
    let call_ptr = admission::admitted_struct(call)?;
    let written = admission::admitted(out_written)?;
    let out_ext = output.extent();
    let _ = out_ext.range().map_err(Status::extent)?;
    let len_ext = Extent::pointee(Some(written));
    let ext_in = if size_of::<BtSubtensorTransactionExtensions>() == 0 {
        Extent::elements(ptr::null::<u8>(), 0)
    } else {
        Extent::pointee(Some(ext_ptr))
    };
    let separated = range::admit(
        [out_ext, len_ext],
        [
            ext_in,
            raw_address.extent(),
            Extent::pointee(Some(sig_ptr)),
            Extent::pointee(Some(call_ptr)),
        ],
    )
    .map_err(Status::ranges)?;
    let empty = Extent::elements(ptr::null::<u8>(), 0);
    let mut lending = Lending::new(&[out_ext, empty], &[len_ext, empty]).map_err(Status::extent)?;
    let mut m_call = Sink::measure(&mut lending);
    unsafe {
        crate::encode::encode_type_162(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut m_call)
    }
    .map_err(EncodeError::to_status)?;
    let call_len = m_call.position();
    let mut m_ext = Sink::measure(&mut lending);
    unsafe { crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut m_ext) }
        .map_err(EncodeError::to_status)?;
    let ext_len = m_ext.position();
    let sig = unsafe { sig_ptr.read_unaligned() };
    let signer = AddressSigner {
        address_tag: RAW_ADDRESS_TAG,
        address: Address::Raw(raw_bytes),
        signature_tag: sig_tag,
        signature: to_sig(&sig),
    };
    let required = signed::encoded_len_with_raw_address(
        raw_bytes.len(),
        signer.signature.scheme(),
        ext_len,
        call_len,
    )
    .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let target = unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    unsafe {
        write_signed_frame(
            &signer,
            ext_ptr.as_ptr().cast_const(),
            ext_len,
            call_ptr.as_ptr().cast_const(),
            call_len,
            target,
        )
    }?;
    unsafe { written.write_unaligned(required) };
    Ok(())
}

unsafe fn sign_extrinsic<
    const N: usize,
    Secret,
    I: FnOnce(
        &Secret,
        Option<&Sr25519SigningEntropy>,
        &[u8],
        &mut [u8; ss58::ACCOUNT_ID_BYTES],
        &mut [u8; N],
    ) -> Result<(), Status>,
>(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    secret: Option<NonNull<Secret>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
    scheme: SigningScheme,
    sig_tag: u8,
    identity: I,
    to_sig: for<'b> fn(&'b [u8; N]) -> MultiSignature<'b>,
) -> Result<(), Status> {
    let ext_ptr = if size_of::<BtSubtensorTransactionExtensions>() == 0 {
        NonNull::dangling()
    } else {
        admission::admitted_struct(extensions)?
    };
    let call_ptr = admission::admitted_struct(call)?;
    let secret_ptr = slice::unaligned(secret).map_err(Status::pointer)?;
    let entropy_ptr = if matches!(scheme, SigningScheme::Sr25519) {
        Some(slice::unaligned(entropy).map_err(Status::pointer)?)
    } else {
        None
    };
    let written = admission::admitted(out_written)?;
    let out_ext = output.extent();
    let _ = out_ext.range().map_err(Status::extent)?;
    let len_ext = Extent::pointee(Some(written));
    let ext_in = if size_of::<BtSubtensorTransactionExtensions>() == 0 {
        Extent::elements(ptr::null::<u8>(), 0)
    } else {
        Extent::pointee(Some(ext_ptr))
    };
    let separated = range::admit(
        [out_ext, len_ext],
        [
            ext_in,
            Extent::pointee(Some(call_ptr)),
            Extent::pointee(Some(secret_ptr)),
            Extent::pointee(entropy_ptr),
        ],
    )
    .map_err(Status::ranges)?;
    let empty = Extent::elements(ptr::null::<u8>(), 0);
    let mut lending = Lending::new(&[out_ext, empty], &[len_ext, empty]).map_err(Status::extent)?;
    let mut m_call = Sink::measure(&mut lending);
    unsafe {
        crate::encode::encode_type_162(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut m_call)
    }
    .map_err(EncodeError::to_status)?;
    let call_len = m_call.position();
    let mut m_ext = Sink::measure(&mut lending);
    unsafe { crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut m_ext) }
        .map_err(EncodeError::to_status)?;
    let ext_len = m_ext.position();
    let mut m_imp = Sink::measure(&mut lending);
    unsafe { crate::extensions::encode_all_implicit(ext_ptr.as_ptr().cast_const(), &mut m_imp) }
        .map_err(EncodeError::to_status)?;
    let imp_len = m_imp.position();
    let payload_len =
        message::payload_len(call_len, ext_len, imp_len).ok_or(Status::InvalidArgument)?;
    let required = signed::encoded_len(scheme, ext_len, call_len).ok_or(Status::InvalidArgument)?;
    if output.len < required {
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let mut direct = Zeroizing::new([0u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES]);
    let mut digest = Zeroizing::new([0u8; hash::BLAKE2_256_BYTES]);
    let signing_msg: &[u8] = if message::is_direct(payload_len) {
        let slot = direct.get_mut(..payload_len).ok_or(Status::RuntimeEncodeMismatch)?;
        let mut sink = Sink::write(slot);
        unsafe {
            crate::encode::encode_type_162(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut sink)
        }
        .map_err(EncodeError::to_status)?;
        unsafe { crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut sink) }
            .map_err(EncodeError::to_status)?;
        unsafe { crate::extensions::encode_all_implicit(ext_ptr.as_ptr().cast_const(), &mut sink) }
            .map_err(EncodeError::to_status)?;
        direct.get(..payload_len).ok_or(Status::RuntimeEncodeMismatch)?
    } else {
        let mut sink = Sink::Blake2_256(Blake2b::EMPTY);
        unsafe {
            crate::encode::encode_type_162(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut sink)
        }
        .map_err(EncodeError::to_status)?;
        unsafe { crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut sink) }
            .map_err(EncodeError::to_status)?;
        unsafe { crate::extensions::encode_all_implicit(ext_ptr.as_ptr().cast_const(), &mut sink) }
            .map_err(EncodeError::to_status)?;
        if let Sink::Blake2_256(mut hasher) = sink {
            hasher.finalize_public(&mut digest);
        }
        digest.as_slice()
    };
    let mut account = Zeroizing::new([0u8; ss58::ACCOUNT_ID_BYTES]);
    let mut sig_bytes = Zeroizing::new([0u8; N]);
    let key_ref = unsafe { secret_ptr.as_ref() };
    let random_ref = entropy_ptr.map(|p| unsafe { p.as_ref() });
    identity(key_ref, random_ref, signing_msg, &mut account, &mut sig_bytes)?;
    let signer = AddressSigner {
        address_tag: ADDRESS_TAG,
        address: Address::Id(&account),
        signature_tag: sig_tag,
        signature: to_sig(&sig_bytes),
    };
    let target = unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    unsafe {
        write_signed_frame(
            &signer,
            ext_ptr.as_ptr().cast_const(),
            ext_len,
            call_ptr.as_ptr().cast_const(),
            call_len,
            target,
        )
    }?;
    unsafe { written.write_unaligned(required) };
    Ok(())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_ed25519_encode(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Ed25519Signature>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        encode_signed_account(
            extensions,
            account_id,
            signature,
            call,
            out,
            out_written,
            SIG_TAGS[0],
            |s| MultiSignature::Ed25519(&s.bytes),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_sr25519_encode(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Sr25519Signature>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        encode_signed_account(
            extensions,
            account_id,
            signature,
            call,
            out,
            out_written,
            SIG_TAGS[1],
            |s| MultiSignature::Sr25519(&s.bytes),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_ecdsa_encode(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<EcdsaSignature>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        encode_signed_account(
            extensions,
            account_id,
            signature,
            call,
            out,
            out_written,
            SIG_TAGS[2],
            |s| MultiSignature::Ecdsa(&s.bytes),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_ed25519_raw_address_encode(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<Ed25519Signature>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        encode_signed_raw(
            extensions,
            raw_address,
            signature,
            call,
            out,
            out_written,
            SIG_TAGS[0],
            |s| MultiSignature::Ed25519(&s.bytes),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_sr25519_raw_address_encode(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<Sr25519Signature>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        encode_signed_raw(
            extensions,
            raw_address,
            signature,
            call,
            out,
            out_written,
            SIG_TAGS[1],
            |s| MultiSignature::Sr25519(&s.bytes),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_ecdsa_raw_address_encode(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<EcdsaSignature>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        encode_signed_raw(
            extensions,
            raw_address,
            signature,
            call,
            out,
            out_written,
            SIG_TAGS[2],
            |s| MultiSignature::Ecdsa(&s.bytes),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_ed25519_sign(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    seed: Option<NonNull<Ed25519Seed>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        sign_extrinsic::<64, _, _>(
            extensions,
            call,
            seed,
            None,
            output,
            out_written,
            SigningScheme::Ed25519,
            SIG_TAGS[0],
            |k, _, m, a, s| signers::ed25519_identity(k, m, a, s),
            |b| MultiSignature::Ed25519(b),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_sr25519_sign(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    keypair: Option<NonNull<Sr25519Keypair>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        sign_extrinsic::<64, _, _>(
            extensions,
            call,
            keypair,
            entropy,
            output,
            out_written,
            SigningScheme::Sr25519,
            SIG_TAGS[1],
            |k, e, m, a, s| {
                signers::sr25519_identity(k, e.ok_or(Status::InvalidArgument)?, m, a, s)
            },
            |b| MultiSignature::Sr25519(b),
        )
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_extrinsic_ecdsa_sign(
    extensions: Option<NonNull<BtSubtensorTransactionExtensions>>,
    call: Option<NonNull<BtSubtensorRuntimeCall>>,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    support::status(unsafe {
        sign_extrinsic::<65, _, _>(
            extensions,
            call,
            private_key,
            None,
            output,
            out_written,
            SigningScheme::Ecdsa,
            SIG_TAGS[2],
            |k, _, m, a, s| signers::ecdsa_identity(k, m, a, s),
            |b| MultiSignature::Ecdsa(b),
        )
    })
}
