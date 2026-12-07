//! Validates the reports of the Pico 2 firmwares and adds the evidence of
//! the ELF to the measurement report.
//!
//! Schema 3 follows the checks of `pico2.py`. Schema 4 adds the F0
//! measurements. Integer fields require JSON integers.

use std::io;

use crate::elf::{self, Sizes};
use crate::name::{Case, Field};
use crate::tool::Digest;
use crate::value::Json;

/// Samples of each series in the measurement report.
pub(crate) const SAMPLE_COUNT: i128 = 31;

/// Schema of the original measurement report.
const REPORT_SCHEMA: i128 = 3;

/// Schema of the measurement report with F0.
const F0_SCHEMA: i128 = 4;

/// Schema of the C ABI report.
const C_ABI_SCHEMA: i128 = 1;

/// Bytes of the stack guard below every painted stack.
const STACK_GUARD_BYTES: i128 = 32;

/// Most stack bytes a schema 3 measurement may use.
const MAX_MEASUREMENT_STACK_BYTES: i128 = 2048;

/// Stack bytes reserved by the F0 firmware's linker map.
const F0_STACK_RESERVED_BYTES: i128 = 65_536;

/// Least chip revision of the RP2350.
const MIN_CHIP_REVISION: i128 = 1;

/// Greatest chip revision of the RP2350.
const MAX_CHIP_REVISION: i128 = 15;

/// Greatest value of a 32-bit register or cycle count.
const MAX_WORD: i128 = 0xFFFF_FFFF;

/// Bytes of the Pico 2 flash.
const FLASH_BYTES: i128 = 4 * 1024 * 1024;

/// Bytes of the XIP cache.
const XIP_CACHE_BYTES: i128 = 16 * 1024;

/// Bytes of one line of the XIP cache.
const XIP_CACHE_LINE_BYTES: i128 = 8;

/// Bits of the XIP cache control register that enable the cache ways.
const XIP_CACHE_ENABLE_MASK: i128 = 0x3;

/// Bit of the XIP cache control register that powers the cache down.
const XIP_CACHE_POWER_DOWN: i128 = 0x8;

/// Hex digits of a JEDEC identity.
const JEDEC_ID_LEN: usize = 6;

/// JEDEC identities read when no flash chip answers.
const ABSENT_JEDEC_IDS: [&str; 2] = ["000000", "ffffff"];

/// Scratch bytes the signing rows add to the Shield scratch: the firmware
/// prints `192u + sizeof(shield_scratch)`.
const SIGNING_SCRATCH_EXTRA_BYTES: i128 = 192;

/// Scratch bytes of the Shield proof encoder.
const PROOF_SCRATCH_BYTES: i128 = 68_264;

/// The measurement cases shared by both schemas, in report order.
const MEASUREMENTS: [Measurement; 2] = [
    Measurement { case: Case::ScaleU32Encode, operations: 1000, input_bytes: 4, output_bytes: 4 },
    Measurement { case: Case::Blake2b256, operations: 100, input_bytes: 32, output_bytes: 32 },
];

/// The F0 cases in report order, with fixture byte counts from `pico2.c`.
const F0_MEASUREMENTS: [Measurement; 6] = [
    Measurement {
        case: Case::MiniSecretFromMnemonic,
        operations: 1,
        input_bytes: 93,
        output_bytes: 32,
    },
    Measurement {
        case: Case::Sr25519KeypairFromMiniSecret,
        operations: 1,
        input_bytes: 32,
        output_bytes: 96,
    },
    Measurement { case: Case::Sr25519Sign, operations: 1, input_bytes: 146, output_bytes: 64 },
    Measurement { case: Case::Sr25519Verify, operations: 1, input_bytes: 114, output_bytes: 0 },
    Measurement {
        case: Case::MetadataProofTransactionInit,
        operations: 1,
        input_bytes: 2593,
        output_bytes: 32,
    },
    Measurement { case: Case::ShieldEncrypt, operations: 1, input_bytes: 1288, output_bytes: 1194 },
];

/// The resource cases, in the order of the report.
const RESOURCES: [Resource; 10] = [
    Resource {
        case: Case::ShieldKeygen,
        input_bytes: 64,
        output_bytes: 3584,
        scratch: Scratch::Shield { extra: 0 },
    },
    Resource {
        case: Case::ShieldEncryptMax,
        input_bytes: 8286,
        output_bytes: 8192,
        scratch: Scratch::Shield { extra: 0 },
    },
    Resource {
        case: Case::ShieldUnshieldMax,
        input_bytes: 10_592,
        output_bytes: 7046,
        scratch: Scratch::Shield { extra: 0 },
    },
    Resource {
        case: Case::ShieldProofEncode,
        input_bytes: 381_012,
        output_bytes: 4445,
        scratch: Scratch::Fixed(PROOF_SCRATCH_BYTES),
    },
    Resource {
        case: Case::SigningShieldEd25519,
        input_bytes: 8649,
        output_bytes: 1374,
        scratch: Scratch::Shield { extra: SIGNING_SCRATCH_EXTRA_BYTES },
    },
    Resource {
        case: Case::SigningShieldSr25519,
        input_bytes: 8690,
        output_bytes: 1374,
        scratch: Scratch::Shield { extra: SIGNING_SCRATCH_EXTRA_BYTES },
    },
    Resource {
        case: Case::SigningShieldEcdsa,
        input_bytes: 8650,
        output_bytes: 1376,
        scratch: Scratch::Shield { extra: SIGNING_SCRATCH_EXTRA_BYTES },
    },
    Resource {
        case: Case::SigningShieldEd25519Max,
        input_bytes: 15_588,
        output_bytes: 8313,
        scratch: Scratch::Shield { extra: SIGNING_SCRATCH_EXTRA_BYTES },
    },
    Resource {
        case: Case::SigningShieldSr25519Max,
        input_bytes: 15_629,
        output_bytes: 8313,
        scratch: Scratch::Shield { extra: SIGNING_SCRATCH_EXTRA_BYTES },
    },
    Resource {
        case: Case::SigningShieldEcdsaMax,
        input_bytes: 15_589,
        output_bytes: 8315,
        scratch: Scratch::Shield { extra: SIGNING_SCRATCH_EXTRA_BYTES },
    },
];

/// The fields of the measurement report.
const REPORT_FIELDS: [&str; 20] = [
    "schema",
    "completed",
    "build_id",
    "source_sha256",
    "board",
    "mcu",
    "core",
    "chip_revision",
    "active_core",
    "clock_hz",
    "timer",
    "sdk_commit",
    "toolchain",
    "abi",
    "flash",
    "xip_cache",
    "sample_count",
    "measurements",
    "stack_reserved_bytes",
    "resources",
];

/// The text fields of the board identity and their values.
const IDENTITY_TEXT: [(Field, &str); 6] = [
    (Field::Board, "Raspberry Pi Pico 2"),
    (Field::Mcu, "RP2350"),
    (Field::Core, "Cortex-M33"),
    (Field::Timer, "DWT CYCCNT"),
    (Field::SdkCommit, "a1438dff1d38bd9c65dbd693f0e5db4b9ae91779"),
    (Field::Abi, "softfp/eabi"),
];

