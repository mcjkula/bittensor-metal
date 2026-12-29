//! The `metadata-pin` test: the tracked Subtensor metadata against the runtime versions and the
//! RFC-0078 digest pinned by `subtensor_metadata`.

use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::merkle;
use vectors::metadata_proof;

use crate::proof_support;

#[test]
fn tracked_metadata_matches_its_runtime_and_rfc_0078_pin() {
    let mut work = proof_support::workspace(subtensor_metadata::METADATA);
    let metadata = proof_support::open(subtensor_metadata::METADATA, &mut work);
    assert_eq!(metadata.spec_version(), subtensor_metadata::SPEC_VERSION);
    assert_eq!(metadata.transaction_version(), subtensor_metadata::TRANSACTION_VERSION);
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let [call, extension, implicit] =
        ["call", "extension", "implicit"].map(|name| proof_support::field(&row, name));
    let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
    let info = merkle::digest_info(&metadata, proof_support::TAO_DECIMALS, proof_support::TAO);
    let generator = Generator::transaction(&metadata, &parts, None, &info).unwrap();
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut proof = vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut scratch, &mut proof).unwrap();
    assert_eq!(written.len, proof.len());
    assert_eq!(written.digest, subtensor_metadata::DIGEST);
}

/// The transaction proof `source` gives for `parts`, and its digest.
fn transaction_proof_of(source: &[u8], parts: &TransactionParts<'_>) -> (Vec<u8>, [u8; 32]) {
    let mut work = proof_support::workspace(source);
    let metadata = proof_support::open(source, &mut work);
    let info = merkle::digest_info(&metadata, proof_support::TAO_DECIMALS, proof_support::TAO);
    let generator = Generator::transaction(&metadata, parts, None, &info).unwrap();
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut proof = vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut scratch, &mut proof).unwrap();
    assert_eq!(written.len, proof.len());
    (proof, written.digest)
}

#[test]
fn equivalent_v15_and_v16_sources_give_the_same_transaction_proof() {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let [call, extension, implicit] =
        ["call", "extension", "implicit"].map(|name| proof_support::field(&row, name));
    let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
    let v15 = transaction_proof_of(vectors::metadata::SUBTENSOR_SPEC452_V15, &parts);
    let v16 = transaction_proof_of(vectors::metadata::SUBTENSOR_SPEC452_V16, &parts);
    assert_eq!(v15, v16);
}
