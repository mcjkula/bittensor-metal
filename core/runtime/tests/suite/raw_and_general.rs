//! `MultiAddress::Raw` signed framing, streaming unshortened signing payloads (`<= 16 MiB`),
//! and General-v5 (`0x45`, `ext_version == 0`) extrinsic decoding in mixed blocks.

use bittensor_crypto::hash;
use bittensor_metadata::decode::extrinsic::ExtensionOrder;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::registry::static_registry::{Definition, Entry, Records, StaticRegistry};
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::value::WalkError;
use bittensor_runtime::cursor::static_decoder::StaticDecoder;
use bittensor_runtime::cursor::{CursorError, Decoder, ExtrinsicCursor, PartKind};
use bittensor_runtime::encoding::{self, TagError, VariantError};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::message::{self, FeedError, Payload};
use bittensor_runtime::signed::in_place::{self, InPlaceError, Placed};
use bittensor_runtime::signed::{
    self, Address, AddressSigner, EncodeError, MultiSignature, PartsError, Signer,
};
use bittensor_scale::{compact, primitive, sequence};

use crate::fixture;

/// Subtensor v499 `MultiAddress::Raw` proof byte lengths and their SCALE compact prefixes.
const RAW_PROOF_PROFILES: [(usize, [u8; 2]); 4] =
    [(106, [0xA9, 0x01]), (1_669, [0x15, 0x1A]), (3_179, [0xAD, 0x31]), (5_367, [0xDD, 0x53])];

/// Carrier signature placed in `MultiSignature::Ed25519` for PQ extrinsics.
const CARRIER_SIGNATURE: [u8; 64] = [0x4D; 64];

/// Sentinel byte verifying failure atomicity leaves caller buffers untouched.
const UNTOUCHED: u8 = 0xA5;

/// Sample `System::remark([1, 2, 3])` call on the pinned Subtensor metadata.
const REMARK_CALL: [u8; 6] = [0, 0, 12, 1, 2, 3];

/// Extension count of the pinned Subtensor metadata.
const PINNED_EXTENSION_COUNT: usize = 13;

/// Static registry type ids for zero-extension `StaticDecoder` tests.
const UNIT_STATIC_IDS: [TypeId; 1] = [TypeId::new(0)];

/// Static registry entries with one `u8` primitive call type for zero-extension `StaticDecoder`.
const UNIT_STATIC_ENTRIES: [Entry; 1] = [Entry {
    path: Records { start: 0, end: 0, count: 0 },
    definition: Definition::Primitive(Primitive::U8),
    zero_depth: None,
}];

/// Static registry backing [`ZERO_EXT_DECODER`].
const UNIT_STATIC_REGISTRY: StaticRegistry<'static> =
    StaticRegistry::new(1, &UNIT_STATIC_IDS, &UNIT_STATIC_ENTRIES, &[]);

/// `StaticDecoder` supporting extrinsic versions 4 and 5 with zero transaction extensions.
const ZERO_EXT_DECODER: StaticDecoder = StaticDecoder {
    versions: &[4, 5],
    extensions: &[],
    address: TypeId::new(0),
    signature: TypeId::new(0),
    call: TypeId::new(0),
    registry: &UNIT_STATIC_REGISTRY,
};

/// Returns the implicit extension bytes for the pinned Subtensor metadata.
fn pinned_implicit() -> [u8; fixture::IMPLICIT_BYTES] {
    let parts: [&[u8]; 3] = [
        &subtensor_metadata::SPEC_VERSION.to_le_bytes(),
        &subtensor_metadata::TRANSACTION_VERSION.to_le_bytes(),
        &[0_u8; 65],
    ];
    <[u8; fixture::IMPLICIT_BYTES]>::try_from(parts.concat()).unwrap()
}

/// Returns deterministic non-zero raw proof bytes of length `len`.
fn raw_proof_bytes(len: usize) -> Vec<u8> {
    (0..len).map(|index| u8::try_from((index % 251) + 1).unwrap()).collect()
}

/// Copies `source` into `destination`, which has the same length.
fn write_slice(destination: &mut [u8], source: &[u8]) {
    assert_eq!(destination.len(), source.len());
    for (slot, &byte) in destination.iter_mut().zip(source) {
        *slot = byte;
    }
}