/// The integer fields of the board identity and their values.
const IDENTITY_INTEGERS: [(Field, i128); 3] =
    [(Field::ActiveCore, 0), (Field::ClockHz, 150_000_000), (Field::SampleCount, SAMPLE_COUNT)];

/// The fields of one measurement.
const MEASUREMENT_FIELDS: [&str; 10] = [
    "case",
    "operations_per_sample",
    "input_bytes",
    "output_bytes",
    "stack_guard_bytes",
    "stack_bytes",
    "stack_baseline_bytes",
    "stack_paint_boundary_bytes",
    "samples_cycles",
    "control_cycles",
];

/// The fields of one resource row.
const RESOURCE_FIELDS: [&str; 8] = [
    "case",
    "input_bytes",
    "output_bytes",
    "scratch_bytes",
    "stack_guard_bytes",
    "stack_bytes",
    "stack_baseline_bytes",
    "stack_paint_boundary_bytes",
];

/// The fields of the C ABI report.
const C_ABI_FIELDS: [&str; 9] =
    ["schema", "completed", "build_id", "source_sha256", "board", "mcu", "core", "abi", "case"];

/// The text fields of the C ABI report and their values.
const C_ABI_TEXT: [(&str, &str); 5] = [
    ("board", "Raspberry Pi Pico 2"),
    ("mcu", "RP2350"),
    ("core", "Cortex-M33"),
    ("abi", "softfp/eabi"),
    ("case", "sr25519_c_abi"),
];

/// A measurement case: what one sample runs, and its sizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Measurement {
    /// The case.
    case: Case,
    /// Operations each sample runs.
    operations: i128,
    /// Bytes of the input.
    input_bytes: i128,
    /// Bytes of the output.
    output_bytes: i128,
}

/// A resource case: the sizes of one Shield or signing call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Resource {
    /// The case.
    case: Case,
    /// Bytes of the input.
    input_bytes: i128,
    /// Bytes of the output.
    output_bytes: i128,
    /// The scratch the row reports.
    scratch: Scratch,
}

/// The scratch a resource row reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scratch {
    /// A fixed number of bytes.
    Fixed(i128),
    /// The Shield scratch of the C header, plus `extra` bytes.
    Shield {
        /// Bytes added to the Shield scratch.
        extra: i128,
    },
}

/// Reasons a report of the Pico 2 is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReportError {
    /// The build digest differs from the ELF's: the report is stale.
    BuildMismatch,
    /// The report does not have exactly the fields of its schema.
    FieldsMismatch,
    /// The C ABI report differs from the one the ELF produces.
    InvalidCAbiReport,
    /// The XIP cache is not an object of its three fields.
    InvalidCache,
    /// The XIP cache control is not a 32-bit integer.
    InvalidCacheControl,
    /// The XIP cache is not 16 KiB in lines of 8 bytes.
    InvalidCacheGeometry,
    /// The XIP cache is not enabled, or is powered down.
    InvalidCacheState,
    /// The chip revision is not an integer from 1 to 15.
    InvalidChipRevision,
    /// The flash is not an object of its two fields.
    InvalidFlash,
    /// The flash did not answer, or is not 4 MiB.
    InvalidFlashIdentity,
    /// A field of the board identity has another value or type.
    InvalidIdentity {
        /// The field.
        field: Field,
    },
    /// The JEDEC identity is not six lowercase hex digits.
    InvalidJedecId,
    /// A field of a measurement has another value or type.
    InvalidMeasurement {
        /// The case of the measurement.
        case: Case,
        /// The field.
        field: Field,
    },
    /// A field of a resource row has another value or type.
    InvalidResource {
        /// The case of the row.
        case: Case,
        /// The field.
        field: Field,
    },
    /// The report is not complete, or its schema is another.
    InvalidSchema,
    /// The stack reservation is not an integer from 1 to the SRAM size.
    InvalidStackReservation,
    /// The toolchain identity holds a character outside its alphabet.
    InvalidToolchain,
    /// A measurement does not have exactly its fields.
    MeasurementFieldsMismatch {
        /// The case of the measurement.
        case: Case,
    },
    /// The measurements differ from the schema's ordered cases.
    MeasurementsMismatch,
    /// A resource row does not have exactly its fields.
    ResourceFieldsMismatch {
        /// The case of the row.
        case: Case,
    },
    /// The resource rows are not the ten cases in their order.
    ResourcesMismatch,
    /// A series does not hold [`SAMPLE_COUNT`] samples.
    SampleCountMismatch {
        /// The case of the measurement.
        case: Case,
        /// The series.
        field: Field,
    },
    /// The source digest differs from the digest of the firmware source.
    SourceMismatch,
    /// The stack origin lies above the high-water mark.
    StackOriginTooLarge {
        /// The case of the measurement or the row.
        case: Case,
    },
    /// The stack reservation differs from the one of the ELF.
    StackReservationMismatch,
    /// The static storage and the stack reservation exceed the SRAM.
    StorageTooLarge,
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: ReportError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        ReportError::BuildMismatch => {
            diagnostics.write_all(b"report is stale or does not match the ELF")
        }
        ReportError::FieldsMismatch => {
            diagnostics.write_all(b"report has unsupported or missing fields")
        }
        ReportError::InvalidCache => diagnostics.write_all(b"XIP cache identity is invalid"),
        ReportError::InvalidCacheControl => diagnostics.write_all(b"XIP cache control is invalid"),
        ReportError::InvalidCacheGeometry => {
            diagnostics.write_all(b"XIP cache geometry is invalid")
        }
        ReportError::InvalidCacheState => diagnostics.write_all(b"XIP cache is not enabled"),
        ReportError::InvalidCAbiReport => {
            diagnostics.write_all(b"C ABI report is invalid, incomplete, or stale")
        }
        ReportError::InvalidChipRevision => diagnostics.write_all(b"chip revision is invalid"),
        ReportError::InvalidFlash => diagnostics.write_all(b"flash identity is invalid"),
        ReportError::InvalidFlashIdentity => {
            diagnostics.write_all(b"flash identity is unavailable")
        }
        ReportError::InvalidIdentity { field } => {
            write!(diagnostics, "report has invalid {}", field.key())
        }
        ReportError::InvalidJedecId => diagnostics.write_all(b"flash JEDEC identity is invalid"),
        ReportError::InvalidMeasurement { case, field }
        | ReportError::InvalidResource { case, field } => {
            write!(diagnostics, "{} has invalid {}", case.name(), field.key())
        }
        ReportError::InvalidSchema => {
            diagnostics.write_all(b"report is incomplete or has the wrong schema")
        }
        ReportError::InvalidStackReservation => {
            diagnostics.write_all(b"stack reservation is invalid")
        }
        ReportError::InvalidToolchain => diagnostics.write_all(b"toolchain identity is invalid"),
        ReportError::MeasurementFieldsMismatch { case } => {
            write!(diagnostics, "{} has unsupported or missing fields", case.name())
        }
        ReportError::MeasurementsMismatch => {
            diagnostics.write_all(b"measurements are missing or reordered")
        }
        ReportError::ResourceFieldsMismatch { case } => {
            write!(diagnostics, "{} has unsupported or missing resource fields", case.name())
        }
        ReportError::ResourcesMismatch => {
            diagnostics.write_all(b"Shield resource cases are missing or reordered")
        }
        ReportError::SampleCountMismatch { case, field } => {
            write!(diagnostics, "{} does not contain {SAMPLE_COUNT} {}", case.name(), field.key())
        }
        ReportError::SourceMismatch => diagnostics.write_all(b"report does not match its source"),
        ReportError::StackOriginTooLarge { case } => {
            write!(diagnostics, "{} stack origin exceeds the high-water bound", case.name())
        }
        ReportError::StackReservationMismatch => {
            diagnostics.write_all(b"stack reservation does not match its ELF")
        }
        ReportError::StorageTooLarge => {
            diagnostics.write_all(b"static storage plus stack reservation exceeds SRAM")
        }
    }
}

