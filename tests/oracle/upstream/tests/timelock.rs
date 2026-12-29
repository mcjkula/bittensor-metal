//! The `timelock` crate against upstream implementations, one group of tests per component.
//!
//! AES-GCM: `bittensor_timelock::aes_gcm` against the `Aes256Gcm` of aes-gcm 0.10.3 with empty associated
//! data (0.11.1 is in the registry but needs inout 0.2.6, which the workspace's minimum publish
//! age refuses): every message length from 0 to 300 under drawn keys and nonces, lengths at the
//! block and pair boundaries up to 4,129 bytes, every changed tag bit and ciphertext byte, and
//! drawn associated data, which upstream binds into a tag that the timelock crate, which takes
//! none, rejects.
//!
//! Timelock encryption: `bittensor_timelock::ibe` against `tle` at the git revision that Subtensor pins,
//! over arkworks 0.4. The crates.io `timelock` 0.3.0 is not the oracle: over arkworks 0.5 it
//! encodes V and W without the length prefixes that the chain's revision writes. Under drawn
//! master keys, rounds, scalars, AES keys, nonces and messages, the ciphertext of `ibe::encrypt`
//! is byte for byte the ark-compressed `TLECiphertext` of `tle` when its random number generator
//! replays the scalar and nonce of the entropy; `tld` decrypts it with the round signature, `ibe::decrypt` decrypts it with the same
//! pulse, and both reject a signature of another round. H2 is checked as the SHA-256 digest of the
//! ark-compressed pairing value of drawn points, which the pairing of the timelock crate encodes
//! byte for byte.

use aes_gcm::aead::{AeadInPlace as _, KeyInit as _};
use aes_gcm::{Aes256Gcm, Nonce, Tag};
use ark_bls12_381::{Bls12_381, Fr as ArkFr, G1Affine, G1Projective, G2Affine, G2Projective};
use ark_ec::pairing::Pairing as _;
use ark_ec::{CurveGroup as _, Group as _};
use ark_ff::PrimeField as _;
use ark_serialize::{CanonicalDeserialize as _, CanonicalSerialize};
use rand_core::{CryptoRng, RngCore};
use sha2::{Digest as _, Sha256};
use testing::SplitMix64;
use bittensor_timelock::aes_gcm::{self as gcm, KEY_BYTES, NONCE_BYTES, OpenError, Scratch, TAG_BYTES};
use bittensor_timelock::bls12_381::fp12::{self, ARK_BYTES};
use bittensor_timelock::bls12_381::group::{g1, g2};
use bittensor_timelock::bls12_381::pairing;
use bittensor_timelock::ibe::{self, DecryptError, DecryptScratch, Entropy, OVERHEAD_BYTES};
use bittensor_timelock::quicknet::{self, VerifyError};
use tle::curves::drand::TinyBLS381;
use tle::ibe::fullident::Identity;
use tle::stream_ciphers::AESGCMStreamCipherProvider;
use tle::tlock::{TLECiphertext, tld};

/// The seed of the drawn timelock encryptions; a disagreement replays from it.
const TLE_SEED: u64 = 0x544C_455F_4942_4521;

/// Drawn encryptions checked against `tle`.
const TLE_DRAWS: usize = 24;

/// The seed of the drawn pairings of the H2 check.
const H2_SEED: u64 = 0x4832_5041_4952_494E;

/// Drawn pairings of the H2 check.
const H2_DRAWS: usize = 8;

/// The seed of the drawn AES-GCM inputs; a disagreement replays from it.
const AES_GCM_SEED: u64 = 0x4145_5347_434D_5550;

/// The longest message of the AES-GCM sweep over every length.
const AES_GCM_MAX_SWEPT: usize = 300;

/// Draws per message length of the AES-GCM sweep.
const AES_GCM_DRAWS_PER_LENGTH: usize = 4;

fn draw_bytes(random: &mut SplitMix64, len: usize) -> Vec<u8> {
    (0..len).map(|_| random.draw() as u8).collect()
}

fn draw_array<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    draw_bytes(random, N).try_into().unwrap()
}

/// Upstream's ciphertext and tag of `plaintext` with `associated` data.
fn aes_gcm_upstream_seal(
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    associated: &[u8],
    plaintext: &[u8],
) -> (Vec<u8>, [u8; TAG_BYTES]) {
    let cipher = Aes256Gcm::new(key.into());
    let mut buffer = plaintext.to_vec();
    let tag = cipher
        .encrypt_in_place_detached(Nonce::from_slice(nonce), associated, &mut buffer)
        .unwrap();
    (buffer, tag.into())
}

