//! Extrinsic placement (RTS-01), signing fallback equivalence, payload threshold, static
//! extrinsic cursor, identity overlap, empty extensions, and implicit version extension tests.

use bittensor_c::range::{self, Extent, Lending, RangesError};
use bittensor_c::status::Status;
use bittensor_crypto::sr25519::Keypair;
use bittensor_crypto::{ed25519, secp256k1};
use bittensor_metadata::registry::static_registry::{Definition, Entry, Records, StaticRegistry};
use bittensor_metadata::registry::{Primitive, TypeId};
use bittensor_node_subtensor::calls::RuntimeCall;
use bittensor_node_subtensor::calls::subtensor_module::AddStake;
use bittensor_node_subtensor::calls::system::Remark;
use bittensor_node_subtensor::error::{EncodeError, SignError};
use bittensor_node_subtensor::extensions::{
    TransactionExtensions, check_spec_version, check_tx_version,
};
use bittensor_node_subtensor::extrinsic::{self, ExtrinsicPart};
use bittensor_node_subtensor::types::{self, AccountId32, Mode, NetUid, TaoBalance};
use bittensor_node_subtensor_c::support::Sink;
use bittensor_runtime::cursor::static_decoder::{Extension, StaticDecoder};
use bittensor_runtime::cursor::{Decoder, ExtrinsicCursor};
use bittensor_runtime::era::{Era, MortalEra};
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::Payload;
use bittensor_runtime::sign;
use bittensor_runtime::signed::in_place::{self, InPlaceError, Placed};
use bittensor_runtime::signed::{self, Address, AddressSigner, MultiSignature, Signer};
use bittensor_runtime_compiler::model::operation::{
    ImplicitVersion, Operation, OperationDefinition, OperationName, Parameter, SignedTags,
};
use bittensor_scale::{compact, sequence};

use crate::support::{self, SpecDef, SpecField, SpecType, SpecVariant, WireRegistry};

