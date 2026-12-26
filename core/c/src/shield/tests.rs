//! Tests of the Shield C exports.

extern crate alloc;

use alloc::vec;
use core::{mem, slice};

use super::*;

/// The byte a test fills the scratch with, to see that a call erases it.
const MARKER: u8 = 0xA5;

/// The byte a test fills an output with, to see which bytes a call writes.
const UNWRITTEN: u8 = 0xCC;

/// The plaintext the tests seal.
const PLAINTEXT: &[u8] = b"shielded extrinsic bytes";

/// A scratch the size and alignment of the Shield scratch.
#[repr(C, align(8))]
struct ScratchBytes {
    /// The bytes of the scratch.
    bytes: [u8; SHIELD_SCRATCH_BYTES],
}

const _: () = assert!(size_of::<ScratchBytes>() == SHIELD_SCRATCH_BYTES, "a scratch is its bytes");

impl ScratchBytes {
    /// A scratch filled with [`MARKER`].
    const MARKED: Self = Self { bytes: [MARKER; SHIELD_SCRATCH_BYTES] };

    /// The scratch a call borrows, filled with [`MARKER`] first.
    fn marked(&mut self) -> Scratch {
        self.bytes.fill(MARKER);
        self.lent()
    }

    /// The scratch a call borrows, as the previous call left it.
    const fn lent(&mut self) -> Scratch {
        Scratch { ptr: self.bytes.as_mut_ptr(), len: SHIELD_SCRATCH_BYTES }
    }

    /// Whether every byte of the scratch is zero.
    fn erased(&self) -> bool {
        self.bytes.iter().all(|&byte| byte == 0)
    }

    /// Whether the ML-KEM part of the scratch is zero and the shared secret after it still holds
    /// the marker, as a key operation that never derives a secret leaves it.
    fn kem_erased(&self) -> bool {
        let Some((kem, shared_secret)) = self.bytes.split_at_checked(size_of::<kem::Scratch>())
        else {
            return false;
        };
        kem.iter().all(|&byte| byte == 0) && shared_secret.iter().all(|&byte| byte == MARKER)
    }
}

