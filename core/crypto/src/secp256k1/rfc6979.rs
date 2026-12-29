//! Deterministic ECDSA nonces: the HMAC-SHA256 generator of RFC 6979 section 3.2.
//!
//! Each key K is keyed once for every MAC under it: a second MAC under one key takes a copy of
//! the keyed state.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::hash::hmac::HmacSha256;
use crate::hash::sha2;
use crate::secp256k1::scalar::{self, Scalar};
use crate::wipe::{self, SecretBytes};

/// The separator byte of steps d and f of RFC 6979 section 3.2.
const STEP_D_SEPARATOR: u8 = 0;

/// See [`STEP_D_SEPARATOR`].
const STEP_F_SEPARATOR: u8 = 1;

/// The initial V of step b: 32 bytes of 1.
const INITIAL_VALUE: [u8; sha2::SHA256_DIGEST_BYTES] = [1; sha2::SHA256_DIGEST_BYTES];

/// The initial K of step c: 32 bytes of 0.
const INITIAL_KEY: [u8; sha2::SHA256_DIGEST_BYTES] = [0; sha2::SHA256_DIGEST_BYTES];

/// The state of RFC 6979 section 3.2: the key K, and V before its step h update.
///
/// The bytes are wiped on drop. The type is neither `Clone` nor `PartialEq`, and its `Debug`
/// output holds no byte of it.
#[clippy::has_significant_drop]
pub(crate) struct Generator {
    /// K.
    key: [u8; sha2::SHA256_DIGEST_BYTES],
    /// V.
    value: [u8; sha2::SHA256_DIGEST_BYTES],
}

impl Generator {
    /// The empty state, to be overwritten in its place.
    pub(crate) const ZERO: Self =
        Self { key: [0; sha2::SHA256_DIGEST_BYTES], value: [0; sha2::SHA256_DIGEST_BYTES] };

    /// Runs steps b to g for `private_key` and the reduced message hash `message`, in place.
    /// Nothing is written on failure.
    // reason: barrier so that the HMAC state of the setup is released before signing goes
    // on: ECDSA signing peaks 216 bytes of stack lower on Cortex-M33 with it.
    #[inline(never)]
    pub(crate) fn init(
        &mut self,
        private_key: &Scalar,
        message: &Scalar,
    ) -> Result<(), NonceError> {
        let _timing_guard = DataIndependentTiming::enable();
        if private_key.is_zero() {
            return Err(NonceError::InvalidPrivateKey);
        }
        let mut private_bytes = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
        private_key.encode_into(private_bytes.expose_secret_mut());
        let mut message_bytes = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
        message.encode_into(message_bytes.expose_secret_mut());
        let mut key = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
        let step_d: &[&[u8]] = &[
            &INITIAL_VALUE,
            &[STEP_D_SEPARATOR],
            private_bytes.expose_secret(),
            message_bytes.expose_secret(),
        ];
        let first_key = key.expose_secret_mut();
        HmacSha256::with_key_in_timing(&INITIAL_KEY, |keyed| mac_parts(step_d, keyed, first_key));
        let step_f: &[&[u8]] =
            &[&[STEP_F_SEPARATOR], private_bytes.expose_secret(), message_bytes.expose_secret()];
        let outputs = (&mut self.value, &mut self.key);
        HmacSha256::with_key_in_timing(key.expose_secret(), |keyed| rekey(step_f, keyed, outputs));
        Ok(())
    }

    /// Writes the next candidate of step h that is a nonzero scalar below n into `output`,
    /// running step h3 for each candidate it rejects.
    // reason: barrier so that the HMAC state of a candidate is released before signing goes
    // on: ECDSA signing peaks 232 bytes of stack lower on Cortex-M33 with it.
    #[inline(never)]
    pub(crate) fn next_into(&mut self, output: &mut Scalar) {
        let _timing_guard = DataIndependentTiming::enable();
        // Bound: RFC 6979 iterates step h until a nonzero scalar below n is produced.
        loop {
            HmacSha256::with_key_in_timing(&self.key, |keyed| advance(keyed, &mut self.value));
            match Scalar::decode_private_key_into(&self.value, output) {
                Ok(()) => return,
                Err(scalar::PrivateKeyError::InvalidPrivateKey) => self.reject(),
            }
        }
    }

    /// Runs the K update of step h3 after a rejected candidate; V takes its update in the next
    /// [`Generator::next_into`].
    // reason: barrier so that the rare update of a rejected candidate holds no frame in
    // `next_into`: ECDSA signing peaks 112 bytes of stack lower on Cortex-M33 with it.
    #[inline(never)]
    pub(crate) fn reject(&mut self) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut key = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
        key.init_in_place(|slot| *slot = self.key);
        let parts: &[&[u8]] = &[&self.value, &[STEP_D_SEPARATOR]];
        HmacSha256::with_key_in_timing(key.expose_secret(), |keyed| {
            mac_parts(parts, keyed, &mut self.key);
        });
    }
}

impl Zeroize for Generator {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.key);
        wipe::bytes(&mut self.value);
    }
}

impl Drop for Generator {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Generator {}

impl fmt::Debug for Generator {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Generator(<redacted>)")
    }
}

/// Reasons the generator does not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NonceError {
    /// The private key is zero.
    InvalidPrivateKey,
}

