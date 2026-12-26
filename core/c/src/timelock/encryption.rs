//! The pulse verification, timelock encryption and timelock decryption exports.

use core::ptr::NonNull;

use timelock::ibe::memory::DecryptMemory as _;
use timelock::ibe::{self, DecryptError, EncryptError, Entropy};
use timelock::quicknet;
use zeroize::Zeroize as _;

use crate::admission;
use crate::range::Extent;
use crate::slice::{self, MutSlice, Scratch, Slice};
use crate::status::Status;
use crate::timelock::scratch::{self, LentEncryptScratch, LentPhases};
use crate::timelock::{
    DrandPublicKey, DrandPulse, DrandRandomness, DrandSignature, EncryptionEntropy,
};

/// The inputs of one encryption, as the export receives them.
#[derive(Clone, Copy)]
struct Encryption {
    /// The drand public key.
    public_key: Option<NonNull<DrandPublicKey>>,
    /// The message.
    plaintext: Slice,
    /// The round.
    round: u64,
    /// The caller's entropy.
    entropy: Option<NonNull<EncryptionEntropy>>,
    /// The working memory.
    scratch: Scratch,
}

/// The inputs of one decryption, as the export receives them.
#[derive(Clone, Copy)]
struct Decryption {
    /// The drand pulse.
    pulse: Option<NonNull<DrandPulse>>,
    /// The ciphertext.
    encoded_ciphertext: Slice,
    /// The working memory.
    scratch: Scratch,
}

/// Verifies the drand pulse of `round`: its signature under `public_key` and its randomness. The
/// scratch is wiped once the pulse is read.
///
/// # Safety
///
/// `public_key`, `signature` and `randomness`, when not null, are valid for a read; `scratch`
/// describes writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_pulse_verify(
    public_key: Option<NonNull<DrandPublicKey>>,
    signature: Option<NonNull<DrandSignature>>,
    round: u64,
    randomness: Option<NonNull<DrandRandomness>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { pulse_verify(public_key, signature, round, randomness, scratch) })
}

/// [`bittensor_metal_timelock_pulse_verify`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_pulse_verify`].
unsafe fn pulse_verify(
    public_key: Option<NonNull<DrandPublicKey>>,
    signature: Option<NonNull<DrandSignature>>,
    round: u64,
    randomness: Option<NonNull<DrandRandomness>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let signature = admission::admitted(signature)?;
    let randomness = admission::admitted(randomness)?;
    let start = scratch.admit::<{ scratch::PULSE_SCRATCH_BYTES }>(scratch::SCRATCH_ALIGNMENT)?;
    let separated = admission::separate(
        [scratch.extent()],
        [
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(signature)),
            Extent::pointee(Some(randomness)),
        ],
    )?;
    // SAFETY: the scratch is admitted and separated from every other buffer, and the caller
    // guarantees it is writable for the call.
    let mut phases = unsafe { LentPhases::new(start, separated) };
    // SAFETY: the pointer is admitted, the carrier needs no alignment, and the caller guarantees
    // the read; nothing writes it during the call.
    let DrandPublicKey { bytes: key } = unsafe { public_key.as_ref() };
    // SAFETY: as above.
    let DrandSignature { bytes: signature } = unsafe { signature.as_ref() };
    // SAFETY: as above.
    let DrandRandomness { bytes: randomness } = unsafe { randomness.as_ref() };
    let verified = quicknet::verify(key, signature, round, randomness, phases.pairing());
    phases.zeroize();
    match verified {
        Ok(_) => Ok(()),
        Err(failure) => Err(crate::timelock::verify_status(failure)),
    }
}

/// Encrypts `plaintext` to the quicknet round `round` under `public_key`.
///
/// The ciphertext of the caller's `entropy` goes to the start of `out` and its length to
/// `out_written`; on a short `out` only `out_written` changes, to the length of the ciphertext.
///
/// # Safety
///
/// `public_key` and `entropy`, when not null, are valid for a read; `plaintext` describes readable
/// caller memory; `scratch` and `out` describe writable caller memory; `out_written`, when not
/// null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_encrypt(
    public_key: Option<NonNull<DrandPublicKey>>,
    plaintext: Slice,
    round: u64,
    entropy: Option<NonNull<EncryptionEntropy>>,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encrypt(
            &Encryption { public_key, plaintext, round, entropy, scratch },
            output,
            output_written,
        )
    })
}

