//! Merlin transcripts: labeled messages framed by their 32-bit length over STROBE-128, and the
//! challenges and witness-keyed outputs drawn from them.
//!
//! Spec: the Merlin transcript protocol, version 1.0. A message, challenge or witness longer than
//! `u32::MAX` bytes cannot be framed; the slice operations reject it, and the operations on arrays
//! take lengths a compile-time assertion bounds.

use core::error::Error;
use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::cast;
use crate::strobe::{Segment, Strobe};

/// The STROBE customization of every Merlin transcript.
const PROTOCOL: &[u8] = b"Merlin v1.0";

/// The label of the protocol name a transcript starts with.
const DOMAIN_SEPARATOR: &[u8] = b"dom-sep";

/// Bytes of a framed length.
const FRAME_BYTES: usize = 4;

/// The largest length a frame holds.
const MAX_FRAMED_BYTES: usize = 0xFFFF_FFFF;

/// Reasons a message, challenge or witness cannot be framed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthError {
    /// The length exceeds `u32::MAX` bytes.
    TooLong,
}

impl fmt::Display for LengthError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::TooLong => f.write_str("Merlin transcript item exceeds u32::MAX bytes"),
        }
    }
}

impl Error for LengthError {}

/// A Merlin transcript. Messages may be secret, so the state is wiped on drop; a transcript is
/// started and copied in its place, never moved out of it.
#[clippy::has_significant_drop]
pub struct Transcript {
    /// The STROBE state.
    strobe: Strobe,
}

impl Transcript {
    /// A transcript that holds nothing yet, to be started in its place.
    pub const EMPTY: Self = Self { strobe: Strobe::EMPTY };

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Starts, in place, the transcript of the protocol named `label`.
    pub fn start<const N: usize>(&mut self, label: &[u8; N]) {
        self.strobe.start(PROTOCOL);
        self.append_array(DOMAIN_SEPARATOR, label);
    }