/// What a report must agree with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Expected {
    /// The build digest of the ELF.
    pub build_id: Digest,
    /// Bytes of the Shield scratch, from the C header.
    pub shield_scratch_bytes: i128,
    /// The digest of the firmware source.
    pub source_sha256: Digest,
}

/// The digests of a firmware's two files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ArtifactDigests {
    /// The digest of the ELF.
    pub elf: Digest,
    /// The digest of the UF2 image beside it.
    pub uf2: Digest,
}

/// The stack fields of a measurement or a resource row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stack {
    /// Bytes in use before the call.
    baseline: i128,
    /// Bytes below the painted region.
    paint_boundary: i128,
    /// The high-water mark.
    used: i128,
}

impl Stack {
    /// Reads the three stack fields of `item`, each at most `maximum`, and
    /// returns the first invalid field otherwise.
    fn read(item: &Json, maximum: i128) -> Result<Self, Field> {
        let used = integer_in(item.member(Field::StackBytes.key()), 1, maximum)
            .ok_or(Field::StackBytes)?;
        let baseline = integer_in(item.member(Field::StackBaselineBytes.key()), 0, maximum)
            .ok_or(Field::StackBaselineBytes)?;
        let paint_boundary =
            integer_in(item.member(Field::StackPaintBoundaryBytes.key()), 0, maximum)
                .ok_or(Field::StackPaintBoundaryBytes)?;
        Ok(Self { baseline, paint_boundary, used })
    }

    /// Returns whether the baseline and the guard lie below the paint
    /// boundary, and the paint boundary at or below the high-water mark.
    const fn is_ordered(&self) -> bool {
        self.baseline.saturating_add(STACK_GUARD_BYTES) <= self.paint_boundary
            && self.paint_boundary <= self.used
    }
}

/// Checks the measurement report of the firmware `pico2.c`.
pub(crate) fn validate(report: &Json, expected: &Expected) -> Result<(), ReportError> {
    let schema = report.member("schema").and_then(Json::integer);
    let completed = matches!(report.member("completed"), Some(Json::Boolean(true)));
    let additional = match schema {
        Some(REPORT_SCHEMA) if completed => &[][..],
        Some(F0_SCHEMA) if completed => &F0_MEASUREMENTS[..],
        _ => return Err(ReportError::InvalidSchema),
    };
    if !report.member("build_id").is_some_and(|value| is_digest(value, &expected.build_id)) {
        return Err(ReportError::BuildMismatch);
    }
    let source = report.member("source_sha256");
    if !source.is_some_and(|value| is_digest(value, &expected.source_sha256)) {
        return Err(ReportError::SourceMismatch);
    }
    if !report.has_keys(&REPORT_FIELDS) {
        return Err(ReportError::FieldsMismatch);
    }
    validate_identity(report)?;
    validate_flash(report.member("flash"))?;
    validate_cache(report.member("xip_cache"))?;
    validate_measurements(report.member("measurements"), additional)?;
    let reserved =
        integer_in(report.member("stack_reserved_bytes"), 1, elf::SRAM_END - elf::SRAM_START)
            .ok_or(ReportError::InvalidStackReservation)?;
    if schema == Some(F0_SCHEMA) && reserved != F0_STACK_RESERVED_BYTES {
        return Err(ReportError::InvalidStackReservation);
    }
    validate_resources(report.member("resources"), reserved, expected.shield_scratch_bytes)
}

/// Checks the board identity, the chip revision and the toolchain.
fn validate_identity(report: &Json) -> Result<(), ReportError> {
    for (field, text) in IDENTITY_TEXT {
        if !report.member(field.key()).is_some_and(|value| value.is_text(text)) {
            return Err(ReportError::InvalidIdentity { field });
        }
    }
    for (field, number) in IDENTITY_INTEGERS {
        if report.member(field.key()).and_then(Json::integer) != Some(number) {
            return Err(ReportError::InvalidIdentity { field });
        }
    }
    if integer_in(report.member("chip_revision"), MIN_CHIP_REVISION, MAX_CHIP_REVISION).is_none() {
        return Err(ReportError::InvalidChipRevision);
    }
    let toolchain = report.member("toolchain");
    if !toolchain.is_some_and(|value| value.is_ascii_where(is_toolchain_byte)) {
        return Err(ReportError::InvalidToolchain);
    }
    Ok(())
}

/// Returns whether a toolchain identity may hold `byte`: `[A-Za-z0-9_.+-]`.
const fn is_toolchain_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'+' | b'-')
}

/// Checks the identity of the flash chip.
fn validate_flash(flash: Option<&Json>) -> Result<(), ReportError> {
    let Some(flash) = flash.filter(|flash| flash.has_keys(&["jedec_id", "bytes"])) else {
        return Err(ReportError::InvalidFlash);
    };
    let Some(jedec_id) = flash.member("jedec_id") else { return Err(ReportError::InvalidJedecId) };
    let six_digits = jedec_id.units().map(<[u16]>::len) == Some(JEDEC_ID_LEN);
    if !six_digits || !jedec_id.is_ascii_where(is_lower_hex_byte) {
        return Err(ReportError::InvalidJedecId);
    }
    let absent = ABSENT_JEDEC_IDS.iter().any(|absent| jedec_id.is_text(absent));
    if absent || flash.member("bytes").and_then(Json::integer) != Some(FLASH_BYTES) {
        return Err(ReportError::InvalidFlashIdentity);
    }
    Ok(())
}

/// Returns whether `byte` is a lowercase hex digit.
const fn is_lower_hex_byte(byte: u8) -> bool {
    matches!(byte, b'0'..=b'9' | b'a'..=b'f')
}

/// Checks the state and the geometry of the XIP cache.
fn validate_cache(cache: Option<&Json>) -> Result<(), ReportError> {
    let Some(cache) = cache.filter(|cache| cache.has_keys(&["control", "bytes", "line_bytes"]))
    else {
        return Err(ReportError::InvalidCache);
    };
    let control =
        integer_in(cache.member("control"), 0, MAX_WORD).ok_or(ReportError::InvalidCacheControl)?;
    if control & XIP_CACHE_ENABLE_MASK == 0 || control & XIP_CACHE_POWER_DOWN != 0 {
        return Err(ReportError::InvalidCacheState);
    }
    let bytes = cache.member("bytes").and_then(Json::integer);
    let line_bytes = cache.member("line_bytes").and_then(Json::integer);
    if bytes != Some(XIP_CACHE_BYTES) || line_bytes != Some(XIP_CACHE_LINE_BYTES) {
        return Err(ReportError::InvalidCacheGeometry);
    }
    Ok(())
}

