//! Tests of the EVM C exports and known-answer vectors.

extern crate alloc;

use alloc::vec::Vec;
use core::{mem, ptr, slice, str};

use vectors::regression;
use vectors::table::Row;

use super::*;
use crate::crypto::ecdsa;
use crate::evm::transaction::{
    self, EvmEip1559Transaction, EvmEip2930Transaction, EvmEip7702Transaction, EvmLegacyTransaction,
};

/// The byte a test fills its buffers with, to see which bytes an export writes.
const MARKER: u8 = 0xA5;

/// The address of the private key 1.
const KEY_ONE_ADDRESS: [u8; h160::ADDRESS_BYTES] = [
    0x7E, 0x5F, 0x45, 0x52, 0x09, 0x1A, 0x69, 0x12, 0x5D, 0x5D, 0xFC, 0xB7, 0xB8, 0xC2, 0x65, 0x90,
    0x29, 0x39, 0x5B, 0xDF,
];

/// Room for the longest signed transaction of the vector rows.
const SIGNED_CAPACITY: usize = 512;

/// Test rows at the top of the `u64` chain-id domain.
const CHAIN_ROWS: [ChainRow; 4] = [
    ChainRow {
        chain_id: 9_223_372_036_854_775_790,
        nonce: 0,
        signed: concat!(
            "f8688001825208941111111111111111111111111111111111111111808089010000000000000000a050",
            "0dbaab15dbee6f90b72268514b2497b3fdb2a6ea3c2c5ffab03dc1cbfe35a6a05bf66dc22fed5abba9b2",
            "ad4718f9d19f3dd447878461e39e7dbb2c1fdc3be231"
        ),
        signature: concat!(
            "500dbaab15dbee6f90b72268514b2497b3fdb2a6ea3c2c5ffab03dc1cbfe35a65bf66dc22fed5abba9b2",
            "ad4718f9d19f3dd447878461e39e7dbb2c1fdc3be23101"
        ),
    },
    ChainRow {
        chain_id: 9_223_372_036_854_775_790,
        nonce: 1,
        signed: concat!(
            "f8670101825208941111111111111111111111111111111111111111808088ffffffffffffffffa04b78",
            "b39abc302e8dd742587582a1786bb1f5e377141e1c24b2c5e796247d729ea0500620fa9931099c135f65",
            "e673c48b0cf777fa769667c67d1c92ff0409795ff8"
        ),
        signature: concat!(
            "4b78b39abc302e8dd742587582a1786bb1f5e377141e1c24b2c5e796247d729e500620fa9931099c135f",
            "65e673c48b0cf777fa769667c67d1c92ff0409795ff800"
        ),
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_615,
        nonce: 0,
        signed: concat!(
            "f8688001825208941111111111111111111111111111111111111111808089020000000000000022a01c",
            "dbb4dbb6e8328368fb0cb20a1e5882eef30648faf157ff2de5ea5695144523a0403337d1d8743c04bd0f",
            "8fd6a969a9318289241c5832f6b0f8db334fa3478290"
        ),
        signature: concat!(
            "1cdbb4dbb6e8328368fb0cb20a1e5882eef30648faf157ff2de5ea5695144523403337d1d8743c04bd0f",
            "8fd6a969a9318289241c5832f6b0f8db334fa347829001"
        ),
    },
    ChainRow {
        chain_id: 18_446_744_073_709_551_615,
        nonce: 1,
        signed: concat!(
            "f8680101825208941111111111111111111111111111111111111111808089020000000000000021a0bc",
            "f809cb9b22f2946dc07d2e480dc5f547342021e4e2a8c745d4c35d8655cc1aa05ce3b50aa72fa0fc5027",
            "23df738a6f3837a603a4f0e39e76b80338a09e1c97ae"
        ),
        signature: concat!(
            "bcf809cb9b22f2946dc07d2e480dc5f547342021e4e2a8c745d4c35d8655cc1a5ce3b50aa72fa0fc5027",
            "23df738a6f3837a603a4f0e39e76b80338a09e1c97ae00"
        ),
    },
];

/// A legacy transaction at the top of the chain-id domain, signed with the private key 1.
struct ChainRow {
    /// The chain id.
    chain_id: u64,
    /// The nonce.
    nonce: u128,
    /// The signed encoding, as hex.
    signed: &'static str,
    /// The signature: r, s and the recovery id, as hex.
    signature: &'static str,
}

/// The bytes a transaction row lends.
struct RowBytes {
    /// The call data.
    data: Vec<u8>,
    /// The access list.
    access_list: Vec<u8>,
    /// The authorization list; empty unless the row is EIP-7702.
    authorizations: Vec<u8>,
    /// The signed encoding.
    signed: Vec<u8>,
}

/// A transaction carrier of any kind.
#[derive(Debug, Clone, Copy)]
enum Carried {
    /// A legacy transaction.
    Legacy(EvmLegacyTransaction),
    /// An EIP-2930 transaction.
    Eip2930(EvmEip2930Transaction),
    /// An EIP-1559 transaction.
    Eip1559(EvmEip1559Transaction),
    /// An EIP-7702 transaction.
    Eip7702(EvmEip7702Transaction),
}

impl RowBytes {
    /// The bytes of `row`.
    fn of(row: &Row) -> Self {
        Self {
            data: cell_bytes(row, "data"),
            access_list: cell_bytes(row, "access_list_rlp"),
            authorizations: cell_bytes(row, "authorization_list_rlp"),
            signed: cell_bytes(row, "signed"),
        }
    }
}

impl Carried {
    /// The carrier of the transaction row `row`, lending `bytes`.
    fn of(row: &Row, bytes: &RowBytes) -> Self {
        let chain_id = u64::try_from(number(row, "chain_id")).unwrap();
        let nonce_le = quantity(number(row, "nonce"));
        let gas_limit_le = quantity(number(row, "gas_limit"));
        let destination = to(&cell(row, "to"));
        let value_le = quantity(number(row, "value"));
        let data = lent(&bytes.data);
        let access_list_rlp = lent(&bytes.access_list);
        let gas_price_le = quantity(number(row, "gas_price"));
        let max_priority_fee_per_gas_le = quantity(number(row, "max_priority_fee_per_gas"));
        let max_fee_per_gas_le = quantity(number(row, "max_fee_per_gas"));
        match row.get("kind").unwrap().as_str() {
            "legacy" => Self::Legacy(EvmLegacyTransaction {
                chain_id,
                nonce_le,
                gas_price_le,
                gas_limit_le,
                to: destination,
                value_le,
                data,
            }),
            "eip2930" => Self::Eip2930(EvmEip2930Transaction {
                chain_id,
                nonce_le,
                gas_price_le,
                gas_limit_le,
                to: destination,
                value_le,
                data,
                access_list_rlp,
            }),
            "eip1559" => Self::Eip1559(EvmEip1559Transaction {
                chain_id,
                nonce_le,
                max_priority_fee_per_gas_le,
                max_fee_per_gas_le,
                gas_limit_le,
                to: destination,
                value_le,
                data,
                access_list_rlp,
            }),
            _ => Self::Eip7702(EvmEip7702Transaction {
                chain_id,
                nonce_le,
                max_priority_fee_per_gas_le,
                max_fee_per_gas_le,
                gas_limit_le,
                to: destination,
                value_le,
                data,
                access_list_rlp,
                authorization_list_rlp: lent(&bytes.authorizations),
            }),
        }
    }

