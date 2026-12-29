//! `bittensor_crypto::merlin` against merlin 3.0.0 on its test vector and on drawn transcripts, and
//! `bittensor_crypto::sr25519` against schnorrkel 0.11.5: public keys, hard and soft child public keys and
//! chain codes, and signature validity in both directions. The nonces of the two differ by design,
//! so no secret nonce and no signature byte is compared here.

use bittensor_crypto::merlin::Transcript;
use bittensor_crypto::sr25519::{self, CHAIN_CODE_BYTES, Keypair, PublicKey, SignInput, Signature};
use rand_core::{CryptoRng, RngCore};
use schnorrkel::derive::{ChainCode, Derivation};
use schnorrkel::{ExpansionMode, MiniSecretKey};
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5352_2551_9000_0003;
const TRANSCRIPT_DRAWS: usize = 2_000;
const KEY_DRAWS: usize = 300;
const SIGNATURE_DRAWS: usize = 300;
const MAX_DRAWN_LEN: u64 = 400;

/// Hands merlin the caller entropy of one witness, as the crate's own `finalize_rng` takes it.
struct FixedEntropy([u8; 32]);

impl RngCore for FixedEntropy {
    fn next_u32(&mut self) -> u32 {
        unreachable!("merlin draws its entropy with fill_bytes")
    }
    fn next_u64(&mut self) -> u64 {
        unreachable!("merlin draws its entropy with fill_bytes")
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        assert_eq!(dest.len(), 32, "merlin draws 32 bytes of entropy");
        dest.copy_from_slice(&self.0);
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for FixedEntropy {}

fn draw_bytes<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    for chunk in bytes.chunks_mut(8) {
        let word = random.draw().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    bytes
}

fn draw_vec(random: &mut SplitMix64) -> Vec<u8> {
    let len = usize::try_from(random.draw() % MAX_DRAWN_LEN).unwrap();
    (0..len).map(|_| random.draw() as u8).collect()
}

#[test]
fn merlin_test_vector_agrees() {
    let mut ours = Transcript::EMPTY;
    ours.start(b"test protocol");
    let mut theirs = merlin::Transcript::new(b"test protocol");
    ours.append_message(b"some label", b"some data").unwrap();
    theirs.append_message(b"some label", b"some data");
    let mut ours_challenge = [0_u8; 32];
    let mut theirs_challenge = [0_u8; 32];
    ours.challenge_bytes(b"challenge", &mut ours_challenge).unwrap();
    theirs.challenge_bytes(b"challenge", &mut theirs_challenge);
    assert_eq!(ours_challenge, theirs_challenge);
}

/// Applies one witness rekeying of the fixed length `N` to both transcripts and compares the
/// 64 bytes each fills.
fn witness_agrees<const N: usize>(
    ours: &Transcript,
    theirs: &merlin::Transcript,
    random: &mut SplitMix64,
) {
    let witness: [u8; N] = draw_bytes(random);
    let entropy: [u8; 32] = draw_bytes(random);
    let label = draw_vec(random);
    let mut ours_rng = Transcript::EMPTY;
    ours_rng.assign(ours);
    ours_rng.rekey_with_witness_array(&label, &witness);
    ours_rng.finalize_rng(b"rng", &entropy);
    let mut ours_output = [0_u8; 64];
    ours_rng.fill_array(&mut ours_output);
    let mut theirs_rng = theirs
        .build_rng()
        .rekey_with_witness_bytes(leak(label), &witness)
        .finalize(&mut FixedEntropy(entropy));
    let mut theirs_output = [0_u8; 64];
    theirs_rng.fill_bytes(&mut theirs_output);
    assert_eq!(ours_output, theirs_output);
}

/// merlin takes `'static` labels; a drawn label lives for the rest of the test process.
fn leak(label: Vec<u8>) -> &'static [u8] {
    Box::leak(label.into_boxed_slice())
}

#[test]
fn drawn_transcripts_agree_with_merlin() {
    let mut random = SplitMix64::new(SEED);
    for draw in 0..TRANSCRIPT_DRAWS {
        let protocol: [u8; 13] = draw_bytes(&mut random);
        let mut ours = Transcript::EMPTY;
        ours.start(&protocol);
        let mut theirs = merlin::Transcript::new(leak(protocol.to_vec()));
        for _ in 0..(random.draw() % 6) {
            let label = draw_vec(&mut random);
            let data = draw_vec(&mut random);
            match random.draw() % 4 {
                0 => {
                    let mut ours_challenge = vec![0_u8; data.len()];
                    let mut theirs_challenge = vec![0_u8; data.len()];
                    ours.challenge_bytes(&label, &mut ours_challenge).unwrap();
                    theirs.challenge_bytes(leak(label), &mut theirs_challenge);
                    assert_eq!(ours_challenge, theirs_challenge, "draw {draw}");
                }
                1 => match random.draw() % 3 {
                    0 => witness_agrees::<0>(&ours, &theirs, &mut random),
                    1 => witness_agrees::<32>(&ours, &theirs, &mut random),
                    _ => witness_agrees::<200>(&ours, &theirs, &mut random),
                },
                _ => {
                    ours.append_message(&label, &data).unwrap();
                    theirs.append_message(leak(label), &data);
                }
            }
        }
        let mut ours_challenge = [0_u8; 64];
        let mut theirs_challenge = [0_u8; 64];
        ours.challenge_bytes(b"end", &mut ours_challenge).unwrap();
        theirs.challenge_bytes(b"end", &mut theirs_challenge);
        assert_eq!(ours_challenge, theirs_challenge, "draw {draw}");
    }
}

fn theirs_keypair(seed: &[u8; 32]) -> schnorrkel::Keypair {
    MiniSecretKey::from_bytes(seed).unwrap().expand_to_keypair(ExpansionMode::Ed25519)
}

#[test]
fn drawn_keys_and_children_agree_with_schnorrkel() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for draw in 0..KEY_DRAWS {
        let seed: [u8; 32] = draw_bytes(&mut random);
        let chain_code: [u8; CHAIN_CODE_BYTES] = draw_bytes(&mut random);
        let mut ours = Keypair::ZERO;
        ours.expand(&seed);
        let theirs = theirs_keypair(&seed);
        assert_eq!(ours.public_key().bytes, theirs.public.to_bytes(), "draw {draw}");

        let mut ours_hard = Keypair::ZERO;
        ours.derive_hard(&chain_code, &mut ours_hard);
        let (theirs_hard, _) =
            theirs.secret.hard_derive_mini_secret_key(Some(ChainCode(chain_code)), b"");
        assert_eq!(
            ours_hard.public_key().bytes,
            theirs_hard.expand_to_keypair(ExpansionMode::Ed25519).public.to_bytes(),
            "draw {draw}"
        );

        let mut ours_soft = Keypair::ZERO;
        let mut ours_chain_code = [0_u8; CHAIN_CODE_BYTES];
        ours.derive_soft(&chain_code, &mut ours_soft, &mut ours_chain_code).unwrap();
        let (theirs_soft, theirs_chain_code) =
            theirs.public.derived_key_simple(ChainCode(chain_code), b"");
        assert_eq!(ours_soft.public_key().bytes, theirs_soft.to_bytes(), "draw {draw}");
        assert_eq!(ours_chain_code, theirs_chain_code.0, "draw {draw}");
    }
}