/// [`bittensor_metal_timelock_encrypt`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_encrypt`].
unsafe fn encrypt(
    call: &Encryption,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(call.public_key)?;
    let entropy = admission::admitted(call.entropy)?;
    let written = admission::admitted(out_written)?;
    // SAFETY: the caller guarantees `plaintext` is valid for the call.
    let plaintext = unsafe { admission::input(call.plaintext) }?;
    let _: Option<_> = output.extent().range().map_err(Status::extent)?;
    let start = call.scratch.admit::<{ scratch::SCRATCH_BYTES }>(scratch::SCRATCH_ALIGNMENT)?;
    let separated = admission::separate(
        [call.scratch.extent(), output.extent(), Extent::pointee(Some(written))],
        [
            Extent::pointee(Some(public_key)),
            call.plaintext.extent(),
            Extent::pointee(Some(entropy)),
        ],
    )?;
    // SAFETY: the scratch is admitted and separated from every other buffer, and the caller
    // guarantees it is writable for the call.
    let mut memory = unsafe { LentEncryptScratch::new(start, separated) };
    // SAFETY: the pointer is admitted, the carrier needs no alignment, and the caller guarantees
    // the read; nothing writes it during the call.
    let DrandPublicKey { bytes: key } = unsafe { public_key.as_ref() };
    // SAFETY: as above.
    let EncryptionEntropy { scalar_le, aes_key, nonce } = unsafe { entropy.as_ref() };
    let secrets = Entropy { scalar_le, aes_key, nonce };
    let len = match ibe::encrypt_with(
        key,
        plaintext,
        call.round,
        &secrets,
        output.len,
        |needed| {
            if output.len < needed {
                return None;
            }
            // SAFETY: `output` is separated from every other buffer, holds `needed` bytes, and
            // header sealing has already succeeded; zeroing initializes caller memory before
            // `&mut [u8]`.
            unsafe { admission::output_zeroed(output, needed, separated) }.ok()
        },
        &mut memory,
    ) {
        Ok(len) => len,
        Err(EncryptError::OutputTooSmall { required }) => {
            // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
            // guarantees it is valid for a write.
            unsafe { admission::put(written, required) };
            return Err(Status::OutputTooSmall);
        }
        Err(failure) => return Err(crate::timelock::encrypt_status(failure)),
    };
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

/// Decrypts `encoded_ciphertext` with the drand `pulse`.
///
/// The message goes to the start of `out` and its length to `out_written`; on a short `out` only
/// `out_written` changes, to the length of the message.
///
/// # Safety
///
/// `pulse`, when not null and aligned, is valid for a read; `encoded_ciphertext` describes
/// readable caller memory; `scratch` and `out` describe writable caller memory; `out_written`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_decrypt(
    pulse: Option<NonNull<DrandPulse>>,
    encoded_ciphertext: Slice,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        decrypt(&Decryption { pulse, encoded_ciphertext, scratch }, output, output_written)
    })
}

