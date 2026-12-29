//! `metadata` RFC-0078 digests and proofs against Parity's `merkleized-metadata`, which reads
//! V15 metadata through `frame-metadata`.

use frame_metadata::{RuntimeMetadata, RuntimeMetadataPrefixed};
use merkleized_metadata::{ExtraInfo, FrameMetadataPrepared, SignedExtrinsicData};
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::merkle;
use parity_scale_codec::{Decode, Encode};
use vectors::metadata::{SUBTENSOR_SPEC419_V15, SUBTENSOR_SPEC452_V15, SUBTENSOR_SPEC452_V16};
use vectors::metadata_proof::{CURRENT, OCCURRENCE_CENSUS, OCCURRENCE_CLOSURE};
use vectors::table::{Cell, Row};

/// Decimals of TAO.
const TAO_DECIMALS: u8 = 9;

/// The token symbol of TAO.
const TAO: &str = "TAO";

/// Returns the bytes of a hex cell.
fn bytes(cell: Cell) -> Vec<u8> {
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Returns the hex cell `field` of `row`.
fn field(row: &Row, field: &str) -> Vec<u8> {
    bytes(row.get(field).unwrap())
}

/// Upstream's reading of `bytes`.
fn upstream(bytes: &[u8]) -> RuntimeMetadata {
    RuntimeMetadataPrefixed::decode(&mut &bytes[..]).unwrap().1
}

/// Upstream's chain facts for `metadata`.
fn extra_info(metadata: &Metadata<'_>) -> ExtraInfo {
    ExtraInfo {
        spec_version: metadata.spec_version(),
        spec_name: String::from_utf8(metadata.spec_name().to_vec()).unwrap(),
        base58_prefix: metadata.ss58_prefix(),
        decimals: TAO_DECIMALS,
        token_symbol: String::from(TAO),
    }
}

/// Upstream's RFC-0078 proof of a transaction's parts: the proof, the extrinsic metadata and
/// the chain facts.
fn upstream_proof(
    source: &RuntimeMetadata,
    info: &ExtraInfo,
    parts: &TransactionParts<'_>,
) -> Vec<u8> {
    let signed = SignedExtrinsicData {
        included_in_extrinsic: parts.extension,
        included_in_signed_data: parts.implicit,
    };
    let proof =
        merkleized_metadata::generate_proof_for_extrinsic_parts(parts.call, Some(signed), source)
            .unwrap();
    let prepared = FrameMetadataPrepared::prepare(source).unwrap();
    let extrinsic = prepared.as_type_information().unwrap().extrinsic_metadata;
    let mut output = proof.encode();
    extrinsic.encode_to(&mut output);
    info.spec_version.encode_to(&mut output);
    info.spec_name.encode_to(&mut output);
    info.base58_prefix.encode_to(&mut output);
    info.decimals.encode_to(&mut output);
    info.token_symbol.encode_to(&mut output);
    output
}

/// Opens `bytes` in `work`.
fn open<'metadata>(bytes: &'metadata [u8], work: &'metadata mut [u8]) -> Metadata<'metadata> {
    let mut required = 0_usize;
    Metadata::open(bytes, work, &mut required).unwrap().unwrap()
}

/// The digest and transaction proof `metadata` generates for `parts`.
fn generated(metadata: &Metadata<'_>, parts: &TransactionParts<'_>) -> (Vec<u8>, [u8; 32]) {
    let info = merkle::digest_info(metadata, TAO_DECIMALS, TAO.as_bytes());
    let generator = Generator::transaction(metadata, parts, None, &info).unwrap();
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut proof = vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut scratch, &mut proof).unwrap();
    (proof, written.digest)
}

#[test]
fn the_metadata_digest_matches_upstream_for_the_v15_and_v16_forms() {
    for (rust_source, upstream_source) in [
        (SUBTENSOR_SPEC452_V16, SUBTENSOR_SPEC452_V15),
        (SUBTENSOR_SPEC452_V15, SUBTENSOR_SPEC452_V15),
        (SUBTENSOR_SPEC419_V15, SUBTENSOR_SPEC419_V15),
    ] {
        let mut work = vec![0_u8; census::workspace_len(rust_source).unwrap()];
        let metadata = open(rust_source, &mut work);
        let measured = merkle::measure_tree(&metadata).unwrap();
        let mut scratch = vec![0_u8; measured.scratch];
        let digest = merkle::metadata_hash(&metadata, TAO_DECIMALS, TAO.as_bytes(), &mut scratch);
        let expected = merkleized_metadata::generate_metadata_digest(
            &upstream(upstream_source),
            extra_info(&metadata),
        )
        .unwrap()
        .hash();
        assert_eq!(digest, Ok(expected));
    }
}

#[test]
fn transaction_proofs_match_upstream_byte_for_byte() {
    let closure: Vec<Row> = OCCURRENCE_CLOSURE.rows().collect();
    let mut checked = 0_usize;
    for (version, rust_source, v15) in [
        (15_u128, SUBTENSOR_SPEC419_V15, SUBTENSOR_SPEC419_V15),
        (16, SUBTENSOR_SPEC452_V16, SUBTENSOR_SPEC452_V15),
    ] {
        let cohort = closure
            .iter()
            .find(|row| row.get("version").unwrap().parse_unsigned().unwrap() == version)
            .unwrap();
        let (extension, implicit) = (field(cohort, "extension"), field(cohort, "implicit"));
        let mut work = vec![0_u8; census::workspace_len(rust_source).unwrap()];
        let metadata = open(rust_source, &mut work);
        let source = upstream(v15);
        let info = extra_info(&metadata);
        let calls = OCCURRENCE_CENSUS
            .rows()
            .filter(|row| row.get("version").unwrap().parse_unsigned().unwrap() == version)
            .map(|row| field(&row, "call"));
        for call in calls {
            let parts =
                TransactionParts { call: &call, extension: &extension, implicit: &implicit };
            let (proof, _) = generated(&metadata, &parts);
            assert_eq!(proof, upstream_proof(&source, &info, &parts), "{call:02x?}");
            checked += 1;
        }
    }
    let row = CURRENT.rows().next().unwrap();
    let cohort = closure
        .iter()
        .find(|item| item.get("version").unwrap().parse_unsigned().unwrap() == 16)
        .unwrap();
    let (call, extension, implicit) =
        (field(&row, "call"), field(cohort, "extension"), field(cohort, "implicit"));
    let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
    let mut work = vec![0_u8; census::workspace_len(SUBTENSOR_SPEC452_V16).unwrap()];
    let metadata = open(SUBTENSOR_SPEC452_V16, &mut work);
    let (proof, _) = generated(&metadata, &parts);
    let expected = upstream_proof(&upstream(SUBTENSOR_SPEC452_V15), &extra_info(&metadata), &parts);
    assert_eq!(proof, expected);
    assert!(checked > 0);
}