    /// The status of the sign export of the carrier's kind.
    fn sign(&self, key: &EcdsaPrivateKey, output: MutSlice, written: &mut usize) -> Status {
        let key = at(key);
        let written = at_mut(written);
        match self {
            Self::Legacy(carrier) => {
                // SAFETY: the carrier lends live buffers, and the caller passes valid outputs.
                unsafe {
                    transaction::bittensor_metal_evm_legacy_transaction_sign(
                        at(carrier),
                        key,
                        output,
                        written,
                    )
                }
            }
            Self::Eip2930(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip2930_transaction_sign(
                        at(carrier),
                        key,
                        output,
                        written,
                    )
                }
            }
            Self::Eip1559(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip1559_transaction_sign(
                        at(carrier),
                        key,
                        output,
                        written,
                    )
                }
            }
            Self::Eip7702(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip7702_transaction_sign(
                        at(carrier),
                        key,
                        output,
                        written,
                    )
                }
            }
        }
    }

    /// The status of the signing-hash export of the carrier's kind, and the hash it leaves over
    /// a marked output.
    fn signing_hash(&self) -> (Status, [u8; 32]) {
        let mut hash = H256 { bytes: [MARKER; 32] };
        let output = at_mut(&mut hash);
        let status = match self {
            Self::Legacy(carrier) => {
                // SAFETY: the carrier lends live buffers, and the output is valid.
                unsafe {
                    transaction::bittensor_metal_evm_legacy_transaction_signing_hash(
                        at(carrier),
                        output,
                    )
                }
            }
            Self::Eip2930(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip2930_transaction_signing_hash(
                        at(carrier),
                        output,
                    )
                }
            }
            Self::Eip1559(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip1559_transaction_signing_hash(
                        at(carrier),
                        output,
                    )
                }
            }
            Self::Eip7702(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip7702_transaction_signing_hash(
                        at(carrier),
                        output,
                    )
                }
            }
        };
        (status, hash.bytes)
    }

    /// The status of the signed-encode export of the carrier's kind.
    fn signed_encode(
        &self,
        signature: &EcdsaSignature,
        output: MutSlice,
        written: &mut usize,
    ) -> Status {
        let signature = at(signature);
        let written = at_mut(written);
        match self {
            Self::Legacy(carrier) => {
                // SAFETY: the carrier lends live buffers, and the caller passes valid outputs.
                unsafe {
                    transaction::bittensor_metal_evm_legacy_transaction_signed_encode(
                        at(carrier),
                        signature,
                        output,
                        written,
                    )
                }
            }
            Self::Eip2930(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip2930_transaction_signed_encode(
                        at(carrier),
                        signature,
                        output,
                        written,
                    )
                }
            }
            Self::Eip1559(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip1559_transaction_signed_encode(
                        at(carrier),
                        signature,
                        output,
                        written,
                    )
                }
            }
            Self::Eip7702(carrier) => {
                // SAFETY: as above.
                unsafe {
                    transaction::bittensor_metal_evm_eip7702_transaction_signed_encode(
                        at(carrier),
                        signature,
                        output,
                        written,
                    )
                }
            }
        }
    }
}

/// The pointer to `value`.
fn at<T>(value: &T) -> Option<NonNull<T>> {
    NonNull::new(ptr::from_ref(value).cast_mut())
}

/// The pointer to `value`, for writing.
fn at_mut<T>(value: &mut T) -> Option<NonNull<T>> {
    NonNull::new(ptr::from_mut(value))
}

/// The private key 1.
fn key_one() -> EcdsaPrivateKey {
    let mut bytes = [0_u8; 32];
    bytes[31] = 1;
    EcdsaPrivateKey { bytes }
}

/// The little-endian 256-bit quantity of `value`.
fn quantity(value: u128) -> U256 {
    let mut bytes = [0_u8; 32];
    // reason: the 16 bytes of a u128 fill the low half of the 32.
    for (slot, byte) in bytes.iter_mut().zip(value.to_le_bytes()) {
        *slot = byte;
    }
    U256 { bytes }
}

/// The slice that lends `bytes`.
const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// The slice that lends `bytes` for writing.
const fn writable(bytes: &mut [u8]) -> MutSlice {
    MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
}

/// The slice that lends no bytes for writing.
const fn nothing() -> MutSlice {
    MutSlice { ptr: ptr::null_mut(), len: 0 }
}

/// The present destination `address`.
const fn to(address: &[u8; h160::ADDRESS_BYTES]) -> OptionalH160 {
    OptionalH160 { value: H160 { bytes: *address }, present: 1 }
}

/// No destination: a contract creation.
const fn creation() -> OptionalH160 {
    OptionalH160 { value: H160 { bytes: [0; h160::ADDRESS_BYTES] }, present: 0 }
}

/// The `len` bytes at `start` from `base`, lent for writing.
const fn region(base: *mut u8, start: usize, len: usize) -> MutSlice {
    MutSlice { ptr: base.wrapping_add(start), len }
}

/// The bytes of the hex text `text`.
fn hex_bytes(text: &str) -> Vec<u8> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    assert!(rest.is_empty(), "hex text holds whole bytes");
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// The bytes of the hex text `text`, which holds `N` of them.
fn hex<const N: usize>(text: &str) -> [u8; N] {
    <[u8; N]>::try_from(hex_bytes(text)).unwrap()
}

/// The bytes of the hex cell `field` of `row`.
fn cell_bytes(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).unwrap();
    let mut bytes = alloc::vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut bytes).unwrap();
    bytes
}

/// The fixed-length hex cell `field` of `row`.
fn cell<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field).unwrap().parse_bytes().unwrap()
}

/// The decimal cell `field` of `row`.
fn number(row: &Row, field: &str) -> u128 {
    row.get(field).unwrap().parse_unsigned().unwrap()
}

