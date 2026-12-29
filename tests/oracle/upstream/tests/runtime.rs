//! `runtime` against Parity's extrinsic code: `Era` of `subxt-core`, the wire copy of
//! `sp_runtime::generic::Era`, on every mortal word and on drawn births; and `frame-decode`'s
//! version 4 encoder and decoder, which lay out `UncheckedExtrinsic` and its signed payload from
//! the V16 metadata, on the captured transaction and on drawn calls, signers and signatures.
//!
//! `sp-runtime` itself cannot join this package: its `sp-core` needs `w3f-bls` 0.1.9, and
//! `tle` pins 0.1.3 of the same semver line.

use std::ops::Range;

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::value::walk;
use bittensor_runtime::cursor::{Decoder, ExtrinsicCursor, PartKind};
use bittensor_runtime::era::{self, Era, MortalEra};
use bittensor_runtime::message::{self, Payload};
use bittensor_runtime::signed::{self, MultiSignature};
use frame_decode::extrinsics::{
    ExtrinsicCallInfo, ExtrinsicExtensionInfo, ExtrinsicSignatureInfo, ExtrinsicTypeInfo,
    TransactionExtensions, TransactionExtensionsError, decode_extrinsic,
    encode_call_data_with_info_to, encode_v4_signed_with_info_to,
    encode_v4_signer_payload_with_info, encode_v4_unsigned_with_info_to,
};
use frame_metadata::v16::RuntimeMetadataV16;
use frame_metadata::{RuntimeMetadata, RuntimeMetadataPrefixed};
use parity_scale_codec::{Decode, Encode};
use scale_encode::{EncodeAsFields, EncodeAsType, FieldIter};
use scale_info::PortableRegistry;
use scale_type_resolver::TypeResolver;
use subxt_core::utils::Era as UpstreamEra;
use testing::SplitMix64;
use vectors::metadata::SUBTENSOR_SPEC432;
use vectors::regression::SIGNING_PAYLOAD;
use vectors::table::Row;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5EED_E0A5_0000_0006;

/// Drawn births.
const BIRTH_DRAWS: usize = 200_000;

/// Drawn transactions.
const TRANSACTION_DRAWS: usize = 2_000;

/// The explicit values of the captured transaction.
const EXTENSION: [u8; 8] = [0x26, 0x00, 0xB6, 0xE0, 0x01, 0x00, 0x00, 0x00];

/// `MultiAddress::Id`.
const ADDRESS_ID: u8 = 0;

/// Bytes already encoded, which upstream places where its layout puts the part.
struct Raw<'bytes>(&'bytes [u8]);

impl EncodeAsType for Raw<'_> {
    fn encode_as_type_to<R: TypeResolver>(
        &self,
        _type_id: R::TypeId,
        _types: &R,
        out: &mut Vec<u8>,
    ) -> Result<(), scale_encode::Error> {
        out.extend_from_slice(self.0);
        Ok(())
    }
}

impl EncodeAsFields for Raw<'_> {
    fn encode_as_fields_to<R: TypeResolver>(
        &self,
        _fields: &mut dyn FieldIter<'_, R::TypeId>,
        _types: &R,
        out: &mut Vec<u8>,
    ) -> Result<(), scale_encode::Error> {
        out.extend_from_slice(self.0);
        Ok(())
    }
}

/// Each extension's explicit and implicit encodings by identifier; upstream orders them.
struct Extensions(Vec<(String, Vec<u8>, Vec<u8>)>);

impl Extensions {
    fn find(&self, name: &str) -> Result<&(String, Vec<u8>, Vec<u8>), TransactionExtensionsError> {
        self.0
            .iter()
            .find(|(identifier, _, _)| identifier == name)
            .ok_or_else(|| TransactionExtensionsError::NotFound(name.to_owned()))
    }
}

impl<R: TypeResolver> TransactionExtensions<R> for Extensions {
    fn contains_extension(&self, name: &str) -> bool {
        self.find(name).is_ok()
    }

    fn encode_extension_value_to(
        &self,
        name: &str,
        _type_id: R::TypeId,
        _type_resolver: &R,
        out: &mut Vec<u8>,
    ) -> Result<(), TransactionExtensionsError> {
        out.extend_from_slice(&self.find(name)?.1);
        Ok(())
    }

    fn encode_extension_implicit_to(
        &self,
        name: &str,
        _type_id: R::TypeId,
        _type_resolver: &R,
        out: &mut Vec<u8>,
    ) -> Result<(), TransactionExtensionsError> {
        out.extend_from_slice(&self.find(name)?.2);
        Ok(())
    }
}

/// The pinned metadata, read by upstream and opened by this crate.
struct Fixture {
    upstream: RuntimeMetadataV16,
    work: Vec<u8>,
}