/// Whether upstream accepts `tag` for `ciphertext`, and the plaintext it opens to.
fn aes_gcm_upstream_open(
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    ciphertext: &[u8],
    tag: &[u8; TAG_BYTES],
) -> Option<Vec<u8>> {
    let cipher = Aes256Gcm::new(key.into());
    let mut buffer = ciphertext.to_vec();
    cipher
        .decrypt_in_place_detached(Nonce::from_slice(nonce), &[], &mut buffer, Tag::from_slice(tag))
        .ok()
        .map(|()| buffer)
}

/// The timelock crate's ciphertext and tag of `plaintext`.
fn aes_gcm_ours_seal(
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    plaintext: &[u8],
) -> (Vec<u8>, [u8; TAG_BYTES]) {
    let mut ciphertext = vec![0xA5; plaintext.len()];
    let mut scratch = Scratch::EMPTY;
    let tag = gcm::seal(plaintext, *nonce, key, &mut scratch, &mut ciphertext).unwrap();
    (ciphertext, tag)
}

/// The timelock crate's opening of `ciphertext`; on failure the buffer must keep its marker.
fn aes_gcm_ours_open(
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    ciphertext: &[u8],
    tag: &[u8; TAG_BYTES],
) -> Result<Vec<u8>, OpenError> {
    let mut plaintext = vec![0xA5; ciphertext.len()];
    let mut scratch = Scratch::EMPTY;
    let opened = gcm::open(ciphertext, *tag, *nonce, key, &mut scratch, &mut plaintext);
    if opened.is_err() {
        assert!(plaintext.iter().all(|byte| *byte == 0xA5), "a rejected open wrote");
    }
    opened.map(|()| plaintext)
}

/// Checks both directions of one message, and that both reject one changed tag bit.
fn aes_gcm_check(
    random: &mut SplitMix64,
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    plaintext: &[u8],
) {
    let (ciphertext, tag) = aes_gcm_ours_seal(key, nonce, plaintext);
    assert_eq!(
        (ciphertext.clone(), tag),
        aes_gcm_upstream_seal(key, nonce, &[], plaintext),
        "length {}",
        plaintext.len()
    );
    assert_eq!(aes_gcm_ours_open(key, nonce, &ciphertext, &tag).unwrap(), plaintext);
    assert_eq!(aes_gcm_upstream_open(key, nonce, &ciphertext, &tag).unwrap(), plaintext);
    let bit = (random.draw() % (TAG_BYTES as u64 * 8)) as usize;
    let mut changed = tag;
    changed[bit / 8] ^= 1 << (bit % 8);
    assert_eq!(aes_gcm_ours_open(key, nonce, &ciphertext, &changed), Err(OpenError::TagMismatch));
    assert_eq!(aes_gcm_upstream_open(key, nonce, &ciphertext, &changed), None);
}

#[test]
fn aes_gcm_every_length_to_300_agrees_with_upstream_in_both_directions() {
    let mut random = SplitMix64::new(AES_GCM_SEED);
    for len in 0..=AES_GCM_MAX_SWEPT {
        for _ in 0..AES_GCM_DRAWS_PER_LENGTH {
            let key = draw_array(&mut random);
            let nonce = draw_array(&mut random);
            let plaintext = draw_bytes(&mut random, len);
            aes_gcm_check(&mut random, &key, &nonce, &plaintext);
        }
    }
}

#[test]
fn aes_gcm_lengths_at_block_and_pair_boundaries_agree_with_upstream() {
    let mut random = SplitMix64::new(AES_GCM_SEED ^ 1);
    for blocks in [31_usize, 32, 33, 63, 64, 65, 127, 128, 129, 255, 256, 257, 258] {
        for len in [blocks * 16 - 1, blocks * 16, blocks * 16 + 1] {
            let key = draw_array(&mut random);
            let nonce = draw_array(&mut random);
            let plaintext = draw_bytes(&mut random, len);
            aes_gcm_check(&mut random, &key, &nonce, &plaintext);
        }
    }
}