/// Builds a General-v5 (`0x45`) extrinsic with the given extension version, extensions, and call.
fn general_v5_bytes(extension_version: u8, extension: &[u8], call: &[u8]) -> Vec<u8> {
    let body_len = 2_usize + extension.len() + call.len();
    let mut encoded = fixture::compact_bytes(u128::try_from(body_len).unwrap());
    encoded.push(0x45);
    encoded.push(extension_version);
    encoded.extend_from_slice(extension);
    encoded.extend_from_slice(call);
    encoded
}

/// Walks every part of `encoded` with `decoder` and asserts it matches `MetadataView` stepping.
fn collect_parts<'bytes>(
    metadata: &'bytes Metadata<'bytes>,
    encoded: &'bytes [u8],
) -> Vec<(PartKind<'bytes>, &'bytes [u8])> {
    let decoder = Decoder::Metadata(metadata);
    let mut cursor = ExtrinsicCursor::open(decoder, encoded).unwrap();
    let view = metadata.view();
    let mut view_cursor = ExtrinsicCursor::new_metadata_view(&view, encoded).unwrap();
    assert_eq!(cursor, view_cursor);

    let mut parts = Vec::new();
    while let Some(part) = cursor.next(decoder, encoded).unwrap() {
        let view_part = view_cursor.next_metadata_view(&view, encoded).unwrap().unwrap();
        assert_eq!(part, view_part);
        assert_eq!(cursor, view_cursor);
        parts.push((part.kind, part.encoded));
    }
    assert_eq!(cursor.next(decoder, encoded), Ok(None));
    assert_eq!(view_cursor.next_metadata_view(&view, encoded), Ok(None));
    parts
}

/// Builds the expected signed-v4 wire bytes for a `MultiAddress::Raw` extrinsic.
fn expected_raw_wire(raw_tag: u8, compact_prefix: &[u8], raw: &[u8], signature_tag: u8) -> Vec<u8> {
    let mut body = Vec::new();
    body.push(0x84);
    body.push(raw_tag);
    body.extend_from_slice(compact_prefix);
    body.extend_from_slice(raw);
    body.push(signature_tag);
    body.extend_from_slice(&CARRIER_SIGNATURE);
    body.extend_from_slice(&fixture::EXTENSION);
    body.extend_from_slice(&REMARK_CALL);
    let mut wire = fixture::compact_bytes(u128::try_from(body.len()).unwrap());
    wire.extend_from_slice(&body);
    wire
}

/// Checks `write_address_parts`, `encode_address`, `in_place`, and cursor decode for one profile.
fn verify_raw_profile(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    signer: &AddressSigner<'_>,
    expected_compact: [u8; 2],
    raw: &[u8],
) {
    let scheme = signer.signature.scheme();
    let expected_len = signed::encoded_len_with_raw_address(
        raw.len(),
        scheme,
        fixture::EXTENSION.len(),
        REMARK_CALL.len(),
    )
    .unwrap();
    assert_eq!(
        signed::encoded_len_with_address(
            signer.address,
            scheme,
            fixture::EXTENSION.len(),
            REMARK_CALL.len(),
        ),
        Some(expected_len)
    );
    let expected_wire =
        expected_raw_wire(signer.address_tag, &expected_compact, raw, signer.signature_tag);
    assert_eq!(expected_wire.len(), expected_len);

    let mut short = vec![UNTOUCHED; expected_len - 1];
    assert_eq!(
        signed::write_address_parts(signer, &fixture::EXTENSION, &REMARK_CALL, &mut short),
        Err(PartsError::OutputTooSmall { required: expected_len })
    );
    assert!(short.iter().all(|&byte| byte == UNTOUCHED));

    let mut parts_out = vec![UNTOUCHED; expected_len];
    assert_eq!(
        signed::write_address_parts(signer, &fixture::EXTENSION, &REMARK_CALL, &mut parts_out),
        Ok(expected_len)
    );
    assert_eq!(parts_out, expected_wire);

    let mut encoded_out = vec![UNTOUCHED; expected_len];
    assert_eq!(
        signed::encode_address(
            metadata,
            payload,
            signer.address,
            signer.signature,
            &mut encoded_out,
        ),
        Ok(expected_len)
    );
    assert_eq!(encoded_out, expected_wire);

    verify_raw_in_place(signer, &expected_wire);
    verify_raw_cursor_decode(metadata, signer, expected_compact, raw, &expected_wire);
}