/// Writes to `output` the MAC of the concatenated `parts` under the keyed state `keyed`, which
/// the MAC consumes.
fn mac_parts(
    parts: &[&[u8]],
    keyed: &mut HmacSha256,
    output: &mut [u8; sha2::SHA256_DIGEST_BYTES],
) {
    for part in parts {
        keyed.update_in_timing(part);
    }
    keyed.finalize_in_timing(output);
}

/// Writes V' = `HMAC_K(V)`, V the initial value, to the first output through a copy of the keyed
/// state, then K' = `HMAC_K(V' || suffix)` to the second: steps e and f, keyed once.
fn rekey(
    suffix: &[&[u8]],
    keyed: &mut HmacSha256,
    outputs: (&mut [u8; sha2::SHA256_DIGEST_BYTES], &mut [u8; sha2::SHA256_DIGEST_BYTES]),
) {
    let (value, key) = outputs;
    keyed.with_copy(|state| mac_parts(&[&INITIAL_VALUE], state, value));
    keyed.update_in_timing(value);
    mac_parts(suffix, keyed, key);
}

/// Replaces `value` by `HMAC_K(HMAC_K(value))` under the keyed state, keyed once: step g of a
/// fresh or rejected state, then the T of step h2.
fn advance(keyed: &mut HmacSha256, value: &mut [u8; sha2::SHA256_DIGEST_BYTES]) {
    let mut first = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
    first.init_in_place(|slot| *slot = *value);
    keyed.with_copy(|state| mac_parts(&[first.expose_secret()], state, value));
    let mut second = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
    second.init_in_place(|slot| *slot = *value);
    mac_parts(&[second.expose_secret()], keyed, value);
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use vectors::evm;

    use super::*;

    #[test]
    fn rfc6979_rows_give_their_first_nonce() {
        for row in evm::RFC6979.rows() {
            let private_bytes: [u8; 32] = row.get("private_key").unwrap().parse_bytes().unwrap();
            let hash: [u8; 32] = row.get("message_hash").unwrap().parse_bytes().unwrap();
            let expected: [u8; 32] = row.get("nonce").unwrap().parse_bytes().unwrap();
            let private_key = Scalar::decode(&private_bytes).unwrap();
            let mut generator = Generator::ZERO;
            generator.init(&private_key, &Scalar::reduce(&hash)).unwrap();
            let mut nonce = Scalar::zero();
            generator.next_into(&mut nonce);
            assert_eq!(nonce.encode(), expected);
        }
    }

    #[test]
    fn invalid_initialization_preserves_the_state() {
        let mut generator = Generator { key: [0xA5; 32], value: [0x5A; 32] };
        let zero = Scalar::zero();
        assert_eq!(generator.init(&zero, &zero), Err(NonceError::InvalidPrivateKey));
        assert_eq!((generator.key, generator.value), ([0xA5; 32], [0x5A; 32]));
    }

    #[test]
    fn rejection_advances_the_key_and_the_next_nonce_follows_it() {
        let mut generator = Generator::ZERO;
        generator.init(&Scalar::one(), &Scalar::reduce(&[1; 32])).unwrap();
        let mut nonce = Scalar::zero();
        generator.next_into(&mut nonce);
        let mut input = [0_u8; 33];
        let [first @ .., separator] = &mut input;
        *first = generator.value;
        *separator = STEP_D_SEPARATOR;
        let mut expected_key = [0_u8; 32];
        HmacSha256::mac(&input, &generator.key, &mut expected_key);
        let mut expected_value = [0_u8; 32];
        HmacSha256::mac(&generator.value, &expected_key, &mut expected_value);
        let rejected_value = generator.value;
        generator.reject();
        assert_eq!(generator.key, expected_key);
        assert_eq!(generator.value, rejected_value);
        let mut expected_nonce = [0_u8; 32];
        HmacSha256::mac(&expected_value, &expected_key, &mut expected_nonce);
        generator.next_into(&mut nonce);
        assert_eq!(nonce.encode(), expected_nonce);
    }

    #[test]
    fn initialization_runs_steps_d_to_g_of_rfc_6979() {
        let private_key = Scalar::one();
        let message = Scalar::reduce(&[1; 32]);
        let mut generator = Generator::ZERO;
        generator.init(&private_key, &message).unwrap();
        let private_bytes = private_key.encode();
        let message_bytes = message.encode();
        let step_d =
            [&[1_u8; 32][..], &[STEP_D_SEPARATOR], &private_bytes, &message_bytes].concat();
        let mut key = [0_u8; 32];
        HmacSha256::mac(&step_d, &[0; 32], &mut key);
        let mut value = [0_u8; 32];
        HmacSha256::mac(&[1; 32], &key, &mut value);
        let step_f = [&value[..], &[STEP_F_SEPARATOR], &private_bytes, &message_bytes].concat();
        let mut next_key = [0_u8; 32];
        HmacSha256::mac(&step_f, &key, &mut next_key);
        assert_eq!(generator.key, next_key);
        assert_eq!(generator.value, value);
    }

    #[test]
    fn the_debug_output_of_a_generator_holds_no_byte() {
        assert_eq!(format!("{:?}", Generator::ZERO), "Generator(<redacted>)");
    }
}