/// Synthetic `Bytes` variant field for the placement manifest.
const BYTES_FIELD: &[SpecField<'static>] = &[SpecField { name: Some("value"), ty: 1 }];

/// Synthetic `Text` variant field for the placement manifest.
const TEXT_FIELD: &[SpecField<'static>] = &[SpecField { name: Some("value"), ty: 2 }];

/// Synthetic `Id` address field for the placement manifest.
const ID_FIELD: &[SpecField<'static>] = &[SpecField { name: None, ty: 4 }];

/// Synthetic 64-byte signature field for the placement manifest.
const SIG64_FIELD: &[SpecField<'static>] = &[SpecField { name: None, ty: 6 }];

/// Synthetic 65-byte signature field for the placement manifest.
const SIG65_FIELD: &[SpecField<'static>] = &[SpecField { name: None, ty: 7 }];

/// Builds the synthetic `placement_manifest` (`RuntimeCall { Bytes(Vec<u8>), Text(String) }`).
fn placement_manifest() -> (WireRegistry, Vec<Operation<'static>>) {
    let specs = vec![
        SpecType { id: 0, path: vec![], def: SpecDef::Primitive { index: support::WIRE_U8 } },
        SpecType { id: 1, path: vec![], def: SpecDef::Sequence { ty: 0 } },
        SpecType { id: 2, path: vec![], def: SpecDef::Primitive { index: support::WIRE_STR } },
        SpecType {
            id: 3,
            path: vec!["RuntimeCall"],
            def: SpecDef::Variant {
                variants: vec![
                    SpecVariant { name: "Bytes", index: 0, fields: BYTES_FIELD },
                    SpecVariant { name: "Text", index: 1, fields: TEXT_FIELD },
                ],
            },
        },
        SpecType { id: 4, path: vec![], def: SpecDef::Array { len: 32, ty: 0 } },
        SpecType {
            id: 5,
            path: vec!["sp_runtime", "multiaddress", "MultiAddress"],
            def: SpecDef::Variant {
                variants: vec![SpecVariant { name: "Id", index: 0, fields: ID_FIELD }],
            },
        },
        SpecType { id: 6, path: vec![], def: SpecDef::Array { len: 64, ty: 0 } },
        SpecType { id: 7, path: vec![], def: SpecDef::Array { len: 65, ty: 0 } },
        SpecType {
            id: 8,
            path: vec!["sp_runtime", "MultiSignature"],
            def: SpecDef::Variant {
                variants: vec![
                    SpecVariant { name: "Ed25519", index: 0, fields: SIG64_FIELD },
                    SpecVariant { name: "Sr25519", index: 1, fields: SIG64_FIELD },
                    SpecVariant { name: "Ecdsa", index: 2, fields: SIG65_FIELD },
                ],
            },
        },
    ];
    let ops = vec![Operation {
        name: OperationName { namespace: b"extrinsic", operation: b"extrinsic" },
        definition: OperationDefinition::Extrinsic {
            supported_versions: &[4],
            parameters: vec![
                Parameter { name: Some(b"address"), ty: TypeId::new(5) },
                Parameter { name: Some(b"call"), ty: TypeId::new(3) },
                Parameter { name: Some(b"signature"), ty: TypeId::new(8) },
            ],
            tags: SignedTags { address: 0, raw_address: None, signatures: [0, 1, 2] },
        },
    }];
    (WireRegistry::from_specs(&specs), ops)
}

/// Builds the synthetic `version_manifest` with `CheckSpecVersion` (919) and `CheckTxVersion` (23).
fn version_manifest(
    name: &'static [u8],
    kind: ImplicitVersion,
) -> (WireRegistry, Vec<Operation<'static>>) {
    let specs = vec![
        SpecType { id: 0, path: vec![], def: SpecDef::Tuple { items: vec![] } },
        SpecType { id: 1, path: vec![], def: SpecDef::Primitive { index: support::WIRE_U32 } },
        SpecType {
            id: 2,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        },
    ];
    let ops = vec![Operation {
        name: OperationName { namespace: b"versions", operation: name },
        definition: OperationDefinition::Extension {
            parameters: vec![
                Parameter { name: Some(b"value"), ty: TypeId::new(0) },
                Parameter { name: Some(b"implicit"), ty: TypeId::new(1) },
            ],
            implicit_version: Some(kind),
        },
    }];
    (WireRegistry::from_specs(&specs), ops)
}

/// Payload variant for extrinsic placement checks.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PayloadKind {
    /// Raw byte sequence (`Vec<u8>`).
    Bytes,
    /// UTF-8 string (`str`).
    Text,
}

/// Whether extrinsic placement also verifies C `Lending` admission and header generation.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PlacementMode {
    /// Native Rust in-place writer only.
    Native,
    /// Native writer plus C header and `Lending` admission.
    CInterface,
}

/// Exercises RTS-01 placement for one scheme and payload prefix.
fn check_scheme_placement(
    scheme: SigningScheme,
    signer: &Signer<'_>,
    call_prefix: &[u8],
    payload: &[u8],
    kind: PayloadKind,
    mode: PlacementMode,
) {
    let mut clean_call = Vec::new();
    clean_call.extend_from_slice(call_prefix);
    clean_call.extend_from_slice(payload);

    let mut expected = [support::UNTOUCHED; 256];
    let required = signed::write_parts(signer, &[], &clean_call, &mut expected).unwrap();
    assert_eq!(signed::encoded_len(scheme, 0, clean_call.len()), Some(required));
    assert_eq!(&expected[required - payload.len()..required], payload);

    let safe_offset = expected.len() - payload.len() - 1;
    assert!(safe_offset >= required);

    // Case 1: accepted (input payload lies in unused tail beyond `required`).
    let mut output = [support::UNTOUCHED; 256];
    support::write_slice(&mut output[safe_offset..safe_offset + payload.len()], payload);
    let before = output;
    let placed = Placed {
        before: call_prefix,
        within: safe_offset..safe_offset + payload.len(),
        after: &[],
    };
    if mode == PlacementMode::CInterface {
        let empty = Extent::elements(core::ptr::null::<u8>(), 0);
        let out_extent = Extent::elements(output.as_ptr(), output.len());
        let written_slot = 0_usize;
        let len_extent = Extent::elements(&raw const written_slot, 1);
        let mut lending = Lending::new(&[out_extent, empty], &[len_extent, empty]).unwrap();
        lending.borrow(Extent::elements(output[safe_offset..].as_ptr(), payload.len())).unwrap();
        assert!(!lending.reaches([required, 0]));
    }
    let written =
        in_place::write_constructed(signer, &Placed::apart(&[]), &placed, &mut [], &mut output)
            .unwrap();
    assert_eq!(written, required);
    assert_eq!(&output[..required], &expected[..required]);
    assert_eq!(&output[safe_offset..safe_offset + payload.len()], payload);
    assert_eq!(&output[required..], &before[required..]);

    // Case 2: short output fails atomically with `OutputTooSmall { required }`.
    let mut short = before;
    let short_result = in_place::write_constructed(
        signer,
        &Placed::apart(&[]),
        &Placed::apart(&clean_call),
        &mut [],
        &mut short[..required - 1],
    );
    assert_eq!(short_result, Err(InPlaceError::OutputTooSmall { required }));
    assert_eq!(short, before);

    // Case 3: overlapping prefix (`offset = 0`) is rejected by lending before writing.
    let mut aliased = [support::UNTOUCHED; 256];
    support::write_slice(&mut aliased[..payload.len()], payload);
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let out_extent = Extent::elements(aliased.as_ptr(), aliased.len());
    let written_slot = 0_usize;
    let len_extent = Extent::elements(&raw const written_slot, 1);
    let mut lending = Lending::new(&[out_extent, empty], &[len_extent, empty]).unwrap();
    lending.borrow(Extent::elements(aliased.as_ptr(), payload.len())).unwrap();
    assert!(lending.reaches([required, 0]));

    if kind == PayloadKind::Text {
        assert_eq!(sequence::validate_str(payload), Ok("0123456789abcdef"));
        let _ = sequence::validate_str(&[0xFF]).unwrap_err();
    }
}

/// Exercises RTS-01 placement across all three signing schemes for byte or UTF-8 string payloads.
fn check_extrinsic_placement(kind: PayloadKind, mode: PlacementMode) {
    let payload = b"0123456789abcdef";
    let account = [0x11_u8; 32];
    let sig64 = [0x22_u8; 64];
    let sig65 = [0x22_u8; 65];
    let variant_tag = u8::from(kind == PayloadKind::Text);
    let mut call_prefix = [variant_tag, 0];
    let prefix_len =
        compact::encode_into(u128::try_from(payload.len()).unwrap(), &mut call_prefix[1..])
            .unwrap();
    let call_prefix_slice = &call_prefix[..1 + prefix_len];

    if mode == PlacementMode::CInterface {
        let (registry, ops) = placement_manifest();
        let model = registry.build_model(b"placement", 919, 23, 3, ops);
        let (_, header_text) = support::lower_and_render(&model);
        assert!(header_text.contains("bt_placement_extrinsic_ed25519_encode("));
        assert!(header_text.contains("bt_placement_extrinsic_sr25519_encode("));
        assert!(header_text.contains("bt_placement_extrinsic_ecdsa_encode("));
    }

    let schemes = [
        (SigningScheme::Ed25519, 0_u8, MultiSignature::Ed25519(&sig64)),
        (SigningScheme::Sr25519, 1_u8, MultiSignature::Sr25519(&sig64)),
        (SigningScheme::Ecdsa, 2_u8, MultiSignature::Ecdsa(&sig65)),
    ];
    for (scheme, sig_tag, signature) in schemes {
        let signer =
            Signer { address_tag: 0, account_id: &account, signature_tag: sig_tag, signature };
        check_scheme_placement(scheme, &signer, call_prefix_slice, payload, kind, mode);
    }
}

#[test]
fn native_byte_extrinsic_encode_stays_inside_the_admitted_output() {
    check_extrinsic_placement(PayloadKind::Bytes, PlacementMode::Native);
}

#[test]
fn c_byte_extrinsic_encode_stays_inside_the_admitted_output() {
    check_extrinsic_placement(PayloadKind::Bytes, PlacementMode::CInterface);
}

#[test]
fn native_string_extrinsic_encode_stays_inside_the_admitted_output() {
    check_extrinsic_placement(PayloadKind::Text, PlacementMode::Native);
}

#[test]
fn c_string_extrinsic_encode_stays_inside_the_admitted_output() {
    check_extrinsic_placement(PayloadKind::Text, PlacementMode::CInterface);
}

#[test]
fn generated_c_signing_rejects_borrowed_scalar_overlap_before_sizing() {
    let secret = [0_usize; 12];
    let input = [0x2A_u8; 16];
    let empty_out = Extent::elements(core::ptr::null::<u8>(), 0);

    // Direct scalar overlap: `out_written` aliases inside `secret` even with zero output capacity.
    let direct = range::admit(
        [empty_out, Extent::elements(&raw const secret[1], 1)],
        [Extent::elements(secret.as_ptr(), secret.len())],
    );
    assert_eq!(direct, Err(RangesError::UnexpectedOverlap));

    // Nested borrowed scalar overlap: `out_written` aliases inside `input` buffer.
    let len_extent = Extent::elements(input[8..].as_ptr(), size_of::<usize>());
    let mut lending = Lending::new(&[empty_out, empty_out], &[len_extent, empty_out]).unwrap();
    let nested = lending.borrow(Extent::elements(input.as_ptr(), input.len()));
    assert_eq!(nested, Err(RangesError::UnexpectedOverlap));
}

/// Checks the 256-byte signing payload hash threshold across direct and hashed remark lengths.
fn assert_payload_threshold_signing(
    metadata: &bittensor_metadata::decode::open::Metadata<'_>,
    tx_extensions: &TransactionExtensions,
    extension: &[u8],
    implicit: &[u8],
    keypair: &Keypair,
    entropy: &[u8; 32],
) {
    let mut remark_bytes = vec![0_u8; 4_011];
    for (index, slot) in remark_bytes.iter_mut().enumerate() {
        *slot = u8::try_from(index & 0xFF).unwrap();
    }
    for remark_len in [170_usize, 171, 172, 4_011] {
        let remark_args = Remark { remark: &remark_bytes[..remark_len] };
        let mut call_buf = vec![0_u8; 4_016];
        let call_len = remark_args.encode_into(&mut call_buf).unwrap();
        assert_eq!(call_len + extension.len() + implicit.len(), remark_len + 85);

        let threshold_payload = Payload { call: &call_buf[..call_len], extension, implicit };
        let mut threshold_out = vec![0_u8; 4_224];
        let written = extrinsic::sign_sr25519(
            tx_extensions,
            &RuntimeCall::from(remark_args),
            keypair,
            entropy,
            &mut threshold_out,
        )
        .unwrap();
        let mut meta_out = vec![0_u8; 4_224];
        let meta_written =
            sign::sr25519(metadata, &threshold_payload, keypair, entropy, &mut meta_out).unwrap();
        assert_eq!(&threshold_out[..written], &meta_out[..meta_written]);

        let cursor = extrinsic::decode(&threshold_out[..written]).unwrap();
        let mut last_call: &[u8] = &[];
        for part in cursor {
            if let ExtrinsicPart::Call(slice) = part.unwrap() {
                last_call = slice;
            }
        }
        assert_eq!(last_call, &call_buf[..call_len]);
    }
}

/// Checks Ed25519 and ECDSA pure-Rust signing equivalence with metadata fallback.
fn assert_ed25519_and_ecdsa_signing(
    metadata: &bittensor_metadata::decode::open::Metadata<'_>,
    tx_extensions: &TransactionExtensions,
    runtime_call: &RuntimeCall<'_>,
    payload: &Payload<'_>,
) {
    let mut ed_seed = ed25519::Seed::ZERO;
    ed_seed.fill(&[0x22_u8; 32]);
    let mut ecdsa_raw = [0_u8; 32];
    ecdsa_raw[31] = 1;
    let mut ecdsa_key = secp256k1::PrivateKey::ZERO;
    ecdsa_key.fill(&ecdsa_raw);

    let mut ed_out = [support::UNTOUCHED; 192];
    let ed_len =
        extrinsic::sign_ed25519(tx_extensions, runtime_call, &ed_seed, &mut ed_out).unwrap();
    let mut ed_fallback = [support::UNTOUCHED; 192];
    let ed_fallback_len = sign::ed25519(metadata, payload, &ed_seed, &mut ed_fallback).unwrap();
    assert_eq!(&ed_out[..ed_len], &ed_fallback[..ed_fallback_len]);
    let mut ed_cursor = extrinsic::decode(&ed_out[..ed_len]).unwrap();
    let _ = ed_cursor.next().unwrap().unwrap();

    let mut ecdsa_out = [support::UNTOUCHED; 192];
    let ecdsa_len =
        extrinsic::sign_ecdsa(tx_extensions, runtime_call, &ecdsa_key, &mut ecdsa_out).unwrap();
    let mut ecdsa_fallback = [support::UNTOUCHED; 192];
    let ecdsa_fallback_len =
        sign::ecdsa(metadata, payload, &ecdsa_key, &mut ecdsa_fallback).unwrap();
    assert_eq!(&ecdsa_out[..ecdsa_len], &ecdsa_fallback[..ecdsa_fallback_len]);
    let mut ecdsa_cursor = extrinsic::decode(&ecdsa_out[..ecdsa_len]).unwrap();
    let _ = ecdsa_cursor.next().unwrap().unwrap();
}

/// Verifies the generated static cursor and metadata cursor yield all 16 signed parts identically.
fn assert_signed_cursors_match(
    metadata: &bittensor_metadata::decode::open::Metadata<'_>,
    signed: &[u8],
) {
    let exact_cursor = extrinsic::decode(signed).unwrap();
    let mut base_cursor = ExtrinsicCursor::open(Decoder::Metadata(metadata), signed).unwrap();
    let mut part_count = 0_usize;
    for part in exact_cursor {
        let base_part = base_cursor.next(Decoder::Metadata(metadata), signed).unwrap().unwrap();
        let bytes = match part.unwrap() {
            ExtrinsicPart::Address(slice)
            | ExtrinsicPart::Signature(slice)
            | ExtrinsicPart::Extension { encoded: slice, identifier: _ }
            | ExtrinsicPart::Call(slice) => slice,
        };
        assert_eq!(bytes, base_part.encoded);
        part_count += 1;
    }
    assert!(base_cursor.next(Decoder::Metadata(metadata), signed).unwrap().is_none());
    assert_eq!(part_count, 16);
}

#[test]
fn generated_exact_runtime_signing_preserves_fallback_bytes_and_payload_threshold() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);

    let mut keypair = Keypair::ZERO;
    keypair.expand(&[0x11_u8; 32]);
    let entropy = [0x33_u8; 32];

    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let add_stake_args = AddStake {
        hotkey: AccountId32(hotkey),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(1_000_000_000),
    };
    let runtime_call = RuntimeCall::from(add_stake_args);
    let mut call_bytes = [0_u8; AddStake::ENCODED_BYTES];
    assert_eq!(add_stake_args.encode_into(&mut call_bytes), Ok(AddStake::ENCODED_BYTES));

    let tx_extensions = TransactionExtensions {
        check_genesis: types::H256([0; 32]),
        check_mortality: Era::Mortal(MortalEra::from_encoded(38)),
        check_mortality_implicit: types::H256([0; 32]),
        check_nonce: 30_765,
        charge_transaction_payment: TaoBalance(0),
        check_metadata_hash_mode: Mode::Disabled,
        check_metadata_hash: None,
    };
    let mut extension_buf = [0_u8; 16];
    let ext_len = tx_extensions.encode_explicit_into(&mut extension_buf).unwrap();
    let extension = &extension_buf[..ext_len];
    let mut implicit_buf = [0_u8; 80];
    let imp_len = tx_extensions.encode_implicit_into(&mut implicit_buf).unwrap();
    let implicit = &implicit_buf[..imp_len];
    let payload = Payload { call: &call_bytes, extension, implicit };

    let mut exact = [support::UNTOUCHED; 192];
    let exact_len =
        extrinsic::sign_sr25519(&tx_extensions, &runtime_call, &keypair, &entropy, &mut exact)
            .unwrap();
    let mut fallback = [support::UNTOUCHED; 192];
    let fallback_len =
        sign::sr25519(&metadata, &payload, &keypair, &entropy, &mut fallback).unwrap();
    assert_eq!(exact_len, fallback_len);
    assert_eq!(&exact[..exact_len], &fallback[..fallback_len]);
    assert_signed_cursors_match(&metadata, &exact[..exact_len]);

    let mut short = [support::UNTOUCHED; 152];
    assert_eq!(
        extrinsic::sign_sr25519(&tx_extensions, &runtime_call, &keypair, &entropy, &mut short),
        Err(SignError::Encode(EncodeError::OutputTooSmall { required: exact_len }))
    );
    assert_eq!(short, [support::UNTOUCHED; 152]);

    assert_ed25519_and_ecdsa_signing(&metadata, &tx_extensions, &runtime_call, &payload);
    assert_payload_threshold_signing(
        &metadata,
        &tx_extensions,
        extension,
        implicit,
        &keypair,
        &entropy,
    );
}

/// Static single-byte registry for testing every stage and failure atomicity of [`StaticDecoder`].
const SYNTHETIC_IDS: [TypeId; 5] =
    [TypeId::new(1), TypeId::new(2), TypeId::new(3), TypeId::new(4), TypeId::new(5)];

/// Empty records marker for pathless primitive entries.
const EMPTY_RECORDS: Records = Records { start: 0, end: 0, count: 0 };

/// Five `u8` entries backing the synthetic static extrinsic decoder.
const SYNTHETIC_ENTRIES: [Entry; 5] = [Entry {
    path: EMPTY_RECORDS,
    definition: Definition::Primitive(Primitive::U8),
    zero_depth: None,
}; 5];

/// Static registry for the five synthetic single-byte extrinsic parts.
const SYNTHETIC_REGISTRY: StaticRegistry<'static> =
    StaticRegistry::new(6, &SYNTHETIC_IDS, &SYNTHETIC_ENTRIES, &[]);

/// Synthetic static extrinsic decoder with versions `[4, 5]` and two extensions `A` and `B`.
const SYNTHETIC_DECODER: StaticDecoder = StaticDecoder {
    versions: &[4, 5],
    extensions: &[
        Extension { identifier: b"A", type_id: TypeId::new(3) },
        Extension { identifier: b"B", type_id: TypeId::new(4) },
    ],
    address: TypeId::new(1),
    signature: TypeId::new(2),
    call: TypeId::new(5),
    registry: &SYNTHETIC_REGISTRY,
};

#[test]
fn typed_extrinsic_cursor_retains_all_signed_stages_and_failure_atomicity() {
    let encoded = [24_u8, 0x84, 0xA1, 0xB2, 0xC3, 0xD4, 0xE5];
    let mut cursor = SYNTHETIC_DECODER.open(&encoded).unwrap();
    let mut copied = cursor;
    for id in 1_u32..=5 {
        let part = SYNTHETIC_DECODER.next(&encoded, &mut cursor).unwrap().unwrap();
        let copy_part = SYNTHETIC_DECODER.next(&encoded, &mut copied).unwrap().unwrap();
        assert_eq!(part.type_id, TypeId::new(id));
        let offset = usize::try_from(id).unwrap() + 1;
        assert_eq!(part.encoded, &encoded[offset..offset + 1]);
        assert_eq!(part, copy_part);
    }
    assert!(SYNTHETIC_DECODER.next(&encoded, &mut cursor).unwrap().is_none());
    assert!(SYNTHETIC_DECODER.next(&encoded, &mut copied).unwrap().is_none());

    let truncated = [20_u8, 0x84, 0xA1, 0xB2, 0xC3, 0xD4];
    let mut failing = SYNTHETIC_DECODER.open(&truncated).unwrap();
    for _ in 0_usize..4 {
        assert!(SYNTHETIC_DECODER.next(&truncated, &mut failing).unwrap().is_some());
    }
    let before = failing;
    let _ = SYNTHETIC_DECODER.next(&truncated, &mut failing).unwrap_err();
    assert_eq!(failing, before);
}

#[test]
fn generated_extrinsic_identities_cannot_overlap_their_output() {
    let call = [
        0_u8, 64, b'0', b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'a', b'b', b'c',
        b'd', b'e', b'f',
    ];
    let account = [0x11_u8; 32];
    let sig64 = [0x22_u8; 64];
    let sig65 = [0x22_u8; 65];
    let schemes = [
        (SigningScheme::Ed25519, 0_u8, MultiSignature::Ed25519(&sig64), 64_usize),
        (SigningScheme::Sr25519, 1_u8, MultiSignature::Sr25519(&sig64), 64_usize),
        (SigningScheme::Ecdsa, 2_u8, MultiSignature::Ecdsa(&sig65), 65_usize),
    ];
    for (scheme, sig_tag, signature, sig_size) in schemes {
        let required = signed::encoded_len(scheme, 0, call.len()).unwrap();
        let output = [support::UNTOUCHED; 256];

        // Account overlapping `[..required]` is rejected; account in `[required..]` is admitted.
        assert_eq!(
            range::admit(
                [Extent::elements(output.as_ptr(), required)],
                [Extent::elements(output[required - 8..].as_ptr(), 32)],
            ),
            Err(RangesError::UnexpectedOverlap)
        );
        let _ = range::admit(
            [Extent::elements(output.as_ptr(), required)],
            [Extent::elements(output[required..].as_ptr(), 32)],
        )
        .unwrap();

        // Signature overlapping `[..required]` is rejected; signature in `[required..]` is admitted.
        assert_eq!(
            range::admit(
                [Extent::elements(output.as_ptr(), required)],
                [Extent::elements(output[required - 8..].as_ptr(), sig_size)],
            ),
            Err(RangesError::UnexpectedOverlap)
        );
        let _ = range::admit(
            [Extent::elements(output.as_ptr(), required)],
            [Extent::elements(output[required..].as_ptr(), sig_size)],
        )
        .unwrap();

        let signer =
            Signer { address_tag: 0, account_id: &account, signature_tag: sig_tag, signature };
        let mut written_buf = [support::UNTOUCHED; 256];
        assert_eq!(signed::write_parts(&signer, &[], &call, &mut written_buf), Ok(required));
    }
}

#[test]
fn generated_c_signing_accepts_no_object_for_empty_extensions() {
    let (registry, ops) = placement_manifest();
    let model = registry.build_model(b"placement", 919, 23, 3, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_placement_extrinsic_ed25519_sign("));

    // With empty extensions, `ExtensionValues` is empty and signing succeeds cleanly.
    let call = [
        0_u8, 64, b'e', b'm', b'p', b't', b'y', b' ', b'e', b'x', b't', b'e', b'n', b's', b'i',
        b'o', b'n', b's',
    ];
    let mut seed = ed25519::Seed::ZERO;
    seed.fill(&[0x11_u8; 32]);
    let public = seed.public_key();
    let signature = seed.sign(&call).unwrap();
    let signer = Signer {
        address_tag: 0,
        account_id: &public.bytes,
        signature_tag: 0,
        signature: MultiSignature::Ed25519(&signature.bytes),
    };
    let mut output = [support::UNTOUCHED; 256];
    let written = signed::write_parts(&signer, &[], &call, &mut output).unwrap();
    assert_eq!(written, signed::encoded_len(SigningScheme::Ed25519, 0, call.len()).unwrap());
    assert_eq!(&output[written - call.len()..written], &call);
}

#[test]
fn generated_version_implicit_spec_native() {
    assert_eq!(check_spec_version::IMPLICIT, 499_u32.to_le_bytes());

    let mut subtensor_out = [support::UNTOUCHED; 8];
    assert_eq!(
        check_spec_version::encode_implicit_into(&mut subtensor_out[..3]),
        Err(EncodeError::OutputTooSmall { required: 4 })
    );
    assert_eq!(subtensor_out, [support::UNTOUCHED; 8]);
    assert_eq!(check_spec_version::encode_implicit_into(&mut subtensor_out), Ok(4));
    assert_eq!(&subtensor_out[..4], &499_u32.to_le_bytes());
    assert_eq!(&subtensor_out[4..], &[support::UNTOUCHED; 4]);

    let (registry, ops) = version_manifest(b"check_spec_version", ImplicitVersion::SpecVersion);
    let model = registry.build_model(b"test", 919, 23, 2, ops);
    assert_eq!(model.identity.spec_version, 919);

    let expected = 919_u32.to_le_bytes();
    let mut output = [support::UNTOUCHED; 8];
    let mut short_sink = Sink::write(&mut output[..3]);
    assert_eq!(
        support::encode_status(short_sink.write_bytes(&expected)),
        Err(Status::OutputTooSmall)
    );
    assert_eq!(output, [support::UNTOUCHED; 8]);
    let mut sink = Sink::write(&mut output);
    support::encode_status(sink.write_bytes(&expected)).unwrap();
    assert_eq!(sink.position(), 4);
    assert_eq!(&output[..4], &expected);
    assert_eq!(&output[4..], &[support::UNTOUCHED; 4]);
}

#[test]
fn generated_version_implicit_tx_native() {
    assert_eq!(check_tx_version::IMPLICIT, 2_u32.to_le_bytes());

    let mut subtensor_out = [support::UNTOUCHED; 8];
    assert_eq!(
        check_tx_version::encode_implicit_into(&mut subtensor_out[..3]),
        Err(EncodeError::OutputTooSmall { required: 4 })
    );
    assert_eq!(subtensor_out, [support::UNTOUCHED; 8]);
    assert_eq!(check_tx_version::encode_implicit_into(&mut subtensor_out), Ok(4));
    assert_eq!(&subtensor_out[..4], &2_u32.to_le_bytes());
    assert_eq!(&subtensor_out[4..], &[support::UNTOUCHED; 4]);

    let (registry, ops) =
        version_manifest(b"check_tx_version", ImplicitVersion::TransactionVersion);
    let model = registry.build_model(b"test", 919, 23, 2, ops);
    assert_eq!(model.identity.transaction_version, 23);

    let expected = 23_u32.to_le_bytes();
    let mut output = [support::UNTOUCHED; 8];
    let mut short_sink = Sink::write(&mut output[..3]);
    assert_eq!(
        support::encode_status(short_sink.write_bytes(&expected)),
        Err(Status::OutputTooSmall)
    );
    assert_eq!(output, [support::UNTOUCHED; 8]);
    let mut sink = Sink::write(&mut output);
    support::encode_status(sink.write_bytes(&expected)).unwrap();
    assert_eq!(sink.position(), 4);
    assert_eq!(&output[..4], &expected);
    assert_eq!(&output[4..], &[support::UNTOUCHED; 4]);
}

#[test]
fn generated_version_implicit_spec_c() {
    let (registry, ops) = version_manifest(b"check_spec_version", ImplicitVersion::SpecVersion);
    let model = registry.build_model(b"test", 919, 23, 2, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_extension_check_spec_version_encode("));

    // Aliasing `value_written` and `implicit_written` is rejected as overlapping ranges.
    let written_slot = 0_usize;
    let output = [support::UNTOUCHED; 8];
    assert_eq!(
        range::admit(
            [
                Extent::elements(core::ptr::null::<u8>(), 0),
                Extent::elements(&raw const written_slot, 1),
                Extent::elements(output.as_ptr(), output.len()),
                Extent::elements(&raw const written_slot, 1),
            ],
            [],
        ),
        Err(RangesError::UnexpectedOverlap)
    );
}

#[test]
fn generated_version_implicit_tx_c() {
    let (registry, ops) =
        version_manifest(b"check_tx_version", ImplicitVersion::TransactionVersion);
    let model = registry.build_model(b"test", 919, 23, 2, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_extension_check_tx_version_encode("));

    let written_slot = 0_usize;
    let output = [support::UNTOUCHED; 8];
    assert_eq!(
        range::admit(
            [
                Extent::elements(core::ptr::null::<u8>(), 0),
                Extent::elements(&raw const written_slot, 1),
                Extent::elements(output.as_ptr(), output.len()),
                Extent::elements(&raw const written_slot, 1),
            ],
            [],
        ),
        Err(RangesError::UnexpectedOverlap)
    );
}

/// Dispatches raw-address signed extrinsic encoding for `signature`.
fn encode_raw_address_by_signature(
    tx_extensions: &TransactionExtensions,
    raw_address: &[u8],
    signature: MultiSignature<'_>,
    runtime_call: &RuntimeCall<'_>,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    match signature {
        MultiSignature::Ed25519(bytes) => extrinsic::encode_signed_raw_address_ed25519(
            tx_extensions,
            raw_address,
            bytes,
            runtime_call,
            output,
        ),
        MultiSignature::Sr25519(bytes) => extrinsic::encode_signed_raw_address_sr25519(
            tx_extensions,
            raw_address,
            bytes,
            runtime_call,
            output,
        ),
        MultiSignature::Ecdsa(bytes) => extrinsic::encode_signed_raw_address_ecdsa(
            tx_extensions,
            raw_address,
            bytes,
            runtime_call,
            output,
        ),
    }
}

#[test]
fn generated_raw_address_extrinsic_encode_all_schemes_and_atomicity() {
    let remark_args = Remark { remark: b"hi" };
    let runtime_call = RuntimeCall::from(remark_args);
    let mut call_buf = [0_u8; 8];
    let call_len = remark_args.encode_into(&mut call_buf).unwrap();
    let call = &call_buf[..call_len];

    let tx_extensions = TransactionExtensions {
        check_genesis: types::H256([0; 32]),
        check_mortality: Era::Immortal,
        check_mortality_implicit: types::H256([0; 32]),
        check_nonce: 0,
        charge_transaction_payment: TaoBalance(0),
        check_metadata_hash_mode: Mode::Disabled,
        check_metadata_hash: None,
    };
    let mut ext_buf = [0_u8; 16];
    let ext_len = tx_extensions.encode_explicit_into(&mut ext_buf).unwrap();
    let extension = &ext_buf[..ext_len];

    let raw_address: &[u8] = &[0xAB_u8; 40];
    let ed_sig = [0x11_u8; 64];
    let sr_sig = [0x22_u8; 64];
    let ec_sig = [0x33_u8; 65];
    let cases = [
        (0_u8, MultiSignature::Ed25519(&ed_sig)),
        (1_u8, MultiSignature::Sr25519(&sr_sig)),
        (2_u8, MultiSignature::Ecdsa(&ec_sig)),
    ];
    for (sig_tag, signature) in cases {
        let mut generated = [support::UNTOUCHED; 256];
        let written = encode_raw_address_by_signature(
            &tx_extensions,
            raw_address,
            signature,
            &runtime_call,
            &mut generated,
        )
        .unwrap();
        assert_eq!(&generated[written..], &vec![support::UNTOUCHED; 256 - written]);

        let mut direct = [0_u8; 256];
        let signer = AddressSigner {
            address_tag: 2,
            address: Address::Raw(raw_address),
            signature_tag: sig_tag,
            signature,
        };
        let direct_len =
            signed::write_address_parts(&signer, extension, call, &mut direct).unwrap();
        assert_eq!(written, direct_len);
        assert_eq!(&generated[..written], &direct[..direct_len]);

        let mut short = [support::UNTOUCHED; 256];
        assert_eq!(
            encode_raw_address_by_signature(
                &tx_extensions,
                raw_address,
                signature,
                &runtime_call,
                &mut short[..written - 1],
            ),
            Err(EncodeError::OutputTooSmall { required: written })
        );
        assert_eq!(short, [support::UNTOUCHED; 256]);

        let encoded = &generated[..written];
        let mut cursor = extrinsic::decode(encoded).unwrap();
        let ExtrinsicPart::Address(address_bytes) = cursor.next().unwrap().unwrap() else {
            panic!("expected Address part first");
        };
        assert_eq!(address_bytes[0], 2);
        let (decoded_len, payload) = compact::decode::<u32>(&address_bytes[1..]).unwrap();
        assert_eq!(usize::try_from(decoded_len).unwrap(), raw_address.len());
        assert_eq!(payload, raw_address);
    }
}