impl Fixture {
    fn new() -> Self {
        let prefixed = RuntimeMetadataPrefixed::decode(&mut &SUBTENSOR_SPEC432[..]).unwrap();
        let RuntimeMetadata::V16(upstream) = prefixed.1 else { panic!("the fixture is V16") };
        Self { upstream, work: vec![0; census::workspace_len(SUBTENSOR_SPEC432).unwrap()] }
    }

    fn types(&self) -> &PortableRegistry {
        &self.upstream.types
    }

    fn signature_info(&self) -> ExtrinsicSignatureInfo<u32> {
        self.upstream.extrinsic_signature_info().unwrap()
    }

    fn extension_info(&self) -> ExtrinsicExtensionInfo<'_, u32> {
        self.upstream.extrinsic_extension_info(None).unwrap()
    }

    fn call_info(&self, call: &[u8]) -> ExtrinsicCallInfo<'_, u32> {
        self.upstream.extrinsic_call_info_by_index(call[0], call[1]).unwrap()
    }
}

/// The captured transaction: signer, call, implicit values at spec 432 and sr25519 signature.
struct Captured {
    account: [u8; 32],
    call: Vec<u8>,
    implicit: Vec<u8>,
    signature: [u8; 64],
    signed_expected: Vec<u8>,
}

fn field(row: &Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).unwrap();
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

impl Captured {
    fn read() -> Self {
        let row = SIGNING_PAYLOAD.rows().next().unwrap();
        let implicit = [
            &432_u32.to_le_bytes()[..],
            &1_u32.to_le_bytes(),
            &field(&row, "genesis_hash"),
            &field(&row, "head_hash"),
            &[0],
        ]
        .concat();
        Self {
            account: field(&row, "account").try_into().unwrap(),
            call: field(&row, "call"),
            implicit,
            signature: field(&row, "signature").try_into().unwrap(),
            signed_expected: field(&row, "signed_expected"),
        }
    }
}

/// The extensions of `extension` and `implicit`, split by this crate's walk of their types.
fn split(ours: &Metadata<'_>, extension: &[u8], implicit: &[u8]) -> Extensions {
    let mut items = Vec::new();
    let mut cursor = ours.transaction_extension_cursor().unwrap();
    let (mut explicit_rest, mut implicit_rest) = (extension, implicit);
    while let Some(item) = cursor.next(ours).unwrap() {
        let (_, after_explicit) = walk::decode(ours, item.ty, explicit_rest).unwrap();
        let (_, after_implicit) = walk::decode(ours, item.implicit, implicit_rest).unwrap();
        let explicit_len = explicit_rest.len() - after_explicit.len();
        let implicit_len = implicit_rest.len() - after_implicit.len();
        items.push((
            String::from_utf8(item.identifier.to_vec()).unwrap(),
            explicit_rest[..explicit_len].to_vec(),
            implicit_rest[..implicit_len].to_vec(),
        ));
        (explicit_rest, implicit_rest) = (after_explicit, after_implicit);
    }
    Extensions(items)
}

/// A `System::remark` call of `remark`, encoded by upstream from its metadata.
fn remark_call(fixture: &Fixture, remark: Vec<u8>) -> Vec<u8> {
    let info = fixture.upstream.extrinsic_call_info_by_name("System", "remark").unwrap();
    let mut call = Vec::new();
    encode_call_data_with_info_to(&(remark,), &info, fixture.types(), &mut call).unwrap();
    call
}

/// The MultiSignature of `scheme` over `bytes`: the tag order of `sp_runtime::MultiSignature`.
fn multi_signature(scheme: u64, bytes: &[u8; 65]) -> (MultiSignature<'_>, Vec<u8>) {
    match scheme % 3 {
        0 => {
            let signature = bytes.first_chunk::<64>().unwrap();
            (MultiSignature::Ed25519(signature), [&[0][..], signature].concat())
        }
        1 => {
            let signature = bytes.first_chunk::<64>().unwrap();
            (MultiSignature::Sr25519(signature), [&[1][..], signature].concat())
        }
        _ => (MultiSignature::Ecdsa(bytes), [&[2][..], bytes].concat()),
    }
}

/// Upstream's signed extrinsic of these parts.
fn upstream_signed(
    fixture: &Fixture,
    call: &[u8],
    extensions: &Extensions,
    account: &[u8; 32],
    signature: &[u8],
) -> Vec<u8> {
    let address = [&[ADDRESS_ID][..], account].concat();
    let mut out = Vec::new();
    let call_info = fixture.call_info(call);
    encode_v4_signed_with_info_to(
        &Raw(&call[2..]),
        extensions,
        &Raw(&address),
        &Raw(signature),
        fixture.types(),
        &call_info,
        &fixture.signature_info(),
        &fixture.extension_info(),
        &mut out,
    )
    .unwrap();
    out
}