/// The signature of the transaction row `row`: r, s, then the recovery id or y parity.
fn row_signature(row: &Row) -> EcdsaSignature {
    let mut bytes = [0_u8; 65];
    let r_bytes: [u8; 32] = cell(row, "r");
    let s_bytes: [u8; 32] = cell(row, "s");
    // reason: r and s fill the first 64 of the 65 bytes.
    for (slot, byte) in bytes.iter_mut().zip(r_bytes.iter().chain(&s_bytes)) {
        *slot = *byte;
    }
    let parity =
        if row.get("kind").unwrap().as_str() == "legacy" { "recovery_id" } else { "y_parity" };
    bytes[64] = u8::try_from(number(row, parity)).unwrap();
    EcdsaSignature { bytes }
}

/// The status of the sender-recovery export on `signed`, and the address it leaves over a
/// marked output.
fn recover_sender(signed: Slice) -> (Status, [u8; h160::ADDRESS_BYTES]) {
    let mut sender = H160 { bytes: [MARKER; h160::ADDRESS_BYTES] };
    // SAFETY: the input is live, and the output is valid.
    let status = unsafe {
        transaction::bittensor_metal_evm_transaction_sender_recover(signed, at_mut(&mut sender))
    };
    (status, sender.bytes)
}

/// The status of the public-key address export on `public_key`, and the address it leaves
/// over a marked output.
fn address_of_public_key(
    public_key: &[u8; PUBLIC_KEY_BYTES],
) -> (Status, [u8; h160::ADDRESS_BYTES]) {
    let mut address = H160 { bytes: [MARKER; h160::ADDRESS_BYTES] };
    // SAFETY: both pointers are valid and distinct.
    let status =
        unsafe { bittensor_metal_evm_h160_from_public_key(at(public_key), at_mut(&mut address)) };
    (status, address.bytes)
}

/// The status of the private-key address export on `key`, and the address it leaves over a
/// marked output.
fn address_of_private_key(key: &EcdsaPrivateKey) -> (Status, [u8; h160::ADDRESS_BYTES]) {
    let mut address = H160 { bytes: [MARKER; h160::ADDRESS_BYTES] };
    // SAFETY: both pointers are valid and distinct.
    let status =
        unsafe { bittensor_metal_evm_h160_from_private_key(at(key), at_mut(&mut address)) };
    (status, address.bytes)
}

/// The status of the account export on `address`, and the account it leaves over a marked
/// output.
fn account_of(address: &H160) -> (Status, [u8; 32]) {
    let mut account = AccountId32 { bytes: [MARKER; 32] };
    // SAFETY: both pointers are valid and distinct.
    let status =
        unsafe { bittensor_metal_evm_account_id_from_h160(at(address), at_mut(&mut account)) };
    (status, account.bytes)
}

/// The status of the quantity export on `big_endian`, and the value it leaves over a marked
/// output.
fn quantity_of(big_endian: &[u8]) -> (Status, [u8; 32]) {
    let mut value = U256 { bytes: [MARKER; 32] };
    // SAFETY: both buffers are valid and distinct.
    let status =
        unsafe { bittensor_metal_evm_u256_from_big_endian(lent(big_endian), at_mut(&mut value)) };
    (status, value.bytes)
}

/// The status of the ECDSA sign export on `key` and `message_hash`, and the signature it leaves
/// over a marked output.
fn ecdsa_sign(key: &EcdsaPrivateKey, message_hash: &[u8; 32]) -> (Status, [u8; 65]) {
    let hash = H256 { bytes: *message_hash };
    let mut signature = EcdsaSignature { bytes: [MARKER; 65] };
    // SAFETY: every pointer is valid, and the output is distinct.
    let status = unsafe {
        ecdsa::bittensor_metal_crypto_ecdsa_sign(at(key), at(&hash), at_mut(&mut signature))
    };
    (status, signature.bytes)
}

/// The status of the access-list export.
fn encode_access_list(
    addresses: H160Slice,
    keys: H256Slice,
    counts: SizeSlice,
    output: MutSlice,
    written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the tests pass live inputs, and outputs that are valid or rejected.
    unsafe { bittensor_metal_evm_access_list_encode(addresses, keys, counts, output, written) }
}

/// The status of the association hash export, and the hash it leaves over a marked output.
fn association_hash_of(hotkey: &AccountId32, block_number: u64) -> (Status, [u8; 32]) {
    let mut hash = H256 { bytes: [MARKER; 32] };
    // SAFETY: both pointers are valid and distinct.
    let status = unsafe {
        bittensor_metal_evm_association_message_hash(at(hotkey), block_number, at_mut(&mut hash))
    };
    (status, hash.bytes)
}

/// The status of the association sign export, and the signature it leaves over a marked
/// output.
fn associate(hotkey: &AccountId32, block_number: u64, key: &EcdsaPrivateKey) -> (Status, [u8; 65]) {
    let mut signature = EcdsaSignature { bytes: [MARKER; 65] };
    // SAFETY: every pointer is valid, and the output is distinct.
    let status = unsafe {
        bittensor_metal_evm_association_sign(
            at(hotkey),
            block_number,
            at(key),
            at_mut(&mut signature),
        )
    };
    (status, signature.bytes)
}

/// The status of the association recover export, and the address it leaves over a marked
/// output.
fn recover_association(
    hotkey: &AccountId32,
    block_number: u64,
    signature: &EcdsaSignature,
) -> (Status, [u8; h160::ADDRESS_BYTES]) {
    let mut address = H160 { bytes: [MARKER; h160::ADDRESS_BYTES] };
    // SAFETY: every pointer is valid, and the output is distinct.
    let status = unsafe {
        bittensor_metal_evm_association_recover(
            at(hotkey),
            block_number,
            at(signature),
            at_mut(&mut address),
        )
    };
    (status, address.bytes)
}

/// A legacy transfer of nothing on chain 1 with call data `data` to `destination`.
fn legacy(data: &[u8], destination: &OptionalH160) -> EvmLegacyTransaction {
    EvmLegacyTransaction {
        chain_id: 1,
        nonce_le: quantity(0),
        gas_price_le: quantity(1),
        gas_limit_le: quantity(21_000),
        to: *destination,
        value_le: quantity(0),
        data: lent(data),
    }
}

/// An EIP-2930 creation of nothing on chain 1 lending `data` and `access_list`.
fn eip2930(data: Slice, access_list: Slice) -> EvmEip2930Transaction {
    EvmEip2930Transaction {
        chain_id: 1,
        nonce_le: quantity(0),
        gas_price_le: quantity(1),
        gas_limit_le: quantity(21_000),
        to: creation(),
        value_le: quantity(0),
        data,
        access_list_rlp: access_list,
    }
}

