//! The programs measured for constant-time behavior.
//!
//! Each [`Row`] is one program. For every sample a driver draws a class
//! from an [`Xoshiro256`] generator, lets [`Benchmark::prepare`] set up the
//! input of that class, and measures [`Benchmark::run`]. The two classes of
//! a row differ only in the data a constant-time program must not let its
//! duration depend on; the positive control differs in its amount of work,
//! so that a measurement which cannot tell its classes apart is not trusted.

#![no_std]
#![forbid(unsafe_code)]

use core::hint;

use bittensor_crypto::curve25519::ristretto::Ristretto255;
use bittensor_crypto::curve25519::scalar::{self, CanonicalScalar};
use bittensor_crypto::secp256k1;
use bittensor_crypto::secp256k1::group::Point;
use bittensor_crypto::secp256k1::scalar::Scalar;
use bittensor_shield::kem::{self, DecapsulationKey, Scratch};
use bittensor_timelock::bls12_381::field::{self, Fr, FrReductionScratch};
use bittensor_timelock::bls12_381::fp2::Fp2;
use bittensor_timelock::bls12_381::group::{g1, g2};
use bittensor_timelock::bls12_381::jacobian::{self, ScalarScratch};
use bittensor_timelock::bls12_381::{hash_to_g1, pairing};
use bittensor_timelock::{aes_gcm, quicknet};
use bittensor_timing::{Choice, DataIndependentTiming};

/// Rotation of the output of [`Xoshiro256::draw`].
const DRAW_ROTATION: u32 = 23;

/// The fraction of the golden ratio in 64 bits: the multiplier of the
/// positive control, and the step of the [`split_mix`] state.
const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// Bytes of each input of the timing rows.
const INPUT_BYTES: usize = 32;

/// Rounds of the positive control in class 1.
const LONG_ROUNDS: u64 = 512;

/// Byte that fills the encapsulation seed of the decapsulation row.
const ML_KEM_ENCAPSULATION_BYTE: u8 = 0x42;

/// Byte that fills the key seed of the decapsulation row.
const ML_KEM_KEY_BYTE: u8 = 0x31;

/// Byte that fills the rejection seed of the decapsulation row.
const ML_KEM_REJECTION_BYTE: u8 = 0x73;

/// The scalar 1, the fixed input of the base-point product row.
const ONE: [u8; scalar::ENCODED_BYTES] = {
    let mut bytes = [0; scalar::ENCODED_BYTES];
    bytes[0] = 1;
    bytes
};

/// Bytes of the message of the AES-GCM row.
const AES_GCM_MESSAGE_BYTES: usize = 64;

/// Byte that fills the message of the AES-GCM row.
const AES_GCM_MESSAGE_BYTE: u8 = 0xA5;

/// Byte that fills the nonce of the AES-GCM row.
const AES_GCM_NONCE_BYTE: u8 = 0x11;

/// Byte that fills the fixed input of the reduction row and the fixed scalar of the G2 rows.
const BLS_FIXED_BYTE: u8 = 0x11;

/// The message whose quicknet hash to G1 is the fixed G1 point of the pairing row.
const PAIRING_MESSAGE: &[u8] = b"constant-time";

/// Mask of the last byte of a drawn G2 scalar, which keeps it below 2^255.
const SCALAR_TOP_MASK: u8 = 0x7F;

/// Bytes of the input of the reduction row.
const WIDE_INPUT_BYTES: usize = 64;

/// Byte that fills the other input of the selection row.
const OTHER_BYTE: u8 = 0xAA;

/// The rows in the order a driver measures them.
pub const ROWS: &[Row] = &[
    Row::PositiveControl,
    Row::TimingSafeEql,
    Row::TimingSafeSelect,
    Row::Ristretto255MulBase,
    Row::Ristretto255MulBaseSparse,
    Row::Secp256k1MulGenerator,
    Row::MlKem768Decaps,
    Row::Timelock(TimelockRow::FrReduceBe),
    Row::Timelock(TimelockRow::G2MulScalar),
    Row::Timelock(TimelockRow::G2MulScalarComb),
    Row::Timelock(TimelockRow::G2MulScalarZero),
    Row::Timelock(TimelockRow::G2MulScalarOne),
    Row::Timelock(TimelockRow::G2MulScalarCombZero),
    Row::Timelock(TimelockRow::G2MulScalarCombOne),
    Row::Timelock(TimelockRow::PairSecret),
    Row::Timelock(TimelockRow::AesGcmSeal),
    Row::Timelock(TimelockRow::G2MulScalarCombAffine),
];

/// Byte that fills the selected input, and the fixed input of the equality
/// row.
const SELECTED_BYTE: u8 = 0x55;

/// The scalar 1 + 8 * 2^248, the fixed input of the sparse base-point product row: two nonzero
/// bytes at the ends of the encoding.
const SPARSE: [u8; scalar::ENCODED_BYTES] = {
    let mut bytes = ONE;
    bytes[scalar::ENCODED_BYTES - 1] = 8;
    bytes
};

/// The scalar 1, big-endian: the fixed input of the secp256k1 generator product row.
const SECP256K1_ONE: [u8; secp256k1::scalar::ENCODED_BYTES] = {
    let mut bytes = [0; secp256k1::scalar::ENCODED_BYTES];
    bytes[secp256k1::scalar::ENCODED_BYTES - 1] = 1;
    bytes
};

/// Words of the state of [`Xoshiro256`].
const STATE_WORDS: usize = 4;

/// Shift of the generator state in [`Xoshiro256::draw`].
const STATE_SHIFT: u32 = 17;

/// Rotation of the last word of the generator state in [`Xoshiro256::draw`].
const STATE_ROTATION: u32 = 45;

/// Rounds of the positive control in class 0.
const SHORT_ROUNDS: u64 = 8;

/// Multiplier of the first step of the [`split_mix`] mix.
const SPLIT_MIX_FIRST: u64 = 0xBF58_476D_1CE4_E5B9;

/// Multiplier of the second step of the [`split_mix`] mix.
const SPLIT_MIX_SECOND: u64 = 0x94D0_49BB_1331_11EB;

/// Shift of the first step of the [`split_mix`] mix.
const SPLIT_MIX_SHIFT_FIRST: u32 = 30;

/// Shift of the second step of the [`split_mix`] mix.
const SPLIT_MIX_SHIFT_SECOND: u32 = 27;

/// Shift of the last step of the [`split_mix`] mix.
const SPLIT_MIX_SHIFT_LAST: u32 = 31;

/// Bytes of one number of [`Xoshiro256`].
const WORD_BYTES: usize = size_of::<u64>();