/// Verifies separate, overlapped, and atomic-short `in_place::write_constructed_address`.
fn verify_raw_in_place(signer: &AddressSigner<'_>, expected_wire: &[u8]) {
    let expected_len = expected_wire.len();
    let mut in_place_out = vec![UNTOUCHED; expected_len];
    let mut staging = [0_u8; fixture::EXTENSION.len()];
    assert_eq!(
        in_place::write_constructed_address(
            signer,
            &Placed::apart(&fixture::EXTENSION),
            &Placed::apart(&REMARK_CALL),
            &mut staging,
            &mut in_place_out,
        ),
        Ok(expected_len)
    );
    assert_eq!(in_place_out, expected_wire);

    let mut overlapped = vec![UNTOUCHED; expected_len];
    write_slice(&mut overlapped[..REMARK_CALL.len()], &REMARK_CALL);
    let extension_start = REMARK_CALL.len();
    let extension_end = extension_start + fixture::EXTENSION.len();
    write_slice(&mut overlapped[extension_start..extension_end], &fixture::EXTENSION);
    let placed_call = Placed { before: &[], within: 0..REMARK_CALL.len(), after: &[] };
    let placed_ext = Placed { before: &[], within: extension_start..extension_end, after: &[] };
    assert_eq!(
        in_place::write_constructed_address(
            signer,
            &placed_ext,
            &placed_call,
            &mut staging,
            &mut overlapped,
        ),
        Ok(expected_len)
    );
    assert_eq!(overlapped, expected_wire);

    let mut short_in_place = vec![UNTOUCHED; expected_len - 1];
    let mut untouched_staging = [0x5A_u8; fixture::EXTENSION.len()];
    assert_eq!(
        in_place::write_constructed_address(
            signer,
            &Placed::apart(&fixture::EXTENSION),
            &Placed::apart(&REMARK_CALL),
            &mut untouched_staging,
            &mut short_in_place,
        ),
        Err(InPlaceError::OutputTooSmall { required: expected_len })
    );
    assert!(short_in_place.iter().all(|&byte| byte == UNTOUCHED));
    assert_eq!(untouched_staging, [0x5A; fixture::EXTENSION.len()]);
}

/// Verifies `ExtrinsicCursor` decodes a `MultiAddress::Raw` extrinsic back to its exact parts.
fn verify_raw_cursor_decode(
    metadata: &Metadata<'_>,
    signer: &AddressSigner<'_>,
    expected_compact: [u8; 2],
    raw: &[u8],
    expected_wire: &[u8],
) {
    let decoded = collect_parts(metadata, expected_wire);
    assert_eq!(decoded.len(), PINNED_EXTENSION_COUNT + 3);
    assert_eq!(decoded[0].0, PartKind::Address);
    assert_eq!(decoded[0].1, [&[signer.address_tag][..], &expected_compact, raw].concat());
    assert_eq!(decoded[1].0, PartKind::Signature);
    assert_eq!(decoded[1].1, [&[signer.signature_tag][..], &CARRIER_SIGNATURE].concat());
    let mut extension_bytes = Vec::new();
    for (kind, bytes) in &decoded[2..PINNED_EXTENSION_COUNT + 2] {
        assert!(matches!(kind, PartKind::Extension(_)));
        extension_bytes.extend_from_slice(bytes);
    }
    assert_eq!(extension_bytes, fixture::EXTENSION);
    assert_eq!(decoded[PINNED_EXTENSION_COUNT + 2], (PartKind::Call, &REMARK_CALL[..]));
}

/// Returns a copy of the pinned metadata with all extension versions incremented past zero.
fn metadata_without_ext_version_zero(metadata: &Metadata<'_>) -> Vec<u8> {
    let mut edited = Vec::from(subtensor_metadata::METADATA);
    let ExtensionOrder::Indexed(versions) = metadata.extrinsic().unwrap().extension_order else {
        panic!("Subtensor V16 metadata does not use indexed extension order");
    };
    let offset = versions.bytes.as_ptr().addr() - subtensor_metadata::METADATA.as_ptr().addr();
    let mut reader = versions.bytes;
    for _ in 0..versions.count {
        let version_offset = versions.bytes.len() - reader.len();
        let (version, rest) = primitive::decode::<u8>(reader).unwrap();
        edited[offset + version_offset] = version.checked_add(1).unwrap();
        let (count, mut rest) = sequence::decode_length(rest).unwrap();
        for _ in 0..count {
            let (_, next) = compact::decode::<u32>(rest).unwrap();
            rest = next;
        }
        reader = rest;
    }
    edited
}

