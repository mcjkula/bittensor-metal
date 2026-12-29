//! `evm` against alloy-consensus 2.3.0, alloy-eips 2.3.0, alloy-rlp 0.3.16, alloy-primitives
//! 1.6.1 and k256 0.13.4 on drawn inputs: RLP prefixes and items, access lists, signing hashes,
//! signed encodings and sender recovery of all four transaction types, addresses, and the EIP-191
//! account association.

use alloy_consensus::transaction::SignerRecoverable;
use alloy_consensus::{SignableTransaction, TxEip1559, TxEip2930, TxEip7702, TxEnvelope, TxLegacy};
use alloy_eips::eip2718::{Decodable2718, Encodable2718};
use alloy_eips::eip2930::{AccessList, AccessListItem};
use alloy_eips::eip7702::{Authorization, SignedAuthorization};
use alloy_primitives::{Address, B256, Bytes, Signature, TxKind, U256};
use alloy_rlp::{Encodable, Header};
use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_evm::access_list;
use bittensor_evm::association;
use bittensor_evm::h160;
use bittensor_evm::rlp::{self, Item};
use bittensor_evm::transaction::{self, Eip1559, Eip2930, Eip7702, Legacy, Transaction, sender};
use k256::ecdsa::SigningKey;
use k256::FieldBytes;
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0xE7A0_0000_0009_0001;
const DRAWS: usize = 300;

fn draw_bytes<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    for byte in &mut bytes {
        *byte = random.draw() as u8;
    }
    bytes
}

fn draw_vec(random: &mut SplitMix64, max: usize) -> Vec<u8> {
    let len = (random.draw() % (max as u64 + 1)) as usize;
    (0..len).map(|_| random.draw() as u8).collect()
}

/// A drawn integer of a drawn width, so short, empty and full encodings all occur.
fn draw_width(random: &mut SplitMix64, bits: u32) -> u128 {
    let width = (random.draw() % u64::from(bits + 1)) as u32;
    let value = (u128::from(random.draw()) << 64) | u128::from(random.draw());
    if width == 0 { 0 } else { value >> (128 - width) }
}

/// A drawn private key that both implementations accept.
fn draw_key(random: &mut SplitMix64) -> ([u8; 32], SigningKey) {
    loop {
        let bytes: [u8; 32] = draw_bytes(random);
        if let Ok(key) = SigningKey::from_bytes(&FieldBytes::from(bytes)) {
            return (bytes, key);
        }
    }
}

fn private_key(bytes: &[u8; 32]) -> PrivateKey {
    let mut key = PrivateKey::ZERO;
    key.fill(bytes);
    key
}

fn quantity(value: u128) -> [u8; 32] {
    let mut bytes = [0_u8; 32];
    bytes[..16].copy_from_slice(&value.to_le_bytes());
    bytes
}

fn draw_access_list(random: &mut SplitMix64) -> AccessList {
    let entries = (random.draw() % 4) as usize;
    AccessList(
        (0..entries)
            .map(|_| AccessListItem {
                address: Address::from(draw_bytes::<20>(random)),
                storage_keys: (0..random.draw() % 4).map(|_| B256::from(draw_bytes::<32>(random))).collect(),
            })
            .collect(),
    )
}

fn draw_authorizations(random: &mut SplitMix64) -> Vec<SignedAuthorization> {
    let count = 1 + (random.draw() % 3) as usize;
    (0..count)
        .map(|_| {
            let inner = Authorization {
                chain_id: U256::from(draw_width(random, 64)),
                address: Address::from(draw_bytes::<20>(random)),
                nonce: draw_width(random, 64) as u64,
            };
            let r = U256::from_be_bytes(draw_bytes::<32>(random)) >> (random.draw() % 256) as usize;
            let s = U256::from_be_bytes(draw_bytes::<32>(random)) >> (random.draw() % 256) as usize;
            SignedAuthorization::new_unchecked(inner, (random.draw() % 2) as u8, r, s)
        })
        .collect()
}

fn rlp_of<T: Encodable>(value: &T) -> Vec<u8> {
    let mut encoded = Vec::new();
    value.encode(&mut encoded);
    encoded
}

/// One drawn transaction of each type in turn, as alloy builds it and as the lent inputs of
/// `evm`.
struct Drawn {
    alloy: AlloyTransaction,
    chain_id: u64,
    nonce: u64,
    gas_price: u128,
    max_priority_fee: u128,
    max_fee: u128,
    gas_limit: u64,
    to: Option<[u8; 20]>,
    value: u128,
    data: Vec<u8>,
    access_list: Vec<u8>,
    authorizations: Vec<u8>,
}

enum AlloyTransaction {
    Legacy(TxLegacy),
    Eip2930(TxEip2930),
    Eip1559(TxEip1559),
    Eip7702(TxEip7702),
}