#[test]
fn aes_gcm_every_changed_tag_bit_is_rejected_by_both() {
    let mut random = SplitMix64::new(AES_GCM_SEED ^ 2);
    let key = draw_array(&mut random);
    let nonce = draw_array(&mut random);
    let plaintext = draw_bytes(&mut random, 77);
    let (ciphertext, tag) = aes_gcm_ours_seal(&key, &nonce, &plaintext);
    for bit in 0..TAG_BYTES * 8 {
        let mut changed = tag;
        changed[bit / 8] ^= 1 << (bit % 8);
        assert_eq!(
            aes_gcm_ours_open(&key, &nonce, &ciphertext, &changed),
            Err(OpenError::TagMismatch),
            "bit {bit}"
        );
        assert_eq!(aes_gcm_upstream_open(&key, &nonce, &ciphertext, &changed), None, "bit {bit}");
    }
}

#[test]
fn aes_gcm_a_ciphertext_changed_anywhere_is_rejected_by_both() {
    let mut random = SplitMix64::new(AES_GCM_SEED ^ 3);
    let key = draw_array(&mut random);
    let nonce = draw_array(&mut random);
    let plaintext = draw_bytes(&mut random, 130);
    let (ciphertext, tag) = aes_gcm_ours_seal(&key, &nonce, &plaintext);
    for index in 0..ciphertext.len() {
        let mut changed = ciphertext.clone();
        changed[index] ^= 1 << (random.draw() % 8);
        assert_eq!(
            aes_gcm_ours_open(&key, &nonce, &changed, &tag),
            Err(OpenError::TagMismatch),
            "byte {index}"
        );
        assert_eq!(aes_gcm_upstream_open(&key, &nonce, &changed, &tag), None, "byte {index}");
    }
}

#[test]
fn aes_gcm_a_drawn_ciphertext_and_tag_are_rejected_by_both() {
    let mut random = SplitMix64::new(AES_GCM_SEED ^ 4);
    for _ in 0..300 {
        let key = draw_array(&mut random);
        let nonce = draw_array(&mut random);
        let len = (random.draw() % 100) as usize;
        let ciphertext = draw_bytes(&mut random, len);
        let tag = draw_array(&mut random);
        assert_eq!(aes_gcm_ours_open(&key, &nonce, &ciphertext, &tag), Err(OpenError::TagMismatch));
        assert_eq!(aes_gcm_upstream_open(&key, &nonce, &ciphertext, &tag), None);
    }
}

#[test]
fn aes_gcm_drawn_associated_data_gives_upstream_a_tag_the_timelock_crate_rejects() {
    let mut random = SplitMix64::new(AES_GCM_SEED ^ 5);
    for _ in 0..300 {
        let key = draw_array(&mut random);
        let nonce = draw_array(&mut random);
        let len = (random.draw() % 200) as usize;
        let plaintext = draw_bytes(&mut random, len);
        let associated_len = 1 + (random.draw() % 80) as usize;
        let associated = draw_bytes(&mut random, associated_len);
        let (ciphertext, tag) = aes_gcm_upstream_seal(&key, &nonce, &associated, &plaintext);
        let (ours_ciphertext, ours_tag) = aes_gcm_ours_seal(&key, &nonce, &plaintext);
        assert_eq!(ciphertext, ours_ciphertext, "the keystream does not depend on associated data");
        assert_ne!(tag, ours_tag);
        assert_eq!(aes_gcm_ours_open(&key, &nonce, &ciphertext, &tag), Err(OpenError::TagMismatch));
    }
}

/// A random number generator that replays fixed bytes: the Montgomery limbs of the scalar and the
/// nonce of the entropy, in the order `tle` draws them.
struct Replay {
    /// The bytes to replay.
    bytes: Vec<u8>,
    /// The next byte.
    next: usize,
}

impl RngCore for Replay {
    fn next_u32(&mut self) -> u32 {
        let mut word = [0; 4];
        self.fill_bytes(&mut word);
        u32::from_le_bytes(word)
    }