/// One measured program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// A loop of 8 rounds in class 0 and of 512 in class 1, which a working
    /// measurement tells apart.
    PositiveControl,
    /// [`bittensor_timing::eql`] of two 32-byte arrays: equal in class 0, and
    /// different at the first byte and random after it in class 1.
    TimingSafeEql,
    /// [`bittensor_timing::select`] of two fixed 32-byte arrays, with the class as
    /// the choice.
    TimingSafeSelect,
    /// [`Ristretto255::mul_base`] of the scalar 1 in class 0, and of a
    /// random nonzero scalar in class 1.
    Ristretto255MulBase,
    /// [`Ristretto255::mul_base`] of the scalar 1 + 8 * 2^248 in class 0,
    /// and of a random nonzero scalar in class 1.
    Ristretto255MulBaseSparse,
    /// [`Point::mul_generator_affine`] of the scalar 1 in class 0, and of a
    /// random odd 32-byte integer reduced modulo n in class 1.
    Secp256k1MulGenerator,
    /// [`DecapsulationKey::decapsulate`] of an input whose blocks of 32 bytes are those of a valid
    /// ciphertext in class 0 and random in class 1, so that class 1 takes the implicit rejection.
    MlKem768Decaps,
    /// A program of the timelock crate.
    Timelock(TimelockRow),
}

/// One measured program of the timelock crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelockRow {
    /// [`Fr::reduce_be_into`] of 64 bytes of 0x11 in class 0, and of 64 random bytes in class 1.
    FrReduceBe,
    /// [`g2::mul_scalar_projective_secret`] of the generator by the scalar of 0x11 bytes in
    /// class 0, and by a random nonzero scalar in class 1.
    G2MulScalar,
    /// The comb product of the generator, as [`TimelockG2MulScalar`](Self::G2MulScalar).
    G2MulScalarComb,
    /// [`TimelockG2MulScalar`](Self::G2MulScalar) with the scalar 0 in class 0.
    G2MulScalarZero,
    /// [`TimelockG2MulScalar`](Self::G2MulScalar) with the scalar 1 in class 0.
    G2MulScalarOne,
    /// [`TimelockG2MulScalarComb`](Self::G2MulScalarComb) with the scalar 0 in class 0.
    G2MulScalarCombZero,
    /// [`TimelockG2MulScalarComb`](Self::G2MulScalarComb) with the scalar 1 in class 0.
    G2MulScalarCombOne,
    /// [`pairing::pair_secret`] of a fixed G1 point with the comb product of the generator by the
    /// scalar of [`TimelockG2MulScalarComb`](Self::G2MulScalarComb).
    PairSecret,
    /// [`aes_gcm::seal`] of 64 fixed bytes under a key of 0x55 bytes in class 0, and of random
    /// bytes in class 1.
    AesGcmSeal,
    /// The comb product of [`TimelockG2MulScalarComb`](Self::G2MulScalarComb) and its
    /// affine form.
    G2MulScalarCombAffine,
}

/// The inputs of the programs, kept between samples.
#[derive(Debug)]
pub struct Benchmark {
    /// Second operand of the equality row: a copy of `selected` in class 0,
    /// and random bytes that differ from it at the first byte in class 1.
    compared: [u8; INPUT_BYTES],
    /// Key and valid ciphertext of the decapsulation row, which its first `prepare` sets.
    decapsulation: Option<Decapsulation>,
    /// Input of the decapsulation row.
    decapsulation_input: [u8; kem::CIPHERTEXT_BYTES],
    /// Input that the selection row returns in class 0.
    other: [u8; INPUT_BYTES],
    /// Scalar of the base-point product rows, which the first `prepare` of
    /// one of them sets.
    scalar: Option<CanonicalScalar>,
    /// Scalar of the secp256k1 generator product row, which its first
    /// `prepare` sets.
    secp256k1_scalar: Option<Scalar>,
    /// Input that the selection row returns in class 1, and the fixed
    /// operand of the equality row.
    selected: [u8; INPUT_BYTES],
    /// Inputs, outputs and scratch of the timelock rows.
    timelock: Timelock,
}

/// The inputs, outputs and scratch of the timelock rows.
#[derive(Debug)]
struct Timelock {
    /// Input of the reduction row.
    fr_input: [u8; WIDE_INPUT_BYTES],
    /// Output of the reduction row.
    fr_output: Fr,
    /// Scratch of the reduction row.
    fr_scratch: FrReductionScratch,
    /// Scalar of the G2 rows and of the pairing row.
    g2_input: jacobian::CanonicalScalar,
    /// Output of the G2 rows.
    g2_output: g2::Projective,
    /// Scratch of the G2 rows.
    g2_scratch: ScalarScratch<Fp2>,
    /// The fixed G1 point of the pairing row, which its first `prepare` sets.
    pairing_g1: Option<g1::Point>,
    /// The G2 point of the pairing row, and the affine output of the comb affine row.
    pairing_g2: g2::Point,
    /// Scratch and output of the pairing row.
    pairing_scratch: pairing::SecretScratch,
    /// Key of the AES-GCM row.
    aes_key: [u8; INPUT_BYTES],
    /// Ciphertext of the AES-GCM row.
    aes_output: [u8; AES_GCM_MESSAGE_BYTES],
    /// Tag of the AES-GCM row.
    aes_tag: [u8; aes_gcm::TAG_BYTES],
    /// Scratch of the AES-GCM row.
    aes_scratch: aes_gcm::Scratch,
}

/// The fixed key of the decapsulation row and a valid ciphertext to it.
#[derive(Debug)]
struct Decapsulation {
    /// The key that FIPS 203 derives from seeds of 0x31 and 0x73 bytes.
    key: DecapsulationKey,
    /// The encapsulation to `key` under a seed of 0x42 bytes.
    ciphertext: [u8; kem::CIPHERTEXT_BYTES],
}

/// The xoshiro256++ generator, seeded through `SplitMix64`.
///
/// For one seed it draws a deterministic sequence of numbers, bytes and classes across runs.
#[derive(Debug, Clone)]
pub struct Xoshiro256 {
    /// The four words of the state.
    state: [u64; STATE_WORDS],
}

impl Row {
    /// Returns the name of the row, which names its file of samples.
    pub const fn name(self) -> &'static str {
        match self {
            Self::PositiveControl => "positive_control",
            Self::TimingSafeEql => "timing_safe_eql",
            Self::TimingSafeSelect => "timing_safe_select",
            Self::Ristretto255MulBase => "ristretto255_mul_base",
            Self::Ristretto255MulBaseSparse => "ristretto255_mul_base_sparse",
            Self::Secp256k1MulGenerator => "secp256k1_mul_generator",
            Self::MlKem768Decaps => "ml_kem_768_decaps",
            Self::Timelock(row) => row.name(),
        }
    }
}