/// An EIP-1559 creation of nothing on chain 1 lending `data` and `access_list`.
fn eip1559(data: Slice, access_list: Slice) -> EvmEip1559Transaction {
    EvmEip1559Transaction {
        chain_id: 1,
        nonce_le: quantity(0),
        max_priority_fee_per_gas_le: quantity(1),
        max_fee_per_gas_le: quantity(2),
        gas_limit_le: quantity(21_000),
        to: creation(),
        value_le: quantity(0),
        data,
        access_list_rlp: access_list,
    }
}

/// An EIP-7702 transfer of nothing on chain 1 to the zero address with the authorization list
/// `authorizations`.
fn eip7702(authorizations: &[u8]) -> EvmEip7702Transaction {
    EvmEip7702Transaction {
        chain_id: 1,
        nonce_le: quantity(0),
        max_priority_fee_per_gas_le: quantity(1),
        max_fee_per_gas_le: quantity(2),
        gas_limit_le: quantity(21_000),
        to: to(&[0; h160::ADDRESS_BYTES]),
        value_le: quantity(0),
        data: lent(&[]),
        access_list_rlp: lent(&[0xC0]),
        authorization_list_rlp: lent(authorizations),
    }
}

#[test]
fn typed_access_list_values_encode() {
    let addresses = [H160 { bytes: [1; h160::ADDRESS_BYTES] }];
    let keys = [H256 { bytes: [2; 32] }];
    let counts = [1_usize];
    let mut output = [MARKER; 58];
    let mut written = 0_usize;
    let status = encode_access_list(
        H160Slice { ptr: addresses.as_ptr(), len: 1 },
        H256Slice { ptr: keys.as_ptr(), len: 1 },
        SizeSlice { ptr: counts.as_ptr(), len: 1 },
        writable(&mut output),
        at_mut(&mut written),
    );
    assert_eq!((status, written, output[0]), (Status::Ok, 58, 0xF8));
}

#[test]
fn fixed_primitives_match_the_rows() {
    let row = vectors::evm::H160.rows().nth(2).unwrap();
    let address = H160 { bytes: cell(&row, "h160") };
    assert_eq!(
        address_of_public_key(&cell(&row, "uncompressed_public_key")),
        (Status::Ok, address.bytes)
    );
    assert_eq!(account_of(&address), (Status::Ok, cell(&row, "account_id")));
    let mut expected = [0_u8; 32];
    expected[0] = 2;
    expected[1] = 1;
    assert_eq!(quantity_of(&[1, 2]), (Status::Ok, expected));
    let mut empty = [MARKER; 1];
    let mut written = 0_usize;
    let status = encode_access_list(
        H160Slice { ptr: ptr::null(), len: 0 },
        H256Slice { ptr: ptr::null(), len: 0 },
        SizeSlice { ptr: ptr::null(), len: 0 },
        writable(&mut empty),
        at_mut(&mut written),
    );
    assert_eq!((status, empty, written), (Status::Ok, [0xC0], 1));
}

#[test]
fn quantities_longer_than_32_bytes_are_invalid_input() {
    let long = [1_u8; 33];
    assert_eq!(quantity_of(&long), (Status::EvmInvalidInput, [MARKER; 32]));
    assert_eq!(quantity_of(&long[..32]), (Status::Ok, [1; 32]));
}

#[test]
fn nested_slices_aliasing_an_output_are_rejected_before_writes() {
    let key = key_one();
    let access_list = [0xC0_u8];
    let mut output = [MARKER; 256];
    let mut written = 0xDEAD_usize;
    let into_output = writable(&mut output);
    let data_in_output = eip2930(Slice { ptr: into_output.ptr, len: 1 }, lent(&access_list));
    assert_eq!(
        Carried::Eip2930(data_in_output).sign(&key, into_output, &mut written),
        Status::OverlappingRanges
    );
    let list_in_output = eip1559(lent(&[]), Slice { ptr: into_output.ptr, len: 1 });
    assert_eq!(
        Carried::Eip1559(list_in_output).sign(&key, into_output, &mut written),
        Status::OverlappingRanges
    );
    assert_eq!((output, written), ([MARKER; 256], 0xDEAD));
    let mut aliased_written = 0xC0_usize;
    let in_written = Slice { ptr: ptr::from_ref(&aliased_written).cast::<u8>(), len: 1 };
    let data_in_written = Carried::Eip2930(eip2930(in_written, lent(&access_list)));
    let list_in_written = Carried::Eip1559(eip1559(lent(&[]), in_written));
    for carried in [data_in_written, list_in_written] {
        assert_eq!(
            carried.sign(&key, writable(&mut output), &mut aliased_written),
            Status::OverlappingRanges
        );
        assert_eq!(aliased_written, 0xC0);
    }
}

#[test]
fn a_private_key_inside_the_output_is_rejected_before_writes() {
    let mut frame = [MARKER; 256];
    frame[..32].fill(0);
    frame[31] = 1;
    let before = frame;
    let output = writable(&mut frame);
    let key = NonNull::new(output.ptr.cast::<EcdsaPrivateKey>());
    let carrier = legacy(&[], &creation());
    let mut written = 0xDEAD_usize;
    // SAFETY: the overlap is rejected before any read of the key or write.
    let status = unsafe {
        transaction::bittensor_metal_evm_legacy_transaction_sign(
            at(&carrier),
            key,
            output,
            at_mut(&mut written),
        )
    };
    assert_eq!((status, frame, written), (Status::OverlappingRanges, before, 0xDEAD));
}

#[test]
fn invalid_inputs_leave_the_outputs_alone() {
    assert_eq!(recover_sender(lent(&[0xFF])), (Status::EvmTransactionMalformed, [MARKER; 20]));
    assert_eq!(
        recover_sender(lent(&[0x03])),
        (Status::EvmUnsupportedTransactionType, [MARKER; 20])
    );
    assert_eq!(
        address_of_public_key(&[0; PUBLIC_KEY_BYTES]),
        (Status::EvmInvalidInput, [MARKER; 20])
    );
    let hotkey = AccountId32 { bytes: [0; 32] };
    let invalid_private = EcdsaPrivateKey { bytes: [0xFF; 32] };
    assert_eq!(associate(&hotkey, 1, &invalid_private), (Status::EvmInvalidInput, [MARKER; 65]));
    let mut bad_flag = legacy(&[], &creation());
    bad_flag.to.present = 2;
    let mut output = [0xC3_u8; 256];
    let mut written = 0xDEAD_usize;
    assert_eq!(
        Carried::Legacy(bad_flag).sign(&key_one(), writable(&mut output), &mut written),
        Status::InvalidArgument
    );
    assert_eq!((output, written), ([0xC3; 256], 0xDEAD));
}

