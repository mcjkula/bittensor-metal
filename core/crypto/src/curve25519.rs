//! Curve25519: the field of integers modulo 2^255 - 19, the twisted Edwards
//! curve over it, the field of scalars modulo its prime subgroup order, and
//! the ristretto255 group built on that curve.
//!
//! Every public operation that handles a secret holds the processor's
//! data-independent timing mode while it runs, and wipes the temporaries it
//! derives from its inputs before it returns. Only functions whose names end
//! in `_vartime` take time that depends on their input, and they take public
//! input only.

mod base_table;
mod coordinates;
mod double_base;
pub mod edwards;
pub mod field;
mod fixed_base;
pub mod ristretto;
pub mod scalar;

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Returns whether `account_id` is rejected by both legacy Curve25519 public-key decoders:
/// permissive ZIP-215 Edwards25519 decompression and canonical ristretto255 decompression.
///
/// Unreduced ZIP-215 Edwards encodings (`y >= p`) and negative-zero encodings decompress as
/// Edwards points and therefore return `false`.
#[must_use]
pub fn rejects_legacy_public_keys(account_id: &[u8; edwards::ENCODED_BYTES]) -> bool {
    edwards::Edwards25519::decode(account_id).is_none()
        && ristretto::Ristretto255::decode(account_id).is_err()
}

#[cfg(test)]
mod tests {
    use core::str;

    use super::*;

    fn hex32(text: &str) -> [u8; edwards::ENCODED_BYTES] {
        let mut bytes = [0_u8; edwards::ENCODED_BYTES];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        assert_eq!(pairs.len(), edwards::ENCODED_BYTES);
        // reason: the hex text is asserted to hold 32 byte pairs.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    #[test]
    fn zip215_noncanonical_edwards_encodings_are_not_rejected() {
        let noncanonical: [&str; 4] = [
            "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        ];
        for encoded in noncanonical {
            assert!(!rejects_legacy_public_keys(&hex32(encoded)), "{encoded}");
        }
    }

    #[test]
    fn valid_edwards_and_ristretto_keys_return_false_and_off_curve_accounts_return_true() {
        // Identity (decodes under both Edwards and Ristretto).
        assert!(!rejects_legacy_public_keys(&[0_u8; 32]));
        // Valid Ed25519 public key (RFC 8032 KAT).
        assert!(!rejects_legacy_public_keys(&hex32(
            "2d6f7455d97b4a3a10d7293909d1a4f2058cb9a370e43fa8154bb280db839083"
        )));
        // Valid Ristretto255 encoding (RFC 9496 / ristretto.rs KAT).
        let ristretto_key =
            hex32("6a493210f7499cd17fecb510ae0cea23a110e8d5b901f8acadd3095c73a3b919");
        let _: ristretto::Ristretto255 = ristretto::Ristretto255::decode(&ristretto_key).unwrap();
        assert!(!rejects_legacy_public_keys(&ristretto_key));

        // Find a valid Ristretto255 encoding that is NOT a valid Edwards25519 point so the
        // Ristretto branch of `rejects_legacy_public_keys` is independently exercised.
        let mut found_ristretto_only = false;
        for step in 1_u8..=32 {
            let mut raw = [0_u8; 32];
            raw[0] = step;
            let scalar = scalar::CanonicalScalar::decode(&raw).unwrap();
            let mut point = ristretto::Ristretto255::IDENTITY;
            assert!(ristretto::Ristretto255::mul_base(&scalar, &mut point));
            let encoded = point.encode();
            if edwards::Edwards25519::decode(&encoded).is_none() {
                let _: ristretto::Ristretto255 = ristretto::Ristretto255::decode(&encoded).unwrap();
                assert!(!rejects_legacy_public_keys(&encoded));
                found_ristretto_only = true;
                break;
            }
        }
        assert!(found_ristretto_only);

        // All 14 small-order Edwards25519 encodings decode permissively under ZIP-215.
        let all_14_small_order: [&str; 14] = [
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0000000000000000000000000000000000000000000000000000000000000080",
            "0100000000000000000000000000000000000000000000000000000000000000",
            "0100000000000000000000000000000000000000000000000000000000000080",
            "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
            "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
            "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
            "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
            "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        ];
        for encoded in all_14_small_order {
            assert!(!rejects_legacy_public_keys(&hex32(encoded)), "{encoded}");
        }

        // Upstream off-curve accounts (safe multisig 2-of-2, 2-of-3, and fixed ML-DSA-65).
        let off_curve: [&str; 3] = [
            "2a229586f1080d8fe0c8b0054e714552eeff5d1c852d931c07075c3c5acd5f6d",
            "ac41577a3fbc8615cae86a48a256f1878be1ea6b4c59301dbe1ceeb90324602e",
            "aa4018475de4922453c911cc9b469f6c5b0c85135e77a3db98d8f6fe325064ef",
        ];
        for encoded in off_curve {
            assert!(rejects_legacy_public_keys(&hex32(encoded)), "{encoded}");
        }
    }
}