#[test]
fn raw_address_framing_matches_subtensor_v499_lengths_and_prefixes() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let raw_tag = encoding::raw_address_tag(&metadata).unwrap().unwrap();
    assert_eq!(raw_tag, 2);
    let ed25519_tag = encoding::signature_tag(&metadata, SigningScheme::Ed25519).unwrap();
    let sr25519_tag = encoding::signature_tag(&metadata, SigningScheme::Sr25519).unwrap();
    let implicit = pinned_implicit();
    let payload =
        Payload { call: &REMARK_CALL, extension: &fixture::EXTENSION, implicit: &implicit };

    for (raw_len, expected_compact) in RAW_PROOF_PROFILES {
        let raw = raw_proof_bytes(raw_len);
        let address = Address::Raw(&raw);
        let expected_address_len = 1 + expected_compact.len() + raw_len;
        assert_eq!(Address::raw_encoded_len(raw_len), Some(expected_address_len));
        assert_eq!(address.encoded_len(), Some(expected_address_len));

        for (signature_tag, signature) in [
            (ed25519_tag, MultiSignature::Ed25519(&CARRIER_SIGNATURE)),
            (sr25519_tag, MultiSignature::Sr25519(&CARRIER_SIGNATURE)),
        ] {
            let signer = AddressSigner { address_tag: raw_tag, address, signature_tag, signature };
            verify_raw_profile(&metadata, &payload, &signer, expected_compact, &raw);
        }
    }
}

#[test]
fn address_id_and_raw_length_helpers_preserve_overflow_checks() {
    let account = [0x33_u8; 32];
    let signature = MultiSignature::Sr25519(&CARRIER_SIGNATURE);
    let legacy_signer =
        Signer { address_tag: 0, account_id: &account, signature_tag: 1, signature };
    let unified_signer = legacy_signer.as_address_signer();
    assert_eq!(unified_signer.address, Address::Id(&account));

    let expected_len =
        signed::encoded_len(SigningScheme::Sr25519, fixture::EXTENSION.len(), REMARK_CALL.len())
            .unwrap();
    assert_eq!(
        signed::encoded_len_with_address(
            Address::Id(&account),
            SigningScheme::Sr25519,
            fixture::EXTENSION.len(),
            REMARK_CALL.len(),
        ),
        Some(expected_len)
    );

    let mut legacy_out = vec![0_u8; expected_len];
    let mut unified_out = vec![0_u8; expected_len];
    assert_eq!(
        signed::write_parts(&legacy_signer, &fixture::EXTENSION, &REMARK_CALL, &mut legacy_out),
        Ok(expected_len)
    );
    assert_eq!(
        signed::write_address_parts(
            &unified_signer,
            &fixture::EXTENSION,
            &REMARK_CALL,
            &mut unified_out,
        ),
        Ok(expected_len)
    );
    assert_eq!(legacy_out, unified_out);

    assert_eq!(Address::raw_encoded_len(usize::MAX), None);
    assert_eq!(
        signed::encoded_len_with_raw_address(usize::MAX, SigningScheme::Ed25519, 0, 0),
        None
    );
    assert_eq!(
        signed::encoded_len_with_raw_address(106, SigningScheme::Ed25519, usize::MAX, 0),
        None
    );
    if size_of::<usize>() > 4 {
        let over_u32 = usize::try_from(u32::MAX).unwrap() + 1;
        assert_eq!(Address::raw_encoded_len(over_u32), None);
        assert_eq!(
            signed::encoded_len_with_raw_address(over_u32, SigningScheme::Ed25519, 0, 0),
            None
        );
    }
}