#[test]
fn eip2930_and_eip7702_sign_and_recover() {
    let key = key_one();
    let mut output = [0_u8; 256];
    let mut written = 0_usize;
    let mut with_destination = eip2930(lent(&[]), lent(&[0xC0]));
    with_destination.to = to(&[0; h160::ADDRESS_BYTES]);
    assert_eq!(
        Carried::Eip2930(with_destination).sign(&key, writable(&mut output), &mut written),
        Status::Ok
    );
    assert_eq!(output[0], 0x01);
    let authorization: [u8; 28] = hex("dbda0194000000000000000000000000000000000000000080800101");
    assert_eq!(
        Carried::Eip7702(eip7702(&authorization)).sign(&key, writable(&mut output), &mut written),
        Status::Ok
    );
    assert_eq!(output[0], 0x04);
    assert_eq!(recover_sender(lent(&output[..written])), (Status::Ok, KEY_ONE_ADDRESS));
    output.fill(MARKER);
    written = 0xB6;
    assert_eq!(
        Carried::Eip7702(eip7702(&[0xC0])).sign(&key, writable(&mut output), &mut written),
        Status::EvmTransactionMalformed
    );
    assert_eq!((output, written), ([MARKER; 256], 0xB6));
}

#[test]
fn wrapping_nested_slices_are_rejected_before_reads() {
    let mut wrapping = legacy(&[], &creation());
    wrapping.data = Slice { ptr: ptr::without_provenance(usize::MAX - 9), len: 20 };
    let mut output = [MARKER; 256];
    let mut written = 0xDEAD_usize;
    assert_eq!(
        Carried::Legacy(wrapping).sign(&key_one(), writable(&mut output), &mut written),
        Status::InvalidArgument
    );
    assert_eq!((output, written), ([MARKER; 256], 0xDEAD));
}

#[test]
fn zero_chain_ids_are_invalid_input_before_writes() {
    let list = [0xC0_u8];
    let mut zero_legacy = legacy(&[], &creation());
    zero_legacy.chain_id = 0;
    let mut zero_eip2930 = eip2930(lent(&[]), lent(&list));
    zero_eip2930.chain_id = 0;
    let mut zero_eip1559 = eip1559(lent(&[]), lent(&list));
    zero_eip1559.chain_id = 0;
    let mut zero_eip7702 = eip7702(&list);
    zero_eip7702.chain_id = 0;
    for carried in [
        Carried::Legacy(zero_legacy),
        Carried::Eip2930(zero_eip2930),
        Carried::Eip1559(zero_eip1559),
        Carried::Eip7702(zero_eip7702),
    ] {
        let mut output = [MARKER; 256];
        let mut written = 0xA5A5_usize;
        assert_eq!(
            carried.sign(&key_one(), writable(&mut output), &mut written),
            Status::EvmInvalidInput
        );
        assert_eq!((output, written), ([MARKER; 256], 0xA5A5));
    }
}

#[test]
fn an_empty_output_gets_a_bound_without_the_key_and_a_short_one_the_exact_size() {
    let mut transaction = legacy(&[], &to(&[0; h160::ADDRESS_BYTES]));
    transaction.chain_id = 46;
    transaction.gas_limit_le = quantity(0x5208);
    let carried = Carried::Legacy(transaction);
    let valid = EcdsaPrivateKey { bytes: [0x46; 32] };
    let invalid = EcdsaPrivateKey { bytes: [0; 32] };
    let mut required = 0xB6_usize;
    assert_eq!(carried.sign(&invalid, nothing(), &mut required), Status::OutputTooSmall);
    assert_eq!(required, 98);
    let mut expected = [0_u8; 97];
    assert_eq!(carried.sign(&valid, writable(&mut expected), &mut required), Status::Ok);
    assert_eq!(required, 97);
    // `evm`'s transaction vectors write every short capacity through the signed encoding that
    // signing shares; the export keeps the smallest and the largest.
    for capacity in [1, 96] {
        let mut output = [MARKER; 98];
        required = 0xB6;
        assert_eq!(
            carried.sign(&valid, writable(&mut output[..capacity]), &mut required),
            Status::OutputTooSmall
        );
        assert_eq!((required, output), (97, [MARKER; 98]));
    }
    let mut output = [MARKER; 98];
    required = 0xB6;
    assert_eq!(
        carried.sign(&invalid, writable(&mut output[..1]), &mut required),
        Status::EvmInvalidInput
    );
    assert_eq!((required, output), (0xB6, [MARKER; 98]));
}

#[test]
fn legacy_signing_and_attachment_keep_the_whole_u64_chain_domain() {
    for row in &CHAIN_ROWS {
        let mut transaction = legacy(&[], &to(&[0x11; h160::ADDRESS_BYTES]));
        transaction.chain_id = row.chain_id;
        transaction.nonce_le = quantity(row.nonce);
        let carried = Carried::Legacy(transaction);
        let expected = hex_bytes(row.signed);
        let signature = EcdsaSignature { bytes: hex(row.signature) };
        let invalid = EcdsaPrivateKey { bytes: [0; 32] };
        let mut written = 0xA5_usize;
        assert_eq!(carried.sign(&invalid, nothing(), &mut written), Status::OutputTooSmall);
        assert!(written >= expected.len());
        assert_eq!(
            carried.signed_encode(&signature, nothing(), &mut written),
            Status::OutputTooSmall
        );
        assert_eq!(written, expected.len());
        let mut output = alloc::vec![MARKER; expected.len()];
        assert_eq!(carried.sign(&key_one(), writable(&mut output), &mut written), Status::Ok);
        assert_eq!((&output, written), (&expected, expected.len()));
        assert_eq!(
            carried.signed_encode(&signature, writable(&mut output), &mut written),
            Status::Ok
        );
        assert_eq!((&output, written), (&expected, expected.len()));
        output.fill(MARKER);
        let short = expected.len() - 1;
        assert_eq!(
            carried.sign(&key_one(), writable(&mut output[..short]), &mut written),
            Status::OutputTooSmall
        );
        assert_eq!(written, expected.len());
        assert_eq!(
            carried.signed_encode(&signature, writable(&mut output[..short]), &mut written),
            Status::OutputTooSmall
        );
        assert_eq!(written, expected.len());
        assert!(output.iter().all(|byte| *byte == MARKER));
        assert_eq!(recover_sender(lent(&expected)), (Status::Ok, KEY_ONE_ADDRESS));
    }
}

