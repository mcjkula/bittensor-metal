//! The recorded proofs of `metadata_proof_vectors.recorded.tsv`, which the C tests read instead
//! of generating, against what the generator writes for their inputs.

use bittensor_metadata::decode::encoding::CallEncoding;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::{CallInput, Generator, TransactionParts};
use bittensor_metadata::proof::merkle;
use bittensor_metadata::registry::TypeId;
use vectors::metadata_proof;
use vectors::table::{Cell, Row};

use crate::proof_support;

/// The base metadata of `row` with its patches applied.
fn patched(row: &Row) -> Vec<u8> {
    let base = metadata_proof::base(row.get("base").unwrap().as_str()).unwrap();
    let mut metadata = Vec::with_capacity(base.len());
    let mut offset = 0_usize;
    for patch in row.get("patches").unwrap().items() {
        let mut fields = patch.as_str().split(':').map(Cell::from_text);
        let [at, removed] = [fields.next(), fields.next()]
            .map(|cell| usize::try_from(cell.unwrap().parse_unsigned().unwrap()).unwrap());
        metadata.extend_from_slice(&base[offset..at]);
        metadata.extend(proof_support::bytes(fields.next().unwrap()));
        offset = proof_support::sum(at, removed);
    }
    metadata.extend_from_slice(&base[offset..]);
    metadata
}

/// The `MevShield::submit_encrypted` call of `metadata`, which `row` names by its indices.
fn shield_call(metadata: &Metadata<'_>, row: &Row) -> CallEncoding {
    let call = metadata.call_encoding(b"MevShield", b"submit_encrypted").unwrap().unwrap();
    assert_eq!(proof_support::field(row, "outer_call"), [call.pallet_index, call.call_index]);
    call
}

/// The decimal integer of the cell `name` of `row`.
fn unsigned(row: &Row, name: &str) -> u128 {
    row.get(name).unwrap().parse_unsigned().unwrap()
}

#[test]
fn every_recorded_proof_is_what_the_generator_writes() {
    for row in metadata_proof::RECORDED.rows() {
        let metadata_bytes = patched(&row);
        let mut work = proof_support::workspace(&metadata_bytes);
        let metadata = proof_support::open(&metadata_bytes, &mut work);
        let token_symbol = proof_support::field(&row, "token_symbol");
        let decimals = u8::try_from(unsigned(&row, "decimals")).unwrap();
        let info = merkle::digest_info(&metadata, decimals, &token_symbol);
        let [value, extension, implicit] =
            ["value", "extension", "implicit"].map(|name| proof_support::field(&row, name));
        let outer_values = if row.get("outer_call").unwrap().is_null() {
            None
        } else {
            Some([
                proof_support::field(&row, "outer_extension"),
                proof_support::field(&row, "outer_implicit"),
            ])
        };
        let outer = outer_values.as_ref().map(|[shield_extension, shield_implicit]| CallInput {
            call: shield_call(&metadata, &row),
            extension: shield_extension,
            implicit: shield_implicit,
        });
        let generator = if row.get("root").unwrap().is_null() {
            let parts =
                TransactionParts { call: &value, extension: &extension, implicit: &implicit };
            Generator::transaction(&metadata, &parts, outer.as_ref(), &info)
        } else {
            let root = TypeId::new(u32::try_from(unsigned(&row, "root")).unwrap());
            Generator::value(&metadata, root, &value, &info)
        };
        let generator = generator.unwrap();
        let mut scratch = vec![0_u8; generator.scratch_len()];
        let mut output = vec![0_u8; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut output).unwrap();
        output.truncate(written.len);
        assert_eq!(output, proof_support::field(&row, "proof"));
        assert_eq!(written.digest.as_slice(), proof_support::field(&row, "digest"));
        assert_eq!(u128::try_from(scratch.len()), Ok(unsigned(&row, "scratch")));
    }
}