#[test]
fn encode_address_raw_fails_atomically_when_multi_address_raw_is_absent() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let header = metadata.extrinsic_header().unwrap();
    let TypeDef::Variant(variants) = metadata.resolve(header.address_ty).unwrap().type_def else {
        panic!("MultiAddress is not a variant");
    };
    let raw_variant =
        variants.iter().map(Result::unwrap).find(|variant| variant.name == b"Raw").unwrap();
    let raw_offset =
        raw_variant.name.as_ptr().addr() - subtensor_metadata::METADATA.as_ptr().addr();
    let no_raw = fixture::replaced_at(subtensor_metadata::METADATA, raw_offset, b"Raw", b"Oth");
    let mut no_raw_space = fixture::workspace(&no_raw);
    let no_raw_meta = fixture::open(&no_raw, &mut no_raw_space);
    let implicit = pinned_implicit();
    let payload =
        Payload { call: &REMARK_CALL, extension: &fixture::EXTENSION, implicit: &implicit };
    let mut untouched = [UNTOUCHED; 256];
    assert_eq!(
        signed::encode_address(
            &no_raw_meta,
            &payload,
            Address::Raw(&[0x11; 106]),
            MultiSignature::Ed25519(&CARRIER_SIGNATURE),
            &mut untouched,
        ),
        Err(EncodeError::InvalidAddressTag(TagError::InvalidVariant(VariantError::MissingVariant)))
    );
    assert!(untouched.iter().all(|&byte| byte == UNTOUCHED));
}

#[test]
fn payload_feed_streams_unshortened_up_to_16_mib_while_preserving_classical_256_boundary() {
    assert_eq!(extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES, 16 * 1024 * 1024);

    let empty = Payload { call: &[], extension: &[], implicit: &[] };
    assert_eq!(empty.unshortened_byte_len(), Some(0));
    let mut chunks = 0_usize;
    assert_eq!(
        empty.feed(&mut |_| {
            chunks += 1;
        }),
        Ok(())
    );
    assert_eq!(chunks, 0);

    for total in [255_usize, 256, 257, 4_096] {
        let raw = raw_proof_bytes(total);
        let call_end = total / 2;
        let extension_end = call_end + (total - call_end) / 2;
        let payload = Payload {
            call: &raw[..call_end],
            extension: &raw[call_end..extension_end],
            implicit: &raw[extension_end..],
        };
        assert_eq!(payload.unshortened_byte_len(), Some(total));

        let mut streamed = Vec::new();
        assert_eq!(payload.feed(&mut |chunk| streamed.extend_from_slice(chunk)), Ok(()));
        assert_eq!(streamed, raw);

        let mut classical = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
        let written = message::write_transaction(&payload, &mut classical).unwrap();
        let mut fixed = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
        let fixed_message = message::write_transaction_fixed(&payload, &mut fixed).unwrap();
        assert_eq!(&classical[..written], fixed_message);
        if total <= 256 {
            assert_eq!(written, total);
            assert_eq!(&classical[..written], raw.as_slice());
        } else {
            assert_eq!(written, hash::BLAKE2_256_BYTES);
            let mut expected_digest = [0_u8; hash::BLAKE2_256_BYTES];
            hash::blake2_256(&raw, &mut expected_digest);
            assert_eq!(&classical[..written], &expected_digest);
            assert_ne!(streamed.as_slice(), &classical[..written]);
        }
    }

    let max_bytes = extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES;
    let half = vec![0x5C_u8; max_bytes / 2];
    let exact = Payload { call: &half, extension: &half[..max_bytes / 2 - 1], implicit: &[0x99] };
    assert_eq!(exact.byte_len(), Some(max_bytes));
    assert_eq!(exact.unshortened_byte_len(), Some(max_bytes));
    let mut fed_bytes = 0_usize;
    let mut last_byte = 0_u8;
    assert_eq!(
        exact.feed(&mut |chunk| {
            fed_bytes += chunk.len();
            if let Some(&byte) = chunk.last() {
                last_byte = byte;
            }
        }),
        Ok(())
    );
    assert_eq!(fed_bytes, max_bytes);
    assert_eq!(last_byte, 0x99);

    let over = Payload { call: &half, extension: &half, implicit: &[0x01] };
    assert_eq!(over.byte_len(), Some(max_bytes + 1));
    assert_eq!(over.unshortened_byte_len(), None);
    let mut called = false;
    assert_eq!(
        over.feed(&mut |_| {
            called = true;
        }),
        Err(FeedError::TooLarge)
    );
    assert!(!called);
}