/// Upstream's signing message: the payload, hashed above 256 bytes.
fn upstream_message(fixture: &Fixture, call: &[u8], extensions: &Extensions) -> Vec<u8> {
    let call_info = fixture.call_info(call);
    encode_v4_signer_payload_with_info(
        &Raw(&call[2..]),
        extensions,
        fixture.types(),
        &call_info,
        &fixture.extension_info(),
    )
    .unwrap()
}

/// The range a part's bytes take in `encoded`.
fn range_in(encoded: &[u8], part: &[u8]) -> Range<usize> {
    let start = part.as_ptr() as usize - encoded.as_ptr() as usize;
    start..start + part.len()
}

/// The parts this crate's cursor reads, by kind and range.
fn cursor_parts(ours: &Metadata<'_>, encoded: &[u8]) -> Option<Vec<(String, Range<usize>)>> {
    let mut cursor = ExtrinsicCursor::open(Decoder::Metadata(ours), encoded).ok()?;
    let mut parts = Vec::new();
    while let Some(part) = cursor.next(Decoder::Metadata(ours), encoded).ok()? {
        let kind = match part.kind {
            PartKind::Address => "address".to_owned(),
            PartKind::Signature => "signature".to_owned(),
            PartKind::Extension(identifier) => String::from_utf8(identifier.to_vec()).unwrap(),
            PartKind::Call => "call".to_owned(),
        };
        parts.push((kind, range_in(encoded, part.encoded)));
    }
    Some(parts)
}

/// The parts upstream's decoder reads, by kind and range, when the call ends the extrinsic, as
/// `UncheckedExtrinsic`'s decoding requires; `decode_extrinsic` leaves that check to its caller.
fn upstream_parts(fixture: &Fixture, encoded: &[u8]) -> Option<Vec<(String, Range<usize>)>> {
    let mut rest = encoded;
    let decoded = decode_extrinsic(&mut rest, &fixture.upstream, fixture.types()).ok()?;
    if !rest.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    if let Some(signature) = decoded.signature_payload() {
        parts.push(("address".to_owned(), signature.address_range()));
        parts.push(("signature".to_owned(), signature.signature_range()));
    }
    if let Some(extensions) = decoded.transaction_extension_payload() {
        parts.extend(extensions.iter().map(|arg| (arg.name().to_owned(), arg.range())));
    }
    parts.push(("call".to_owned(), decoded.call_data_range()));
    Some(parts)
}

#[test]
fn every_mortal_word_decodes_as_upstream_decodes_it() {
    for word in 0..=u16::MAX {
        let bytes = word.to_le_bytes();
        let upstream = UpstreamEra::decode(&mut &bytes[..]).ok().map(|era| match era {
            UpstreamEra::Immortal => (0, 0, 1),
            UpstreamEra::Mortal { period, phase } => (period, phase, 2),
        });
        let ours = era::decode(&bytes).ok().map(|(decoded, consumed)| match decoded {
            Era::Immortal => (0, 0, consumed),
            Era::Mortal(mortal) => (mortal.period(), mortal.phase(), consumed),
        });
        assert_eq!(ours, upstream, "word {word:#06x}");
    }
    assert_eq!(era::decode(&[]).is_err(), UpstreamEra::decode(&mut &[][..]).is_err());
    for byte in 1..=u8::MAX {
        assert!(era::decode(&[byte]).is_err());
        assert!(UpstreamEra::decode(&mut &[byte][..]).is_err());
    }
}

#[test]
fn mortal_eras_encode_as_upstream_quantizes_them() {
    let mut random = SplitMix64::new(SEED);
    let edges = [0, 1, 2, 3, 4, 5, 63, 64, 65, 4095, 4096, 4097, 65_535, 65_536, 65_537, u64::MAX];
    let check = |requested: u64, current: u64| {
        let upstream = UpstreamEra::mortal(requested, current);
        let UpstreamEra::Mortal { period, phase } = upstream else { panic!("mortal") };
        let ours = MortalEra::new(requested, current);
        assert_eq!((ours.period(), ours.phase()), (period, phase), "{requested} at {current}");
        assert_eq!(
            era::mortal_encode(requested, current).as_slice(),
            upstream.encode().as_slice(),
            "{requested} at {current}"
        );
    };
    for requested in edges {
        for current in edges {
            check(requested, current);
        }
    }
    for _ in 0..BIRTH_DRAWS {
        let requested = random.draw() >> (random.draw() % 64);
        let current = random.draw() >> (random.draw() % 64);
        check(requested, current);
    }
}

