//! The BIP-39 English word list and mnemonic exports.

use core::fmt;
use core::ptr::{self, NonNull};

use crypto::bip39::{self, EntropyError};
use crypto::sr25519;
use zeroize::Zeroizing;

use crate::admission;
use crate::crypto::sr25519::Sr25519MiniSecret;
use crate::range::{Extent, Separated};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// A half-open range of English word indices (`BittensorMetalBip39EnglishWordRange`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Bip39EnglishWordRange {
    /// The first index.
    pub first: u16,
    /// The index past the last.
    pub end: u16,
}

/// A secret 64-byte standard BIP-39 PBKDF2-HMAC-SHA-512 seed (`BittensorMetalBip39Seed`).
#[repr(C)]
pub struct Bip39Seed {
    /// The secret seed bytes.
    pub bytes: [u8; bip39::SEED_BYTES],
}

impl fmt::Debug for Bip39Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Bip39Seed(<redacted>)")
    }
}

const _: () = assert!(
    size_of::<Bip39EnglishWordRange>() == 2 * size_of::<u16>()
        && align_of::<Bip39EnglishWordRange>() == align_of::<u16>()
        && size_of::<Bip39Seed>() == bip39::SEED_BYTES
        && align_of::<Bip39Seed>() == 1,
    "BIP-39 carrier layouts"
);

/// Lends in `out_word` the English word at `index`, in static memory.
///
/// # Safety
///
/// `out_word`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_bip39_english_word(
    index: u16,
    output_word: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { english_word(index, output_word) })
}

/// [`bittensor_metal_crypto_bip39_english_word`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_bip39_english_word`].
unsafe fn english_word(index: u16, output_word: Option<NonNull<Slice>>) -> Result<(), Status> {
    let output = slice::aligned(output_word).map_err(Status::pointer)?;
    let Ok(word) = bip39::word(index) else { return Err(Status::InvalidArgument) };
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees it is valid for a
    // write.
    unsafe { admission::put(output, Slice::lent(word)) };
    Ok(())
}

/// Writes to `out_range` the indices of the English words that start with `prefix`, or the
/// empty range where `prefix` would sort.
///
/// # Safety
///
/// `prefix` describes readable caller memory; `out_range`, when not null and aligned, is valid
/// for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_bip39_english_prefix_range(
    prefix: Slice,
    out_range: Option<NonNull<Bip39EnglishWordRange>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { prefix_range(prefix, out_range) })
}

/// [`bittensor_metal_crypto_bip39_english_prefix_range`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_bip39_english_prefix_range`].
unsafe fn prefix_range(
    prefix: Slice,
    out_range: Option<NonNull<Bip39EnglishWordRange>>,
) -> Result<(), Status> {
    let output = slice::aligned(out_range).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees `prefix` is valid for the call.
    let letters = unsafe { admission::input(prefix) }?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [prefix.extent()])?;
    let range = bip39::prefix_range(letters).map_err(|_invalid| Status::InvalidArgument)?;
    // SAFETY: the pointer is admitted, aligned and separated from the prefix, and the caller
    // guarantees it is valid for a write.
    unsafe { admission::put(output, Bip39EnglishWordRange { first: range.first, end: range.end }) };
    Ok(())
}

/// Writes to `out_mini_secret` the Substrate mini-secret of `mnemonic` under `password`.
///
/// # Safety
///
/// `mnemonic` and `password` describe readable caller memory; `out_mini_secret`, when not null,
/// is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mini_secret_from_mnemonic(
    mnemonic: Slice,
    password: Slice,
    out_mini_secret: Option<NonNull<Sr25519MiniSecret>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { mini_secret_from_mnemonic(mnemonic, password, out_mini_secret) })
}

/// [`bittensor_metal_crypto_mini_secret_from_mnemonic`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mini_secret_from_mnemonic`].
unsafe fn mini_secret_from_mnemonic(
    mnemonic: Slice,
    password: Slice,
    out_mini_secret: Option<NonNull<Sr25519MiniSecret>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_mini_secret)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [mnemonic.extent(), password.extent()],
    )?;
    // SAFETY: the caller guarantees `mnemonic` is valid for the call.
    let phrase = unsafe { admission::input(mnemonic) }?;
    // SAFETY: the caller guarantees `password` is valid for the call.
    let salt = unsafe { admission::input(password) }?;
    let mut bytes = Zeroizing::new([0_u8; sr25519::MINI_SECRET_BYTES]);
    bip39::mnemonic_to_mini_secret(phrase, salt, &mut bytes)
        .map_err(|_malformed| Status::CryptoMalformed)?;
    // SAFETY: the pointer is admitted, separated from both inputs, needs no alignment, and the
    // caller guarantees it is valid for a write; `copy_bytes` avoids an un-zeroized stack copy.
    unsafe { admission::copy_bytes(output, &bytes) };
    Ok(())
}

