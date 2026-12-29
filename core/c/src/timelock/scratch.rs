//! The scratch a caller lends to the timelock exports (`BtScratch`), its admission,
//! and the overlapping phases of encryption and decryption lent from its bytes.

use core::ptr::NonNull;

use bittensor_timelock::aes_gcm;
use bittensor_timelock::bls12_381::field::FrReductionScratch;
use bittensor_timelock::bls12_381::fp2::Fp2;
use bittensor_timelock::bls12_381::group::g2;
use bittensor_timelock::bls12_381::jacobian::ScalarScratch;
use bittensor_timelock::bls12_381::pairing;
use bittensor_timelock::ibe::memory::{self, DecryptMemory, EncodedHeader, EncryptMemory};
use zeroize::Zeroize;

use crate::range::Separated;

/// Bytes of the scratch of encryption (`bt_timelock_scratch_len`).
pub const SCRATCH_BYTES: usize = memory::ENCRYPT_SCRATCH_BYTES;

/// Bytes of the scratch of decryption (`bt_timelock_decrypt_scratch_len`).
pub const DECRYPT_SCRATCH_BYTES: usize = memory::DECRYPT_SCRATCH_BYTES;

/// Bytes of the scratch of pulse verification (`bt_timelock_pulse_scratch_len`).
pub const PULSE_SCRATCH_BYTES: usize = memory::PULSE_SCRATCH_BYTES;

/// Alignment of every timelock scratch (`bt_timelock*_scratch_align`).
pub const SCRATCH_ALIGNMENT: usize = memory::SCRATCH_ALIGNMENT;

/// The phases as the words they are wiped by.
const PHASE_WORDS: usize = memory::PHASE_BYTES / size_of::<u64>();

/// The header as the words it is wiped by.
const HEADER_WORDS: usize = memory::HEADER_BYTES / size_of::<u64>();

/// The phases of an admitted scratch, lent for one call: its first [`memory::PHASE_BYTES`] bytes,
/// aligned to [`SCRATCH_ALIGNMENT`]. Every phase is lent from their start.
#[derive(Debug)]
pub(crate) struct LentPhases<'call> {
    /// The bytes.
    bytes: &'call mut [u8; memory::PHASE_BYTES],
}

/// The scratch of encryption, lent for one call: the phases, then the header.
#[derive(Debug)]
pub(crate) struct LentEncryptScratch<'call> {
    /// The phases.
    phases: LentPhases<'call>,
    /// The [`memory::HEADER_BYTES`] bytes after the phases, aligned to [`SCRATCH_ALIGNMENT`].
    header: &'call mut [u8; memory::HEADER_BYTES],
}

impl LentPhases<'_> {
    /// The phases of the scratch at `pointer`, once the call's buffers are [`Separated`].
    ///
    /// # Safety
    ///
    /// `pointer` came from [`Scratch::admit`](crate::slice::Scratch::admit), and addresses at least
    /// [`memory::PHASE_BYTES`] writable bytes that nothing else reads or writes for the lifetime of
    /// the result.
    pub(crate) unsafe fn new<const BYTES: usize>(
        pointer: NonNull<[u8; BYTES]>,
        separated: Separated,
    ) -> Self {
        const { assert!(BYTES >= memory::PHASE_BYTES, "the scratch holds the phases") };
        let Separated { .. } = separated;
        let phases = pointer.cast::<[u8; memory::PHASE_BYTES]>();
        // SAFETY: the caller lends at least `PHASE_BYTES` writable bytes exclusively for the
        // lifetime; zero-initializing them makes the `&mut [u8; PHASE_BYTES]` valid even when the
        // caller passed uninitialized scratch memory.
        unsafe { phases.cast::<u8>().write_bytes(0, memory::PHASE_BYTES) };
        // SAFETY: the bytes are now initialized and lent exclusively for the lifetime; an array
        // of bytes needs no alignment.
        Self { bytes: unsafe { &mut *phases.as_ptr() } }
    }
}

impl Zeroize for LentPhases<'_> {
    fn zeroize(&mut self) {
        // SAFETY: the phases begin at the admitted, aligned start of the scratch.
        unsafe { view::<[u64; PHASE_WORDS], { memory::PHASE_BYTES }>(self.bytes) }.zeroize();
    }
}

impl DecryptMemory for LentPhases<'_> {
    fn scalar(&mut self) -> &mut ScalarScratch<Fp2> {
        // SAFETY: the phases begin at the admitted, aligned start of the scratch.
        unsafe { view(self.bytes) }
    }

    fn pairing(&mut self) -> &mut pairing::SecretScratch {
        // SAFETY: the phases begin at the admitted, aligned start of the scratch.
        unsafe { view(self.bytes) }
    }

    fn aes_gcm(&mut self) -> &mut aes_gcm::Scratch {
        // SAFETY: the phases begin at the admitted, aligned start of the scratch.
        unsafe { view(self.bytes) }
    }
}