#[test]
fn the_captured_transaction_is_laid_out_as_upstream_lays_it_out() {
    let fixture = Fixture::new();
    let captured = Captured::read();
    let mut work = fixture.work.clone();
    let ours = Metadata::init(SUBTENSOR_SPEC432, &mut work).unwrap();
    let extensions = split(&ours, &EXTENSION, &captured.implicit);
    let signature = [&[1][..], &captured.signature].concat();
    let expected =
        upstream_signed(&fixture, &captured.call, &extensions, &captured.account, &signature);
    assert_eq!(expected, captured.signed_expected);
    let payload =
        Payload { call: &captured.call, extension: &EXTENSION, implicit: &captured.implicit };
    let mut output = vec![0; expected.len()];
    let written = signed::encode(
        &ours,
        &payload,
        &captured.account,
        MultiSignature::Sr25519(&captured.signature),
        &mut output,
    )
    .unwrap();
    assert_eq!(&output[..written], expected.as_slice());
    let mut message_bytes = vec![0; 256];
    let message_len =
        message::write_validated_transaction(&ours, &payload, &mut message_bytes).unwrap();
    let upstream = upstream_message(&fixture, &captured.call, &extensions);
    assert_eq!(&message_bytes[..message_len], upstream.as_slice());
    assert_eq!(cursor_parts(&ours, &expected), upstream_parts(&fixture, &expected));
}

#[test]
fn drawn_transactions_agree_with_upstream_byte_for_byte() {
    let fixture = Fixture::new();
    let captured = Captured::read();
    let mut work = fixture.work.clone();
    let ours = Metadata::init(SUBTENSOR_SPEC432, &mut work).unwrap();
    let extensions = split(&ours, &EXTENSION, &captured.implicit);
    let mut random = SplitMix64::new(SEED ^ 1);
    let mut hashed = 0_usize;
    for draw in 0..TRANSACTION_DRAWS {
        let remark_len = (random.draw() % 600) as usize;
        let remark: Vec<u8> = (0..remark_len).map(|_| random.draw() as u8).collect();
        let call = remark_call(&fixture, remark);
        let payload = Payload { call: &call, extension: &EXTENSION, implicit: &captured.implicit };

        let mut message_bytes = vec![0; 1024];
        let message_len =
            message::write_validated_transaction(&ours, &payload, &mut message_bytes).unwrap();
        let upstream = upstream_message(&fixture, &call, &extensions);
        assert_eq!(&message_bytes[..message_len], upstream.as_slice(), "draw {draw}");
        hashed += usize::from(message_len == 32 && payload.byte_len().unwrap() > 256);

        let account: [u8; 32] = std::array::from_fn(|_| random.draw() as u8);
        let signature_bytes: [u8; 65] = std::array::from_fn(|_| random.draw() as u8);
        let (signature, carried) = multi_signature(random.draw(), &signature_bytes);
        let expected = upstream_signed(&fixture, &call, &extensions, &account, &carried);
        let mut output = vec![0xA5; expected.len()];
        let written = signed::encode(&ours, &payload, &account, signature, &mut output).unwrap();
        assert_eq!(&output[..written], expected.as_slice(), "draw {draw}");
        assert_eq!(cursor_parts(&ours, &expected), upstream_parts(&fixture, &expected), "{draw}");

        let mut bare_expected = Vec::new();
        let call_info = fixture.call_info(&call);
        encode_v4_unsigned_with_info_to(
            &Raw(&call[2..]),
            fixture.types(),
            &call_info,
            &mut bare_expected,
        )
        .unwrap();
        let mut bare = vec![0xA5; bare_expected.len()];
        let bare_len = signed::write_bare(&ours, &call, &mut bare).unwrap();
        assert_eq!(&bare[..bare_len], bare_expected.as_slice(), "draw {draw}");
        let bare_parts = cursor_parts(&ours, &bare_expected);
        assert_eq!(bare_parts, upstream_parts(&fixture, &bare_expected), "{draw}");
    }
    assert!(hashed > TRANSACTION_DRAWS / 4, "the 256-byte hashing boundary is crossed");
}

#[test]
fn changed_extrinsics_are_rejected_where_upstream_rejects_them() {
    let fixture = Fixture::new();
    let captured = Captured::read();
    let mut work = fixture.work.clone();
    let ours = Metadata::init(SUBTENSOR_SPEC432, &mut work).unwrap();
    let mut random = SplitMix64::new(SEED ^ 2);
    let original = captured.signed_expected.clone();
    let mut disagreements = Vec::new();
    for at in 0..original.len() {
        for _ in 0..16 {
            let mut changed = original.clone();
            changed[at] = random.draw() as u8;
            let ours_parts = cursor_parts(&ours, &changed);
            let upstream = upstream_parts(&fixture, &changed);
            if ours_parts.is_some() != upstream.is_some()
                || (ours_parts.is_some() && ours_parts != upstream)
            {
                disagreements.push((at, changed[at], ours_parts.is_some(), upstream.is_some()));
            }
        }
    }
    assert_eq!(disagreements, Vec::new());
}