/// Checks the measurements in the schema's order.
fn validate_measurements(
    measurements: Option<&Json>,
    additional: &[Measurement],
) -> Result<(), ReportError> {
    let Some(Json::Array(items)) = measurements else {
        return Err(ReportError::MeasurementsMismatch);
    };
    if items.len() != MEASUREMENTS.len() + additional.len() {
        return Err(ReportError::MeasurementsMismatch);
    }
    let base_cases = MEASUREMENTS.iter().map(|case| (case, MAX_MEASUREMENT_STACK_BYTES));
    let additional_cases = additional.iter().map(|case| (case, F0_STACK_RESERVED_BYTES - 1));
    let cases = base_cases.chain(additional_cases);
    // reason: items has the length of both case lists, checked above.
    let in_order =
        items.iter().zip(cases.clone()).all(|(item, (case, _))| case_is(item, case.case));
    if !in_order {
        return Err(ReportError::MeasurementsMismatch);
    }
    // reason: items has the length of both case lists, checked above.
    for (item, (measurement, stack_limit)) in items.iter().zip(cases) {
        validate_measurement(item, measurement, stack_limit)?;
    }
    Ok(())
}

/// Checks one measurement against its case.
fn validate_measurement(
    item: &Json,
    measurement: &Measurement,
    stack_limit: i128,
) -> Result<(), ReportError> {
    let case = measurement.case;
    if !item.has_keys(&MEASUREMENT_FIELDS) {
        return Err(ReportError::MeasurementFieldsMismatch { case });
    }
    let fixed = [
        (Field::OperationsPerSample, measurement.operations),
        (Field::InputBytes, measurement.input_bytes),
        (Field::OutputBytes, measurement.output_bytes),
        (Field::StackGuardBytes, STACK_GUARD_BYTES),
    ];
    for (field, number) in fixed {
        if item.member(field.key()).and_then(Json::integer) != Some(number) {
            return Err(ReportError::InvalidMeasurement { case, field });
        }
    }
    let stack = Stack::read(item, stack_limit)
        .map_err(|field| ReportError::InvalidMeasurement { case, field })?;
    if !stack.is_ordered() {
        return Err(ReportError::StackOriginTooLarge { case });
    }
    for field in [Field::SamplesCycles, Field::ControlCycles] {
        validate_samples(item.member(field.key()), case, field)?;
    }
    Ok(())
}

/// Checks one series of cycle counts.
fn validate_samples(samples: Option<&Json>, case: Case, field: Field) -> Result<(), ReportError> {
    let Some(Json::Array(samples)) = samples else {
        return Err(ReportError::SampleCountMismatch { case, field });
    };
    if i128::try_from(samples.len()).ok() != Some(SAMPLE_COUNT) {
        return Err(ReportError::SampleCountMismatch { case, field });
    }
    if !samples.iter().all(|sample| integer_in(Some(sample), 1, MAX_WORD).is_some()) {
        return Err(ReportError::InvalidMeasurement { case, field });
    }
    Ok(())
}

/// Checks the ten resource rows against a stack reservation of `reserved`
/// bytes.
fn validate_resources(
    resources: Option<&Json>,
    reserved: i128,
    shield_scratch_bytes: i128,
) -> Result<(), ReportError> {
    let Some(Json::Array(rows)) = resources else { return Err(ReportError::ResourcesMismatch) };
    if rows.len() != RESOURCES.len() || !rows.iter().all(|row| matches!(row, Json::Object(_))) {
        return Err(ReportError::ResourcesMismatch);
    }
    // reason: rows has the length of RESOURCES, checked above.
    if !rows.iter().zip(RESOURCES).all(|(row, resource)| case_is(row, resource.case)) {
        return Err(ReportError::ResourcesMismatch);
    }
    // reason: rows has the length of RESOURCES, checked above.
    for (row, resource) in rows.iter().zip(RESOURCES) {
        validate_resource(row, &resource, reserved, shield_scratch_bytes)?;
    }
    Ok(())
}

/// Checks one resource row against its case.
fn validate_resource(
    row: &Json,
    resource: &Resource,
    reserved: i128,
    shield_scratch_bytes: i128,
) -> Result<(), ReportError> {
    let case = resource.case;
    if !row.has_keys(&RESOURCE_FIELDS) {
        return Err(ReportError::ResourceFieldsMismatch { case });
    }
    let scratch_bytes = match resource.scratch {
        Scratch::Fixed(bytes) => bytes,
        Scratch::Shield { extra } => shield_scratch_bytes.saturating_add(extra),
    };
    let fixed = [
        (Field::InputBytes, resource.input_bytes),
        (Field::OutputBytes, resource.output_bytes),
        (Field::ScratchBytes, scratch_bytes),
        (Field::StackGuardBytes, STACK_GUARD_BYTES),
    ];
    for (field, number) in fixed {
        if row.member(field.key()).and_then(Json::integer) != Some(number) {
            return Err(ReportError::InvalidResource { case, field });
        }
    }
    let stack = Stack::read(row, reserved.saturating_sub(1))
        .map_err(|field| ReportError::InvalidResource { case, field })?;
    if !stack.is_ordered() {
        return Err(ReportError::StackOriginTooLarge { case });
    }
    Ok(())
}

/// Checks the report of the C ABI firmware: exactly its nine fields, each of
/// its value and type.
pub(crate) fn validate_c_abi(
    report: &Json,
    build_id: &Digest,
    source_sha256: &Digest,
) -> Result<(), ReportError> {
    let complete = report.has_keys(&C_ABI_FIELDS)
        && report.member("schema").and_then(Json::integer) == Some(C_ABI_SCHEMA)
        && matches!(report.member("completed"), Some(Json::Boolean(true)));
    let current = report.member("build_id").is_some_and(|value| is_digest(value, build_id))
        && report.member("source_sha256").is_some_and(|value| is_digest(value, source_sha256));
    let identified = C_ABI_TEXT
        .iter()
        .all(|(field, text)| report.member(field).is_some_and(|value| value.is_text(text)));
    if !complete || !current || !identified {
        return Err(ReportError::InvalidCAbiReport);
    }
    Ok(())
}

/// Adds the digests and the sizes of the ELF to a validated measurement
/// report.
pub(crate) fn add_artifact_evidence(
    report: &mut Json,
    sizes: &Sizes,
    digests: &ArtifactDigests,
) -> Result<(), ReportError> {
    let reserved = report.member("stack_reserved_bytes").and_then(Json::integer);
    if reserved != Some(sizes.stack_reserved) {
        return Err(ReportError::StackReservationMismatch);
    }
    if sizes.static_storage.saturating_add(sizes.stack_reserved) > elf::SRAM_END - elf::SRAM_START {
        return Err(ReportError::StorageTooLarge);
    }
    report.push_member("elf_sha256", Json::ascii(digests.elf.as_bytes()));
    report.push_member("uf2_sha256", Json::ascii(digests.uf2.as_bytes()));
    report.push_member("linked_bytes", Json::Integer(sizes.linked));
    report.push_member("static_bytes", Json::Integer(sizes.static_storage));
    for list in ["measurements", "resources"] {
        let Some(Json::Array(items)) = report.member_mut(list) else { continue };
        for item in items.iter_mut() {
            add_item_sizes(item, sizes);
        }
    }
    Ok(())
}

