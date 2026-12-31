//! `bittensor_crypto::slhdsa` against `fips205::slh_dsa_shake_128s`: key generation, deterministic
//! and hedged pure-mode signing across empty/Subtensor/255-byte contexts, bidirectional
//! cross-verification, and tamper rejection.

use bittensor_crypto::slhdsa::{
    self, PUBLIC_KEY_BYTES, RND_BYTES, SECRET_KEY_BYTES, SEED_BYTES, SIGNATURE_BYTES, SigningKey,
    VerifyingKey,
};
use fips205::slh_dsa_shake_128s;
use fips205::traits::{KeyGen as _, SerDes as _, Signer as _, Verifier as _};
use rand_core::{CryptoRng, Error as RngError, RngCore};
use testing::SplitMix64;

const SEED: u64 = 0x534C_4844_5341_0128;

/// Deterministic RNG yielding a single fixed 16-byte `opt_rand` for bit-for-bit hedged parity.
struct FixedRng {
    bytes: [u8; RND_BYTES],
}

impl RngCore for FixedRng {
    fn next_u32(&mut self) -> u32 {
        unimplemented!()
    }
    fn next_u64(&mut self) -> u64 {
        unimplemented!()
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        dest.copy_from_slice(&self.bytes[..dest.len()]);
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RngError> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for FixedRng {}

fn draw_array<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    let (chunks, tail) = bytes.as_chunks_mut::<8>();
    for chunk in chunks {
        *chunk = random.draw().to_le_bytes();
    }
    if !tail.is_empty() {
        let word = random.draw().to_le_bytes();
        for (slot, byte) in tail.iter_mut().zip(word) {
            *slot = byte;
        }
    }
    bytes
}

#[test]
fn slhdsa_shake_128s_agrees_bit_for_bit_with_fips205() {
    let mut random = SplitMix64::new(SEED);
    let max_ctx = [0xA5_u8; 255];
    let contexts: [&[u8]; 3] = [b"", b"bittensor/pq-keys/v1/transaction", &max_ctx];

    for (draw, ctx) in contexts.iter().enumerate() {
        let seed =
            if draw == 0 { [0_u8; SEED_BYTES] } else { draw_array::<SEED_BYTES>(&mut random) };
        let sk_seed = <&[u8; 16]>::try_from(&seed[..16]).unwrap();
        let sk_prf = <&[u8; 16]>::try_from(&seed[16..32]).unwrap();
        let pk_seed = <&[u8; 16]>::try_from(&seed[32..48]).unwrap();

        let mut ours_pk = VerifyingKey::ZERO;
        let mut ours_sk = SigningKey::ZERO;
        SigningKey::generate_into(&seed, &mut ours_pk, &mut ours_sk);

        let (theirs_pk, theirs_sk) =
            slh_dsa_shake_128s::KG::keygen_from_seed(sk_seed, sk_prf, pk_seed);
        assert_eq!(*ours_pk.as_bytes(), theirs_pk.clone().into_bytes(), "pk mismatch draw {draw}");
        assert_eq!(
            *ours_sk.expose_secret(),
            theirs_sk.clone().into_bytes(),
            "sk mismatch draw {draw}"
        );

        let message = if draw == 0 {
            &b""[..]
        } else if draw == 1 {
            &b"subtensor-v607-slh-dsa-shake-128s"[..]
        } else {
            &[0x42_u8; 300][..]
        };

        let mut unused_rng = FixedRng { bytes: [0; RND_BYTES] };
        let mut ours_sig = [0_u8; SIGNATURE_BYTES];
        ours_sk.sign_deterministic(ctx, message, &mut ours_sig).unwrap();
        let theirs_sig = theirs_sk.try_sign_with_rng(&mut unused_rng, message, ctx, false).unwrap();
        assert_eq!(ours_sig, theirs_sig, "deterministic sig mismatch draw {draw}");

        assert!(theirs_pk.verify(message, &ours_sig, ctx));
        assert!(ours_pk.verify(ctx, message, &theirs_sig));

        let opt_rand = draw_array::<RND_BYTES>(&mut random);
        let mut hedged_rng = FixedRng { bytes: opt_rand };
        let mut ours_hedged = [0_u8; SIGNATURE_BYTES];
        ours_sk.sign_hedged(ctx, message, opt_rand, &mut ours_hedged).unwrap();
        let theirs_hedged =
            theirs_sk.try_sign_with_rng(&mut hedged_rng, message, ctx, true).unwrap();
        assert_eq!(ours_hedged, theirs_hedged, "hedged sig mismatch draw {draw}");
        assert!(theirs_pk.verify(message, &ours_hedged, ctx));
        assert!(ours_pk.verify(ctx, message, &theirs_hedged));

        for offset in [0_usize, 15, 16, 2_927, 2_928, 5_000, SIGNATURE_BYTES - 1] {
            let mut bad_sig = ours_sig;
            bad_sig[offset] ^= 0x01;
            assert!(!ours_pk.verify(ctx, message, &bad_sig));
            assert!(!theirs_pk.verify(message, &bad_sig, ctx));
        }

        let mut bad_pk = [0_u8; PUBLIC_KEY_BYTES];
        bad_pk.copy_from_slice(ours_pk.as_bytes());
        bad_pk[31] ^= 1;
        assert!(!slhdsa::verify(&bad_pk, ctx, message, &ours_sig));
        assert!(!slh_dsa_shake_128s::PublicKey::try_from_bytes(bad_pk)
            .unwrap()
            .verify(message, &ours_sig, ctx));
    }

    let _ = SECRET_KEY_BYTES;
}