    /// Copies `source` into this transcript, in place: the copy from which a witness-keyed output
    /// is built while the source goes on.
    pub const fn assign(&mut self, source: &Self) {
        self.strobe.assign(&source.strobe);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Commits `message` under `label`.
    pub fn append_message(&mut self, label: &[u8], message: &[u8]) -> Result<(), LengthError> {
        let frame = frame(message.len())?;
        self.append_framed(label, frame, message);
        Ok(())
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Commits the array `message` under `label`.
    pub fn append_array<const N: usize>(&mut self, label: &[u8], message: &[u8; N]) {
        self.append_framed(label, array_frame::<N>(), message);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Fills `output` with the challenge labeled `label`.
    pub fn challenge_bytes(&mut self, label: &[u8], output: &mut [u8]) -> Result<(), LengthError> {
        let frame = frame(output.len())?;
        self.challenge_framed(label, frame, output);
        Ok(())
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Fills the array `output` with the challenge labeled `label`.
    pub fn challenge_array<const N: usize>(&mut self, label: &[u8], output: &mut [u8; N]) {
        self.challenge_framed(label, array_frame::<N>(), output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Rekeys a transcript copied by [`Transcript::assign`] with the secret `witness` under
    /// `label`.
    pub fn rekey_with_witness_array<const N: usize>(&mut self, label: &[u8], witness: &[u8; N]) {
        self.strobe.meta_ad(label, Segment::Start);
        self.strobe.meta_ad(&array_frame::<N>(), Segment::More);
        self.strobe.key(witness);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Ends the rekeying of a transcript copied by [`Transcript::assign`] with the caller's
    /// `entropy` under `label`.
    pub fn finalize_rng(&mut self, label: &[u8], entropy: &[u8]) {
        self.strobe.meta_ad(label, Segment::Start);
        self.strobe.key(entropy);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Fills the array `output` from a finalized witness-keyed transcript.
    pub fn fill_array<const N: usize>(&mut self, output: &mut [u8; N]) {
        self.strobe.meta_ad(&array_frame::<N>(), Segment::Start);
        self.strobe.prf(output);
    }

    /// Commits `message`, whose frame is `frame`, under `label`.
    // reason: one out-of-line body for every message; the Cortex-M33 `keys` signing closure
    // measured 48,952 bytes of .text with it and 49,652 without.
    #[inline(never)]
    fn append_framed(&mut self, label: &[u8], frame: [u8; FRAME_BYTES], message: &[u8]) {
        self.strobe.meta_ad(label, Segment::Start);
        self.strobe.meta_ad(&frame, Segment::More);
        self.strobe.ad(message);
    }

    /// Fills `output`, whose frame is `frame`, with the challenge labeled `label`.
    // reason: one out-of-line body for every challenge; the Cortex-M33 `keys` signing closure
    // measured 48,952 bytes of .text with it and 48,972 without.
    #[inline(never)]
    fn challenge_framed(&mut self, label: &[u8], frame: [u8; FRAME_BYTES], output: &mut [u8]) {
        self.strobe.meta_ad(label, Segment::Start);
        self.strobe.meta_ad(&frame, Segment::More);
        self.strobe.prf(output);
    }
}

impl Zeroize for Transcript {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.strobe.zeroize();
    }
}

impl Drop for Transcript {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Transcript {}

impl fmt::Debug for Transcript {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Transcript(<redacted>)")
    }
}

/// The frame of a length: its 32-bit little-endian bytes.
fn frame(len: usize) -> Result<[u8; FRAME_BYTES], LengthError> {
    let Ok(framed) = u32::try_from(len) else { return Err(LengthError::TooLong) };
    Ok(framed.to_le_bytes())
}

/// The frame of an array of `N` bytes, which a compile-time assertion keeps framable.
const fn array_frame<const N: usize>() -> [u8; FRAME_BYTES] {
    const { assert!(N <= MAX_FRAMED_BYTES, "an array a frame cannot hold") };
    cast::truncate_usize_to_u32(N).to_le_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_holds_every_length_up_to_u32_max() {
        assert_eq!(frame(0), Ok([0; 4]));
        assert_eq!(frame(0x0102_0304), Ok([4, 3, 2, 1]));
        assert_eq!(frame(MAX_FRAMED_BYTES), Ok([0xFF; 4]));
    }

    #[test]
    fn a_length_above_u32_max_has_no_frame() {
        if let Some(beyond) = MAX_FRAMED_BYTES.checked_add(1) {
            assert_eq!(frame(beyond), Err(LengthError::TooLong));
            assert_eq!(frame(usize::MAX), Err(LengthError::TooLong));
        }
    }

    #[test]
    fn an_array_frame_is_the_frame_of_its_length() {
        assert_eq!(Ok(array_frame::<0>()), frame(0));
        assert_eq!(Ok(array_frame::<32>()), frame(32));
        assert_eq!(Ok(array_frame::<64>()), frame(64));
    }

    #[test]
    fn the_array_and_slice_operations_agree() {
        let mut by_array = Transcript::EMPTY;
        by_array.start(b"agreement");
        let mut by_slice = Transcript::EMPTY;
        by_slice.start(b"agreement");
        by_array.append_array(b"message", b"payload");
        by_slice.append_message(b"message", b"payload").unwrap();
        let mut from_array = [0_u8; 32];
        let mut from_slice = [0_u8; 32];
        by_array.challenge_array(b"challenge", &mut from_array);
        drop(by_array);
        by_slice.challenge_bytes(b"challenge", &mut from_slice).unwrap();
        drop(by_slice);
        assert_eq!(from_array, from_slice);
    }

    /// The challenge merlin 3.0.0 draws from `Transcript::new(b"test protocol")` after one
    /// message.
    #[test]
    fn a_transcript_gives_the_merlin_test_vector() {
        let mut transcript = Transcript::EMPTY;
        transcript.start(b"test protocol");
        transcript.append_message(b"some label", b"some data").unwrap();
        let mut challenge = [0_u8; 32];
        transcript.challenge_bytes(b"challenge", &mut challenge).unwrap();
        drop(transcript);
        assert_eq!(
            challenge,
            [
                0xD5, 0xA2, 0x19, 0x72, 0xD0, 0xD5, 0xFE, 0x32, 0x0C, 0x0D, 0x26, 0x3F, 0xAC, 0x7F,
                0xFF, 0xB8, 0x14, 0x5A, 0xA6, 0x40, 0xAF, 0x6E, 0x9B, 0xCA, 0x17, 0x7C, 0x03, 0xC7,
                0xEF, 0xCF, 0x06, 0x15,
            ]
        );
    }

    #[test]
    fn dropping_a_transcript_erases_its_strobe_context() {
        assert!(core::mem::needs_drop::<Transcript>());
        let mut transcript = Transcript::EMPTY;
        transcript.start(b"erase");
        transcript.append_array(b"secret", &[0xA5; 64]);
        let mut live = Transcript::EMPTY;
        live.assign(&transcript);
        transcript.zeroize();
        let mut erased_output = [0_u8; 32];
        let mut empty_output = [0_u8; 32];
        let mut live_output = [0_u8; 32];
        let mut empty = Transcript::EMPTY;
        transcript.challenge_array(b"probe", &mut erased_output);
        empty.challenge_array(b"probe", &mut empty_output);
        live.challenge_array(b"probe", &mut live_output);
        assert_eq!(erased_output, empty_output);
        assert_ne!(erased_output, live_output);
    }
}