/// Writes to `output_seed` the 64-byte standard BIP-39 seed of `mnemonic` under `passphrase`.
///
/// # Safety
///
/// `mnemonic` and `passphrase` describe readable caller memory; `output_seed`, when not null,
/// is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_bip39_standard_seed(
    mnemonic: Slice,
    passphrase: Slice,
    output_seed: Option<NonNull<Bip39Seed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { standard_seed(mnemonic, passphrase, output_seed) })
}

/// [`bittensor_metal_crypto_bip39_standard_seed`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_bip39_standard_seed`].
unsafe fn standard_seed(
    mnemonic: Slice,
    passphrase: Slice,
    output_seed: Option<NonNull<Bip39Seed>>,
) -> Result<(), Status> {
    let output = admission::admitted(output_seed)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [mnemonic.extent(), passphrase.extent()],
    )?;
    // SAFETY: the caller guarantees `mnemonic` is valid for the call.
    let phrase = unsafe { admission::input(mnemonic) }?;
    // SAFETY: the caller guarantees `passphrase` is valid for the call.
    let salt = unsafe { admission::input(passphrase) }?;
    let mut bytes = Zeroizing::new([0_u8; bip39::SEED_BYTES]);
    bip39::standard_seed(phrase, salt, &mut bytes).map_err(|_malformed| Status::CryptoMalformed)?;
    // SAFETY: `output` is admitted, separated from both inputs, needs no alignment, and is
    // written only on success; `copy_bytes` avoids an un-zeroized stack copy.
    unsafe { admission::copy_bytes(output, &bytes) };
    Ok(())
}

/// Writes the English mnemonic of `entropy` to the start of `out` and its length to
/// `out_written`; on a short `out` only `out_written` changes, to the length of the mnemonic.
///
/// # Safety
///
/// `entropy` describes readable caller memory and `out` writable caller memory; `out_written`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mnemonic_from_entropy(
    entropy: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { mnemonic_from_entropy(entropy, output, out_written) })
}

/// [`bittensor_metal_crypto_mnemonic_from_entropy`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mnemonic_from_entropy`].
unsafe fn mnemonic_from_entropy(
    entropy: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let written = admission::admitted(out_written)?;
    // SAFETY: the caller guarantees `entropy` is valid for the call.
    let secret = unsafe { admission::input(entropy) }?;
    let Separated { .. } =
        admission::separate([output.extent(), Extent::pointee(Some(written))], [entropy.extent()])?;
    let len = match bip39::entropy_to_mnemonic_with(secret, output.len, |offset, bytes| {
        if !bytes.is_empty() {
            // SAFETY: `separate` validated `output` as non-null, non-overflowing, and disjoint
            // from `entropy` and `written`; `entropy_to_mnemonic_with` checks `output.len` before
            // invoking this callback so `offset + bytes.len() <= output.len`.
            unsafe {
                ptr::copy_nonoverlapping(
                    bytes.as_ptr(),
                    output.ptr.wrapping_add(offset),
                    bytes.len(),
                );
            }
        }
    }) {
        Ok(len) => len,
        Err(EntropyError::InvalidLength) => return Err(Status::CryptoMalformed),
        Err(EntropyError::OutputTooSmall { required }) => {
            // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
            // guarantees it is valid for a write.
            unsafe { admission::put(written, required) };
            return Err(Status::OutputTooSmall);
        }
    };
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

/// Writes the entropy of the English `mnemonic` to the start of `out` and its length to
/// `out_written`; on a short `out` only `out_written` changes, to the length of the entropy.
///
/// # Safety
///
/// `mnemonic` describes readable caller memory and `out` writable caller memory; `out_written`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_entropy_from_mnemonic(
    mnemonic: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { entropy_from_mnemonic(mnemonic, output, out_written) })
}

