//! The era exports and the mirrors of the header's era carriers.

use core::ptr::NonNull;

use runtime::extrinsic::era::{self, Era};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{self, Slice};
use crate::status::Status;

/// Bytes of an encoded mortal era.
const MORTAL_ERA_BYTES: usize = 2;

/// The header's `BittensorMetalRuntimeEraInput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RuntimeEraInput {
    /// The requested period.
    pub period: u64,
    /// The block the era starts from.
    pub current: u64,
}

/// The header's `BittensorMetalRuntimeEraBirth`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RuntimeEraBirth {
    /// The block whose hash anchors the era.
    pub birth: u64,
    /// The quantized period.
    pub period: u64,
}

/// The header's `BittensorMetalRuntimeEra`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RuntimeEra {
    /// The period.
    pub period: u64,
    /// The phase.
    pub phase: u64,
}

/// The header's `BittensorMetalRuntimeOptionalEra`; absent is the immortal era.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RuntimeOptionalEra {
    /// The mortal era, zero when absent.
    pub value: RuntimeEra,
    /// `BITTENSOR_METAL_TRUE` for a mortal era.
    pub present: u8,
    /// The bytes up to the carrier's alignment, kept zero.
    pub tail: [u8; OPTIONAL_ERA_TAIL],
}

/// Bytes after the flag up to the carrier's alignment, which is a `u64`'s.
const OPTIONAL_ERA_TAIL: usize = align_of::<u64>() - 1;

const _: () = assert!(
    size_of::<RuntimeEraInput>() == 16
        && size_of::<RuntimeEraBirth>() == 16
        && size_of::<RuntimeEra>() == 16
        && size_of::<RuntimeOptionalEra>() == 24
        && align_of::<RuntimeOptionalEra>() == align_of::<u64>(),
    "runtime era carrier layouts",
);

/// Derives a mortal era's birth block and quantized period.
///
/// # Safety
///
/// `input`, when not null and aligned, is readable; `out_birth`, when not null and aligned, is
/// valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_era_derive(
    input: Option<NonNull<RuntimeEraInput>>,
    out_birth: Option<NonNull<RuntimeEraBirth>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { era_derive(input, out_birth) })
}

/// Encodes the two-byte mortal era of a requested period from a block.
///
/// # Safety
///
/// `input`, when not null and aligned, is readable; `out`, when not null, is valid for a write
/// of two bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_era_mortal_encode(
    input: Option<NonNull<RuntimeEraInput>>,
    output: Option<NonNull<[u8; MORTAL_ERA_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { era_mortal_encode(input, output) })
}

/// Decodes an era at the start of `encoded`; an absent era is the immortal era.
///
/// # Safety
///
/// `encoded` lends readable bytes; `out_era`, when not null and aligned, and `out_consumed`,
/// when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_era_decode(
    encoded: Slice,
    out_era: Option<NonNull<RuntimeOptionalEra>>,
    out_consumed: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { era_decode(encoded, out_era, out_consumed) })
}

/// Derives an era's birth.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_era_derive`].
unsafe fn era_derive(
    input: Option<NonNull<RuntimeEraInput>>,
    out_birth: Option<NonNull<RuntimeEraBirth>>,
) -> Result<(), Status> {
    let source = slice::aligned(input).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted aligned, and the caller guarantees the read.
    let RuntimeEraInput { period, current } = unsafe { source.read() };
    let output = slice::aligned(out_birth).map_err(Status::pointer)?;
    let _: Separated = admission::separate([Extent::pointee(out_birth)], [Extent::pointee(input)])?;
    let anchored = era::birth(period, current);
    let birth = RuntimeEraBirth { birth: anchored.birth, period: anchored.period };
    // SAFETY: the out-parameter is admitted aligned and separated from the input.
    unsafe { output.write(birth) };
    Ok(())
}

/// Encodes a mortal era.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_era_mortal_encode`].
unsafe fn era_mortal_encode(
    input: Option<NonNull<RuntimeEraInput>>,
    output: Option<NonNull<[u8; MORTAL_ERA_BYTES]>>,
) -> Result<(), Status> {
    let source = slice::aligned(input).map_err(Status::pointer)?;
    // SAFETY: the pointer is admitted aligned, and the caller guarantees the read.
    let RuntimeEraInput { period, current } = unsafe { source.read() };
    let destination = admission::admitted(output)?;
    let _: Separated = admission::separate([Extent::pointee(output)], [Extent::pointee(input)])?;
    // SAFETY: the out-parameter is admitted and separated from the input.
    unsafe { admission::put(destination, era::mortal_encode(period, current)) };
    Ok(())
}

/// Decodes an era.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_era_decode`].
unsafe fn era_decode(
    encoded: Slice,
    out_era: Option<NonNull<RuntimeOptionalEra>>,
    out_consumed: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let era_out = slice::aligned(out_era).map_err(Status::pointer)?;
    let consumed_out = admission::admitted(out_consumed)?;
    let _: Separated = admission::separate(
        [Extent::pointee(out_era), Extent::pointee(out_consumed)],
        [encoded.extent()],
    )?;
    // SAFETY: the caller guarantees the bytes are readable.
    let bytes = unsafe { admission::input(encoded) }?;
    let (decoded, consumed) = era::decode(bytes).map_err(era_status)?;
    let optional = match decoded {
        Era::Immortal => RuntimeOptionalEra {
            value: RuntimeEra { period: 0, phase: 0 },
            present: crate::runtime::FALSE,
            tail: [0; OPTIONAL_ERA_TAIL],
        },
        Era::Mortal(mortal) => RuntimeOptionalEra {
            value: RuntimeEra { period: mortal.period(), phase: mortal.phase() },
            present: crate::runtime::TRUE,
            tail: [0; OPTIONAL_ERA_TAIL],
        },
    };
    // SAFETY: the out-parameters are admitted, aligned where the carrier needs it, and
    // separated from every buffer.
    unsafe { era_out.write(optional) };
    // SAFETY: as above.
    unsafe { admission::put(consumed_out, consumed) };
    Ok(())
}

/// The status of an era that does not decode.
const fn era_status(failure: era::DecodeError) -> Status {
    match failure {
        era::DecodeError::UnexpectedEnd => Status::ScaleEndOfInput,
        era::DecodeError::InvalidEra => Status::RuntimeDecodeMalformed,
    }
}