/// Encodes a signed-v4 extrinsic carrying `address` and `signature`.
fn encode_signed_vec(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    address: Address<'_>,
    signature: MultiSignature<'_>,
) -> Vec<u8> {
    let required = signed::encoded_len_with_address(
        address,
        signature.scheme(),
        payload.extension.len(),
        payload.call.len(),
    )
    .unwrap();
    let mut output = vec![0_u8; required];
    assert_eq!(
        signed::encode_address(metadata, payload, address, signature, &mut output),
        Ok(required)
    );
    output
}

#[test]
fn cursor_decodes_mixed_block_of_bare_4_bare_5_signed_id_signed_raw_and_general_5() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let implicit = pinned_implicit();
    let payload =
        Payload { call: &REMARK_CALL, extension: &fixture::EXTENSION, implicit: &implicit };
    let account = [0x77_u8; 32];

    let mut bare_v4 = [0_u8; 64];
    let bare_v4_len = signed::write_bare(&metadata, &REMARK_CALL, &mut bare_v4).unwrap();
    let bare_v4 = Vec::from(&bare_v4[..bare_v4_len]);
    let mut bare_v5 = bare_v4.clone();
    bare_v5[1] = 5;

    let signed_id = encode_signed_vec(
        &metadata,
        &payload,
        Address::Id(&account),
        MultiSignature::Sr25519(&CARRIER_SIGNATURE),
    );
    let raw_hashed = raw_proof_bytes(106);
    let signed_raw_hashed = encode_signed_vec(
        &metadata,
        &payload,
        Address::Raw(&raw_hashed),
        MultiSignature::Sr25519(&CARRIER_SIGNATURE),
    );
    let raw_mldsa = raw_proof_bytes(5_367);
    let signed_raw_mldsa = encode_signed_vec(
        &metadata,
        &payload,
        Address::Raw(&raw_mldsa),
        MultiSignature::Ed25519(&CARRIER_SIGNATURE),
    );
    let general_v5 = general_v5_bytes(0, &fixture::EXTENSION, &REMARK_CALL);

    for (encoded, expected_parts, has_signer) in [
        (&bare_v4, 1_usize, false),
        (&bare_v5, 1, false),
        (&signed_id, PINNED_EXTENSION_COUNT + 3, true),
        (&signed_raw_hashed, PINNED_EXTENSION_COUNT + 3, true),
        (&signed_raw_mldsa, PINNED_EXTENSION_COUNT + 3, true),
        (&general_v5, PINNED_EXTENSION_COUNT + 1, false),
    ] {
        let parts = collect_parts(&metadata, encoded);
        assert_eq!(parts.len(), expected_parts);
        assert_eq!(parts[0].0 == PartKind::Address, has_signer);
        assert_eq!(parts.last(), Some(&(PartKind::Call, &REMARK_CALL[..])));
        if expected_parts == PINNED_EXTENSION_COUNT + 1 {
            let extension_bytes: Vec<u8> = parts[..PINNED_EXTENSION_COUNT]
                .iter()
                .flat_map(|(kind, bytes)| {
                    assert!(matches!(kind, PartKind::Extension(_)));
                    bytes.iter().copied()
                })
                .collect();
            assert_eq!(extension_bytes, fixture::EXTENSION);
        }
    }

    let zero_ext_general = [3_u8 << 2_u8, 0x45, 0, 0x2A];
    let mut static_cursor = ZERO_EXT_DECODER.open(&zero_ext_general).unwrap();
    let call_part = ZERO_EXT_DECODER.next(&zero_ext_general, &mut static_cursor).unwrap().unwrap();
    assert_eq!(call_part.kind, PartKind::Call);
    assert_eq!(call_part.encoded, &[0x2A]);
    assert_eq!(ZERO_EXT_DECODER.next(&zero_ext_general, &mut static_cursor), Ok(None));
}