impl LentEncryptScratch<'_> {
    /// The scratch of encryption at `pointer`, once the call's buffers are [`Separated`].
    ///
    /// # Safety
    ///
    /// `pointer` came from [`Scratch::admit`](crate::slice::Scratch::admit), and addresses
    /// [`SCRATCH_BYTES`] writable bytes that nothing else reads or writes for the lifetime of the
    /// result.
    pub(crate) unsafe fn new(pointer: NonNull<[u8; SCRATCH_BYTES]>, separated: Separated) -> Self {
        // SAFETY: the header begins `PHASE_BYTES` into the `SCRATCH_BYTES` bytes at `pointer`.
        let header = unsafe { pointer.cast::<u8>().add(memory::PHASE_BYTES) }
            .cast::<[u8; memory::HEADER_BYTES]>();
        // SAFETY: the caller's guarantees cover the phases, the first `PHASE_BYTES` bytes.
        let phases = unsafe { LentPhases::new(pointer, separated) };
        // SAFETY: the header bytes are the last `HEADER_BYTES` of the scratch, lent exclusively
        // for the lifetime; zero-initializing them makes `&mut [u8; HEADER_BYTES]` valid even
        // when the caller passed uninitialized scratch memory.
        unsafe { header.cast::<u8>().write_bytes(0, memory::HEADER_BYTES) };
        // SAFETY: the header bytes are now initialized and lent exclusively for the lifetime; an
        // array of bytes needs no alignment.
        Self { phases, header: unsafe { &mut *header.as_ptr() } }
    }
}

impl Zeroize for LentEncryptScratch<'_> {
    fn zeroize(&mut self) {
        self.phases.zeroize();
        // SAFETY: the header begins `PHASE_BYTES`, a multiple of the alignment, after the
        // admitted, aligned start of the scratch.
        unsafe { view::<[u64; HEADER_WORDS], { memory::HEADER_BYTES }>(self.header) }.zeroize();
    }
}

impl DecryptMemory for LentEncryptScratch<'_> {
    fn scalar(&mut self) -> &mut ScalarScratch<Fp2> {
        self.phases.scalar()
    }

    fn pairing(&mut self) -> &mut pairing::SecretScratch {
        self.phases.pairing()
    }

    fn aes_gcm(&mut self) -> &mut aes_gcm::Scratch {
        self.phases.aes_gcm()
    }
}

impl EncryptMemory for LentEncryptScratch<'_> {
    fn reduction(&mut self) -> &mut FrReductionScratch {
        // SAFETY: the phases begin at the admitted, aligned start of the scratch.
        unsafe { view(self.phases.bytes) }
    }

    fn scalar_and_projective(&mut self) -> (&mut ScalarScratch<Fp2>, &mut g2::Projective) {
        // SAFETY: the header begins `PHASE_BYTES`, a multiple of the alignment, after the
        // admitted, aligned start of the scratch.
        let projective = unsafe { view(self.header) };
        (self.phases.scalar(), projective)
    }

    fn encoded(&mut self) -> &mut EncodedHeader {
        // SAFETY: the header begins `PHASE_BYTES`, a multiple of the alignment, after the
        // admitted, aligned start of the scratch.
        unsafe { view(self.header) }
    }
}

/// The `T` at the start of `bytes`.
///
/// Every `T` it is called with is a scratch type of `timelock` that holds only integers and arrays
/// of integers (`bittensor_timelock::ibe::memory`), or the array of words a wipe stores, so the bytes are a
/// value of it whatever they hold.
///
/// # Safety
///
/// `bytes` begin at an address aligned to [`SCRATCH_ALIGNMENT`].
unsafe fn view<T, const N: usize>(bytes: &mut [u8; N]) -> &mut T {
    const {
        assert!(
            size_of::<T>() <= N && align_of::<T>() <= SCRATCH_ALIGNMENT,
            "the bytes hold a T at the scratch alignment"
        );
    };
    let pointer = bytes.as_mut_ptr().cast::<T>();
    // SAFETY: `pointer` is aligned, as the caller guarantees, and addresses `size_of::<T>()`
    // initialized bytes borrowed exclusively from `bytes` for the returned lifetime; every
    // initialized byte pattern is a value of a `timelock` scratch type.
    unsafe { &mut *pointer }
}
