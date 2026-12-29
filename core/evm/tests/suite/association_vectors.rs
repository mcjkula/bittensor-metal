//! Every row of `vectors::evm::ASSOCIATION` and of `vectors::evm::PRODUCER`.

use bittensor_crypto::hash;
use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_crypto::secp256k1::ecdsa::RecoverError;
use bittensor_evm::association::{self, RecoverAddressError};
use bittensor_evm::h160;

use crate::support;

#[test]
fn association_rows_hash_sign_and_recover() {
    assert_eq!(vectors::evm::ASSOCIATION.rows().count(), 1);
    for row in vectors::evm::ASSOCIATION.rows() {
        let hotkey = support::array::<32>(&row, "hotkey");
        let block_number = u64::try_from(support::unsigned(&row, "block_number")).unwrap();
        assert_eq!(support::bytes(&row, "block_scale"), block_number.to_le_bytes());
        let mut block_hash = [0_u8; 32];
        hash::keccak_256(&block_number.to_le_bytes(), &mut block_hash);
        assert_eq!(block_hash, support::array::<32>(&row, "block_hash"));
        let message = support::bytes(&row, "message");
        assert_eq!(message[..32], hotkey);
        assert_eq!(message[32..], block_hash);
        let preimage = support::bytes(&row, "eip191_preimage");
        assert_eq!(preimage[preimage.len() - 64..], message);
        let message_hash = association::message_hash(&hotkey, block_number);
        assert_eq!(message_hash, support::array::<32>(&row, "message_hash"));
        let mut key = PrivateKey::ZERO;
        key.fill(&support::array(&row, "private_key"));
        let mut signature = [0_u8; 65];
        association::sign(&hotkey, block_number, &key, &mut signature).unwrap();
        assert_eq!(signature, support::array::<65>(&row, "signature_v27"));
        assert_eq!(signature[..32], support::array::<32>(&row, "r"));
        assert_eq!(signature[32..64], support::array::<32>(&row, "s"));
        let recovery_id = u8::try_from(support::unsigned(&row, "recovery_id")).unwrap();
        assert_eq!(signature[64], recovery_id + 27);
        let address = support::array::<20>(&row, "evm_address");
        assert_eq!(h160::try_from_private_key(&key), Ok(address));
        assert_eq!(association::recover(&hotkey, block_number, &signature), Ok(address));
        let mut raw = signature;
        raw[64] = recovery_id;
        assert_eq!(association::recover(&hotkey, block_number, &raw), Ok(address));
        raw[64] = 31;
        assert_eq!(
            association::recover(&hotkey, block_number, &raw),
            Err(RecoverAddressError::InvalidSignature(RecoverError::InvalidSignature))
        );
    }
}

#[test]
fn producer_rows_name_every_producer() {
    assert_eq!(vectors::evm::PRODUCER.rows().count(), 1);
    for row in vectors::evm::PRODUCER.rows() {
        for field in [
            "python",
            "field_scalar",
            "rfc6979",
            "secp256k1",
            "transactions",
            "transaction_v3",
            "association",
        ] {
            assert!(!row.get(field).unwrap().as_str().is_empty(), "{field} names its producer");
        }
    }
}