#[test]
fn typed_admission_reports_alignment_before_any_write() {
    let counts = [usize::from(MARKER); 2];
    let misaligned = SizeSlice { ptr: counts.as_ptr().wrapping_byte_add(1), len: 1 };
    let addresses = [H160 { bytes: [0x11; h160::ADDRESS_BYTES] }];
    let address_slice = H160Slice { ptr: addresses.as_ptr(), len: 1 };
    let keys = [H256 { bytes: [0x22; 32] }];
    let key_slice = H256Slice { ptr: keys.as_ptr(), len: 1 };
    let mut output = [MARKER; 64];
    let mut written = 0xA5_usize;
    assert_eq!(
        encode_access_list(
            address_slice,
            key_slice,
            misaligned,
            writable(&mut output),
            at_mut(&mut written)
        ),
        Status::MisalignedBuffer
    );
    assert_eq!((written, output, counts), (0xA5, [MARKER; 64], [usize::from(MARKER); 2]));
    let mismatched = [2_usize];
    assert_eq!(
        encode_access_list(
            address_slice,
            key_slice,
            SizeSlice { ptr: mismatched.as_ptr(), len: 1 },
            writable(&mut output),
            at_mut(&mut written)
        ),
        Status::EvmInvalidInput
    );
    assert_eq!((written, output), (0xA5, [MARKER; 64]));
    let valid = [1_usize];
    assert_eq!(
        encode_access_list(
            address_slice,
            key_slice,
            SizeSlice { ptr: valid.as_ptr(), len: 1 },
            nothing(),
            at_mut(&mut written)
        ),
        Status::OutputTooSmall
    );
    assert_eq!((written, output), (58, [MARKER; 64]));
    let storage = [legacy(&[], &creation()); 2];
    let shifted = NonNull::new(storage.as_ptr().wrapping_byte_add(1).cast_mut());
    let mut hash = H256 { bytes: [MARKER; 32] };
    // SAFETY: the misaligned pointer is rejected before any read.
    let status = unsafe {
        transaction::bittensor_metal_evm_legacy_transaction_signing_hash(shifted, at_mut(&mut hash))
    };
    assert_eq!((status, hash.bytes), (Status::MisalignedBuffer, [MARKER; 32]));
}

#[test]
fn every_transaction_row_signs_hashes_attaches_and_recovers_through_c() {
    assert_eq!(vectors::evm::TRANSACTION.rows().count(), 4);
    for row in vectors::evm::TRANSACTION.rows() {
        let bytes = RowBytes::of(&row);
        let carried = Carried::of(&row, &bytes);
        let key = EcdsaPrivateKey { bytes: cell(&row, "private_key") };
        let signed_len = bytes.signed.len();
        let mut output = [MARKER; SIGNED_CAPACITY];
        let mut written = 0_usize;
        assert_eq!(
            carried.sign(&key, writable(&mut output[..signed_len]), &mut written),
            Status::Ok
        );
        assert_eq!((&output[..written], written), (bytes.signed.as_slice(), signed_len));
        assert_eq!(carried.signing_hash(), (Status::Ok, cell(&row, "signing_hash")));
        output.fill(MARKER);
        let signature = row_signature(&row);
        assert_eq!(
            carried.signed_encode(&signature, writable(&mut output[..signed_len]), &mut written),
            Status::Ok
        );
        assert_eq!((&output[..written], written), (bytes.signed.as_slice(), signed_len));
        assert_eq!(recover_sender(lent(&bytes.signed)), (Status::Ok, cell(&row, "sender")));
        output.fill(MARKER);
        let mut short_written = 0xA5A5_usize;
        assert_eq!(
            carried.sign(&key, writable(&mut output[..signed_len - 1]), &mut short_written),
            Status::OutputTooSmall
        );
        assert_eq!((output, short_written), ([MARKER; SIGNED_CAPACITY], signed_len));
        let mut required = 0_usize;
        assert_eq!(carried.sign(&key, nothing(), &mut required), Status::OutputTooSmall);
        assert!(required >= signed_len);
    }
}

#[test]
fn legacy_recovery_requires_a_protected_parity_and_leaves_the_output_alone() {
    let row = vectors::evm::TRANSACTION.rows().next().unwrap();
    let mut signed = cell_bytes(&row, "signed");
    let v_offset = signed.len() - 67;
    assert_eq!(u128::from(signed[v_offset]), number(&row, "v"));
    for v_byte in [35, 36, 27, 28] {
        signed[v_offset] = v_byte;
        assert_eq!(recover_sender(lent(&signed)), (Status::EvmTransactionMalformed, [MARKER; 20]));
    }
}

#[test]
fn association_rows_hash_sign_and_recover_through_c() {
    assert_eq!(vectors::evm::ASSOCIATION.rows().count(), 1);
    for row in vectors::evm::ASSOCIATION.rows() {
        let hotkey = AccountId32 { bytes: cell(&row, "hotkey") };
        let block_number = u64::try_from(number(&row, "block_number")).unwrap();
        let key = EcdsaPrivateKey { bytes: cell(&row, "private_key") };
        let expected_address: [u8; h160::ADDRESS_BYTES] = cell(&row, "evm_address");
        assert_eq!(
            association_hash_of(&hotkey, block_number),
            (Status::Ok, cell(&row, "message_hash"))
        );
        let (signed, signature_bytes) = associate(&hotkey, block_number, &key);
        assert_eq!((signed, signature_bytes), (Status::Ok, cell(&row, "signature_v27")));
        assert_eq!(address_of_private_key(&key), (Status::Ok, expected_address));
        let mut signature = EcdsaSignature { bytes: signature_bytes };
        assert_eq!(
            recover_association(&hotkey, block_number, &signature),
            (Status::Ok, expected_address)
        );
        signature.bytes[64] = signature_bytes[64].checked_sub(27).unwrap();
        assert_eq!(
            recover_association(&hotkey, block_number, &signature),
            (Status::Ok, expected_address)
        );
        signature.bytes[64] = 31;
        assert_eq!(
            recover_association(&hotkey, block_number, &signature),
            (Status::EvmInvalidSignature, [MARKER; h160::ADDRESS_BYTES])
        );
    }
}

#[test]
fn the_public_key_export_matches_the_subtensor_fixture() {
    for row in regression::EVM_ADDRESS.rows() {
        let mut public_key = [4_u8; PUBLIC_KEY_BYTES];
        let coordinates: [u8; 64] = cell(&row, "public_key");
        // reason: the 64 coordinate bytes follow the one prefix byte.
        for (slot, byte) in public_key[1..].iter_mut().zip(coordinates) {
            *slot = byte;
        }
        assert_eq!(address_of_public_key(&public_key), (Status::Ok, cell(&row, "expected")));
    }
}