impl Drawn {
    fn new(random: &mut SplitMix64, kind: usize) -> Self {
        let chain_id = match random.draw() % 8 {
            0 => u64::MAX,
            1 => 1,
            _ => (draw_width(random, 64) as u64).max(1),
        };
        let nonce = draw_width(random, 64) as u64;
        let gas_price = draw_width(random, 128);
        let max_priority_fee = draw_width(random, 128);
        let max_fee = draw_width(random, 128);
        let gas_limit = draw_width(random, 64) as u64;
        let to = if kind != 3 && random.draw() % 4 == 0 { None } else { Some(draw_bytes::<20>(random)) };
        let value = draw_width(random, 128);
        let data = draw_vec(random, 80);
        let list = draw_access_list(random);
        let authorizations = draw_authorizations(random);
        let kind_to = to.map_or(TxKind::Create, |address| TxKind::Call(Address::from(address)));
        let input = Bytes::from(data.clone());
        let alloy = match kind {
            0 => AlloyTransaction::Legacy(TxLegacy {
                chain_id: Some(chain_id),
                nonce,
                gas_price,
                gas_limit,
                to: kind_to,
                value: U256::from(value),
                input,
            }),
            1 => AlloyTransaction::Eip2930(TxEip2930 {
                chain_id,
                nonce,
                gas_price,
                gas_limit,
                to: kind_to,
                value: U256::from(value),
                access_list: list.clone(),
                input,
            }),
            2 => AlloyTransaction::Eip1559(TxEip1559 {
                chain_id,
                nonce,
                gas_limit,
                max_fee_per_gas: max_fee,
                max_priority_fee_per_gas: max_priority_fee,
                to: kind_to,
                value: U256::from(value),
                access_list: list.clone(),
                input,
            }),
            _ => AlloyTransaction::Eip7702(TxEip7702 {
                chain_id,
                nonce,
                gas_limit,
                max_fee_per_gas: max_fee,
                max_priority_fee_per_gas: max_priority_fee,
                to: Address::from(to.unwrap()),
                value: U256::from(value),
                access_list: list.clone(),
                authorization_list: authorizations.clone(),
                input,
            }),
        };
        Self {
            alloy,
            chain_id,
            nonce,
            gas_price,
            max_priority_fee,
            max_fee,
            gas_limit,
            to,
            value,
            data,
            access_list: rlp_of(&list),
            authorizations: rlp_of(&authorizations),
        }
    }

    fn ours(&self) -> Transaction<'_> {
        let nonce_le = quantity(u128::from(self.nonce));
        let gas_limit_le = quantity(u128::from(self.gas_limit));
        let value_le = quantity(self.value);
        match self.alloy {
            AlloyTransaction::Legacy(_) => Transaction::Legacy(Legacy {
                chain_id: self.chain_id,
                nonce_le,
                gas_price_le: quantity(self.gas_price),
                gas_limit_le,
                to: self.to,
                value_le,
                data: &self.data,
            }),
            AlloyTransaction::Eip2930(_) => Transaction::Eip2930(Eip2930 {
                chain_id: self.chain_id,
                nonce_le,
                gas_price_le: quantity(self.gas_price),
                gas_limit_le,
                to: self.to,
                value_le,
                data: &self.data,
                access_list_rlp: &self.access_list,
            }),
            AlloyTransaction::Eip1559(_) => Transaction::Eip1559(Eip1559 {
                chain_id: self.chain_id,
                nonce_le,
                max_priority_fee_per_gas_le: quantity(self.max_priority_fee),
                max_fee_per_gas_le: quantity(self.max_fee),
                gas_limit_le,
                to: self.to,
                value_le,
                data: &self.data,
                access_list_rlp: &self.access_list,
            }),
            AlloyTransaction::Eip7702(_) => Transaction::Eip7702(Eip7702 {
                chain_id: self.chain_id,
                nonce_le,
                max_priority_fee_per_gas_le: quantity(self.max_priority_fee),
                max_fee_per_gas_le: quantity(self.max_fee),
                gas_limit_le,
                to: self.to,
                value_le,
                data: &self.data,
                access_list_rlp: &self.access_list,
                authorization_list_rlp: &self.authorizations,
            }),
        }
    }

    fn signature_hash(&self) -> B256 {
        match &self.alloy {
            AlloyTransaction::Legacy(tx) => tx.signature_hash(),
            AlloyTransaction::Eip2930(tx) => tx.signature_hash(),
            AlloyTransaction::Eip1559(tx) => tx.signature_hash(),
            AlloyTransaction::Eip7702(tx) => tx.signature_hash(),
        }
    }

    fn signed(&self, signature: Signature) -> Vec<u8> {
        let envelope: TxEnvelope = match &self.alloy {
            AlloyTransaction::Legacy(tx) => tx.clone().into_signed(signature).into(),
            AlloyTransaction::Eip2930(tx) => tx.clone().into_signed(signature).into(),
            AlloyTransaction::Eip1559(tx) => tx.clone().into_signed(signature).into(),
            AlloyTransaction::Eip7702(tx) => tx.clone().into_signed(signature).into(),
        };
        envelope.encoded_2718()
    }
}