/// [`bittensor_metal_timelock_decrypt`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_decrypt`].
unsafe fn decrypt(
    call: &Decryption,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let pulse = slice::aligned(call.pulse).map_err(Status::pointer)?;
    let written = admission::admitted(out_written)?;
    // SAFETY: the caller guarantees `encoded_ciphertext` is valid for the call.
    let ciphertext = unsafe { admission::input(call.encoded_ciphertext) }?;
    let _: Option<_> = output.extent().range().map_err(Status::extent)?;
    let start =
        call.scratch.admit::<{ scratch::DECRYPT_SCRATCH_BYTES }>(scratch::SCRATCH_ALIGNMENT)?;
    let separated = admission::separate(
        [call.scratch.extent(), output.extent(), Extent::pointee(Some(written))],
        [Extent::pointee(Some(pulse)), call.encoded_ciphertext.extent()],
    )?;
    // SAFETY: the scratch is admitted and separated from every other buffer, and the caller
    // guarantees it is writable for the call.
    let mut phases = unsafe { LentPhases::new(start, separated) };
    // SAFETY: the pointer is admitted aligned, separated from every writable buffer, and the
    // caller guarantees the read; nothing writes it during the call.
    let DrandPulse {
        public_key: DrandPublicKey { bytes: key },
        signature: DrandSignature { bytes: signature },
        round,
        randomness: DrandRandomness { bytes: randomness },
    } = unsafe { pulse.as_ref() };
    let drand_pulse =
        ibe::Pulse { public_key: key, signature_bytes: signature, round: *round, randomness };
    let opened = ibe::decrypt_with(
        &drand_pulse,
        ciphertext,
        output.len,
        |needed| {
            if output.len < needed {
                return None;
            }
            // SAFETY: `output` is separated from every other buffer, holds `needed` bytes, and
            // authentication has already succeeded; zeroing initializes caller memory before
            // `&mut [u8]`.
            unsafe { admission::output_zeroed(output, needed, separated) }.ok()
        },
        &mut phases,
    );
    let len = match opened {
        Ok(len) => len,
        Err(DecryptError::OutputTooSmall { required }) => {
            // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
            // guarantees it is valid for a write.
            unsafe { admission::put(written, required) };
            return Err(Status::OutputTooSmall);
        }
        Err(failure) => return Err(crate::timelock::decrypt_status(failure)),
    };
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use timelock::bls12_381::group::g2;

    use super::*;

    mod completed;

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;
    const MARKER_WORD: u64 = u64::from_le_bytes([MARKER; 8]);
    const UNTOUCHED: usize = 0xA5A5;
    /// Words of caller memory: the encryption scratch, room to misalign it, and a tail.
    const STORAGE_WORDS: usize = scratch::SCRATCH_BYTES / 8 + 2;
    const OUT_BYTES: usize = 256;
    /// Knuth's MMIX linear congruential generator, which draws stale scratch contents.
    const LCG_MULTIPLIER: u64 = 6_364_136_223_846_793_005;
    const LCG_INCREMENT: u64 = 1_442_695_040_888_963_407;
    const ZERO_KEY: DrandPublicKey = DrandPublicKey { bytes: [0; g2::COMPRESSED_BYTES] };
    const INFINITY_KEY: DrandPublicKey = DrandPublicKey { bytes: infinity() };
    const SIGNATURE: DrandSignature = DrandSignature { bytes: [0; 48] };
    const RANDOMNESS: DrandRandomness = DrandRandomness { bytes: [0; 32] };
    /// A ciphertext of a 2-byte message whose U is the point at infinity, which decodes, so that
    /// every failure past it is fast enough for Miri: U, V, W, the body of the message, its tag
    /// and nonce, and the cipher suite.
    static TWO_BYTE_CIPHERTEXT: [u8; 246] = [
        0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x33,
        0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33,
        0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33,
        0x33, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44,
        0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44,
        0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x44, 0x2E, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x12, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x11, 0x11,
        0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x0C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22,
        0x22, 0x22, 0x22, 0x22, 0x22, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x41, 0x45,
        0x53, 0x5F, 0x47, 0x43, 0x4D, 0x5F,
    ];

    /// The memory of one call: scratch storage, the output and the written length.
    struct Buffers {
        storage: [u64; STORAGE_WORDS],
        output: [u8; OUT_BYTES],
        written: usize,
    }

    /// Pointers into one [`Buffers`], taken once so that no later borrow invalidates them.
    #[derive(Clone, Copy)]
    struct Pointers {
        storage: *mut u8,
        output: *mut u8,
        written: NonNull<usize>,
    }

    /// The writable buffers one call receives.
    #[derive(Clone, Copy)]
    struct Lent {
        scratch: Scratch,
        output: MutSlice,
        written: Option<NonNull<usize>>,
    }

    /// What one encryption encrypts, and to whom.
    struct Message<'call> {
        public_key: &'call [u8; g2::COMPRESSED_BYTES],
        plaintext: &'call [u8],
        round: u64,
    }

    /// One encryption that fails in the core.
    struct Failure {
        seed: u64,
        key: DrandPublicKey,
        entropy: EncryptionEntropy,
        round: u64,
        expected: Status,
    }

    /// One decryption that fails in the core.
    struct Rejection {
        seed: u64,
        key: DrandPublicKey,
        ciphertext: Slice,
        round: u64,
        expected: Status,
    }

    /// One pulse that fails in the core.
    struct Unpublished {
        seed: u64,
        key: DrandPublicKey,
        round: u64,
        expected: Status,
    }

    /// One decryption that admission rejects.
    struct Violation {
        ciphertext: Slice,
        call: Lent,
        expected: Status,
    }

    /// One pulse verification that admission rejects.
    struct Unverified {
        key: Option<NonNull<DrandPublicKey>>,
        scratch: Scratch,
        expected: Status,
    }

    impl Buffers {
        fn filled() -> Self {
            Self {
                storage: [MARKER_WORD; STORAGE_WORDS],
                output: [MARKER; OUT_BYTES],
                written: UNTOUCHED,
            }
        }

        /// Storage holding words drawn from `seed`, as a caller's stale memory.
        fn drawn(seed: u64) -> Self {
            let mut state = seed;
            let mut buffers = Self::filled();
            for word in &mut buffers.storage {
                state = state.wrapping_mul(LCG_MULTIPLIER).wrapping_add(LCG_INCREMENT);
                *word = state | 1;
            }
            buffers
        }

        fn pointers(&mut self) -> Pointers {
            Pointers {
                storage: self.storage.as_mut_ptr().cast(),
                output: self.output.as_mut_ptr(),
                written: NonNull::from(&mut self.written),
            }
        }

        /// Whether the first `len` bytes of storage hold `byte`, and the output and the written
        /// length are untouched.
        fn left(&self, len: usize, byte: u8) -> bool {
            let word = u64::from_le_bytes([byte; 8]);
            self.storage.iter().take(len / 8).all(|held| *held == word)
                && self.output.iter().all(|held| *held == MARKER)
                && self.written == UNTOUCHED
        }
    }

    impl Pointers {
        fn scratch(self, offset: usize, len: usize) -> Scratch {
            Scratch { ptr: self.storage.wrapping_add(offset), len }
        }

        fn lent(self, scratch_len: usize, out_len: usize) -> Lent {
            Lent {
                scratch: self.scratch(0, scratch_len),
                output: MutSlice { ptr: self.output, len: out_len },
                written: Some(self.written),
            }
        }
    }

    const fn infinity() -> [u8; g2::COMPRESSED_BYTES] {
        let mut bytes = [0; g2::COMPRESSED_BYTES];
        bytes[0] = 0xC0;
        bytes
    }

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    const fn entropy(scalar: u8, aes_key: u8) -> EncryptionEntropy {
        EncryptionEntropy { scalar_le: [scalar; 32], aes_key: [aes_key; 32], nonce: [0; 12] }
    }

    fn encrypt_with(message: &Message<'_>, entropy: &EncryptionEntropy, buffers: &Lent) -> Status {
        let Lent { scratch, output, written } = *buffers;
        let key = NonNull::from(message.public_key).cast::<DrandPublicKey>();
        // SAFETY: every carrier is valid or null, and the test chooses which buffers overlap.
        unsafe {
            bittensor_metal_timelock_encrypt(
                Some(key),
                lent(message.plaintext),
                message.round,
                Some(NonNull::from(entropy)),
                scratch,
                output,
                written,
            )
        }
    }

    fn message(key: &DrandPublicKey, round: u64) -> Message<'_> {
        Message { public_key: &key.bytes, plaintext: &[0x42, 0x43], round }
    }

    fn decrypt_with(key: &DrandPublicKey, round: u64, ciphertext: Slice, buffers: &Lent) -> Status {
        let Lent { scratch, output, written } = *buffers;
        let pulse =
            DrandPulse { public_key: *key, signature: SIGNATURE, round, randomness: RANDOMNESS };
        // SAFETY: every carrier is valid or null, and the test chooses which buffers overlap.
        unsafe {
            bittensor_metal_timelock_decrypt(
                Some(NonNull::from(&pulse)),
                ciphertext,
                scratch,
                output,
                written,
            )
        }
    }

    fn verify_with(key: Option<NonNull<DrandPublicKey>>, round: u64, scratch: Scratch) -> Status {
        // SAFETY: every carrier is valid or null, and the test chooses which buffers overlap.
        unsafe {
            bittensor_metal_timelock_pulse_verify(
                key,
                Some(NonNull::from(&SIGNATURE)),
                round,
                Some(NonNull::from(&RANDOMNESS)),
                scratch,
            )
        }
    }

    #[test]
    fn encryption_rejects_scratch_and_range_violations_before_mutation() {
        let mut buffers = Buffers::filled();
        let at = buffers.pointers();
        let lent = at.lent(scratch::SCRATCH_BYTES, OUT_BYTES);
        let zero = entropy(0, 0);
        let message = message(&ZERO_KEY, 1);
        let null = Scratch { ptr: ptr::null_mut(), len: scratch::SCRATCH_BYTES };
        let empty = Scratch { ptr: ptr::null_mut(), len: 0 };
        let aliased = MutSlice { ptr: at.storage, len: 1 };
        let cases = [
            (
                Lent {
                    scratch: at.scratch(0, scratch::SCRATCH_BYTES - 1),
                    output: lent.output,
                    written: lent.written,
                },
                Status::InsufficientScratch,
            ),
            (
                Lent {
                    scratch: at.scratch(1, scratch::SCRATCH_BYTES),
                    output: lent.output,
                    written: lent.written,
                },
                Status::MisalignedBuffer,
            ),
            (
                Lent { scratch: null, output: lent.output, written: lent.written },
                Status::InvalidArgument,
            ),
            (
                Lent { scratch: empty, output: lent.output, written: lent.written },
                Status::InsufficientScratch,
            ),
            (
                Lent { scratch: lent.scratch, output: aliased, written: lent.written },
                Status::OverlappingRanges,
            ),
            (
                Lent { scratch: lent.scratch, output: lent.output, written: None },
                Status::InvalidArgument,
            ),
        ];
        for (call, expected) in cases {
            assert_eq!(encrypt_with(&message, &zero, &call), expected);
        }
        assert!(buffers.left(STORAGE_WORDS * 8, MARKER));
    }

    #[test]
    fn encryption_rejects_null_carriers_and_an_unreadable_plaintext() {
        let mut buffers = Buffers::filled();
        let Lent { scratch, output, written } =
            buffers.pointers().lent(scratch::SCRATCH_BYTES, OUT_BYTES);
        let one = entropy(1, 1);
        let key = Some(NonNull::from(&ZERO_KEY));
        let plaintext = lent(&[1]);
        let unreadable = Slice { ptr: ptr::null(), len: 1 };
        let entropy = Some(NonNull::from(&one));
        // SAFETY: the null key is rejected before any read.
        let no_key = unsafe {
            bittensor_metal_timelock_encrypt(None, plaintext, 1, entropy, scratch, output, written)
        };
        // SAFETY: the null entropy is rejected before any read.
        let no_entropy = unsafe {
            bittensor_metal_timelock_encrypt(key, plaintext, 1, None, scratch, output, written)
        };
        // SAFETY: the null plaintext is rejected before any read.
        let no_plaintext = unsafe {
            bittensor_metal_timelock_encrypt(key, unreadable, 1, entropy, scratch, output, written)
        };
        assert_eq!([no_key, no_entropy, no_plaintext], [Status::InvalidArgument; 3]);
        assert!(buffers.left(STORAGE_WORDS * 8, MARKER));
    }

    #[test]
    fn encryption_erases_the_scratch_and_withholds_output_on_core_failures() {
        let failures = [
            Failure {
                seed: 1,
                key: ZERO_KEY,
                entropy: entropy(0, 1),
                round: 1,
                expected: Status::TimelockMalformed,
            },
            Failure {
                seed: 2,
                key: INFINITY_KEY,
                entropy: entropy(1, 1),
                round: 1,
                expected: Status::TimelockMalformed,
            },
            Failure {
                seed: 3,
                key: INFINITY_KEY,
                entropy: entropy(1, 1),
                round: 0,
                expected: Status::TimelockInvalidRound,
            },
            Failure {
                seed: 4,
                key: INFINITY_KEY,
                entropy: entropy(1, 0),
                round: 1,
                expected: Status::InvalidArgument,
            },
        ];
        for failure in failures {
            let mut buffers = Buffers::drawn(failure.seed);
            let call = buffers.pointers().lent(scratch::SCRATCH_BYTES, OUT_BYTES);
            let status =
                encrypt_with(&message(&failure.key, failure.round), &failure.entropy, &call);
            assert_eq!(status, failure.expected);
            assert!(buffers.left(scratch::SCRATCH_BYTES, 0));
        }
    }

    #[test]
    fn a_short_ciphertext_output_reports_the_exact_length() {
        let mut buffers = Buffers::drawn(7);
        let call = buffers.pointers().lent(scratch::SCRATCH_BYTES, 245);
        assert_eq!(
            encrypt_with(&message(&ZERO_KEY, 1), &entropy(1, 1), &call),
            Status::OutputTooSmall
        );
        assert_eq!(buffers.written, 246);
        buffers.written = UNTOUCHED;
        assert!(buffers.left(scratch::SCRATCH_BYTES, 0));
    }

    #[test]
    fn decryption_erases_the_scratch_and_withholds_output_on_core_failures() {
        let decodable = lent(&TWO_BYTE_CIPHERTEXT);
        let truncated = Slice { ptr: decodable.ptr, len: decodable.len - 1 };
        let rejections = [
            Rejection {
                seed: 11,
                key: ZERO_KEY,
                ciphertext: lent(&[0x80]),
                round: 1,
                expected: Status::TimelockMalformed,
            },
            Rejection {
                seed: 12,
                key: ZERO_KEY,
                ciphertext: decodable,
                round: 1,
                expected: Status::TimelockMalformed,
            },
            Rejection {
                seed: 13,
                key: ZERO_KEY,
                ciphertext: decodable,
                round: 0,
                expected: Status::TimelockInvalidRound,
            },
            Rejection {
                seed: 14,
                key: INFINITY_KEY,
                ciphertext: decodable,
                round: 1,
                expected: Status::TimelockMalformed,
            },
            Rejection {
                seed: 15,
                key: ZERO_KEY,
                ciphertext: truncated,
                round: 1,
                expected: Status::TimelockMalformed,
            },
        ];
        for rejection in rejections {
            let Rejection { seed, key, ciphertext, round, expected } = rejection;
            let mut buffers = Buffers::drawn(seed);
            let call = buffers.pointers().lent(scratch::DECRYPT_SCRATCH_BYTES, 64);
            assert_eq!(decrypt_with(&key, round, ciphertext, &call), expected);
            assert!(buffers.left(scratch::DECRYPT_SCRATCH_BYTES, 0));
        }
    }

    #[test]
    fn a_short_message_output_reports_the_exact_length() {
        let ciphertext = lent(&TWO_BYTE_CIPHERTEXT);
        let mut buffers = Buffers::drawn(21);
        let call = buffers.pointers().lent(scratch::DECRYPT_SCRATCH_BYTES, 1);
        assert_eq!(decrypt_with(&ZERO_KEY, 1, ciphertext, &call), Status::OutputTooSmall);
        assert_eq!(buffers.written, 2);
        buffers.written = UNTOUCHED;
        assert!(buffers.left(scratch::DECRYPT_SCRATCH_BYTES, 0));
    }

    #[test]
    fn decryption_rejects_scratch_and_range_violations_before_mutation() {
        let ciphertext = lent(&TWO_BYTE_CIPHERTEXT);
        let mut buffers = Buffers::filled();
        let at = buffers.pointers();
        let lent = at.lent(scratch::DECRYPT_SCRATCH_BYTES, 64);
        let reading_out = Slice { ptr: at.output.cast_const(), len: 8 };
        let tail = at.storage.wrapping_add(scratch::DECRYPT_SCRATCH_BYTES - 1).cast_const();
        let reading_scratch = Slice { ptr: tail, len: 1 };
        let short = Lent {
            scratch: at.scratch(0, scratch::DECRYPT_SCRATCH_BYTES - 1),
            output: lent.output,
            written: lent.written,
        };
        let misaligned = Lent {
            scratch: at.scratch(4, scratch::DECRYPT_SCRATCH_BYTES),
            output: lent.output,
            written: lent.written,
        };
        let violations = [
            Violation { ciphertext, call: short, expected: Status::InsufficientScratch },
            Violation { ciphertext, call: misaligned, expected: Status::MisalignedBuffer },
            Violation { ciphertext: reading_out, call: lent, expected: Status::OverlappingRanges },
            Violation {
                ciphertext: reading_scratch,
                call: lent,
                expected: Status::OverlappingRanges,
            },
        ];
        for violation in violations {
            let status = decrypt_with(&ZERO_KEY, 1, violation.ciphertext, &violation.call);
            assert_eq!(status, violation.expected);
        }
        assert!(buffers.left(STORAGE_WORDS * 8, MARKER));
    }

    #[test]
    fn pulse_verification_erases_the_scratch_once_admitted() {
        let malformed = Status::TimelockMalformed;
        let failures = [
            Unpublished { seed: 31, key: ZERO_KEY, round: 1000, expected: malformed },
            Unpublished { seed: 32, key: INFINITY_KEY, round: 1000, expected: malformed },
            Unpublished {
                seed: 33,
                key: ZERO_KEY,
                round: 0,
                expected: Status::TimelockInvalidRound,
            },
        ];
        for failure in failures {
            let Unpublished { seed, key, round, expected: status } = failure;
            let mut buffers = Buffers::drawn(seed);
            let scratch = buffers.pointers().scratch(0, scratch::PULSE_SCRATCH_BYTES);
            assert_eq!(status, verify_with(Some(NonNull::from(&key)), round, scratch));
            assert!(buffers.left(scratch::PULSE_SCRATCH_BYTES, 0));
            assert!(
                buffers
                    .storage
                    .iter()
                    .skip(scratch::PULSE_SCRATCH_BYTES / 8)
                    .all(|word| *word != 0)
            );
        }
    }

    #[test]
    fn pulse_verification_rejects_scratch_and_range_violations_before_mutation() {
        let mut buffers = Buffers::filled();
        let at = buffers.pointers();
        let key = Some(NonNull::from(&ZERO_KEY));
        let inside = NonNull::new(at.storage.wrapping_add(40).cast::<DrandPublicKey>());
        let whole = at.scratch(0, scratch::PULSE_SCRATCH_BYTES);
        let insufficient = Status::InsufficientScratch;
        let cases = [
            Unverified {
                key,
                scratch: at.scratch(0, scratch::PULSE_SCRATCH_BYTES - 1),
                expected: insufficient,
            },
            Unverified {
                key,
                scratch: at.scratch(0, scratch::PULSE_SCRATCH_BYTES - 8),
                expected: insufficient,
            },
            Unverified { key, scratch: at.scratch(0, 1), expected: insufficient },
            Unverified {
                key,
                scratch: at.scratch(2, scratch::PULSE_SCRATCH_BYTES),
                expected: Status::MisalignedBuffer,
            },
            Unverified { key: None, scratch: whole, expected: Status::InvalidArgument },
            Unverified { key: inside, scratch: whole, expected: Status::OverlappingRanges },
        ];
        for case in cases {
            assert_eq!(verify_with(case.key, 1000, case.scratch), case.expected);
        }
        assert!(buffers.left(STORAGE_WORDS * 8, MARKER));
    }
}