#[test]
fn private_keys_have_an_address_exactly_below_the_group_order() {
    let order: [u8; 32] = hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
    let mut below = order;
    below[31] = 0x40;
    let mut above = order;
    above[31] = 0x42;
    for (bytes, accepted) in [([0; 32], false), (below, true), (order, false), (above, false)] {
        let key = EcdsaPrivateKey { bytes };
        let (status, _) = address_of_private_key(&key);
        assert_eq!(status == Status::Ok, accepted);
        let (signed, _) = ecdsa_sign(&key, &[0; 32]);
        assert_eq!(signed == Status::Ok, accepted);
    }
}

#[test]
fn the_ecdsa_export_signs_every_row_and_leaves_the_output_alone_for_a_zero_key() {
    assert_eq!(vectors::evm::ECDSA.rows().count(), 3);
    for row in vectors::evm::ECDSA.rows() {
        let key = EcdsaPrivateKey { bytes: cell(&row, "private_key") };
        assert_eq!(
            ecdsa_sign(&key, &cell(&row, "message_hash")),
            (Status::Ok, cell(&row, "signature"))
        );
    }
    let zero = EcdsaPrivateKey { bytes: [0; 32] };
    assert_eq!(ecdsa_sign(&zero, &[0; 32]), (Status::CryptoMalformed, [MARKER; 65]));
}

#[test]
fn fixed_outputs_overlapping_their_inputs_are_rejected() {
    let mut frame = [0_u8; PUBLIC_KEY_BYTES];
    let frame_slice = writable(&mut frame);
    let output = NonNull::new(frame_slice.ptr.cast::<H160>());
    // SAFETY: the overlap is rejected before any write.
    let recovered = unsafe {
        transaction::bittensor_metal_evm_transaction_sender_recover(
            Slice { ptr: frame_slice.ptr, len: 20 },
            output,
        )
    };
    assert_eq!((recovered, frame), (Status::OverlappingRanges, [0; PUBLIC_KEY_BYTES]));
    let row = vectors::evm::ASSOCIATION.rows().next().unwrap();
    let hotkey = AccountId32 { bytes: cell(&row, "hotkey") };
    let mut signature = EcdsaSignature { bytes: cell(&row, "signature_v27") };
    let signature_at = at_mut(&mut signature);
    // SAFETY: the overlap is rejected before any write.
    let associated = unsafe {
        bittensor_metal_evm_association_recover(
            at(&hotkey),
            1,
            signature_at,
            signature_at.map(NonNull::cast),
        )
    };
    assert_eq!(associated, Status::OverlappingRanges);
}

#[test]
fn outputs_aliasing_signed_encode_and_access_list_inputs_are_rejected() {
    let mut arena = [0x5A_u8; 256];
    let base = writable(&mut arena).ptr;
    let signature = NonNull::new(base.cast::<EcdsaSignature>());
    let mut written = 0xA5A5_usize;
    let transfer = legacy(&[], &creation());
    let mut data_alias = transfer;
    data_alias.data = Slice { ptr: base.wrapping_add(200), len: 1 };
    let list_alias = eip1559(lent(&[]), Slice { ptr: base.wrapping_add(200), len: 1 });
    for (carrier, output) in
        [(transfer, region(base, 0, 128)), (data_alias, region(base, 128, 128))]
    {
        // SAFETY: the overlap is rejected before any write.
        let attached = unsafe {
            transaction::bittensor_metal_evm_legacy_transaction_signed_encode(
                at(&carrier),
                signature,
                output,
                at_mut(&mut written),
            )
        };
        assert_eq!(attached, Status::OverlappingRanges);
    }
    // SAFETY: the overlap is rejected before any write.
    let attached = unsafe {
        transaction::bittensor_metal_evm_eip1559_transaction_signed_encode(
            at(&list_alias),
            signature,
            region(base, 128, 128),
            at_mut(&mut written),
        )
    };
    assert_eq!(attached, Status::OverlappingRanges);
    let counts = [0_usize];
    for (address_at, keys, output) in [
        (0, H256Slice { ptr: ptr::null(), len: 0 }, region(base, 0, 64)),
        (
            64,
            H256Slice { ptr: base.wrapping_add(96).cast::<H256>(), len: 1 },
            region(base, 100, 64),
        ),
    ] {
        let encoded = encode_access_list(
            H160Slice { ptr: base.wrapping_add(address_at).cast::<H160>(), len: 1 },
            keys,
            SizeSlice { ptr: counts.as_ptr(), len: 1 },
            output,
            at_mut(&mut written),
        );
        assert_eq!(encoded, Status::OverlappingRanges);
    }
    assert_eq!((arena, written), ([0x5A; 256], 0xA5A5));
}