#[test]
fn rlp_prefixes_and_items_agree() {
    let mut random = SplitMix64::new(SEED);
    for draw in 0..DRAWS * 4 {
        let len = match draw % 4 {
            0 => (random.draw() % 2) as usize,
            1 => (random.draw() % 60) as usize,
            _ => (random.draw() % 600) as usize,
        };
        let payload: Vec<u8> = (0..len).map(|_| random.draw() as u8).collect();
        let theirs = rlp_of(&Bytes::from(payload.clone()));
        let mut ours = rlp::bytes_prefix(&payload).as_bytes().to_vec();
        ours.extend_from_slice(&payload);
        assert_eq!(ours, theirs, "byte string of {len} bytes");
        assert_eq!(rlp::decode(&theirs), Ok(Item::Bytes(&payload)));
        let mut header = Vec::new();
        Header { list: true, payload_length: len }.encode(&mut header);
        assert_eq!(rlp::list_prefix(len).as_bytes(), header.as_slice(), "list of {len} bytes");
    }
}

#[test]
fn access_lists_agree() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for _ in 0..DRAWS {
        let list = draw_access_list(&mut random);
        let addresses: Vec<[u8; 20]> = list.0.iter().map(|item| item.address.0.0).collect();
        let keys: Vec<[u8; 32]> = list.0.iter().flat_map(|item| item.storage_keys.iter().map(|key| key.0)).collect();
        let counts: Vec<usize> = list.0.iter().map(|item| item.storage_keys.len()).collect();
        let expected = rlp_of(&list);
        let mut output = vec![0_u8; expected.len()];
        assert_eq!(access_list::encode(&addresses, &keys, &counts, &mut output), Ok(expected.len()));
        assert_eq!(output, expected);
    }
}

#[test]
fn transactions_hash_sign_attach_and_recover_as_alloy() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for draw in 0..DRAWS * 4 {
        let drawn = Drawn::new(&mut random, draw % 4);
        let (key_bytes, theirs) = draw_key(&mut random);
        let hash = drawn.signature_hash();
        let ours = drawn.ours();
        assert_eq!(transaction::signing_hash(&ours), Ok(hash.0), "draw {draw}");
        let (signature, recovery_id) = theirs.sign_prehash_recoverable(hash.as_slice()).unwrap();
        let alloy_signature = Signature::from_signature_and_parity(signature, recovery_id.is_y_odd());
        let expected = drawn.signed(alloy_signature);
        let mut output = vec![0_u8; expected.len()];
        let key = private_key(&key_bytes);
        assert_eq!(transaction::sign(&ours, &key, &mut output), Ok(expected.len()), "draw {draw}");
        assert_eq!(output, expected, "draw {draw}");
        let mut raw = [0_u8; 65];
        raw[..64].copy_from_slice(&signature.to_bytes());
        raw[64] = recovery_id.to_byte();
        output.fill(0);
        assert_eq!(transaction::signed_encode(&ours, &raw, &mut output), Ok(expected.len()));
        assert_eq!(output, expected, "draw {draw}");
        let envelope = TxEnvelope::decode_2718(&mut expected.as_slice()).unwrap();
        let sender_address = envelope.recover_signer().unwrap();
        assert_eq!(sender::recover(&expected), Ok(sender_address.0.0), "draw {draw}");
    }
}

#[test]
fn addresses_and_associations_agree() {
    let mut random = SplitMix64::new(SEED ^ 3);
    for _ in 0..DRAWS {
        let (key_bytes, theirs) = draw_key(&mut random);
        let uncompressed = theirs.verifying_key().to_encoded_point(false);
        let public_key: [u8; 65] = uncompressed.as_bytes().try_into().unwrap();
        let address = Address::from_raw_public_key(&public_key[1..]);
        let key = private_key(&key_bytes);
        assert_eq!(h160::try_from_public_key(&public_key), Ok(address.0.0));
        assert_eq!(h160::try_from_private_key(&key), Ok(address.0.0));
        let mut account_preimage = b"evm:".to_vec();
        account_preimage.extend_from_slice(address.as_slice());
        let account: [u8; 32] = <blake2::Blake2b<blake2::digest::consts::U32> as blake2::Digest>::digest(&account_preimage).into();
        assert_eq!(h160::to_account_id(&address.0.0), account);
        let hotkey: [u8; 32] = draw_bytes(&mut random);
        let block_number = random.draw();
        let mut message = hotkey.to_vec();
        message.extend_from_slice(&k256_keccak(&block_number.to_le_bytes()));
        let hash = alloy_primitives::eip191_hash_message(&message);
        assert_eq!(association::message_hash(&hotkey, block_number), hash.0);
        let (signature, recovery_id) = theirs.sign_prehash_recoverable(hash.as_slice()).unwrap();
        let mut expected = [0_u8; 65];
        expected[..64].copy_from_slice(&signature.to_bytes());
        expected[64] = recovery_id.to_byte() + 27;
        let mut signed = [0_u8; 65];
        association::sign(&hotkey, block_number, &key, &mut signed).unwrap();
        assert_eq!(signed, expected);
        let recovered = Signature::from_raw(&signed).unwrap().recover_address_from_prehash(&hash).unwrap();
        assert_eq!(association::recover(&hotkey, block_number, &signed), Ok(recovered.0.0));
    }
}

fn k256_keccak(bytes: &[u8]) -> [u8; 32] {
    alloy_primitives::keccak256(bytes).0
}