/// The key pair derived from the deterministic test seed with halves 1 and 2.
fn key_pair(scratch: &mut ScratchBytes) -> (ShieldEncapsulationKey, ShieldDecapsulationKey) {
    let seed = ShieldKeygenSeed { key_seed: [1; 32], rejection_seed: [2; 32] };
    let mut encapsulation_key = ShieldEncapsulationKey { bytes: [0; kem::ENCAPSULATION_KEY_BYTES] };
    let mut decapsulation_key = ShieldDecapsulationKey { bytes: [0; kem::DECAPSULATION_KEY_BYTES] };
    // SAFETY: every argument addresses a value of its type that outlives the call.
    let status = unsafe {
        bittensor_metal_shield_keygen(
            Some(NonNull::from(&seed)),
            scratch.marked(),
            Some(NonNull::from(&mut encapsulation_key)),
            Some(NonNull::from(&mut decapsulation_key)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert!(scratch.kem_erased(), "keygen erases its ML-KEM scratch");
    (encapsulation_key, decapsulation_key)
}

/// Seals [`PLAINTEXT`] under `key` into `out`, and returns the status and the length written.
fn encrypt(
    key: &ShieldEncapsulationKey,
    scratch: &mut ScratchBytes,
    output: &mut [u8],
) -> (Status, usize) {
    let seed = ShieldEncryptSeed { encapsulation_seed: [3; 32], nonce: [4; aead::NONCE_BYTES] };
    let mut written = usize::MAX;
    // SAFETY: as in `key_pair`, and `out` is a buffer of its length.
    let status = unsafe {
        bittensor_metal_shield_encrypt(
            Some(NonNull::from(key)),
            Slice { ptr: PLAINTEXT.as_ptr(), len: PLAINTEXT.len() },
            Some(NonNull::from(&seed)),
            scratch.lent(),
            MutSlice { ptr: output.as_mut_ptr(), len: output.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    (status, written)
}

/// Opens `ciphertext` under `key` into `out`, `written` holding `before` first, and returns the
/// status and what `written` holds after.
fn unshield(
    key: &ShieldDecapsulationKey,
    ciphertext: &[u8],
    scratch: &mut ScratchBytes,
    output: &mut [u8],
    before: usize,
) -> (Status, usize) {
    let mut written = before;
    // SAFETY: as in `encrypt`.
    let status = unsafe {
        bittensor_metal_shield_unshield(
            Some(NonNull::from(key)),
            Slice { ptr: ciphertext.as_ptr(), len: ciphertext.len() },
            scratch.lent(),
            MutSlice { ptr: output.as_mut_ptr(), len: output.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    (status, written)
}

#[test]
fn keygen_validate_encrypt_and_unshield_round_trip_and_erase_the_scratch() {
    let mut scratch = ScratchBytes::MARKED;
    let (encapsulation_key, decapsulation_key) = key_pair(&mut scratch);
    // SAFETY: as in `key_pair`.
    let encapsulation_valid = unsafe {
        bittensor_metal_shield_encapsulation_key_validate(
            Some(NonNull::from(&encapsulation_key)),
            scratch.marked(),
        )
    };
    assert_eq!(encapsulation_valid, Status::Ok);
    assert!(scratch.kem_erased());
    // SAFETY: as in `key_pair`.
    let decapsulation_valid = unsafe {
        bittensor_metal_shield_decapsulation_key_validate(
            Some(NonNull::from(&decapsulation_key)),
            scratch.marked(),
        )
    };
    assert_eq!(decapsulation_valid, Status::Ok);
    assert!(scratch.kem_erased());

    let mut size = 0;
    // SAFETY: `size` outlives the call.
    let sized = unsafe {
        bittensor_metal_shield_ciphertext_size(PLAINTEXT.len(), Some(NonNull::from(&mut size)))
    };
    assert_eq!(sized, Status::Ok);
    assert_eq!(ciphertext::encoded_len(PLAINTEXT.len()), Ok(size));

    let mut sealed = vec![UNWRITTEN; size];
    assert_eq!(encrypt(&encapsulation_key, &mut scratch, &mut sealed), (Status::Ok, size));
    assert!(scratch.erased());
    let mut opened = vec![UNWRITTEN; size];
    let (status, written) = unshield(&decapsulation_key, &sealed, &mut scratch, &mut opened, 0);
    assert_eq!(status, Status::Ok);
    assert_eq!(opened.get(..written), Some(PLAINTEXT));
    assert!(scratch.erased());

    let mut short = [UNWRITTEN; 1];
    let short_open = unshield(&decapsulation_key, &sealed, &mut scratch, &mut short, 0);
    assert_eq!(short_open, (Status::OutputTooSmall, PLAINTEXT.len()));
    assert_eq!(short, [UNWRITTEN]);
    assert!(scratch.erased());
    let short_seal = encrypt(&encapsulation_key, &mut scratch, &mut short);
    assert_eq!(short_seal, (Status::OutputTooSmall, size));
    assert_eq!(short, [UNWRITTEN]);
    assert!(scratch.erased());
}

#[test]
fn key_and_ciphertext_failures_are_named_and_withhold_output() {
    let mut scratch = ScratchBytes::MARKED;
    let (mut encapsulation_key, mut decapsulation_key) = key_pair(&mut scratch);
    encapsulation_key.bytes.fill(0xFF);
    // SAFETY: as in `key_pair`.
    let encapsulation_invalid = unsafe {
        bittensor_metal_shield_encapsulation_key_validate(
            Some(NonNull::from(&encapsulation_key)),
            scratch.marked(),
        )
    };
    assert_eq!(encapsulation_invalid, Status::ShieldInvalidKey);
    assert!(scratch.kem_erased());

    let hash = kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET + kem::ENCAPSULATION_KEY_BYTES;
    if let Some(byte) = decapsulation_key.bytes.get_mut(hash) {
        *byte ^= 1;
    }
    // SAFETY: as in `key_pair`.
    let decapsulation_invalid = unsafe {
        bittensor_metal_shield_decapsulation_key_validate(
            Some(NonNull::from(&decapsulation_key)),
            scratch.marked(),
        )
    };
    assert_eq!(decapsulation_invalid, Status::ShieldInvalidKey);
    assert!(scratch.kem_erased());

    let mut output = [UNWRITTEN; 64];
    let truncated = [0_u8; 15];
    let malformed = unshield(&decapsulation_key, &truncated, &mut scratch, &mut output, 0xA5A5);
    assert_eq!(malformed, (Status::ShieldCiphertextMalformed, 0xA5A5));
    assert_eq!(output, [UNWRITTEN; 64]);
    assert!(scratch.kem_erased());
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn shield_exports_accept_uninit_scratch_and_outputs() {
    let mut raw_scratch = [mem::MaybeUninit::<u64>::uninit(); SHIELD_SCRATCH_BYTES / 8];
    let scratch = Scratch { ptr: raw_scratch.as_mut_ptr().cast(), len: SHIELD_SCRATCH_BYTES };
    let mut raw_ek = mem::MaybeUninit::<ShieldEncapsulationKey>::uninit();
    let mut raw_dk = mem::MaybeUninit::<ShieldDecapsulationKey>::uninit();
    let keygen_seed = ShieldKeygenSeed { key_seed: [0x11; 32], rejection_seed: [0x12; 32] };
    // SAFETY: uninitialized key and scratch buffers are separated from `keygen_seed`.
    let generated = unsafe {
        bittensor_metal_shield_keygen(
            Some(NonNull::from(&keygen_seed)),
            scratch,
            NonNull::new(raw_ek.as_mut_ptr()),
            NonNull::new(raw_dk.as_mut_ptr()),
        )
    };
    assert_eq!(generated, Status::Ok);
    // SAFETY: `bittensor_metal_shield_keygen` initialized both keys on `Ok`.
    let ek = unsafe { raw_ek.assume_init() };
    // SAFETY: as above.
    let dk = unsafe { raw_dk.assume_init() };

    let size = ciphertext::encoded_len(PLAINTEXT.len()).unwrap();
    let mut raw_ct = vec![mem::MaybeUninit::<u8>::uninit(); size];
    let mut written = 0_usize;
    let enc_seed = ShieldEncryptSeed { encapsulation_seed: [0x22; 32], nonce: [0x33; 24] };
    let mut raw_enc_scratch = [mem::MaybeUninit::<u64>::uninit(); SHIELD_SCRATCH_BYTES / 8];
    let enc_scratch =
        Scratch { ptr: raw_enc_scratch.as_mut_ptr().cast(), len: SHIELD_SCRATCH_BYTES };
    // SAFETY: uninitialized ciphertext and scratch buffers are separated from all inputs.
    let encrypted = unsafe {
        bittensor_metal_shield_encrypt(
            Some(NonNull::from(&ek)),
            Slice { ptr: PLAINTEXT.as_ptr(), len: PLAINTEXT.len() },
            Some(NonNull::from(&enc_seed)),
            enc_scratch,
            MutSlice { ptr: raw_ct.as_mut_ptr().cast(), len: raw_ct.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((encrypted, written), (Status::Ok, size));
    // SAFETY: `written` bytes were initialized by `bittensor_metal_shield_encrypt`.
    let ct = unsafe { slice::from_raw_parts(raw_ct.as_ptr().cast::<u8>(), written) };

    let mut raw_pt = vec![mem::MaybeUninit::<u8>::uninit(); PLAINTEXT.len()];
    let mut opened_len = 0_usize;
    let mut raw_dec_scratch = [mem::MaybeUninit::<u64>::uninit(); SHIELD_SCRATCH_BYTES / 8];
    let dec_scratch =
        Scratch { ptr: raw_dec_scratch.as_mut_ptr().cast(), len: SHIELD_SCRATCH_BYTES };
    // SAFETY: uninitialized plaintext and scratch buffers are separated from `dk` and `ct`.
    let opened = unsafe {
        bittensor_metal_shield_unshield(
            Some(NonNull::from(&dk)),
            Slice { ptr: ct.as_ptr(), len: ct.len() },
            dec_scratch,
            MutSlice { ptr: raw_pt.as_mut_ptr().cast(), len: raw_pt.len() },
            Some(NonNull::from(&mut opened_len)),
        )
    };
    assert_eq!((opened, opened_len), (Status::Ok, PLAINTEXT.len()));
    // SAFETY: `opened_len` bytes were initialized by `bittensor_metal_shield_unshield`.
    let opened_bytes = unsafe { slice::from_raw_parts(raw_pt.as_ptr().cast::<u8>(), opened_len) };
    assert_eq!(opened_bytes, PLAINTEXT);
}

#[test]
fn shield_encrypt_invalid_key_and_unshield_bad_tag_preserve_output() {
    let mut scratch = ScratchBytes::MARKED;
    let (mut invalid_ek, dk) = key_pair(&mut scratch);
    let size = ciphertext::encoded_len(PLAINTEXT.len()).unwrap();
    let mut valid_ct = vec![UNWRITTEN; size];
    assert_eq!(encrypt(&invalid_ek, &mut scratch, &mut valid_ct), (Status::Ok, size));

    invalid_ek.bytes.fill(0xFF);
    let mut short = [UNWRITTEN; 1];
    assert_eq!(encrypt(&invalid_ek, &mut scratch, &mut short), (Status::OutputTooSmall, size));
    assert_eq!(short, [UNWRITTEN]);

    let mut full = vec![UNWRITTEN; size];
    assert_eq!(
        encrypt(&invalid_ek, &mut scratch, &mut full),
        (Status::ShieldInvalidKey, usize::MAX)
    );
    assert_eq!(full, vec![UNWRITTEN; size]);

    let mut tampered = valid_ct;
    if let Some(last) = tampered.last_mut() {
        *last ^= 1;
    }
    let mut opened = vec![UNWRITTEN; PLAINTEXT.len()];
    assert_eq!(
        unshield(&dk, &tampered, &mut scratch, &mut opened, 0xA5A5),
        (Status::ShieldAuthenticationFailed, 0xA5A5)
    );
    assert_eq!(opened, vec![UNWRITTEN; PLAINTEXT.len()]);
}