/// Adds the sizes of the ELF, and the static storage plus the stack it used,
/// to one measurement or resource row.
fn add_item_sizes(item: &mut Json, sizes: &Sizes) {
    let Some(stack_bytes) = item.member(Field::StackBytes.key()).and_then(Json::integer) else {
        return;
    };
    let static_plus_stack = sizes.static_storage.saturating_add(stack_bytes);
    item.push_member("linked_bytes", Json::Integer(sizes.linked));
    item.push_member("static_bytes", Json::Integer(sizes.static_storage));
    item.push_member("static_plus_stack_bytes", Json::Integer(static_plus_stack));
}

/// Returns whether `value` is a string of the hex digits of `digest`.
fn is_digest(value: &Json, digest: &Digest) -> bool {
    value.is_ascii_bytes(digest.as_bytes())
}

/// Returns whether `item` is an object whose `case` is `case`.
fn case_is(item: &Json, case: Case) -> bool {
    item.member("case").is_some_and(|value| value.is_text(case.name()))
}

/// Returns the integer of `value` when it is an integer from `minimum` to
/// `maximum`, as `require_integer` of `pico2.py` accepts it.
fn integer_in(value: Option<&Json>, minimum: i128, maximum: i128) -> Option<i128> {
    value.and_then(Json::integer).filter(|number| (minimum..=maximum).contains(number))
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::{parser, tests, value};

    /// The Shield scratch size the tests take from the C header.
    const SHIELD: i128 = 3200;

    /// A report `pico2.py` accepts, with Shield scratch of 3200 bytes.
    const VALID: &str = concat!(
        r#"{"schema":3,"completed":true,"build_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source_sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","#,
        r#""board":"Raspberry Pi Pico 2","mcu":"RP2350","core":"Cortex-M33","chip_revision":2,"#,
        r#""active_core":0,"clock_hz":150000000,"timer":"DWT CYCCNT","#,
        r#""sdk_commit":"a1438dff1d38bd9c65dbd693f0e5db4b9ae91779","toolchain":"GNU-15.3.1","#,
        r#""abi":"softfp/eabi","flash":{"jedec_id":"ef4018","bytes":4194304},"#,
        r#""xip_cache":{"control":3,"bytes":16384,"line_bytes":8},"sample_count":31,"#,
        r#""measurements":["#,
        r#"{"case":"scale_u32_encode","operations_per_sample":1000,"samples_cycles":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"control_cycles":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"stack_bytes":128,"stack_baseline_bytes":64,"stack_guard_bytes":32,"stack_paint_boundary_bytes":112,"input_bytes":4,"output_bytes":4},"#,
        r#"{"case":"blake2_256_32_bytes","operations_per_sample":100,"samples_cycles":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"control_cycles":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"stack_bytes":128,"stack_baseline_bytes":64,"stack_guard_bytes":32,"stack_paint_boundary_bytes":112,"input_bytes":32,"output_bytes":32}"#,
        r#"],"stack_reserved_bytes":65536,"resources":["#,
        r#"{"case":"shield_keygen","input_bytes":64,"output_bytes":3584,"scratch_bytes":3200,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"shield_encrypt_max","input_bytes":8286,"output_bytes":8192,"scratch_bytes":3200,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"shield_unshield_max","input_bytes":10592,"output_bytes":7046,"scratch_bytes":3200,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"shield_proof_encode","input_bytes":381012,"output_bytes":4445,"scratch_bytes":68264,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"signing_shield_ed25519","input_bytes":8649,"output_bytes":1374,"scratch_bytes":3392,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"signing_shield_sr25519","input_bytes":8690,"output_bytes":1374,"scratch_bytes":3392,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"signing_shield_ecdsa","input_bytes":8650,"output_bytes":1376,"scratch_bytes":3392,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"signing_shield_ed25519_max","input_bytes":15588,"output_bytes":8313,"scratch_bytes":3392,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"signing_shield_sr25519_max","input_bytes":15629,"output_bytes":8313,"scratch_bytes":3392,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192},"#,
        r#"{"case":"signing_shield_ecdsa_max","input_bytes":15589,"output_bytes":8315,"scratch_bytes":3392,"stack_bytes":1024,"stack_baseline_bytes":128,"stack_guard_bytes":32,"stack_paint_boundary_bytes":192}"#,
        r#"]}"#,
    );

    /// A C ABI report `pico2.py` accepts.
    const C_ABI_VALID: &str = concat!(
        r#"{"schema":1,"completed":true,"build_id":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","#,
        r#""source_sha256":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","#,
        r#""board":"Raspberry Pi Pico 2","mcu":"RP2350","core":"Cortex-M33","#,
        r#""abi":"softfp/eabi","case":"sr25519_c_abi"}"#,
    );

    /// A value a change writes into the valid report.
    #[derive(Debug, Clone, Copy)]
    enum Raw {
        Bool(bool),
        EmptyArray,
        Float(f64),
        Int(i64),
        Null,
        Cycles { value: i64, count: usize },
        Text(&'static str),
    }

    /// A change of the valid report: a value set at a path, or a member
    /// removed from the object at a path.
    #[derive(Debug, Clone, Copy)]
    enum Change {
        Remove { path: &'static [&'static str], key: &'static str },
        Set { path: &'static [&'static str], raw: Raw },
    }

    /// Returns the change that sets `path` to `raw`.
    const fn set(path: &'static [&'static str], raw: &Raw) -> Change {
        Change::Set { path, raw: *raw }
    }

    /// Returns the change that removes `key` from the object at `path`.
    const fn remove(path: &'static [&'static str], key: &'static str) -> Change {
        Change::Remove { path, key }
    }

    /// What the report must match: the digests of `tests::digest(b'a')` and
    /// `tests::digest(b'b')`, and the test Shield scratch size.
    fn expected() -> Expected {
        Expected {
            build_id: tests::digest(b'a'),
            shield_scratch_bytes: SHIELD,
            source_sha256: tests::digest(b'b'),
        }
    }

    /// Returns the valid report.
    fn valid() -> Json {
        parser::parse(VALID.as_bytes()).unwrap()
    }

    /// Returns a schema 4 report with the published cases and fixture sizes.
    fn f0_report() -> Json {
        let mut report = changed(valid(), &set(&["schema"], &Raw::Int(4)));
        let Json::Array(items) = at(&mut report, &["measurements"]) else { panic!("not an array") };
        for (name, input, output) in [
            ("mini_secret_from_mnemonic", 93, 32),
            ("sr25519_keypair_from_mini_secret", 32, 96),
            ("sr25519_sign", 146, 64),
            ("sr25519_verify", 114, 0),
            ("metadata_proof_transaction_init", 2593, 32),
            ("shield_encrypt", 1288, 1194),
        ] {
            let cycles = Raw::Cycles { value: 1, count: 31 };
            let mut item = Json::Object(Vec::with_capacity(MEASUREMENT_FIELDS.len()));
            item.push_member("case", Json::String(value::units(name)));
            item.push_member("operations_per_sample", Json::Integer(1));
            item.push_member("input_bytes", Json::Integer(input));
            item.push_member("output_bytes", Json::Integer(output));
            item.push_member("stack_bytes", Json::Integer(4096));
            item.push_member("stack_baseline_bytes", Json::Integer(128));
            item.push_member("stack_guard_bytes", Json::Integer(32));
            item.push_member("stack_paint_boundary_bytes", Json::Integer(160));
            item.push_member("samples_cycles", json(&cycles));
            item.push_member("control_cycles", json(&cycles));
            items.push(item);
        }
        report
    }

    /// Returns the valid C ABI report.
    fn c_abi_valid() -> Json {
        parser::parse(C_ABI_VALID.as_bytes()).unwrap()
    }

    /// Returns the JSON value of `raw`.
    fn json(raw: &Raw) -> Json {
        match *raw {
            Raw::Bool(fact) => Json::Boolean(fact),
            Raw::EmptyArray => Json::Array(Vec::new()),
            Raw::Float(number) => Json::Float(number),
            Raw::Int(number) => Json::Integer(i128::from(number)),
            Raw::Null => Json::Null,
            Raw::Cycles { value, count } => {
                let mut items: Vec<Json> = Vec::new();
                for _ in 0..count {
                    items.push(Json::Integer(i128::from(value)));
                }
                Json::Array(items)
            }
            Raw::Text(text) => Json::String(value::units(text)),
        }
    }

    /// Returns the value at `path`: member keys and array indexes.
    fn at<'value>(value: &'value mut Json, path: &[&str]) -> &'value mut Json {
        let mut node = value;
        for segment in path {
            node = match segment.parse::<usize>() {
                Ok(index) => element(node, index),
                Err(_) => node.member_mut(segment).unwrap(),
            };
        }
        node
    }

    /// Returns item `index` of an array.
    fn element(node: &mut Json, index: usize) -> &mut Json {
        let Json::Array(items) = node else { panic!("not an array") };
        &mut items[index]
    }

    /// Returns `report` with `change` applied.
    fn changed(mut report: Json, change: &Change) -> Json {
        match *change {
            Change::Remove { path, key } => {
                let Json::Object(members) = at(&mut report, path) else { panic!("not an object") };
                members.retain(|member| !value::units_equal(&member.key, key));
            }
            Change::Set { path, raw } => {
                let (key, parent) = path.split_last().unwrap();
                let target = at(&mut report, parent);
                if target.member(key).is_none() && key.parse::<usize>().is_err() {
                    target.push_member(key, json(&raw));
                } else {
                    *at(target, &[key]) = json(&raw);
                }
            }
        }
        report
    }

    /// Validates the valid report with `change` applied.
    fn checked(change: &Change) -> Result<(), ReportError> {
        validate(&changed(valid(), change), &expected())
    }

    #[test]
    fn validate_accepts_the_valid_report() {
        assert_eq!(validate(&valid(), &expected()), Ok(()));
    }

    #[test]
    fn validate_accepts_f0_at_the_stack_limit() {
        let change = set(&["measurements", "7", "stack_bytes"], &Raw::Int(65_535));
        assert_eq!(validate(&changed(f0_report(), &change), &expected()), Ok(()));
    }

    #[test]
    fn validate_rejects_f0_when_one_case_is_missing() {
        let mut report = f0_report();
        let Json::Array(items) = at(&mut report, &["measurements"]) else { panic!("not an array") };
        assert!(items.pop().is_some());
        assert_eq!(validate(&report, &expected()), Err(ReportError::MeasurementsMismatch));
    }

    #[test]
    fn validate_rejects_reordered_f0_cases() {
        let mut report = f0_report();
        let Json::Array(items) = at(&mut report, &["measurements"]) else { panic!("not an array") };
        let [left, right] = items.get_disjoint_mut([2, 7]).unwrap();
        core::mem::swap(left, right);
        assert_eq!(validate(&report, &expected()), Err(ReportError::MeasurementsMismatch));
    }

    #[test]
    fn validate_rejects_f0_rows_in_schema_three() {
        let change = set(&["schema"], &Raw::Int(3));
        let report = changed(f0_report(), &change);
        assert_eq!(validate(&report, &expected()), Err(ReportError::MeasurementsMismatch));
    }

    #[test]
    fn validate_rejects_f0_with_a_different_stack_reservation() {
        let change = set(&["stack_reserved_bytes"], &Raw::Int(65_535));
        let report = changed(f0_report(), &change);
        assert_eq!(validate(&report, &expected()), Err(ReportError::InvalidStackReservation));
    }

    #[test]
    fn validate_rejects_f0_when_stack_usage_reaches_the_reservation() {
        let change = set(&["measurements", "7", "stack_bytes"], &Raw::Int(65_536));
        let failure =
            ReportError::InvalidMeasurement { case: Case::ShieldEncrypt, field: Field::StackBytes };
        assert_eq!(validate(&changed(f0_report(), &change), &expected()), Err(failure));
    }

    #[test]
    fn validate_keeps_the_base_cases_stack_limit_in_f0() {
        let change = set(&["measurements", "0", "stack_bytes"], &Raw::Int(2049));
        let failure = ReportError::InvalidMeasurement {
            case: Case::ScaleU32Encode,
            field: Field::StackBytes,
        };
        assert_eq!(validate(&changed(f0_report(), &change), &expected()), Err(failure));
    }

    #[test]
    fn validate_rejects_f0_with_different_case_sizes() {
        for (field, value) in
            [(Field::OperationsPerSample, 2), (Field::InputBytes, 1287), (Field::OutputBytes, 1195)]
        {
            let mut report = f0_report();
            *at(&mut report, &["measurements", "7", field.key()]) = Json::Integer(value);
            let failure = ReportError::InvalidMeasurement { case: Case::ShieldEncrypt, field };
            assert_eq!(validate(&report, &expected()), Err(failure));
        }
    }

    #[test]
    fn validate_rejects_f0_with_an_unpaired_series() {
        let change =
            set(&["measurements", "7", "control_cycles"], &Raw::Cycles { value: 1, count: 30 });
        let failure = ReportError::SampleCountMismatch {
            case: Case::ShieldEncrypt,
            field: Field::ControlCycles,
        };
        assert_eq!(validate(&changed(f0_report(), &change), &expected()), Err(failure));
    }

    #[test]
    fn validate_accepts_a_stack_that_reaches_the_paint_boundary() {
        let change = set(&["measurements", "0", "stack_bytes"], &Raw::Int(112));
        assert_eq!(checked(&change), Ok(()));
    }

    #[test]
    fn validate_accepts_control_cycles_that_overlap_the_samples() {
        let change =
            set(&["measurements", "0", "control_cycles"], &Raw::Cycles { value: 2, count: 31 });
        assert_eq!(checked(&change), Ok(()));
    }

    #[test]
    fn validate_rejects_a_measurement_without_its_stack_origin() {
        let mut report = valid();
        for key in ["stack_baseline_bytes", "stack_guard_bytes", "stack_paint_boundary_bytes"] {
            let Json::Object(members) = at(&mut report, &["measurements", "0"]) else {
                panic!("not an object")
            };
            members.retain(|member| !value::units_equal(&member.key, key));
        }
        let failure = ReportError::MeasurementFieldsMismatch { case: Case::ScaleU32Encode };
        assert_eq!(validate(&report, &expected()), Err(failure));
    }

    #[test]
    fn validate_rejects_an_unsupported_field() {
        for key in ["allocator_calls", "semantic_checksum", "unexpected"] {
            let mut report = valid();
            report.push_member(key, Json::Integer(0));
            assert_eq!(validate(&report, &expected()), Err(ReportError::FieldsMismatch), "{key}");
            let mut measured = valid();
            at(&mut measured, &["measurements", "0"]).push_member(key, Json::Integer(0));
            let failure = ReportError::MeasurementFieldsMismatch { case: Case::ScaleU32Encode };
            assert_eq!(validate(&measured, &expected()), Err(failure), "{key}");
        }
    }

    #[test]
    fn validate_rejects_the_report_level_cases_of_pico2_py() {
        let other = Raw::Text("cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc");
        let cases = [
            (remove(&[], "resources"), ReportError::FieldsMismatch),
            (remove(&[], "stack_reserved_bytes"), ReportError::FieldsMismatch),
            (set(&["allocator_calls"], &Raw::Int(0)), ReportError::FieldsMismatch),
            (set(&["completed"], &Raw::Bool(false)), ReportError::InvalidSchema),
            (set(&["schema"], &Raw::Float(3.0)), ReportError::InvalidSchema),
            (set(&["build_id"], &other), ReportError::BuildMismatch),
            (set(&["source_sha256"], &other), ReportError::SourceMismatch),
            (
                set(&["active_core"], &Raw::Bool(false)),
                ReportError::InvalidIdentity { field: Field::ActiveCore },
            ),
            (
                set(&["board"], &Raw::Text("Pico")),
                ReportError::InvalidIdentity { field: Field::Board },
            ),
        ];
        for (change, failure) in cases {
            assert_eq!(checked(&change), Err(failure), "{change:?}");
        }
    }

    #[test]
    fn validate_rejects_an_invalid_stack_reservation() {
        for raw in [Raw::Int(0), Raw::Bool(true), Raw::Float(1.0), Raw::Int(-1), Raw::Int(0x8_2001)]
        {
            let change = set(&["stack_reserved_bytes"], &raw);
            assert_eq!(checked(&change), Err(ReportError::InvalidStackReservation), "{raw:?}");
        }
    }

    #[test]
    fn validate_rejects_missing_resources() {
        for raw in [Raw::Null, Raw::EmptyArray] {
            let change = set(&["resources"], &raw);
            assert_eq!(checked(&change), Err(ReportError::ResourcesMismatch), "{raw:?}");
        }
    }

    #[test]
    fn validate_rejects_reordered_resources() {
        let mut report = valid();
        let Json::Array(rows) = at(&mut report, &["resources"]) else { panic!("not an array") };
        rows.reverse();
        assert_eq!(validate(&report, &expected()), Err(ReportError::ResourcesMismatch));
    }

    #[test]
    fn validate_rejects_resources_that_are_not_objects() {
        let mut report = valid();
        let Json::Array(rows) = at(&mut report, &["resources"]) else { panic!("not an array") };
        for row in rows {
            *row = Json::Null;
        }
        assert_eq!(validate(&report, &expected()), Err(ReportError::ResourcesMismatch));
    }

    #[test]
    fn validate_rejects_an_invalid_resource_field() {
        let fields = [
            ("input_bytes", Field::InputBytes),
            ("output_bytes", Field::OutputBytes),
            ("scratch_bytes", Field::ScratchBytes),
            ("stack_guard_bytes", Field::StackGuardBytes),
            ("stack_bytes", Field::StackBytes),
            ("stack_baseline_bytes", Field::StackBaselineBytes),
            ("stack_paint_boundary_bytes", Field::StackPaintBoundaryBytes),
        ];
        for (key, field) in fields {
            for raw in [Raw::Bool(true), Raw::Float(1.0), Raw::Int(-1), Raw::Int(65536)] {
                let mut report = valid();
                *at(&mut report, &["resources", "0", key]) = json(&raw);
                let failure = ReportError::InvalidResource { case: Case::ShieldKeygen, field };
                assert_eq!(validate(&report, &expected()), Err(failure), "{key} {raw:?}");
            }
        }
    }

    #[test]
    fn validate_rejects_a_resource_of_other_sizes_or_stack_order() {
        let keygen = Case::ShieldKeygen;
        let cases = [
            (
                set(&["resources", "0", "scratch_bytes"], &Raw::Int(3201)),
                ReportError::InvalidResource { case: keygen, field: Field::ScratchBytes },
            ),
            (
                set(&["resources", "4", "scratch_bytes"], &Raw::Int(3394)),
                ReportError::InvalidResource {
                    case: Case::SigningShieldEd25519,
                    field: Field::ScratchBytes,
                },
            ),
            (
                set(&["resources", "0", "input_bytes"], &Raw::Int(65)),
                ReportError::InvalidResource { case: keygen, field: Field::InputBytes },
            ),
            (
                set(&["resources", "0", "output_bytes"], &Raw::Int(3583)),
                ReportError::InvalidResource { case: keygen, field: Field::OutputBytes },
            ),
            (
                set(&["resources", "0", "stack_guard_bytes"], &Raw::Int(31)),
                ReportError::InvalidResource { case: keygen, field: Field::StackGuardBytes },
            ),
            (
                set(&["resources", "0", "stack_paint_boundary_bytes"], &Raw::Int(159)),
                ReportError::StackOriginTooLarge { case: keygen },
            ),
            (
                set(&["resources", "0", "stack_bytes"], &Raw::Int(191)),
                ReportError::StackOriginTooLarge { case: keygen },
            ),
            (
                set(&["resources", "0", "allocator_calls"], &Raw::Int(0)),
                ReportError::ResourceFieldsMismatch { case: keygen },
            ),
        ];
        for (change, failure) in cases {
            assert_eq!(checked(&change), Err(failure), "{change:?}");
        }
    }

    #[test]
    fn validate_rejects_an_invalid_measurement_stack() {
        let fields = [
            ("stack_baseline_bytes", Field::StackBaselineBytes),
            ("stack_guard_bytes", Field::StackGuardBytes),
            ("stack_paint_boundary_bytes", Field::StackPaintBoundaryBytes),
        ];
        for (key, field) in fields {
            for raw in [Raw::Bool(true), Raw::Float(1.0), Raw::Int(-1), Raw::Int(2049)] {
                let mut report = valid();
                *at(&mut report, &["measurements", "0", key]) = json(&raw);
                let failure = ReportError::InvalidMeasurement { case: Case::ScaleU32Encode, field };
                assert_eq!(validate(&report, &expected()), Err(failure), "{key} {raw:?}");
            }
        }
    }

    #[test]
    fn validate_rejects_a_measurement_of_other_fields_or_stack_order() {
        let scale = Case::ScaleU32Encode;
        let cases = [
            (
                remove(&["measurements", "0"], "stack_baseline_bytes"),
                ReportError::MeasurementFieldsMismatch { case: scale },
            ),
            (
                set(&["measurements", "0", "semantic_checksum"], &Raw::Int(0)),
                ReportError::MeasurementFieldsMismatch { case: scale },
            ),
            (
                set(&["measurements", "0", "stack_baseline_bytes"], &Raw::Int(81)),
                ReportError::StackOriginTooLarge { case: scale },
            ),
            (
                set(&["measurements", "0", "stack_guard_bytes"], &Raw::Int(31)),
                ReportError::InvalidMeasurement { case: scale, field: Field::StackGuardBytes },
            ),
            (
                set(&["measurements", "0", "stack_paint_boundary_bytes"], &Raw::Int(95)),
                ReportError::StackOriginTooLarge { case: scale },
            ),
            (
                set(&["measurements", "0", "stack_bytes"], &Raw::Int(111)),
                ReportError::StackOriginTooLarge { case: scale },
            ),
            (
                set(&["measurements", "0", "operations_per_sample"], &Raw::Float(1000.0)),
                ReportError::InvalidMeasurement { case: scale, field: Field::OperationsPerSample },
            ),
            (
                set(&["measurements", "1", "samples_cycles"], &Raw::Cycles { value: 1, count: 30 }),
                ReportError::SampleCountMismatch {
                    case: Case::Blake2b256,
                    field: Field::SamplesCycles,
                },
            ),
            (set(&["measurements"], &Raw::EmptyArray), ReportError::MeasurementsMismatch),
        ];
        for (change, failure) in cases {
            assert_eq!(checked(&change), Err(failure), "{change:?}");
        }
    }

    #[test]
    fn validate_rejects_reordered_measurements() {
        let mut report = valid();
        let Json::Array(items) = at(&mut report, &["measurements"]) else { panic!("not an array") };
        items.reverse();
        assert_eq!(validate(&report, &expected()), Err(ReportError::MeasurementsMismatch));
    }

    #[test]
    fn validate_rejects_an_invalid_cycle_count() {
        for (key, field) in
            [("samples_cycles", Field::SamplesCycles), ("control_cycles", Field::ControlCycles)]
        {
            for raw in [
                Raw::Int(0),
                Raw::Bool(true),
                Raw::Float(1.0),
                Raw::Int(-1),
                Raw::Int(0x1_0000_0000),
            ] {
                let mut report = valid();
                *at(&mut report, &["measurements", "0", key, "0"]) = json(&raw);
                let failure = ReportError::InvalidMeasurement { case: Case::ScaleU32Encode, field };
                assert_eq!(validate(&report, &expected()), Err(failure), "{key} {raw:?}");
            }
        }
    }

    #[test]
    fn validate_rejects_an_invalid_board_flash_or_cache() {
        let cases = [
            (set(&["chip_revision"], &Raw::Int(16)), ReportError::InvalidChipRevision),
            (set(&["chip_revision"], &Raw::Int(0)), ReportError::InvalidChipRevision),
            (set(&["toolchain"], &Raw::Text("GNU 15")), ReportError::InvalidToolchain),
            (set(&["toolchain"], &Raw::Text("")), ReportError::InvalidToolchain),
            (set(&["flash"], &Raw::Null), ReportError::InvalidFlash),
            (remove(&["flash"], "bytes"), ReportError::InvalidFlash),
            (set(&["flash", "jedec_id"], &Raw::Text("EF4018")), ReportError::InvalidJedecId),
            (set(&["flash", "jedec_id"], &Raw::Text("ef401")), ReportError::InvalidJedecId),
            (set(&["flash", "jedec_id"], &Raw::Text("ffffff")), ReportError::InvalidFlashIdentity),
            (set(&["flash", "bytes"], &Raw::Int(2_097_152)), ReportError::InvalidFlashIdentity),
            (set(&["xip_cache"], &Raw::Null), ReportError::InvalidCache),
            (set(&["xip_cache", "control"], &Raw::Int(-1)), ReportError::InvalidCacheControl),
            (set(&["xip_cache", "control"], &Raw::Int(0)), ReportError::InvalidCacheState),
            (set(&["xip_cache", "control"], &Raw::Int(0xB)), ReportError::InvalidCacheState),
            (set(&["xip_cache", "bytes"], &Raw::Int(8192)), ReportError::InvalidCacheGeometry),
        ];
        for (change, failure) in cases {
            assert_eq!(checked(&change), Err(failure), "{change:?}");
        }
    }

    #[test]
    fn validate_c_abi_accepts_the_valid_report() {
        assert_eq!(
            validate_c_abi(&c_abi_valid(), &tests::digest(b'a'), &tests::digest(b'b')),
            Ok(())
        );
    }

    #[test]
    fn validate_c_abi_rejects_the_cases_of_pico2_py() {
        let cases = [
            set(&["completed"], &Raw::Bool(false)),
            set(&["schema"], &Raw::Bool(true)),
            set(&["measurements"], &Raw::EmptyArray),
            set(&["case"], &Raw::Text("ed25519_c_abi")),
        ];
        for change in cases {
            let report = changed(c_abi_valid(), &change);
            let result = validate_c_abi(&report, &tests::digest(b'a'), &tests::digest(b'b'));
            assert_eq!(result, Err(ReportError::InvalidCAbiReport), "{change:?}");
        }
        let stale = validate_c_abi(&c_abi_valid(), &tests::digest(b'c'), &tests::digest(b'b'));
        assert_eq!(stale, Err(ReportError::InvalidCAbiReport));
    }

    #[test]
    fn add_artifact_evidence_appends_the_digests_and_the_sizes() {
        let mut report = valid();
        let sizes = Sizes { linked: 300_000, stack_reserved: 65536, static_storage: 20_000 };
        let digests = ArtifactDigests { elf: tests::digest(b'c'), uf2: tests::digest(b'd') };
        add_artifact_evidence(&mut report, &sizes, &digests).unwrap();
        assert!(report.member("uf2_sha256").unwrap().is_ascii_bytes(&[b'd'; 64]));
        assert_eq!(report.member("static_bytes").and_then(Json::integer), Some(20_000));
        let row = at(&mut report, &["resources", "9"]);
        assert_eq!(row.member("linked_bytes").and_then(Json::integer), Some(300_000));
        assert_eq!(row.member("static_plus_stack_bytes").and_then(Json::integer), Some(21_024));
    }

    #[test]
    fn add_artifact_evidence_rejects_another_stack_reservation() {
        let sizes = Sizes { linked: 1, stack_reserved: 4096, static_storage: 1 };
        let digests = ArtifactDigests { elf: tests::digest(b'c'), uf2: tests::digest(b'd') };
        let result = add_artifact_evidence(&mut valid(), &sizes, &digests);
        assert_eq!(result, Err(ReportError::StackReservationMismatch));
    }

    #[test]
    fn add_artifact_evidence_accepts_storage_that_fills_the_sram() {
        let static_storage = elf::SRAM_END - elf::SRAM_START - 65536;
        let sizes = Sizes { linked: 1, stack_reserved: 65536, static_storage };
        let digests = ArtifactDigests { elf: tests::digest(b'c'), uf2: tests::digest(b'd') };
        assert_eq!(add_artifact_evidence(&mut valid(), &sizes, &digests), Ok(()));
    }

    #[test]
    fn add_artifact_evidence_rejects_storage_past_the_sram() {
        let static_storage = elf::SRAM_END - elf::SRAM_START - 65536 + 1;
        let sizes = Sizes { linked: 1, stack_reserved: 65536, static_storage };
        let digests = ArtifactDigests { elf: tests::digest(b'c'), uf2: tests::digest(b'd') };
        let result = add_artifact_evidence(&mut valid(), &sizes, &digests);
        assert_eq!(result, Err(ReportError::StorageTooLarge));
    }
}