#[test]
fn cursor_rejects_invalid_general_v5_preambles_and_extension_versions() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let decoder = Decoder::Metadata(&metadata);

    for bad_version in [0x00_u8, 0x03, 0x06, 0x44, 0x46, 0x85, 0xC4, 0xC5, 0xFF] {
        let mut encoded = general_v5_bytes(0, &fixture::EXTENSION, &REMARK_CALL);
        encoded[1] = bad_version;
        assert_eq!(
            ExtrinsicCursor::open(decoder, &encoded),
            Err(CursorError::UnsupportedExtrinsicVersion),
            "version byte 0x{bad_version:02X}"
        );
    }

    for bad_ext_version in [1_u8, 2, 0x7F, 0xFF] {
        let encoded = general_v5_bytes(bad_ext_version, &fixture::EXTENSION, &REMARK_CALL);
        assert_eq!(
            ExtrinsicCursor::open(decoder, &encoded),
            Err(CursorError::UnsupportedExtrinsicVersion),
            "ext_version {bad_ext_version}"
        );
    }

    assert_eq!(
        ExtrinsicCursor::open(decoder, &[1_u8 << 2_u8, 0x45]),
        Err(CursorError::MalformedExtrinsic)
    );

    let no_ext0 = metadata_without_ext_version_zero(&metadata);
    let mut no_ext0_space = fixture::workspace(&no_ext0);
    let no_ext0_meta = fixture::open(&no_ext0, &mut no_ext0_space);
    let valid_general = general_v5_bytes(0, &fixture::EXTENSION, &REMARK_CALL);
    assert_eq!(
        ExtrinsicCursor::open(Decoder::Metadata(&no_ext0_meta), &valid_general),
        Err(CursorError::UnsupportedExtrinsicVersion)
    );
}

#[test]
fn cursor_rejects_general_v5_truncation_and_trailing_bytes_atomically() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let decoder = Decoder::Metadata(&metadata);

    let mut outer_trailing = general_v5_bytes(0, &fixture::EXTENSION, &REMARK_CALL);
    outer_trailing.push(0x00);
    assert_eq!(
        ExtrinsicCursor::open(decoder, &outer_trailing),
        Err(CursorError::MalformedExtrinsic)
    );

    let mut call_with_trailing = Vec::from(REMARK_CALL);
    call_with_trailing.push(0xEE);
    let inner_trailing = general_v5_bytes(0, &fixture::EXTENSION, &call_with_trailing);
    let mut cursor = ExtrinsicCursor::open(decoder, &inner_trailing).unwrap();
    for _ in 0..PINNED_EXTENSION_COUNT {
        assert!(matches!(
            cursor.next(decoder, &inner_trailing),
            Ok(Some(part)) if matches!(part.kind, PartKind::Extension(_))
        ));
    }
    let before_call = cursor;
    assert_eq!(cursor.next(decoder, &inner_trailing), Err(CursorError::MalformedExtrinsic));
    assert_eq!(cursor, before_call);

    let truncated_call =
        general_v5_bytes(0, &fixture::EXTENSION, &REMARK_CALL[..REMARK_CALL.len() - 1]);
    let mut trunc_cursor = ExtrinsicCursor::open(decoder, &truncated_call).unwrap();
    for _ in 0..PINNED_EXTENSION_COUNT {
        let _ = trunc_cursor.next(decoder, &truncated_call).unwrap().unwrap();
    }
    let before_trunc = trunc_cursor;
    assert_eq!(
        trunc_cursor.next(decoder, &truncated_call),
        Err(CursorError::InvalidValue(WalkError::Malformed))
    );
    assert_eq!(trunc_cursor, before_trunc);

    let truncated_ext = general_v5_bytes(0, &fixture::EXTENSION[..1], &[]);
    let mut ext_cursor = ExtrinsicCursor::open(decoder, &truncated_ext).unwrap();
    let mut saw_error = false;
    for _ in 0..=PINNED_EXTENSION_COUNT {
        let before = ext_cursor;
        match ext_cursor.next(decoder, &truncated_ext) {
            Ok(Some(_)) => {}
            Ok(None) => panic!("truncated General-v5 unexpectedly succeeded"),
            Err(CursorError::InvalidValue(WalkError::Malformed)) => {
                assert_eq!(ext_cursor, before);
                saw_error = true;
                break;
            }
            Err(other) => panic!("unexpected error on truncated General-v5: {other:?}"),
        }
    }
    assert!(saw_error);
}