impl TimelockRow {
    /// Returns the name of the row, which names its file of samples.
    pub const fn name(self) -> &'static str {
        match self {
            Self::FrReduceBe => "timelock_fr_reduce_be",
            Self::G2MulScalar => "timelock_g2_mul_scalar",
            Self::G2MulScalarComb => "timelock_g2_mul_scalar_comb",
            Self::G2MulScalarZero => "timelock_g2_mul_scalar_zero",
            Self::G2MulScalarOne => "timelock_g2_mul_scalar_one",
            Self::G2MulScalarCombZero => "timelock_g2_mul_scalar_comb_zero",
            Self::G2MulScalarCombOne => "timelock_g2_mul_scalar_comb_one",
            Self::PairSecret => "timelock_pair_secret",
            Self::AesGcmSeal => "timelock_aes_gcm_seal",
            Self::G2MulScalarCombAffine => "timelock_g2_mul_scalar_comb_affine",
        }
    }
}

impl Benchmark {
    /// The inputs before the first sample.
    pub const EMPTY: Self = Self {
        compared: [SELECTED_BYTE; INPUT_BYTES],
        decapsulation: None,
        decapsulation_input: [0; kem::CIPHERTEXT_BYTES],
        other: [OTHER_BYTE; INPUT_BYTES],
        scalar: None,
        secp256k1_scalar: None,
        selected: [SELECTED_BYTE; INPUT_BYTES],
        timelock: Timelock::EMPTY,
    };

    /// Sets up the input of `row` for a sample of `class`, drawing what it
    /// needs from `generator`.
    pub fn prepare(&mut self, row: Row, class: Choice, generator: &mut Xoshiro256) {
        match row {
            Row::PositiveControl | Row::TimingSafeSelect => {}
            Row::TimingSafeEql => {
                let mut variable = [0_u8; INPUT_BYTES];
                generator.fill(&mut variable);
                variable[0] = self.selected[0] ^ 1;
                self.compared = bittensor_timing::select(variable, self.selected, class);
            }
            Row::Ristretto255MulBase => self.scalar = Some(drawn_scalar(&ONE, class, generator)),
            Row::Ristretto255MulBaseSparse => {
                self.scalar = Some(drawn_scalar(&SPARSE, class, generator));
            }
            Row::Secp256k1MulGenerator => {
                let mut bytes = [0_u8; secp256k1::scalar::ENCODED_BYTES];
                generator.fill(&mut bytes);
                bytes[secp256k1::scalar::ENCODED_BYTES - 1] |= 1;
                let variable = Scalar::reduce(&bytes).encode();
                let selected = bittensor_timing::select(variable, SECP256K1_ONE, class);
                // reason: both encodings are canonical, so the reduction returns the selected one.
                self.secp256k1_scalar = Some(Scalar::reduce(&selected));
            }
            Row::MlKem768Decaps => {
                if self.decapsulation.is_none() {
                    self.decapsulation = Decapsulation::generate();
                }
                generator.fill(&mut self.decapsulation_input);
                let Some(decapsulation) = &self.decapsulation else { return };
                let (blocks, _) = self.decapsulation_input.as_chunks_mut::<INPUT_BYTES>();
                let (valid_blocks, _) = decapsulation.ciphertext.as_chunks::<INPUT_BYTES>();
                // reason: the input and the ciphertext have the same length.
                for (block, valid) in blocks.iter_mut().zip(valid_blocks) {
                    *block = bittensor_timing::select(*block, *valid, class);
                }
            }
            Row::Timelock(row) => self.timelock.prepare(row, &self.selected, class, generator),
        }
    }

    /// Runs the program of `row` once, on the input of `class`.
    pub fn run(&mut self, row: Row, class: Choice) {
        match row {
            Row::PositiveControl => {
                let rounds = if class.get() == 0 { SHORT_ROUNDS } else { LONG_ROUNDS };
                let mut value: u64 = 1;
                for index in 0..rounds {
                    value = value.wrapping_mul(GOLDEN_GAMMA).wrapping_add(index);
                }
                #[expect(
                    clippy::disallowed_methods,
                    reason = "the measured program must keep the optimizer from discarding its result"
                )]
                let _: u64 = hint::black_box(value);
            }
            Row::TimingSafeEql => {
                let equal = bittensor_timing::eql(&self.selected, &self.compared);
                #[expect(
                    clippy::disallowed_methods,
                    reason = "the measured program must keep the optimizer from discarding its result"
                )]
                let _: bool = hint::black_box(equal);
            }
            Row::TimingSafeSelect => {
                let value = bittensor_timing::select(self.selected, self.other, class);
                #[expect(
                    clippy::disallowed_methods,
                    reason = "the measured program must keep the optimizer from discarding its result"
                )]
                let _: [u8; INPUT_BYTES] = hint::black_box(value);
            }
            Row::Ristretto255MulBase | Row::Ristretto255MulBaseSparse => {
                let mut point = Ristretto255::IDENTITY;
                let made = self
                    .scalar
                    .as_ref()
                    .is_some_and(|scalar| Ristretto255::mul_base(scalar, &mut point));
                #[expect(
                    clippy::disallowed_methods,
                    reason = "the measured program must keep the optimizer from discarding its result"
                )]
                let _: (bool, Ristretto255) = hint::black_box((made, point));
            }
            Row::Secp256k1MulGenerator => {
                let point = self.secp256k1_scalar.as_ref().map(Point::mul_generator_affine);
                #[expect(
                    clippy::disallowed_methods,
                    reason = "the measured program must keep the optimizer from discarding its result"
                )]
                let _: Option<_> = hint::black_box(point);
            }
            Row::MlKem768Decaps => {
                let mut shared_secret = [0_u8; kem::SHARED_SECRET_BYTES];
                if let Some(decapsulation) = &self.decapsulation {
                    decapsulation.key.decapsulate(&self.decapsulation_input, &mut shared_secret);
                }
                #[expect(
                    clippy::disallowed_methods,
                    reason = "the measured program must keep the optimizer from discarding its result"
                )]
                let _: [u8; kem::SHARED_SECRET_BYTES] = hint::black_box(shared_secret);
            }
            Row::Timelock(row) => self.timelock.run(row),
        }
    }
}

impl Timelock {
    /// The inputs before the first sample.
    const EMPTY: Self = Self {
        fr_input: [BLS_FIXED_BYTE; WIDE_INPUT_BYTES],
        fr_output: Fr::ZERO,
        fr_scratch: FrReductionScratch::ZERO,
        g2_input: jacobian::CanonicalScalar::ZERO,
        g2_output: g2::Projective::INFINITY,
        g2_scratch: ScalarScratch::ZERO,
        pairing_g1: None,
        pairing_g2: g2::GENERATOR,
        pairing_scratch: pairing::SecretScratch::ZERO,
        aes_key: [SELECTED_BYTE; INPUT_BYTES],
        aes_output: [0; AES_GCM_MESSAGE_BYTES],
        aes_tag: [0; aes_gcm::TAG_BYTES],
        aes_scratch: aes_gcm::Scratch::EMPTY,
    };