    fn next_u64(&mut self) -> u64 {
        let mut word = [0; 8];
        self.fill_bytes(&mut word);
        u64::from_le_bytes(word)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        let end = self.next + dest.len();
        dest.copy_from_slice(&self.bytes[self.next..end]);
        self.next = end;
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for Replay {}

/// The ark-compressed bytes of `value`.
fn ark_bytes(value: &impl CanonicalSerialize) -> Vec<u8> {
    let mut bytes = Vec::new();
    value.serialize_compressed(&mut bytes).unwrap();
    bytes
}

/// A drawn nonzero scalar of arkworks.
fn draw_ark_scalar(random: &mut SplitMix64) -> ArkFr {
    loop {
        let scalar = ArkFr::from_le_bytes_mod_order(&draw_bytes(random, 64));
        if scalar != ArkFr::from(0_u64) {
            return scalar;
        }
    }
}

/// The SHA-256 digest of `input`, by sha2.
fn tle_sha256(input: &[u8]) -> [u8; 32] {
    Sha256::digest(input).into()
}

/// One drawn timelock encryption and the drand key and round signature that unlock it.
struct TleCase {
    /// The drand master key.
    master_key: ArkFr,
    /// The compressed drand public key.
    public_key: [u8; 96],
    /// The compressed round signature.
    signature: [u8; 48],
    /// The round.
    round: u64,
    /// The scalar, little-endian.
    scalar_le: [u8; 32],
    /// The AES key.
    aes_key: [u8; 32],
    /// The nonce.
    nonce: [u8; 12],
    /// The message.
    plaintext: Vec<u8>,
}

impl TleCase {
    /// Draws a case: a master key, a round, entropy with a nonzero AES key, and a message of up
    /// to 80 bytes.
    fn draw(random: &mut SplitMix64) -> Self {
        let master_key = draw_ark_scalar(random);
        let round = random.draw() % 100_000_000 + 1;
        let public_key = (G2Projective::generator() * master_key).into_affine();
        let identity = Identity::new(b"", vec![tle_sha256(&round.to_be_bytes()).to_vec()]);
        let signature = (identity.public::<TinyBLS381>() * master_key).into_affine();
        let mut aes_key = draw_array::<32>(random);
        aes_key[0] |= 1;
        let len = (random.draw() % 81) as usize;
        Self {
            master_key,
            public_key: ark_bytes(&public_key).try_into().unwrap(),
            signature: ark_bytes(&signature).try_into().unwrap(),
            round,
            scalar_le: draw_array(random),
            aes_key,
            nonce: draw_array(random),
            plaintext: draw_bytes(random, len),
        }
    }

    /// The ciphertext of `ibe::encrypt`.
    fn ours(&self) -> Vec<u8> {
        let entropy =
            Entropy { scalar_le: &self.scalar_le, aes_key: &self.aes_key, nonce: &self.nonce };
        let mut scratch = ibe::Scratch::ZERO;
        let mut output = vec![0; self.plaintext.len() + OVERHEAD_BYTES];
        let written = ibe::encrypt(
            &self.public_key,
            &self.plaintext,
            self.round,
            &entropy,
            &mut scratch,
            &mut output,
        )
        .unwrap();
        assert_eq!(written, output.len());
        output
    }

    /// The ark-compressed ciphertext of `tle`, whose generator replays the scalar, which arkworks
    /// samples as the four limbs of its Montgomery form, and the nonce.
    fn upstream(&self) -> Vec<u8> {
        let scalar = ArkFr::from_le_bytes_mod_order(&self.scalar_le);
        let limbs: Vec<u8> = scalar.0.0.iter().flat_map(|limb| limb.to_le_bytes()).collect();
        let replay = Replay { bytes: [limbs.as_slice(), &self.nonce].concat(), next: 0 };
        let public_key = G2Affine::deserialize_compressed(self.public_key.as_slice()).unwrap();
        let identity = Identity::new(b"", vec![tle_sha256(&self.round.to_be_bytes()).to_vec()]);
        let ciphertext = tle::tlock::tle::<TinyBLS381, AESGCMStreamCipherProvider, Replay>(
            public_key.into(),
            self.aes_key,
            &self.plaintext,
            identity,
            replay,
        )
        .unwrap();
        ark_bytes(&ciphertext)
    }

    /// The message of `ciphertext` by `ibe::decrypt` with the round signature `signature`.
    fn decrypt_ours(
        &self,
        signature: &[u8; 48],
        round: u64,
        ciphertext: &[u8],
    ) -> Result<Vec<u8>, DecryptError> {
        let mut scratch = DecryptScratch::ZERO;
        let mut output = vec![0; ciphertext.len()];
        let randomness = tle_sha256(signature);
        let written = ibe::decrypt(
            &self.public_key,
            signature,
            round,
            &randomness,
            ciphertext,
            &mut scratch,
            &mut output,
        )?;
        output.truncate(written);
        Ok(output)
    }

    /// The message of `ciphertext` by `tld` with the round signature `signature`.
    fn decrypt_upstream(
        signature: &[u8; 48],
        ciphertext: &[u8],
    ) -> Result<Vec<u8>, tle::tlock::Error> {
        let ciphertext = TLECiphertext::<TinyBLS381>::deserialize_compressed(ciphertext).unwrap();
        let signature = G1Affine::deserialize_compressed(signature.as_slice()).unwrap();
        tld::<TinyBLS381, AESGCMStreamCipherProvider>(ciphertext, signature.into())
    }
}

#[test]
fn tle_ciphertexts_agree_byte_for_byte_and_decrypt_in_both_directions() {
    let mut random = SplitMix64::new(TLE_SEED);
    for draw in 0..TLE_DRAWS {
        let case = TleCase::draw(&mut random);
        let ours = case.ours();
        assert_eq!(ours, case.upstream(), "draw {draw}");
        assert_eq!(
            case.decrypt_ours(&case.signature, case.round, &ours).as_ref(),
            Ok(&case.plaintext),
            "draw {draw}"
        );
        assert_eq!(
            TleCase::decrypt_upstream(&case.signature, &ours).as_ref(),
            Ok(&case.plaintext),
            "draw {draw}"
        );
    }
}

#[test]
fn tle_a_signature_of_another_round_is_rejected_by_both() {
    let mut random = SplitMix64::new(TLE_SEED ^ 1);
    for draw in 0..TLE_DRAWS / 4 {
        let case = TleCase::draw(&mut random);
        let ours = case.ours();
        let identity =
            Identity::new(b"", vec![tle_sha256(&(case.round + 1).to_be_bytes()).to_vec()]);
        let wrong: [u8; 48] =
            ark_bytes(&(identity.public::<TinyBLS381>() * case.master_key).into_affine())
                .try_into()
                .unwrap();
        assert_eq!(
            TleCase::decrypt_upstream(&wrong, &ours),
            Err(tle::tlock::Error::InvalidSignature),
            "draw {draw}"
        );
        assert_eq!(
            case.decrypt_ours(&wrong, case.round, &ours),
            Err(DecryptError::Pulse(VerifyError::PairingMismatch)),
            "draw {draw}"
        );
    }
}

#[test]
fn tle_decrypts_every_foreign_ciphertext_of_round_1000() {
    let pulse = vectors::foreign::QUICKNET_VERIFY
        .rows()
        .find(|row| row.get("id").unwrap().as_str() == "valid_round_1000")
        .unwrap();
    let signature: [u8; 48] = pulse.get("signature").unwrap().parse_bytes().unwrap();
    let mut rows = 0_usize;
    for row in vectors::foreign::TLE_CIPHERTEXT.rows() {
        let cell = row.get("ciphertext_ark").unwrap();
        let mut ciphertext = vec![0; cell.byte_len()];
        cell.parse_bytes_into(&mut ciphertext).unwrap();
        let cell = row.get("plaintext").unwrap();
        let mut plaintext = vec![0; cell.byte_len()];
        cell.parse_bytes_into(&mut plaintext).unwrap();
        assert_eq!(TleCase::decrypt_upstream(&signature, &ciphertext), Ok(plaintext));
        rows += 1;
    }
    assert!(rows > 0);
    assert_eq!(pulse.get("public_key").unwrap().parse_bytes::<96>().unwrap(), quicknet::PUBLIC_KEY);
}

#[test]
fn h2_is_the_sha256_digest_of_the_ark_compressed_pairing_value() {
    let mut random = SplitMix64::new(H2_SEED);
    let mut scratch = pairing::SecretScratch::ZERO;
    let mut fp12_scratch = fp12::SecretScratch::ZERO;
    for draw in 0..H2_DRAWS {
        let p = (G1Projective::generator() * draw_ark_scalar(&mut random)).into_affine();
        let q = (G2Projective::generator() * draw_ark_scalar(&mut random)).into_affine();
        let upstream = ark_bytes(&Bls12_381::pairing(p, q).0);
        let ours_p = g1::decode_compressed(&ark_bytes(&p)).unwrap();
        let ours_q = g2::decode_compressed(&ark_bytes(&q)).unwrap();
        pairing::pair_secret(ours_p.point(), ours_q.point(), &mut scratch).unwrap();
        let mut ours = [0_u8; ARK_BYTES];
        scratch.value().encode_ark(&mut fp12_scratch, &mut ours);
        assert_eq!(ours.as_slice(), upstream.as_slice(), "draw {draw}");
        assert_eq!(tle_sha256(&ours), tle_sha256(&upstream), "draw {draw}");
    }
}
