//! A decoded metadata, transaction proof and value proof rebuilt from their integers, as the C
//! interface rebuilds them from the handle state in the caller workspace.

use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::{QueryError, census};
use bittensor_metadata::proof::generate::{Generator, Written};
use bittensor_metadata::proof::transaction::{Transaction, TransactionValues};
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::{ProofError, merkle};
use bittensor_metadata::registry::TypeId;
use vectors::metadata_proof;
use vectors::table::Row;

/// Decimals of TAO.
const TAO_DECIMALS: u8 = 9;

/// Returns the hex cell `field` of `row`.
fn field(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).unwrap();
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Returns what the lookups of `metadata` answer, one line per answer.
fn answers(metadata: &Metadata<'_>) -> Vec<String> {
    let mut lines = vec![
        format!("{:?}", metadata.version()),
        format!("{:?}", metadata.spec_name()),
        format!("{} {}", metadata.spec_version(), metadata.transaction_version()),
        format!("{} {:?}", metadata.ss58_prefix(), metadata.call_ty()),
        format!("{:?}", metadata.extension_count()),
        format!("{:?}", metadata.extrinsic()),
        format!("{:?}", metadata.storage_entry_by_name(b"System", b"Account")),
        format!("{:?}", metadata.call_by_name(b"Balances", b"transfer_allow_death")),
        format!("{:?}", metadata.content_hash()),
    ];
    for id in 0..=metadata.type_count() {
        let id = TypeId::new(id);
        lines.push(format!("{:?}", metadata.resolve(id)));
        lines.push(format!("{:?}", metadata.fixed_encoded_len(id)));
        lines.push(format!("{:?}", metadata.extrinsic_type_dense(id)));
    }
    lines
}

#[test]
fn every_fixture_reopens_over_its_bytes_and_tables_with_the_same_answers() {
    for bytes in [
        subtensor_metadata::METADATA,
        vectors::metadata::SUBTENSOR_SPEC419_V15,
        vectors::metadata::ROCOCO_V15,
        vectors::metadata::POLKADOT_ASSET_HUB_V16,
    ] {
        let mut work = vec![0_u8; census::workspace_len(bytes).unwrap()];
        let metadata = Metadata::init(bytes, &mut work).unwrap();
        let opened = metadata.opened();
        let expected = answers(&metadata);
        let reopened = Metadata::reopen(bytes, &work, &opened).unwrap();
        assert_eq!(reopened.opened(), opened);
        assert_eq!(answers(&reopened), expected);
        let start = work.as_ptr().align_offset(4);
        let end = start.checked_add(opened.table_bytes().unwrap()).unwrap();
        let _: Metadata<'_> = Metadata::reopen(bytes, &work[..end], &opened).unwrap();
        let _: QueryError = Metadata::reopen(bytes, &work[..end - 1], &opened).unwrap_err();
    }
}

#[test]
fn a_record_that_declares_extensions_with_a_byte_beyond_one_is_rejected() {
    let mut work = vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let mut opened = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap().opened();
    for declared in 2..=u8::MAX {
        opened.extensions_declared = declared;
        let _: QueryError =
            Metadata::reopen(subtensor_metadata::METADATA, &work, &opened).unwrap_err();
    }
}

#[test]
fn a_transaction_proof_reopens_over_its_values_and_workspace() {
    let row = metadata_proof::TRANSACTION.rows().next().unwrap();
    let (proof, call) = (field(&row, "proof"), field(&row, "call"));
    let (extension, implicit) = (field(&row, "extension"), field(&row, "implicit"));
    let mut work = vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
    let transaction = Transaction::open(&proof, &call, &extension, &implicit, &mut work).unwrap();
    let verified = transaction.verified().unwrap();
    let expected = format!("{transaction:?}");
    let values = TransactionValues {
        proof: &proof,
        call: &call,
        extension: &extension,
        implicit: &implicit,
    };
    let reopened = Transaction::reopen(&values, &work, &verified).unwrap();
    assert_eq!(format!("{reopened:?}"), expected);
    assert_eq!(reopened.verified(), Ok(verified));
    let used = work.len();
    let _: Transaction<'_> = Transaction::reopen(&values, &work[..used], &verified).unwrap();
    let _: ProofError = Transaction::reopen(&values, &work[..used - 1], &verified).unwrap_err();
}

#[test]
fn a_value_proof_reopens_over_its_envelope_and_scratch() {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let call = field(&row, "call");
    let mut work = vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let info = merkle::digest_info(&metadata, TAO_DECIMALS, b"TAO");
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let generator = Generator::value(&metadata, call_ty, &call, &info).unwrap();
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut envelope = vec![0_u8; generator.output_len().unwrap()];
    let _: Written = generator.write(&mut scratch, &mut envelope).unwrap();
    let mut value_scratch = vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
    let value = ProofValueCursor::open(&envelope, &call, &mut value_scratch).unwrap();
    let verified = value.verified().unwrap();
    let root = value.root_type_id();
    let expected = format!("{value:?}");
    let reopened =
        ProofValueCursor::reopen(&envelope, &call, root, &value_scratch, &verified).unwrap();
    assert_eq!(format!("{reopened:?}"), expected);
    assert_eq!(reopened.verified(), Ok(verified));
}
