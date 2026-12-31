//! Deterministic P-384 ECDSA nonces: RFC 6979 Section 3.2 instantiated with HMAC-SHA-384.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::hash::hmac::HmacSha384;
use crate::hash::sha2::SHA384_DIGEST_BYTES;
use crate::p384::scalar::Scalar;
use crate::wipe::{self, SecretBytes};

/// Separator byte `0x00` for RFC 6979 steps d and h3.
const STEP_D_SEPARATOR: u8 = 0;

/// Separator byte `0x01` for RFC 6979 step f.
const STEP_F_SEPARATOR: u8 = 1;

/// Initial `V` of step b: 48 bytes of `0x01`.
const INITIAL_VALUE: [u8; SHA384_DIGEST_BYTES] = [1; SHA384_DIGEST_BYTES];

/// Initial `K` of step c: 48 bytes of `0x00`.
const INITIAL_KEY: [u8; SHA384_DIGEST_BYTES] = [0; SHA384_DIGEST_BYTES];

/// RFC 6979 HMAC-SHA-384 deterministic nonce generator, wiped on drop.
#[clippy::has_significant_drop]
pub(crate) struct Generator {
    /// Current HMAC key `K`.
    key: [u8; SHA384_DIGEST_BYTES],
    /// Current chaining value `V`.
    value: [u8; SHA384_DIGEST_BYTES],
}

impl Generator {
    /// Empty generator state, to be initialized in place.
    pub(crate) const ZERO: Self =
        Self { key: [0; SHA384_DIGEST_BYTES], value: [0; SHA384_DIGEST_BYTES] };

    /// Initializes `(K, V)` via RFC 6979 Section 3.2 steps b..g for `private_key` and `message`.
    // reason: stack-frame barrier keeping the HMAC-SHA-384 state out of signing's frame.
    #[inline(never)]
    pub(crate) fn init(&mut self, private_key: &Scalar, message: &Scalar) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut private_bytes = Zeroizing::new(SecretBytes::<SHA384_DIGEST_BYTES>::ZERO);
        private_key.encode_into(private_bytes.expose_secret_mut());
        let mut message_bytes = Zeroizing::new(SecretBytes::<SHA384_DIGEST_BYTES>::ZERO);
        message.encode_into(message_bytes.expose_secret_mut());
        let mut key = Zeroizing::new(SecretBytes::<SHA384_DIGEST_BYTES>::ZERO);
        let step_d: &[&[u8]] = &[
            &INITIAL_VALUE,
            &[STEP_D_SEPARATOR],
            private_bytes.expose_secret(),
            message_bytes.expose_secret(),
        ];
        let first_key = key.expose_secret_mut();
        HmacSha384::with_key_in_timing(&INITIAL_KEY, |keyed| mac_parts(step_d, keyed, first_key));
        let step_f: &[&[u8]] =
            &[&[STEP_F_SEPARATOR], private_bytes.expose_secret(), message_bytes.expose_secret()];
        let outputs = (&mut self.value, &mut self.key);
        HmacSha384::with_key_in_timing(key.expose_secret(), |keyed| rekey(step_f, keyed, outputs));
    }

    /// Produces the next valid nonzero scalar `< n` into `output` via RFC 6979 Section 3.2 step h.
    // reason: stack-frame barrier keeping the HMAC-SHA-384 state out of signing's frame.
    #[inline(never)]
    pub(crate) fn next_into(&mut self, output: &mut Scalar) {
        let _timing_guard = DataIndependentTiming::enable();
        // Bound: RFC 6979 iterates step h until a valid scalar in `[1, n - 1]` is produced.
        loop {
            HmacSha384::with_key_in_timing(&self.key, |keyed| advance(keyed, &mut self.value));
            if Scalar::decode_nonzero_into(&self.value, output) {
                return;
            }
            self.reject();
        }
    }

    /// Advances `K` via step h3 after a rejected candidate (`V` advances in [`Self::next_into`]).
    // reason: stack-frame barrier keeping the rare rejection HMAC state out of `next_into`'s frame.
    #[inline(never)]
    pub(crate) fn reject(&mut self) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut key = Zeroizing::new(SecretBytes::<SHA384_DIGEST_BYTES>::ZERO);
        key.init_in_place(|slot| *slot = self.key);
        let parts: &[&[u8]] = &[&self.value, &[STEP_D_SEPARATOR]];
        HmacSha384::with_key_in_timing(key.expose_secret(), |keyed| {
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
        f.write_str("P384Rfc6979Generator(<redacted>)")
    }
}

/// Computes the HMAC-SHA-384 of concatenated `parts` into `output`.
fn mac_parts(parts: &[&[u8]], keyed: &mut HmacSha384, output: &mut [u8; SHA384_DIGEST_BYTES]) {
    for part in parts {
        keyed.update_in_timing(part);
    }
    keyed.finalize_in_timing(output);
}

/// Computes `V' = HMAC_K(V_0)` and `K' = HMAC_K(V' || suffix)` under a single keyed state.
fn rekey(
    suffix: &[&[u8]],
    keyed: &mut HmacSha384,
    outputs: (&mut [u8; SHA384_DIGEST_BYTES], &mut [u8; SHA384_DIGEST_BYTES]),
) {
    let (value, key) = outputs;
    keyed.with_copy(|state| mac_parts(&[&INITIAL_VALUE], state, value));
    keyed.update_in_timing(value);
    mac_parts(suffix, keyed, key);
}

/// Advances `value` twice (`V = HMAC_K(V)` for step g/h3, then `T = HMAC_K(V)` for step h2).
fn advance(keyed: &mut HmacSha384, value: &mut [u8; SHA384_DIGEST_BYTES]) {
    let mut first = Zeroizing::new(SecretBytes::<SHA384_DIGEST_BYTES>::ZERO);
    first.init_in_place(|slot| *slot = *value);
    keyed.with_copy(|state| mac_parts(&[first.expose_secret()], state, value));
    let mut second = Zeroizing::new(SecretBytes::<SHA384_DIGEST_BYTES>::ZERO);
    second.init_in_place(|slot| *slot = *value);
    mac_parts(&[second.expose_secret()], keyed, value);
}