/// [`bittensor_metal_crypto_entropy_from_mnemonic`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_entropy_from_mnemonic`].
unsafe fn entropy_from_mnemonic(
    mnemonic: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let written = admission::admitted(out_written)?;
    // SAFETY: the caller guarantees `mnemonic` is valid for the call.
    let phrase = unsafe { admission::input(mnemonic) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(written))],
        [mnemonic.extent()],
    )?;
    let Separated { .. } = separated;
    let mut entropy = Zeroizing::new([0_u8; bip39::MAX_ENTROPY_BYTES]);
    let len = bip39::mnemonic_to_entropy(phrase, &mut entropy)
        .map_err(|_malformed| Status::CryptoMalformed)?;
    if output.len < len {
        // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
        // guarantees it is valid for a write.
        unsafe { admission::put(written, len) };
        return Err(Status::OutputTooSmall);
    }
    if len != 0 {
        // SAFETY: `separate` admitted `out` disjoint from `mnemonic` and `written`, and
        // `out.len >= len`; `entropy` holds at least `len <= MAX_ENTROPY_BYTES` bytes.
        unsafe { ptr::copy_nonoverlapping(entropy.as_ptr(), output.ptr, len) };
    }
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use vectors::regression;

    use super::*;

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;

    const ABOUT: &[u8; 93] = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    fn lent_mut(bytes: &mut [u8]) -> MutSlice {
        MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
    }

    /// The root mini-secret of Substrate's development phrase, which is also its ed25519 seed,
    /// as the regression vectors record it.
    pub(crate) fn development_root() -> [u8; 32] {
        let id = "sr25519.dev_phrase_root";
        let row =
            regression::SURI.rows().find(|row| row.get("id").unwrap().as_str() == id).unwrap();
        row.get("seed").unwrap().parse_bytes::<32>().unwrap()
    }

    fn word(index: u16, output: &mut Slice) -> Status {
        // SAFETY: `out` is aligned and valid for a write.
        unsafe { bittensor_metal_crypto_bip39_english_word(index, Some(NonNull::from(output))) }
    }

    /// Whether a word slot lends the crate's word at `index`.
    fn lends(word_slot: Slice, index: u16) -> bool {
        let expected = bip39::word(index).unwrap();
        word_slot.ptr == expected.as_ptr() && word_slot.len == expected.len()
    }

    fn range_of(prefix: Slice, output: &mut Bip39EnglishWordRange) -> Status {
        // SAFETY: `prefix` is readable or rejected, and `out` is aligned and valid for a write.
        unsafe {
            bittensor_metal_crypto_bip39_english_prefix_range(prefix, Some(NonNull::from(output)))
        }
    }

    fn from_entropy(entropy: &[u8], output: &mut [u8], written: &mut usize) -> Status {
        // SAFETY: every buffer is valid, and they are distinct.
        unsafe {
            bittensor_metal_crypto_mnemonic_from_entropy(
                lent(entropy),
                lent_mut(output),
                Some(NonNull::from(written)),
            )
        }
    }

    fn to_entropy(mnemonic: &[u8], output: &mut [u8], written: &mut usize) -> Status {
        // SAFETY: every buffer is valid, and they are distinct.
        unsafe {
            bittensor_metal_crypto_entropy_from_mnemonic(
                lent(mnemonic),
                lent_mut(output),
                Some(NonNull::from(written)),
            )
        }
    }

    #[test]
    fn words_are_lent_from_the_list() {
        let mut slot = Slice::lent(b"unchanged");
        assert_eq!(word(0, &mut slot), Status::Ok);
        assert!(lends(slot, 0));
        assert_eq!(word(2047, &mut slot), Status::Ok);
        assert!(lends(slot, 2047));
        assert_eq!(word(2048, &mut slot), Status::InvalidArgument);
        assert!(lends(slot, 2047));
        // SAFETY: a null slot is rejected before any write.
        let missing = unsafe { bittensor_metal_crypto_bip39_english_word(0, None) };
        assert_eq!(missing, Status::InvalidArgument);
        let mut storage = [Slice::lent(b""); 2];
        let misaligned =
            NonNull::from(&mut storage).cast::<u8>().map_addr(|addr| addr.saturating_add(1));
        // SAFETY: a misaligned slot is rejected before any write.
        let shifted =
            unsafe { bittensor_metal_crypto_bip39_english_word(0, Some(misaligned.cast())) };
        assert_eq!(shifted, Status::MisalignedBuffer);
    }

    #[test]
    fn prefix_ranges_bound_the_matching_words() {
        let mut range = Bip39EnglishWordRange { first: 7, end: 9 };
        assert_eq!(range_of(Slice { ptr: ptr::null(), len: 0 }, &mut range), Status::Ok);
        assert_eq!(range, Bip39EnglishWordRange { first: 0, end: 2048 });
        assert_eq!(range_of(lent(b"abandon"), &mut range), Status::Ok);
        assert_eq!(range, Bip39EnglishWordRange { first: 0, end: 1 });
        assert_eq!(range_of(lent(b"A"), &mut range), Status::InvalidArgument);
        let missing = Slice { ptr: ptr::null(), len: 1 };
        assert_eq!(range_of(missing, &mut range), Status::InvalidArgument);
        assert_eq!(range, Bip39EnglishWordRange { first: 0, end: 1 });
        // SAFETY: a null output is rejected before any write.
        let unwritable =
            unsafe { bittensor_metal_crypto_bip39_english_prefix_range(lent(b"ab"), None) };
        assert_eq!(unwritable, Status::InvalidArgument);
        let mut ranges = [Bip39EnglishWordRange { first: 0, end: 0 }; 2];
        let misaligned =
            NonNull::from(&mut ranges).cast::<u8>().map_addr(|addr| addr.saturating_add(1));
        // SAFETY: a misaligned output is rejected before any write.
        let shifted = unsafe {
            bittensor_metal_crypto_bip39_english_prefix_range(lent(b"ab"), Some(misaligned.cast()))
        };
        assert_eq!(shifted, Status::MisalignedBuffer);
    }

    #[test]
    fn required_lengths_are_reported_exactly() {
        let mut short = [MARKER; 8];
        let mut written = 777;
        assert_eq!(from_entropy(&[0; 16], &mut short, &mut written), Status::OutputTooSmall);
        assert_eq!((written, short), (ABOUT.len(), [MARKER; 8]));
        written = 777;
        assert_eq!(to_entropy(ABOUT, &mut short, &mut written), Status::OutputTooSmall);
        assert_eq!((written, short), (16, [MARKER; 8]));

        let mut phrase = [MARKER; 128];
        assert_eq!(from_entropy(&[0; 16], &mut phrase, &mut written), Status::Ok);
        assert_eq!(phrase.get(..written), Some(&ABOUT[..]));
        let mut entropy = [MARKER; 32];
        assert_eq!(to_entropy(ABOUT, &mut entropy, &mut written), Status::Ok);
        assert_eq!((written, entropy.get(..16)), (16, Some(&[0; 16][..])));
        assert_eq!(entropy.get(16..), Some(&[MARKER; 16][..]));

        written = 777;
        assert_eq!(from_entropy(&[0; 15], &mut phrase, &mut written), Status::CryptoMalformed);
        assert_eq!(written, 777);
    }

    #[test]
    fn excess_words_and_overlength_input_are_malformed_before_publication() {
        let too_many = [&b"ability"[..]; 25].join(&b' ');
        let mut entropy = [MARKER; 32];
        let mut written = usize::MAX;
        assert_eq!(to_entropy(&too_many, &mut entropy, &mut written), Status::CryptoMalformed);
        assert_eq!(to_entropy(&[0; 216], &mut entropy, &mut written), Status::CryptoMalformed);
        assert_eq!((entropy, written), ([MARKER; 32], usize::MAX));

        let mut seed = Sr25519MiniSecret { bytes: [MARKER; 32] };
        let bad_checksum = [&b"abandon"[..]; 12].join(&b' ');
        // SAFETY: the inputs are readable and `seed` is valid for a write; they are distinct.
        let status = unsafe {
            bittensor_metal_crypto_mini_secret_from_mnemonic(
                lent(&bad_checksum),
                Slice { ptr: ptr::null(), len: 0 },
                Some(NonNull::from(&mut seed)),
            )
        };
        assert_eq!((status, seed.bytes), (Status::CryptoMalformed, [MARKER; 32]));
    }

    #[test]
    fn mini_secret_from_mnemonic_matches_the_vector() {
        let row = regression::MNEMONIC
            .rows()
            .find(|row| row.get("id").unwrap().as_str() == "dev.substrate_password");
        let row = row.unwrap();
        let mnemonic = row.get("mnemonic").unwrap().as_str().as_bytes();
        let password = row.get("password").unwrap().as_str().as_bytes();
        let mut seed = Sr25519MiniSecret { bytes: [MARKER; 32] };
        // SAFETY: the inputs are readable and `seed` is valid for a write; they are distinct.
        let status = unsafe {
            bittensor_metal_crypto_mini_secret_from_mnemonic(
                lent(mnemonic),
                lent(password),
                Some(NonNull::from(&mut seed)),
            )
        };
        let expected = row.get("expected").unwrap().parse_bytes::<32>().unwrap();
        assert_eq!((status, seed.bytes), (Status::Ok, expected));
    }

    #[test]
    fn mnemonic_from_entropy_rejects_overlap_and_keeps_the_output() {
        let mut storage = [MARKER; 256];
        let output = lent_mut(&mut storage);
        let entropy = Slice { ptr: output.ptr.cast_const().wrapping_add(240), len: 16 };
        let mut written = 777;
        // SAFETY: the entropy lies inside the output; the overlap is rejected before writes.
        let status = unsafe {
            bittensor_metal_crypto_mnemonic_from_entropy(
                entropy,
                output,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((status, written), (Status::OverlappingRanges, 777));
        assert_eq!(storage, [MARKER; 256]);
    }

    #[test]
    fn mnemonic_from_entropy_rejects_written_aliases() {
        let mut output = [MARKER; 128];
        let in_output =
            NonNull::from(&mut output).cast::<u8>().map_addr(|addr| addr.saturating_add(8));
        // SAFETY: the length slot lies inside the output; the overlap is rejected before writes.
        let status_1 = unsafe {
            bittensor_metal_crypto_mnemonic_from_entropy(
                lent(&[0; 16]),
                lent_mut(&mut output),
                Some(in_output.cast()),
            )
        };
        assert_eq!(status_1, Status::OverlappingRanges);
        assert_eq!(output, [MARKER; 128]);

        let mut entropy = [0_u8; 16];
        let in_entropy =
            NonNull::from(&mut entropy).cast::<u8>().map_addr(|addr| addr.saturating_add(4));
        // SAFETY: the length slot lies inside the entropy; the overlap is rejected before writes.
        let status_2 = unsafe {
            bittensor_metal_crypto_mnemonic_from_entropy(
                lent(&entropy),
                lent_mut(&mut output),
                Some(in_entropy.cast()),
            )
        };
        assert_eq!(status_2, Status::OverlappingRanges);
        assert_eq!((entropy, output), ([0; 16], [MARKER; 128]));

        let mut storage = [MARKER; 128];
        let slot = NonNull::from(&mut storage).cast::<usize>();
        // SAFETY: the length slot lies inside the output; the overlap is rejected before writes.
        let status_3 = unsafe {
            bittensor_metal_crypto_entropy_from_mnemonic(
                lent(ABOUT),
                lent_mut(&mut storage),
                Some(slot),
            )
        };
        assert_eq!(status_3, Status::OverlappingRanges);
        assert_eq!(storage, [MARKER; 128]);
    }

    #[test]
    fn entropy_from_mnemonic_rejects_overlap_and_keeps_the_output() {
        let mut storage = *ABOUT;
        let base = storage.as_mut_ptr();
        let mnemonic = Slice { ptr: base.cast_const(), len: ABOUT.len() };
        let mut written = 777;
        // SAFETY: the output is the mnemonic; the overlap is rejected before writes.
        let status = unsafe {
            bittensor_metal_crypto_entropy_from_mnemonic(
                mnemonic,
                MutSlice { ptr: base, len: 32 },
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((status, written), (Status::OverlappingRanges, 777));
        assert_eq!(&storage, ABOUT);
    }

    #[test]
    fn mini_secret_from_mnemonic_rejects_input_aliases() {
        let mut storage = *ABOUT;
        let in_mnemonic = NonNull::from(&mut storage).cast::<Sr25519MiniSecret>();
        let mnemonic = Slice { ptr: in_mnemonic.as_ptr().cast_const().cast(), len: ABOUT.len() };
        // SAFETY: the output lies inside the mnemonic; the overlap is rejected before writes.
        let status_1 = unsafe {
            bittensor_metal_crypto_mini_secret_from_mnemonic(mnemonic, lent(b""), Some(in_mnemonic))
        };
        assert_eq!(status_1, Status::OverlappingRanges);
        assert_eq!(&storage, ABOUT);

        let mut password = [MARKER; 32];
        let in_password = NonNull::from(&mut password).cast::<Sr25519MiniSecret>();
        let password_slice = Slice { ptr: in_password.as_ptr().cast_const().cast(), len: 32 };
        // SAFETY: the output is the password; the overlap is rejected before writes.
        let status_2 = unsafe {
            bittensor_metal_crypto_mini_secret_from_mnemonic(
                lent(ABOUT),
                password_slice,
                Some(in_password),
            )
        };
        assert_eq!((status_2, password), (Status::OverlappingRanges, [MARKER; 32]));
    }
}