/// Whether schnorrkel accepts `signature` on `signing` under `public`.
fn theirs_verify(signature: &[u8; 64], public: &[u8; 32], signing: &SignInput<'_>) -> bool {
    let Ok(signature) = schnorrkel::Signature::from_bytes(signature) else { return false };
    let Ok(public) = schnorrkel::PublicKey::from_bytes(public) else { return false };
    public.verify_simple(signing.context, signing.message, &signature).is_ok()
}

/// Whether the crate accepts `signature` on `signing` under `public`.
fn ours_verify(signature: &[u8; 64], public: &[u8; 32], signing: &SignInput<'_>) -> bool {
    sr25519::verify(&Signature { bytes: *signature }, &PublicKey { bytes: *public }, signing)
        == Ok(true)
}

#[test]
fn signatures_verify_in_both_directions() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for draw in 0..SIGNATURE_DRAWS {
        let seed: [u8; 32] = draw_bytes(&mut random);
        let context = draw_vec(&mut random);
        let message = draw_vec(&mut random);
        let signing = SignInput { context: &context, message: &message };
        let mut ours = Keypair::ZERO;
        ours.expand(&seed);
        let theirs = theirs_keypair(&seed);
        let public = ours.public_key().bytes;

        let entropy: [u8; 32] = draw_bytes(&mut random);
        let mut ours_signature = [0; 64];
        ours.sign(&signing, &entropy, &mut ours_signature).unwrap();
        assert!(theirs_verify(&ours_signature, &public, &signing), "draw {draw}");
        let theirs_signature = theirs.sign_simple(&context, &message).to_bytes();
        assert!(ours_verify(&theirs_signature, &public, &signing), "draw {draw}");

        for signature in [ours_signature, theirs_signature] {
            let mut flipped = signature;
            let bit = usize::try_from(random.draw() % 512).unwrap();
            flipped[bit / 8] ^= 1 << (bit % 8);
            assert_eq!(
                ours_verify(&flipped, &public, &signing),
                theirs_verify(&flipped, &public, &signing),
                "draw {draw} bit {bit}"
            );
            let other_message = [message.as_slice(), b"!"].concat();
            let other = SignInput { context: &context, message: &other_message };
            assert!(!ours_verify(&signature, &public, &other), "draw {draw}");
            assert!(!theirs_verify(&signature, &public, &other), "draw {draw}");
        }

        let drawn_signature: [u8; 64] = draw_bytes(&mut random);
        let drawn_public: [u8; 32] = draw_bytes(&mut random);
        assert_eq!(
            ours_verify(&drawn_signature, &drawn_public, &signing),
            theirs_verify(&drawn_signature, &drawn_public, &signing),
            "draw {draw}"
        );
    }
}
