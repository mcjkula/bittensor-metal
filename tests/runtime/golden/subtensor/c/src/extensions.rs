//! The encodings of transaction extensions.

pub mod charge_transaction_payment;
pub mod check_genesis;
pub mod check_metadata_hash;
pub mod check_mortality;
pub mod check_non_zero_sender;
pub mod check_nonce;
pub mod check_shielded_tx_validity;
pub mod check_spec_version;
pub mod check_tx_version;
pub mod check_weight;
pub mod drand_priority;
pub mod subtensor_transaction_extension;
pub mod sudo_transaction_extension;

use core::fmt;
use core::ptr::{self, NonNull};

use c::range::{self, Extent};
use c::slice::{self, MutSlice};
use c::status::Status;
use runtime::extrinsic::era::{Era, MortalEra};
use runtime_interface::input::EncodeError;

/// The two outputs and length destinations of an admitted extension encoder.
#[derive(Debug)]
struct Outputs {
    /// The two output buffers.
    buffers: [MutSlice; 2],
    /// The corresponding writable length destinations.
    lengths: [NonNull<usize>; 2],
}
impl Outputs {
    /// Admits both C output ranges and their length destinations against the input.
    fn admit(
        buffers: &[MutSlice; 2],
        lengths: [Option<NonNull<usize>>; 2],
        input: Extent,
    ) -> Result<Self, Status> {
        let [value, implicit] = buffers;
        let [value_written, implicit_written] = lengths;
        let value_written = slice::unaligned(value_written).map_err(Status::pointer)?;
        let implicit_written = slice::unaligned(implicit_written).map_err(Status::pointer)?;
        let _: range::Separated = range::admit(
            [
                value.extent(),
                Extent::pointee(Some(value_written)),
                implicit.extent(),
                Extent::pointee(Some(implicit_written)),
            ],
            [input],
        )
        .map_err(Status::ranges)?;
        Ok(Self { buffers: *buffers, lengths: [value_written, implicit_written] })
    }
    /// Copies both encodings if both fit, and reports both lengths in either case.
    ///
    /// # Safety
    ///
    /// The admitted output ranges and length destinations are writable and exclusive.
    unsafe fn publish(self, encoded: &[&[u8]; 2]) -> Result<(), Status> {
        let [value, implicit] = self.buffers;
        let [value_bytes, implicit_bytes] = encoded;
        let fits = value.len >= value_bytes.len() && implicit.len >= implicit_bytes.len();
        // reason: the encoder has exactly two parts and exactly two output buffers.
        for (target, bytes) in self.buffers.into_iter().zip(encoded) {
            if !fits || bytes.is_empty() {
                continue;
            }
            // SAFETY: the output is disjoint, non-null for this prefix, and has
            // capacity for the encoded bytes.
            unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), target.ptr, bytes.len()) };
        }
        // reason: there is one length destination for each of the two encodings.
        for (written, bytes) in self.lengths.into_iter().zip(encoded) {
            // SAFETY: the length destinations are admitted and the caller lends the writes.
            unsafe { written.write_unaligned(bytes.len()) };
        }
        if fits { Ok(()) } else { Err(Status::OutputTooSmall) }
    }
}

/// Reports both lengths and writes the implicit encoding when it fits.
///
/// # Safety
///
/// The caller lends both writable byte ranges and both length destinations.
unsafe fn encode_empty(
    buffers: &[MutSlice; 2],
    lengths: [Option<NonNull<usize>>; 2],
    implicit: &[u8],
) -> Result<(), Status> {
    let outputs = Outputs::admit(buffers, lengths, Extent::pointee(None::<NonNull<u8>>))?;
    // SAFETY: admission established disjointness and the caller guarantees the writes.
    unsafe { outputs.publish(&[&[], implicit]) }
}

/// The C input of an extension, with its explicit and implicit encoding bounds.
pub(crate) trait EncodeExtension<const VALUE: usize, const IMPLICIT: usize> {
    /// Encodes an admitted input into local scratch and returns both lengths.
    ///
    /// # Safety
    ///
    /// The C caller initializes every field selected by the input.
    unsafe fn encode(
        &self,
        value_output: &mut [u8; VALUE],
        implicit_output: &mut [u8; IMPLICIT],
    ) -> Result<[usize; 2], EncodeError>;
}
/// Reads an admitted extension input, encodes both parts to local buffers, then publishes them.
///
/// # Safety
///
/// The caller lends the input, both writable byte ranges and both length destinations.
unsafe fn encode_typed<
    const VALUE: usize,
    const IMPLICIT: usize,
    T: EncodeExtension<VALUE, IMPLICIT>,
>(
    input: Option<NonNull<T>>,
    buffers: &[MutSlice; 2],
    lengths: [Option<NonNull<usize>>; 2],
) -> Result<(), Status> {
    let input = slice::aligned(input).map_err(|_failure| Status::InvalidArgument)?;
    let outputs = Outputs::admit(buffers, lengths, Extent::pointee(Some(input)))?;
    let mut value = [0; VALUE];
    let mut implicit = [0; IMPLICIT];
    // SAFETY: the input is admitted and readable under the caller contract.
    let input = unsafe { input.as_ref() };
    // SAFETY: the caller initializes each field selected by the input.
    let [value_len, implicit_len] =
        unsafe { input.encode(&mut value, &mut implicit) }.map_err(crate::input::status)?;
    let (Some(value), Some(implicit)) = (value.get(..value_len), implicit.get(..implicit_len))
    else {
        return Err(Status::RuntimeEncodeMismatch);
    };
    // SAFETY: admission established disjointness and the caller guarantees the writes.
    unsafe { outputs.publish(&[value, implicit]) }
}

/// The C Era: one kind byte and one union payload byte for mortal eras.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EraBytes {
    /// The kind and, for mortal eras, the low byte of the word.
    kind: u8,
    /// The high byte of the mortal word, present when the kind is nonzero.
    payload: EraPayload,
}
/// The high byte selected by a nonzero Era kind.
#[derive(Clone, Copy)]
#[repr(C)]
union EraPayload {
    /// The mortal word's high byte.
    mortal: u8,
    /// The immortal variant leaves the payload uninitialized.
    immortal: (),
}
const _: () = assert!(
    size_of::<EraPayload>() == 1 && align_of::<EraPayload>() == 1,
    "the C Era payload holds one byte",
);
impl fmt::Debug for EraPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EraPayload")
    }
}
const _: () = assert!(size_of::<EraBytes>() == 2, "the C Era holds two bytes");
const _: () = assert!(align_of::<EraBytes>() == 1, "the C Era is byte aligned");
impl EraBytes {
    /// Returns the Era represented by the C carrier.
    ///
    /// # Safety
    ///
    /// The C caller initializes the mortal payload when the kind is nonzero.
    pub(crate) unsafe fn era(self) -> Era {
        if self.kind == 0 {
            Era::Immortal
        } else {
            // SAFETY: a nonzero kind selects the initialized one-byte mortal payload.
            let high = unsafe { self.payload.mortal };
            Era::Mortal(MortalEra::from_encoded(u16::from_le_bytes([self.kind, high])))
        }
    }
}
