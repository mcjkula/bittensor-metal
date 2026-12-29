//! Commit hashes of Subtensor's `get_commit_hash`, from the foreign vectors.

use bittensor_subtensor::weights::{self, NetUidStorageIndex};
use bittensor_weights::{Uid, Weight};
use vectors::foreign;
use vectors::table::{Cell, Row};

/// Rows of the table.
const ROWS: usize = 3;

fn field(row: &Row, name: &str) -> Cell {
    row.get(name).expect("the row has the field")
}

fn integer(cell: Cell) -> u128 {
    cell.parse_unsigned().expect("the cell is an integer")
}

fn words(row: &Row, name: &str) -> Vec<u16> {
    let items = field(row, name).items();
    items.map(|item| u16::try_from(integer(item)).expect("the item is a u16")).collect()
}

#[test]
fn every_foreign_commit_hash_matches_subtensor() {
    let mut rows = 0_usize;
    for row in foreign::WEIGHTS_COMMIT_HASH.rows() {
        let hotkey: [u8; 32] = field(&row, "account").parse_bytes().expect("32 bytes");
        let index = u16::try_from(integer(field(&row, "netuid"))).expect("the netuid is a u16");
        let uids: Vec<Uid> = words(&row, "uids").into_iter().map(|value| Uid { value }).collect();
        let values: Vec<Weight> =
            words(&row, "values").into_iter().map(|value| Weight { value }).collect();
        let salt = words(&row, "salt");
        let version_key = u64::try_from(integer(field(&row, "version_key"))).expect("a u64");
        let expected: [u8; 32] = field(&row, "hash").parse_bytes().expect("32 bytes");
        let hash = weights::commit_hash(
            &hotkey,
            NetUidStorageIndex::new(index),
            &uids,
            &values,
            &salt,
            version_key,
        );
        assert_eq!(hash, Ok(expected), "{}", field(&row, "id").as_str());
        rows += 1;
    }
    assert_eq!(rows, ROWS);
}