    /// Sets up the input of `row` for a sample of `class`; `selected` is the key of the AES-GCM row
    /// in class 0.
    fn prepare(
        &mut self,
        row: TimelockRow,
        selected: &[u8; INPUT_BYTES],
        class: Choice,
        generator: &mut Xoshiro256,
    ) {
        match row {
            TimelockRow::FrReduceBe => {
                let mut variable = [0_u8; WIDE_INPUT_BYTES];
                generator.fill(&mut variable);
                self.fr_input =
                    bittensor_timing::select(variable, [BLS_FIXED_BYTE; WIDE_INPUT_BYTES], class);
            }
            TimelockRow::AesGcmSeal => {
                let mut variable = [0_u8; INPUT_BYTES];
                generator.fill(&mut variable);
                self.aes_key = bittensor_timing::select(variable, *selected, class);
            }
            TimelockRow::G2MulScalar
            | TimelockRow::G2MulScalarComb
            | TimelockRow::G2MulScalarZero
            | TimelockRow::G2MulScalarOne
            | TimelockRow::G2MulScalarCombZero
            | TimelockRow::G2MulScalarCombOne
            | TimelockRow::G2MulScalarCombAffine
            | TimelockRow::PairSecret => self.prepare_scalar(row, class, generator),
        }
    }

    /// Sets the scalar of a G2 row or of the pairing row for a sample of `class`: the fixed scalar
    /// of `row` in class 0, and a random nonzero canonical scalar below 2^255 in class 1. The
    /// pairing row also takes the comb product of the generator by it as its G2 point.
    fn prepare_scalar(&mut self, row: TimelockRow, class: Choice, generator: &mut Xoshiro256) {
        let variable = drawn_fr(generator);
        let fixed = match row {
            TimelockRow::G2MulScalarZero | TimelockRow::G2MulScalarCombZero => [0; field::FR_BYTES],
            TimelockRow::G2MulScalarOne | TimelockRow::G2MulScalarCombOne => ONE,
            TimelockRow::FrReduceBe
            | TimelockRow::G2MulScalar
            | TimelockRow::G2MulScalarComb
            | TimelockRow::PairSecret
            | TimelockRow::AesGcmSeal
            | TimelockRow::G2MulScalarCombAffine => [BLS_FIXED_BYTE; field::FR_BYTES],
        };
        let selected = bittensor_timing::select(variable, fixed, class);
        if let Ok(scalar) = Fr::decode(&selected) {
            self.g2_input.encode_from(&scalar);
        }
        if row == TimelockRow::PairSecret {
            if self.pairing_g1.is_none() {
                self.pairing_g1 = Some(*hash_to_g1::hash(PAIRING_MESSAGE, quicknet::DST).point());
            }
            g2::Projective::mul_scalar_projective_comb_secret(
                &g2::GENERATOR_COMB,
                &self.g2_input,
                &mut self.g2_scratch,
                &mut self.g2_output,
            );
            self.pairing_g2 = self.g2_output.affine();
        }
    }

    /// Runs the timelock program of `row` once in data-independent timing mode.
    fn run(&mut self, row: TimelockRow) {
        let _timing_guard = DataIndependentTiming::enable();
        match row {
            TimelockRow::FrReduceBe => {
                let reduced =
                    Fr::reduce_be_into(&self.fr_input, &mut self.fr_scratch, &mut self.fr_output);
                keep((reduced.is_ok(), &self.fr_output));
            }
            TimelockRow::G2MulScalar
            | TimelockRow::G2MulScalarZero
            | TimelockRow::G2MulScalarOne => {
                let multiplied = g2::mul_scalar_projective_secret(
                    &g2::SubgroupPoint::GENERATOR,
                    &self.g2_input,
                    &mut self.g2_scratch,
                    &mut self.g2_output,
                );
                keep((multiplied.is_ok(), &self.g2_output));
            }
            TimelockRow::G2MulScalarComb
            | TimelockRow::G2MulScalarCombZero
            | TimelockRow::G2MulScalarCombOne => {
                self.comb();
                keep(&self.g2_output);
            }
            TimelockRow::G2MulScalarCombAffine => {
                self.comb();
                let converted = g2::Projective::to_affine_secret(
                    &self.g2_output,
                    &mut self.g2_scratch,
                    &mut self.pairing_g2,
                );
                keep((converted.is_ok(), &self.pairing_g2));
            }
            TimelockRow::PairSecret => {
                let paired = self.pair();
                keep((paired, &self.pairing_scratch));
            }
            TimelockRow::AesGcmSeal => {
                self.seal();
                keep((&self.aes_output, &self.aes_tag));
            }
        }
    }

    /// Pairs the drawn G1 point with the G2 point, and returns whether the pairing succeeded.
    fn pair(&mut self) -> Option<bool> {
        let point = self.pairing_g1.as_ref()?;
        Some(pairing::pair_secret(point, &self.pairing_g2, &mut self.pairing_scratch).is_ok())
    }

    /// Seals the fixed message under the key into the AES-GCM output and tag.
    fn seal(&mut self) {
        let sealed = aes_gcm::seal(
            &[AES_GCM_MESSAGE_BYTE; AES_GCM_MESSAGE_BYTES],
            [AES_GCM_NONCE_BYTE; aes_gcm::NONCE_BYTES],
            &self.aes_key,
            &mut self.aes_scratch,
            &mut self.aes_output,
        );
        if let Ok(tag) = sealed {
            self.aes_tag = tag;
        }
    }

    /// Writes the comb product of the generator by the scalar into the G2 output.
    fn comb(&mut self) {
        g2::Projective::mul_scalar_projective_comb_secret(
            &g2::GENERATOR_COMB,
            &self.g2_input,
            &mut self.g2_scratch,
            &mut self.g2_output,
        );
    }
}

impl Decapsulation {
    /// The key and ciphertext for the decapsulation row, or `None` when the generated
    /// encapsulation key does not decode, which a unit test rules out.
    fn generate() -> Option<Self> {
        let mut key = DecapsulationKey::EMPTY;
        let mut encapsulation_key = [0_u8; kem::ENCAPSULATION_KEY_BYTES];
        key.generate(
            &[ML_KEM_KEY_BYTE; kem::SEED_BYTES],
            &[ML_KEM_REJECTION_BYTE; kem::SEED_BYTES],
            &mut encapsulation_key,
        );
        let mut scratch = Scratch::EMPTY;
        let mut ciphertext = [0_u8; kem::CIPHERTEXT_BYTES];
        let mut shared_secret = [0_u8; kem::SHARED_SECRET_BYTES];
        let encapsulated = kem::encapsulate(
            &encapsulation_key,
            &[ML_KEM_ENCAPSULATION_BYTE; kem::SEED_BYTES],
            &mut scratch,
            &mut ciphertext,
            &mut shared_secret,
        );
        encapsulated.ok().map(|()| Self { key, ciphertext })
    }
}