#[test]
fn a_shifted_out_written_is_admitted_at_every_offset() {
    let mut storage = [0_usize; 2];
    let base = storage.as_mut_ptr();
    for offset in 0..8 {
        let mut output = [MARKER; 1];
        let written = base.wrapping_byte_add(offset);
        let status = encode_access_list(
            H160Slice { ptr: ptr::null(), len: 0 },
            H256Slice { ptr: ptr::null(), len: 0 },
            SizeSlice { ptr: ptr::null(), len: 0 },
            writable(&mut output),
            NonNull::new(written),
        );
        // SAFETY: the export wrote the count there, inside `storage`.
        let count = unsafe { written.read_unaligned() };
        assert_eq!((status, output, count), (Status::Ok, [0xC0], 1));
    }
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn evm_exports_accept_uninit_outputs() {
    let mut raw_list = [mem::MaybeUninit::<u8>::uninit(); 16];
    let mut written = 0_usize;
    let status = encode_access_list(
        H160Slice { ptr: ptr::null(), len: 0 },
        H256Slice { ptr: ptr::null(), len: 0 },
        SizeSlice { ptr: ptr::null(), len: 0 },
        MutSlice { ptr: raw_list.as_mut_ptr().cast(), len: raw_list.len() },
        at_mut(&mut written),
    );
    assert_eq!((status, written), (Status::Ok, 1));
    // SAFETY: `written` bytes were initialized by `encode_access_list`.
    assert_eq!(unsafe { slice::from_raw_parts(raw_list.as_ptr().cast::<u8>(), written) }, &[0xC0]);

    let mut raw_u256 = mem::MaybeUninit::<U256>::uninit();
    // SAFETY: `raw_u256` is writable and separated from the input bytes.
    let u256_status = unsafe {
        bittensor_metal_evm_u256_from_big_endian(
            Slice { ptr: [1_u8, 2].as_ptr(), len: 2 },
            NonNull::new(raw_u256.as_mut_ptr()),
        )
    };
    assert_eq!(u256_status, Status::Ok);
    // SAFETY: initialized by `bittensor_metal_evm_u256_from_big_endian`.
    let parsed = unsafe { raw_u256.assume_init() };
    assert_eq!(parsed.bytes[0], 2);
    assert_eq!(parsed.bytes[1], 1);

    let mut key = EcdsaPrivateKey { bytes: [0; 32] };
    key.bytes[31] = 1;
    let mut raw_sig = mem::MaybeUninit::<EcdsaSignature>::uninit();
    let hotkey = AccountId32 { bytes: [0x11; 32] };
    // SAFETY: `raw_sig` is writable and separated from `key` and `hotkey`.
    let assoc_status = unsafe {
        bittensor_metal_evm_association_sign(
            at(&hotkey),
            1,
            at(&key),
            NonNull::new(raw_sig.as_mut_ptr()),
        )
    };
    assert_eq!(assoc_status, Status::Ok);
    // SAFETY: initialized by `bittensor_metal_evm_association_sign`.
    let _assoc_sig = unsafe { raw_sig.assume_init() };
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn evm_signed_encode_accepts_uninit_output() {
    let mut key = EcdsaPrivateKey { bytes: [0; 32] };
    key.bytes[31] = 1;
    let mut written = 0_usize;
    let tx = EvmLegacyTransaction {
        chain_id: 1,
        nonce_le: U256 { bytes: [0; 32] },
        gas_price_le: U256 { bytes: [0; 32] },
        gas_limit_le: U256 { bytes: [0; 32] },
        to: OptionalH160 { value: H160 { bytes: [0x11; 20] }, present: 1 },
        value_le: U256 { bytes: [0; 32] },
        data: Slice { ptr: ptr::null(), len: 0 },
    };
    let mut raw_hash = mem::MaybeUninit::<H256>::uninit();
    // SAFETY: `raw_hash` is writable and separated from `tx`.
    let hash_status = unsafe {
        transaction::bittensor_metal_evm_legacy_transaction_signing_hash(
            at(&tx),
            NonNull::new(raw_hash.as_mut_ptr()),
        )
    };
    assert_eq!(hash_status, Status::Ok);
    // SAFETY: initialized by `signing_hash`.
    let hash = unsafe { raw_hash.assume_init() };
    let mut raw_tx_sig = mem::MaybeUninit::<EcdsaSignature>::uninit();
    // SAFETY: `raw_tx_sig` is writable and separated from `key` and `hash`.
    let sig_status = unsafe {
        ecdsa::bittensor_metal_crypto_ecdsa_sign(
            at(&key),
            at(&hash),
            NonNull::new(raw_tx_sig.as_mut_ptr()),
        )
    };
    assert_eq!(sig_status, Status::Ok);
    // SAFETY: initialized by `ecdsa_sign`.
    let sig = unsafe { raw_tx_sig.assume_init() };
    let mut raw_signed = [mem::MaybeUninit::<u8>::uninit(); SIGNED_CAPACITY];
    // SAFETY: `raw_signed` holds `SIGNED_CAPACITY` writable bytes separated from `tx` and `sig`.
    let signed_status = unsafe {
        transaction::bittensor_metal_evm_legacy_transaction_signed_encode(
            at(&tx),
            at(&sig),
            MutSlice { ptr: raw_signed.as_mut_ptr().cast(), len: raw_signed.len() },
            at_mut(&mut written),
        )
    };
    assert_eq!(signed_status, Status::Ok);
    assert!(written > 0);
    // SAFETY: `written` bytes were initialized by `signed_encode`.
    let signed_bytes = unsafe { slice::from_raw_parts(raw_signed.as_ptr().cast::<u8>(), written) };
    assert_ne!(signed_bytes, &[]);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn init_absent_to_legacy_tx(raw_tx: &mut mem::MaybeUninit<EvmLegacyTransaction>) {
    let base = raw_tx.as_mut_ptr();
    let zero_u256 = U256 { bytes: [0; 32] };
    let empty = Slice { ptr: ptr::null(), len: 0 };
    // SAFETY: initializes active fields while leaving `to.value` uninitialized (`to.present == 0`).
    unsafe {
        admission::tests::write_field(base, mem::offset_of!(EvmLegacyTransaction, chain_id), &1_u64)
    };
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            base,
            mem::offset_of!(EvmLegacyTransaction, nonce_le),
            &zero_u256,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            base,
            mem::offset_of!(EvmLegacyTransaction, gas_price_le),
            &zero_u256,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            base,
            mem::offset_of!(EvmLegacyTransaction, gas_limit_le),
            &zero_u256,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            base,
            mem::offset_of!(EvmLegacyTransaction, to.present),
            &0_u8,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            base,
            mem::offset_of!(EvmLegacyTransaction, value_le),
            &zero_u256,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(base, mem::offset_of!(EvmLegacyTransaction, data), &empty)
    };
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn evm_sign_accepts_uninit_output_and_uninit_absent_optional_h160() {
    let key = key_one();
    let mut raw_tx = mem::MaybeUninit::<EvmLegacyTransaction>::uninit();
    init_absent_to_legacy_tx(&mut raw_tx);
    let base = raw_tx.as_mut_ptr();
    let mut raw_out = [mem::MaybeUninit::<u8>::uninit(); SIGNED_CAPACITY];
    let mut written = 0_usize;
    // SAFETY: `raw_tx` has all active fields initialized; `raw_out` is separated and writable.
    let status = unsafe {
        transaction::bittensor_metal_evm_legacy_transaction_sign(
            NonNull::new(base),
            at(&key),
            MutSlice { ptr: raw_out.as_mut_ptr().cast(), len: raw_out.len() },
            at_mut(&mut written),
        )
    };
    assert_eq!(status, Status::Ok);
    assert!(written > 0);
    // SAFETY: `written` bytes were initialized by `sign`.
    let signed_bytes = unsafe { slice::from_raw_parts(raw_out.as_ptr().cast::<u8>(), written) };
    assert_eq!(recover_sender(lent(signed_bytes)), (Status::Ok, KEY_ONE_ADDRESS));

    let bad_key = EcdsaPrivateKey { bytes: [0; 32] };
    let mut sentinel = [MARKER; SIGNED_CAPACITY];
    let mut bad_written = 0xDEAD_usize;
    // SAFETY: `raw_tx` remains valid with active fields initialized; `sentinel` is separated.
    let bad_status = unsafe {
        transaction::bittensor_metal_evm_legacy_transaction_sign(
            NonNull::new(base),
            at(&bad_key),
            writable(&mut sentinel),
            at_mut(&mut bad_written),
        )
    };
    assert_eq!(bad_status, Status::EvmInvalidInput);
    assert_eq!((bad_written, sentinel), (0xDEAD, [MARKER; SIGNED_CAPACITY]));
}
