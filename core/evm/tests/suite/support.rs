//! Readers of the vector cells, and the transactions of the transaction table.

use core::str;

use evm::transaction::{self, Eip1559, Eip2930, Eip7702, Legacy, Transaction};
use vectors::table::Row;

/// The inputs a transaction row lends: its data and its two lists.
pub(crate) struct Lent {
    /// The call data.
    pub data: Vec<u8>,
    /// The access list.
    pub access_list: Vec<u8>,
    /// The authorization list; empty unless the row is EIP-7702.
    pub authorization_list: Vec<u8>,
}

/// The bytes of the hex text `text`.
pub(crate) fn hex_bytes(text: &str) -> Vec<u8> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    assert!(rest.is_empty(), "hex text holds whole bytes");
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).expect("ASCII"), 16).expect("hex"))
        .collect()
}

/// Copies `source` over `destination`, which has its length.
pub(crate) fn put(source: &[u8], destination: &mut [u8]) {
    assert_eq!(destination.len(), source.len());
    // reason: the lengths are equal, as asserted above.
    for (slot, byte) in destination.iter_mut().zip(source) {
        *slot = *byte;
    }
}

/// The bytes of the hex text `text`, which holds exactly `N` of them.
pub(crate) fn hex<const N: usize>(text: &str) -> [u8; N] {
    <[u8; N]>::try_from(hex_bytes(text)).expect("the hex text holds the length")
}

/// The bytes of the hex cell `field` of `row`.
pub(crate) fn bytes(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut bytes = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut bytes).expect("the cell holds hex");
    bytes
}

/// The fixed-length bytes of the hex cell `field` of `row`.
pub(crate) fn array<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field)
        .expect("the table has the field")
        .parse_bytes()
        .expect("the cell holds the length in hex")
}

/// The decimal cell `field` of `row`.
pub(crate) fn unsigned(row: &Row, field: &str) -> u128 {
    row.get(field).expect("the table has the field").parse_unsigned().expect("decimal")
}

/// The little-endian 256-bit quantity of `value`.
pub(crate) fn quantity(value: u128) -> [u8; transaction::QUANTITY_BYTES] {
    let mut bytes = [0_u8; transaction::QUANTITY_BYTES];
    put(&value.to_le_bytes(), &mut bytes[..16]);
    bytes
}

/// The lent inputs of the transaction row `row`.
pub(crate) fn lent(row: &Row) -> Lent {
    Lent {
        data: bytes(row, "data"),
        access_list: bytes(row, "access_list_rlp"),
        authorization_list: bytes(row, "authorization_list_rlp"),
    }
}

/// The transaction of the row `row`, over the inputs `lent`.
pub(crate) fn transaction<'input>(row: &Row, lent: &'input Lent) -> Transaction<'input> {
    let chain_id = u64::try_from(unsigned(row, "chain_id")).unwrap();
    let nonce_le = quantity(unsigned(row, "nonce"));
    let gas_limit_le = quantity(unsigned(row, "gas_limit"));
    let to = Some(array::<20>(row, "to"));
    let value_le = quantity(unsigned(row, "value"));
    let gas_price_le = quantity(unsigned(row, "gas_price"));
    let max_priority_fee_per_gas_le = quantity(unsigned(row, "max_priority_fee_per_gas"));
    let max_fee_per_gas_le = quantity(unsigned(row, "max_fee_per_gas"));
    let data = lent.data.as_slice();
    let access_list_rlp = lent.access_list.as_slice();
    match row.get("kind").unwrap().as_str() {
        "legacy" => Transaction::Legacy(Legacy {
            chain_id,
            nonce_le,
            gas_price_le,
            gas_limit_le,
            to,
            value_le,
            data,
        }),
        "eip2930" => Transaction::Eip2930(Eip2930 {
            chain_id,
            nonce_le,
            gas_price_le,
            gas_limit_le,
            to,
            value_le,
            data,
            access_list_rlp,
        }),
        "eip1559" => Transaction::Eip1559(Eip1559 {
            chain_id,
            nonce_le,
            max_priority_fee_per_gas_le,
            max_fee_per_gas_le,
            gas_limit_le,
            to,
            value_le,
            data,
            access_list_rlp,
        }),
        "eip7702" => Transaction::Eip7702(Eip7702 {
            chain_id,
            nonce_le,
            max_priority_fee_per_gas_le,
            max_fee_per_gas_le,
            gas_limit_le,
            to,
            value_le,
            data,
            access_list_rlp,
            authorization_list_rlp: lent.authorization_list.as_slice(),
        }),
        kind => panic!("unknown transaction kind {kind}"),
    }
}

/// `transaction` with its chain id replaced by `chain_id`.
pub(crate) fn with_chain_id<'input>(
    transaction: &Transaction<'input>,
    chain_id: u64,
) -> Transaction<'input> {
    let mut changed = *transaction;
    match &mut changed {
        Transaction::Legacy(legacy) => legacy.chain_id = chain_id,
        Transaction::Eip2930(eip2930) => eip2930.chain_id = chain_id,
        Transaction::Eip1559(eip1559) => eip1559.chain_id = chain_id,
        Transaction::Eip7702(eip7702) => eip7702.chain_id = chain_id,
    }
    changed
}