impl Xoshiro256 {
    /// A generator whose sequence `seed` fixes.
    pub const fn new(seed: u64) -> Self {
        let mut seed_state = seed;
        let first = split_mix(&mut seed_state);
        let second = split_mix(&mut seed_state);
        let third = split_mix(&mut seed_state);
        let fourth = split_mix(&mut seed_state);
        Self { state: [first, second, third, fourth] }
    }

    /// Returns the next number of the sequence.
    pub const fn draw(&mut self) -> u64 {
        let [mut first, mut second, mut third, mut fourth] = self.state;
        let result = first.wrapping_add(fourth).rotate_left(DRAW_ROTATION).wrapping_add(first);
        let shifted = second << STATE_SHIFT;
        third ^= first;
        fourth ^= second;
        second ^= third;
        first ^= fourth;
        third ^= shifted;
        fourth = fourth.rotate_left(STATE_ROTATION);
        self.state = [first, second, third, fourth];
        result
    }

    /// Returns a class: the lowest bit of the next number.
    pub const fn draw_class(&mut self) -> Choice {
        let [low, ..] = self.draw().to_le_bytes();
        Choice::from_low_bit(low)
    }

    /// Fills `buffer` with the bytes of the next numbers, little-endian.
    ///
    /// A buffer whose length is not a multiple of eight takes the low bytes
    /// of one more number and drops the rest.
    pub fn fill(&mut self, buffer: &mut [u8]) {
        let (words, rest) = buffer.as_chunks_mut::<WORD_BYTES>();
        for word in words {
            *word = self.draw().to_le_bytes();
        }
        if rest.is_empty() {
            return;
        }
        let last = self.draw().to_le_bytes();
        // reason: `rest` is shorter than one number on purpose: it takes the low bytes of the
        // last number and drops the others.
        for (byte, drawn) in rest.iter_mut().zip(last) {
            *byte = drawn;
        }
    }
}

/// Returns the scalar of a base-point product row for a sample of `class`:
/// `fixed` in class 0, and in class 1 a random scalar drawn as 64 bytes
/// reduced modulo L, 1 when the reduction is zero.
fn drawn_scalar(
    fixed: &[u8; scalar::ENCODED_BYTES],
    class: Choice,
    generator: &mut Xoshiro256,
) -> CanonicalScalar {
    let mut wide = [0_u8; scalar::WIDE_BYTES];
    generator.fill(&mut wide);
    let mut variable = *CanonicalScalar::from_wide_bytes(&wide).expose_secret();
    if variable == [0; scalar::ENCODED_BYTES] {
        variable = ONE;
    }
    let selected = bittensor_timing::select(variable, *fixed, class);
    let mut widened = [0_u8; scalar::WIDE_BYTES];
    // reason: a canonical scalar is the low half of its 64-byte form, which reduces to it.
    for (slot, byte) in widened.iter_mut().zip(selected) {
        *slot = byte;
    }
    CanonicalScalar::from_wide_bytes(&widened)
}

/// Keeps the optimizer from discarding `value`, a result of a measured program.
fn keep<T>(value: T) {
    #[expect(
        clippy::disallowed_methods,
        reason = "the measured program must keep the optimizer from discarding its result"
    )]
    let _: T = hint::black_box(value);
}

/// Returns a random nonzero canonical scalar below 2^255: 32 bytes with the top bit cleared,
/// drawn again until they decode to a nonzero element.
fn drawn_fr(generator: &mut Xoshiro256) -> [u8; field::FR_BYTES] {
    // Bound: each pass draws a uniform 255-bit integer and stops at the first nonzero canonical Fr.
    loop {
        let mut variable = [0_u8; field::FR_BYTES];
        generator.fill(&mut variable);
        variable[field::FR_BYTES - 1] &= SCALAR_TOP_MASK;
        if Fr::decode(&variable).is_ok_and(|scalar| !scalar.is_zero()) {
            return variable;
        }
    }
}

/// Returns the next number of the `SplitMix64` sequence of `state`, which
/// seeds the state of [`Xoshiro256`].
const fn split_mix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(GOLDEN_GAMMA);
    let mut mixed = *state;
    mixed = (mixed ^ (mixed >> SPLIT_MIX_SHIFT_FIRST)).wrapping_mul(SPLIT_MIX_FIRST);
    mixed = (mixed ^ (mixed >> SPLIT_MIX_SHIFT_SECOND)).wrapping_mul(SPLIT_MIX_SECOND);
    mixed ^ (mixed >> SPLIT_MIX_SHIFT_LAST)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_timelock::bls12_381::fp12;

    use super::*;

    /// The first six numbers of `Xoshiro256::new(0)` seeded via `SplitMix64`.
    const SEED_ZERO_SEQUENCE: [u64; 6] = [
        0x5317_5D61_490B_23DF,
        0x61DA_6F3D_C380_D507,
        0x5C0F_DF91_EC9A_7BFC,
        0x02EE_BF8C_3BBE_5E1A,
        0x7ECA_04EB_AF4A_5EEA,
        0x0543_C377_57F0_8D9A,
    ];

    /// The scalars 1 and 1 + 8 * 2^248 with their ristretto255 points, from libsodium.
    const LIBSODIUM_POINTS: [([u8; 32], [u8; 32]); 2] = [
        (
            ONE,
            [
                0xE2, 0xF2, 0xAE, 0x0A, 0x6A, 0xBC, 0x4E, 0x71, 0xA8, 0x84, 0xA9, 0x61, 0xC5, 0x00,
                0x51, 0x5F, 0x58, 0xE3, 0x0B, 0x6A, 0xA5, 0x82, 0xDD, 0x8D, 0xB6, 0xA6, 0x59, 0x45,
                0xE0, 0x8D, 0x2D, 0x76,
            ],
        ),
        (
            SPARSE,
            [
                0xE2, 0xDA, 0x44, 0xBB, 0xEE, 0xEE, 0x3A, 0x75, 0x50, 0x7C, 0x38, 0x44, 0x3D, 0xE7,
                0xD6, 0x3E, 0x05, 0x1B, 0x8D, 0xB3, 0x76, 0xAD, 0x58, 0xAC, 0x5D, 0x56, 0xF8, 0x7B,
                0x32, 0x33, 0x6A, 0x65,
            ],
        ),
    ];

    /// The compressed SEC1 encoding of the secp256k1 generator, from SEC 2.
    const SECP256K1_GENERATOR: [u8; 33] = [
        0x02, 0x79, 0xBE, 0x66, 0x7E, 0xF9, 0xDC, 0xBB, 0xAC, 0x55, 0xA0, 0x62, 0x95, 0xCE, 0x87,
        0x0B, 0x07, 0x02, 0x9B, 0xFC, 0xDB, 0x2D, 0xCE, 0x28, 0xD9, 0x59, 0xF2, 0x81, 0x5B, 0x16,
        0xF8, 0x17, 0x98,
    ];

    /// The timelock rows, in the order of [`ROWS`].
    const TIMELOCK_ROWS: [TimelockRow; 10] = [
        TimelockRow::FrReduceBe,
        TimelockRow::G2MulScalar,
        TimelockRow::G2MulScalarComb,
        TimelockRow::G2MulScalarZero,
        TimelockRow::G2MulScalarOne,
        TimelockRow::G2MulScalarCombZero,
        TimelockRow::G2MulScalarCombOne,
        TimelockRow::PairSecret,
        TimelockRow::AesGcmSeal,
        TimelockRow::G2MulScalarCombAffine,
    ];

    /// The secret input of a timelock row: the bytes that its two classes vary.
    fn secret_input(benchmark: &Benchmark, row: TimelockRow) -> Vec<u8> {
        let timelock = &benchmark.timelock;
        match row {
            TimelockRow::FrReduceBe => Vec::from(timelock.fr_input),
            TimelockRow::AesGcmSeal => Vec::from(timelock.aes_key),
            TimelockRow::G2MulScalar
            | TimelockRow::G2MulScalarComb
            | TimelockRow::G2MulScalarZero
            | TimelockRow::G2MulScalarOne
            | TimelockRow::G2MulScalarCombZero
            | TimelockRow::G2MulScalarCombOne
            | TimelockRow::PairSecret
            | TimelockRow::G2MulScalarCombAffine => Vec::from(*timelock.g2_input.expose_secret()),
        }
    }

    /// The output of a timelock row, encoded.
    fn output(benchmark: &Benchmark, row: TimelockRow) -> Vec<u8> {
        let timelock = &benchmark.timelock;
        match row {
            TimelockRow::FrReduceBe => Vec::from(timelock.fr_output.encode()),
            TimelockRow::AesGcmSeal => [timelock.aes_output.as_slice(), &timelock.aes_tag].concat(),
            TimelockRow::PairSecret => {
                let mut encoded = [0_u8; fp12::ARK_BYTES];
                let mut scratch = fp12::SecretScratch::ZERO;
                timelock.pairing_scratch.value().encode_ark(&mut scratch, &mut encoded);
                Vec::from(encoded)
            }
            TimelockRow::G2MulScalarCombAffine => {
                Vec::from(g2::encode_compressed(&timelock.pairing_g2))
            }
            TimelockRow::G2MulScalar
            | TimelockRow::G2MulScalarComb
            | TimelockRow::G2MulScalarZero
            | TimelockRow::G2MulScalarOne
            | TimelockRow::G2MulScalarCombZero
            | TimelockRow::G2MulScalarCombOne => {
                Vec::from(g2::encode_compressed(&timelock.g2_output.affine()))
            }
        }
    }

    #[test]
    fn draw_follows_the_seed_zero_sequence() {
        let mut generator = Xoshiro256::new(0);
        for (index, expected) in SEED_ZERO_SEQUENCE.into_iter().enumerate() {
            assert_eq!(generator.draw(), expected, "draw {index}");
        }
    }

    #[test]
    fn draw_class_takes_the_lowest_bit_of_each_number() {
        let mut generator = Xoshiro256::new(0);
        for (index, number) in SEED_ZERO_SEQUENCE.into_iter().enumerate() {
            let expected = u8::try_from(number & 1).unwrap();
            assert_eq!(generator.draw_class().get(), expected, "draw {index}");
        }
    }

    #[test]
    fn fill_cuts_the_last_number_to_the_buffer() {
        let mut generator = Xoshiro256::new(0);
        let mut buffer = [0_u8; 12];
        generator.fill(&mut buffer);
        let first = SEED_ZERO_SEQUENCE[0].to_le_bytes();
        let second = SEED_ZERO_SEQUENCE[1].to_le_bytes();
        assert_eq!(buffer[..8], first);
        assert_eq!(buffer[8..], second[..4]);
        assert_eq!(generator.draw(), SEED_ZERO_SEQUENCE[2]);
    }

    #[test]
    fn fill_draws_nothing_for_an_empty_buffer() {
        let mut generator = Xoshiro256::new(0);
        generator.fill(&mut []);
        assert_eq!(generator.draw(), SEED_ZERO_SEQUENCE[0]);
    }

    #[test]
    fn row_names_match_the_expected_rows() {
        let names: Vec<&str> = ROWS.iter().map(|row| row.name()).collect();
        assert_eq!(
            names,
            [
                "positive_control",
                "timing_safe_eql",
                "timing_safe_select",
                "ristretto255_mul_base",
                "ristretto255_mul_base_sparse",
                "secp256k1_mul_generator",
                "ml_kem_768_decaps",
                "timelock_fr_reduce_be",
                "timelock_g2_mul_scalar",
                "timelock_g2_mul_scalar_comb",
                "timelock_g2_mul_scalar_zero",
                "timelock_g2_mul_scalar_one",
                "timelock_g2_mul_scalar_comb_zero",
                "timelock_g2_mul_scalar_comb_one",
                "timelock_pair_secret",
                "timelock_aes_gcm_seal",
                "timelock_g2_mul_scalar_comb_affine",
            ]
        );
    }

    #[test]
    fn fixed_scalars_give_the_libsodium_points() {
        for (bytes, expected) in LIBSODIUM_POINTS {
            let scalar = CanonicalScalar::decode(&bytes).unwrap();
            let mut point = Ristretto255::IDENTITY;
            assert!(Ristretto255::mul_base(&scalar, &mut point));
            assert_eq!(point.encode(), expected);
        }
    }

    #[test]
    fn prepare_gives_the_fixed_scalar_in_class_0_and_another_in_class_1() {
        let mut generator = Xoshiro256::new(0x251);
        let mut benchmark = Benchmark::EMPTY;
        for (row, fixed) in
            [(Row::Ristretto255MulBase, ONE), (Row::Ristretto255MulBaseSparse, SPARSE)]
        {
            for _ in 0_u32..64 {
                benchmark.prepare(row, Choice::from_low_bit(0), &mut generator);
                let fixed_class = benchmark.scalar.as_ref().unwrap().expose_secret();
                assert_eq!(*fixed_class, fixed);
                benchmark.prepare(row, Choice::from_low_bit(1), &mut generator);
                let drawn_class = benchmark.scalar.as_ref().unwrap().expose_secret();
                assert_ne!(*drawn_class, fixed);
                assert!(CanonicalScalar::decode(drawn_class).is_some());
                let mut point = Ristretto255::IDENTITY;
                assert!(Ristretto255::mul_base(benchmark.scalar.as_ref().unwrap(), &mut point));
            }
        }
    }

    #[test]
    fn secp256k1_fixed_scalar_gives_the_generator() {
        let scalar = Scalar::decode(&SECP256K1_ONE).unwrap();
        assert_eq!(Point::mul_generator_affine(&scalar).to_compressed(), SECP256K1_GENERATOR);
    }

    #[test]
    fn secp256k1_prepare_gives_1_in_class_0_and_another_scalar_in_class_1() {
        let mut generator = Xoshiro256::new(0x251);
        let mut benchmark = Benchmark::EMPTY;
        for _ in 0_u32..64 {
            benchmark.prepare(Row::Secp256k1MulGenerator, Choice::from_low_bit(0), &mut generator);
            assert_eq!(benchmark.secp256k1_scalar.as_ref().unwrap().encode(), SECP256K1_ONE);
            benchmark.prepare(Row::Secp256k1MulGenerator, Choice::from_low_bit(1), &mut generator);
            let drawn = benchmark.secp256k1_scalar.as_ref().unwrap();
            assert_ne!(drawn.encode(), SECP256K1_ONE);
            assert!(!drawn.is_zero());
        }
    }

    #[test]
    fn secp256k1_prepare_reduces_the_drawn_odd_integer() {
        let mut generator = Xoshiro256::new(0);
        let mut benchmark = Benchmark::EMPTY;
        benchmark.prepare(Row::Secp256k1MulGenerator, Choice::from_low_bit(1), &mut generator);
        let mut expected = [0_u8; secp256k1::scalar::ENCODED_BYTES];
        let (words, _) = expected.as_chunks_mut::<WORD_BYTES>();
        // reason: the input holds the first four numbers of the sequence, little-endian.
        for (word, number) in words.iter_mut().zip(&SEED_ZERO_SEQUENCE[..4]) {
            *word = number.to_le_bytes();
        }
        expected[secp256k1::scalar::ENCODED_BYTES - 1] |= 1;
        let reduced = Scalar::reduce(&expected).encode();
        assert_eq!(benchmark.secp256k1_scalar.as_ref().unwrap().encode(), reduced);
        assert_eq!(generator.draw(), SEED_ZERO_SEQUENCE[4]);
    }

    #[test]
    fn prepare_makes_the_equality_classes_differ_at_the_first_byte() {
        for seed in 0..64 {
            let mut generator = Xoshiro256::new(seed);
            let mut benchmark = Benchmark::EMPTY;
            benchmark.prepare(Row::TimingSafeEql, Choice::from_low_bit(1), &mut generator);
            assert_ne!(benchmark.compared[0], benchmark.selected[0], "seed {seed}");
            benchmark.prepare(Row::TimingSafeEql, Choice::from_low_bit(0), &mut generator);
            assert_eq!(benchmark.compared, benchmark.selected, "seed {seed}");
        }
    }

    #[test]
    fn prepare_draws_one_input_for_the_equality_row_only() {
        let mut generator = Xoshiro256::new(0);
        let mut benchmark = Benchmark::EMPTY;
        benchmark.prepare(Row::PositiveControl, Choice::from_low_bit(1), &mut generator);
        benchmark.prepare(Row::TimingSafeSelect, Choice::from_low_bit(1), &mut generator);
        assert_eq!(generator.draw(), SEED_ZERO_SEQUENCE[0]);
        benchmark.prepare(Row::TimingSafeEql, Choice::from_low_bit(1), &mut generator);
        assert_eq!(generator.draw(), SEED_ZERO_SEQUENCE[5]);
        let mut expected = [0_u8; INPUT_BYTES];
        let (words, _) = expected.as_chunks_mut::<WORD_BYTES>();
        // reason: the input holds four numbers, and the four after the first drew it.
        for (word, number) in words.iter_mut().zip(&SEED_ZERO_SEQUENCE[1..5]) {
            *word = number.to_le_bytes();
        }
        expected[0] = SELECTED_BYTE ^ 1;
        assert_eq!(benchmark.compared, expected);
    }

    #[test]
    fn the_decapsulation_key_and_ciphertext_agree_with_the_public_operations() {
        let decapsulation = Decapsulation::generate().unwrap();
        let mut scratch = Scratch::EMPTY;
        let mut encapsulation_key = [0_u8; kem::ENCAPSULATION_KEY_BYTES];
        let mut decapsulation_key = [0_u8; kem::DECAPSULATION_KEY_BYTES];
        kem::keygen(
            &[ML_KEM_KEY_BYTE; kem::SEED_BYTES],
            &[ML_KEM_REJECTION_BYTE; kem::SEED_BYTES],
            &mut scratch,
            &mut encapsulation_key,
            &mut decapsulation_key,
        );
        let mut shared_secret = [0_u8; kem::SHARED_SECRET_BYTES];
        kem::decapsulate(
            &decapsulation_key,
            &decapsulation.ciphertext,
            &mut scratch,
            &mut shared_secret,
        )
        .unwrap();
        let mut direct = [0_u8; kem::SHARED_SECRET_BYTES];
        decapsulation.key.decapsulate(&decapsulation.ciphertext, &mut direct);
        assert_eq!(direct, shared_secret);
        let mut expected_ciphertext = [0_u8; kem::CIPHERTEXT_BYTES];
        let mut expected_secret = [0_u8; kem::SHARED_SECRET_BYTES];
        kem::encapsulate(
            &encapsulation_key,
            &[ML_KEM_ENCAPSULATION_BYTE; kem::SEED_BYTES],
            &mut scratch,
            &mut expected_ciphertext,
            &mut expected_secret,
        )
        .unwrap();
        assert_eq!(decapsulation.ciphertext, expected_ciphertext);
        assert_eq!(shared_secret, expected_secret);
    }

    #[test]
    fn prepare_takes_the_valid_ciphertext_in_class_0_and_rejects_in_class_1() {
        let mut generator = Xoshiro256::new(0x6B);
        let mut benchmark = Benchmark::EMPTY;
        benchmark.prepare(Row::MlKem768Decaps, Choice::from_low_bit(0), &mut generator);
        let decapsulation = benchmark.decapsulation.as_ref().unwrap();
        assert_eq!(benchmark.decapsulation_input, decapsulation.ciphertext);
        let mut valid = [0_u8; kem::SHARED_SECRET_BYTES];
        decapsulation.key.decapsulate(&benchmark.decapsulation_input, &mut valid);
        for _ in 0_u32..8 {
            benchmark.prepare(Row::MlKem768Decaps, Choice::from_low_bit(1), &mut generator);
            let fixed = benchmark.decapsulation.as_ref().unwrap();
            let (blocks, _) = benchmark.decapsulation_input.as_chunks::<INPUT_BYTES>();
            let (valid_blocks, _) = fixed.ciphertext.as_chunks::<INPUT_BYTES>();
            // reason: the input and the ciphertext have the same length.
            for (block, valid_block) in blocks.iter().zip(valid_blocks) {
                assert_ne!(block, valid_block);
            }
            let mut rejected = [0_u8; kem::SHARED_SECRET_BYTES];
            fixed.key.decapsulate(&benchmark.decapsulation_input, &mut rejected);
            assert_ne!(rejected, valid);
        }
    }

    #[test]
    fn prepare_draws_the_input_of_the_decapsulation_row_in_word_order() {
        let mut generator = Xoshiro256::new(0);
        let mut benchmark = Benchmark::EMPTY;
        benchmark.prepare(Row::MlKem768Decaps, Choice::from_low_bit(1), &mut generator);
        let (words, _) = benchmark.decapsulation_input.as_chunks::<WORD_BYTES>();
        let mut expected = Xoshiro256::new(0);
        for word in words {
            assert_eq!(*word, expected.draw().to_le_bytes());
        }
        assert_eq!(generator.draw(), expected.draw());
    }

    #[test]
    fn run_completes_every_row_in_both_classes() {
        let mut generator = Xoshiro256::new(0);
        let mut benchmark = Benchmark::EMPTY;
        for &row in ROWS {
            for bit in [0, 1] {
                let class = Choice::from_low_bit(bit);
                benchmark.prepare(row, class, &mut generator);
                benchmark.run(row, class);
            }
        }
        assert_eq!(benchmark.selected, [SELECTED_BYTE; INPUT_BYTES]);
        assert_eq!(benchmark.other, [OTHER_BYTE; INPUT_BYTES]);
    }

    #[test]
    fn timelock_classes_vary_valid_secrets_with_matched_public_inputs() {
        let mut generator = Xoshiro256::new(0x7E1);
        let mut benchmark = Benchmark::EMPTY;
        for row in TIMELOCK_ROWS {
            benchmark.prepare(Row::Timelock(row), Choice::from_low_bit(0), &mut generator);
            let fixed_input = secret_input(&benchmark, row);
            let expected_fixed = match row {
                TimelockRow::FrReduceBe => Vec::from([BLS_FIXED_BYTE; WIDE_INPUT_BYTES]),
                TimelockRow::AesGcmSeal => Vec::from([SELECTED_BYTE; INPUT_BYTES]),
                TimelockRow::G2MulScalarZero | TimelockRow::G2MulScalarCombZero => {
                    Vec::from([0; field::FR_BYTES])
                }
                TimelockRow::G2MulScalarOne | TimelockRow::G2MulScalarCombOne => Vec::from(ONE),
                TimelockRow::G2MulScalar
                | TimelockRow::G2MulScalarComb
                | TimelockRow::PairSecret
                | TimelockRow::G2MulScalarCombAffine => {
                    Vec::from([BLS_FIXED_BYTE; field::FR_BYTES])
                }
            };
            assert_eq!(fixed_input, expected_fixed, "{}", row.name());
            let fixed_point = benchmark.timelock.pairing_g2;
            benchmark.run(Row::Timelock(row), Choice::from_low_bit(0));
            let fixed_output = output(&benchmark, row);
            benchmark.prepare(Row::Timelock(row), Choice::from_low_bit(1), &mut generator);
            let drawn_input = secret_input(&benchmark, row);
            assert_ne!(drawn_input, fixed_input, "{}", row.name());
            if row == TimelockRow::PairSecret {
                assert!(!fixed_point.eql(&benchmark.timelock.pairing_g2));
            }
            benchmark.run(Row::Timelock(row), Choice::from_low_bit(1));
            assert_ne!(output(&benchmark, row), fixed_output, "{}", row.name());
        }
    }

    #[test]
    fn the_timelock_rows_compute_what_the_public_operations_compute() {
        let mut generator = Xoshiro256::new(0x7E2);
        let mut benchmark = Benchmark::EMPTY;
        for row in TIMELOCK_ROWS {
            benchmark.prepare(Row::Timelock(row), Choice::from_low_bit(1), &mut generator);
            benchmark.run(Row::Timelock(row), Choice::from_low_bit(1));
            let timelock = &benchmark.timelock;
            match row {
                TimelockRow::FrReduceBe => {
                    assert!(Fr::reduce_be(&timelock.fr_input).unwrap().eql(&timelock.fr_output));
                }
                TimelockRow::AesGcmSeal => {
                    let mut opened = [0_u8; AES_GCM_MESSAGE_BYTES];
                    let mut scratch = aes_gcm::Scratch::EMPTY;
                    aes_gcm::open(
                        &timelock.aes_output,
                        timelock.aes_tag,
                        [AES_GCM_NONCE_BYTE; aes_gcm::NONCE_BYTES],
                        &timelock.aes_key,
                        &mut scratch,
                        &mut opened,
                    )
                    .unwrap();
                    assert_eq!(opened, [AES_GCM_MESSAGE_BYTE; AES_GCM_MESSAGE_BYTES]);
                }
                TimelockRow::PairSecret => {
                    let expected = g2::Projective::from_affine(&g2::GENERATOR)
                        .mul_scalar(timelock.g2_input.expose_secret())
                        .affine();
                    assert!(expected.eql(&timelock.pairing_g2));
                }
                TimelockRow::G2MulScalarCombAffine => {
                    assert!(timelock.g2_output.affine().eql(&timelock.pairing_g2));
                }
                TimelockRow::G2MulScalar
                | TimelockRow::G2MulScalarComb
                | TimelockRow::G2MulScalarZero
                | TimelockRow::G2MulScalarOne
                | TimelockRow::G2MulScalarCombZero
                | TimelockRow::G2MulScalarCombOne => {
                    let expected = g2::Projective::from_affine(&g2::GENERATOR)
                        .mul_scalar(timelock.g2_input.expose_secret())
                        .affine();
                    assert!(expected.eql(&timelock.g2_output.affine()));
                }
            }
        }
    }

    #[test]
    fn a_drawn_g2_scalar_is_canonical_nonzero_and_below_2_to_the_255() {
        let mut generator = Xoshiro256::new(0x7E3);
        for _ in 0_u32..256 {
            let scalar = drawn_fr(&mut generator);
            assert_eq!(scalar[field::FR_BYTES - 1] & !SCALAR_TOP_MASK, 0);
            assert!(!Fr::decode(&scalar).unwrap().is_zero());
        }
    }
}
