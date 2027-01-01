//! Sampling, summary statistics, observation helpers and JSON conversion for benchmark cases.

use core::hint;
use core::num::NonZero;

use crate::error::BenchError;
use crate::json::{self, Json};

/// Number of timed samples collected per benchmark case.
pub(crate) const SAMPLE_COUNT: usize = 31;

/// Package name emitted in JSON results.
const LIBRARY_NAME: &str = "Bittensor Metal";

/// Package version emitted in JSON results.
const LIBRARY_VERSION: &str = "0.2.1";

/// Toolchain version emitted in JSON results.
const TOOLCHAIN_VERSION: &str = "rustc 1.100.0";

/// Seed used for `System.Account` leaf checksums across comparators.
pub(crate) const SYSTEM_ACCOUNT_CHECKSUM_SEED: u64 = 0x6A09_E667_F3BC_C909;

/// Number of numeric leaves folded from one `System.Account` value.
pub(crate) const SYSTEM_ACCOUNT_LEAF_COUNT: usize = 8;

/// Mixing multiplier for `System.Account` leaf checksums.
const SYSTEM_ACCOUNT_MIX_MULTIPLIER: u64 = 0x9E37_79B1_85EB_CA87;

/// Bit position of the top bit of a `u128` flag word.
const FLAG_TOP_BIT: u32 = 127;

/// First rotation in [`mix_system_account_leaf`].
const MIX_ROTATE_FIRST: u32 = 7;

/// Second rotation in [`mix_system_account_leaf`].
const MIX_ROTATE_SECOND: u32 = 11;

/// Compile-time target description for macOS arm64.
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
const TARGET_LABEL: &str = "aarch64-macos-none";

/// Compile-time target description for macOS x86-64.
#[cfg(all(target_arch = "x86_64", target_os = "macos"))]
const TARGET_LABEL: &str = "x86_64-macos-none";

/// Compile-time target description for Linux arm64.
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
const TARGET_LABEL: &str = "aarch64-linux-gnu";

/// Compile-time target description for Linux x86-64.
#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
const TARGET_LABEL: &str = "x86_64-linux-gnu";

/// Compile-time target description for other hosts.
#[cfg(not(any(
    all(target_arch = "aarch64", target_os = "macos"),
    all(target_arch = "x86_64", target_os = "macos"),
    all(target_arch = "aarch64", target_os = "linux"),
    all(target_arch = "x86_64", target_os = "linux"),
)))]
const TARGET_LABEL: &str = "unknown-host";

/// Monotonic nanosecond clock injected by `main` or deterministic tests.
pub(crate) trait Clock {
    /// Returns monotonic nanoseconds since an arbitrary fixed epoch.
    fn now_nanos(&mut self) -> Result<u64, BenchError>;
}

/// Comparison row identity emitted alongside a benchmark result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Comparison {
    /// Comparison group name.
    pub group: &'static str,
    /// Case name inside `group`.
    pub case: &'static str,
    /// Optional implementation qualifier (for example `"Rust"` or `"C in-unit"`).
    pub implementation: Option<&'static str>,
    /// Input byte length reported for throughput tables.
    pub input_bytes: Option<usize>,
    /// Operations per sample override; zero inherits the case operation count.
    pub operations: u64,
    /// Whether the comparison table displays aggregate sample latency rather than per-op latency.
    pub aggregate: bool,
}

impl Comparison {
    /// Creates a comparison identity with default optional fields.
    pub(crate) const fn new(group: &'static str, case: &'static str) -> Self {
        Self {
            group,
            case,
            implementation: None,
            input_bytes: None,
            operations: 0,
            aggregate: false,
        }
    }

    /// Serializes this comparison identity into JSON.
    pub(crate) fn to_json(self) -> Json {
        Json::Object(vec![
            ("group", Json::Text(String::from(self.group))),
            ("case", Json::Text(String::from(self.case))),
            ("implementation", json::optional_str(self.implementation)),
            ("input_bytes", json::optional_usize(self.input_bytes)),
            ("operations", Json::Unsigned(self.operations)),
            ("aggregate", Json::Bool(self.aggregate)),
        ])
    }
}

/// Static metadata describing one benchmark case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CaseMeta {
    /// Stable benchmark case name.
    pub name: &'static str,
    /// Human-readable input description.
    pub input: &'static str,
    /// Number of operations executed in one sample.
    pub operations: u64,
    /// Caller-owned workspace capacity in bytes, if applicable.
    pub caller_workspace_bytes: Option<usize>,
    /// Transient scratch capacity in bytes, if applicable.
    pub scratch_bytes: Option<usize>,
    /// Output byte length, if applicable.
    pub output_bytes: Option<usize>,
    /// Expected observation checksum checked against every sample.
    pub expected_observation: Option<u64>,
    /// Comparison identities bound to this benchmark case.
    pub comparisons: &'static [Comparison],
}

impl CaseMeta {
    /// Constructs default metadata for a single-operation benchmark case.
    pub(crate) const fn base(name: &'static str, input: &'static str) -> Self {
        Self {
            name,
            input,
            operations: 1,
            caller_workspace_bytes: None,
            scratch_bytes: None,
            output_bytes: None,
            expected_observation: None,
            comparisons: &[],
        }
    }

    /// Sets the per-sample operation count.
    pub(crate) const fn with_ops(mut self, operations: u64) -> Self {
        self.operations = operations;
        self
    }

    /// Sets the caller-owned workspace capacity in bytes.
    pub(crate) const fn with_workspace(mut self, bytes: usize) -> Self {
        self.caller_workspace_bytes = Some(bytes);
        self
    }

    /// Sets the transient scratch capacity in bytes.
    pub(crate) const fn with_scratch(mut self, bytes: usize) -> Self {
        self.scratch_bytes = Some(bytes);
        self
    }

    /// Sets the output buffer extent in bytes.
    pub(crate) const fn with_output(mut self, bytes: usize) -> Self {
        self.output_bytes = Some(bytes);
        self
    }

    /// Sets the expected deterministic observation checksum.
    pub(crate) const fn with_expected(mut self, checksum: u64) -> Self {
        self.expected_observation = Some(checksum);
        self
    }

    /// Attaches comparison identities to this case.
    pub(crate) const fn with_comparisons(mut self, comparisons: &'static [Comparison]) -> Self {
        self.comparisons = comparisons;
        self
    }
}

/// Summary statistics over a non-empty slice of sample durations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SampleSummary {
    /// Middle value of the sorted samples.
    pub median: u64,
    /// Smallest sample.
    pub minimum: u64,
    /// Largest sample.
    pub maximum: u64,
    /// Median absolute deviation from [`Self::median`].
    pub mad: u64,
}

/// Measured result of one benchmark case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Measurement {
    /// Case metadata.
    pub meta: CaseMeta,
    /// Deterministic checksum observed from every sample.
    pub observed_checksum: u64,
    /// Raw nanosecond durations for every sample.
    pub samples_ns: Vec<u64>,
    /// Summary statistics over [`Self::samples_ns`].
    pub summary: SampleSummary,
}

impl Measurement {
    /// Serializes this measurement to the JSON schema consumed by the comparison runner.
    pub(crate) fn to_json(&self) -> Json {
        let comparisons = self.meta.comparisons.iter().copied().map(Comparison::to_json).collect();
        let samples = self.samples_ns.iter().copied().map(Json::Unsigned).collect();
        let amortized = self.summary.median.checked_div(self.meta.operations).unwrap_or(0);
        Json::Object(vec![
            ("library", Json::Text(String::from(LIBRARY_NAME))),
            ("version", Json::Text(String::from(LIBRARY_VERSION))),
            ("case", Json::Text(String::from(self.meta.name))),
            ("input", Json::Text(String::from(self.meta.input))),
            ("toolchain", Json::Text(String::from(TOOLCHAIN_VERSION))),
            ("target", Json::Text(String::from(TARGET_LABEL))),
            ("operations", Json::Unsigned(self.meta.operations)),
            ("caller_workspace_bytes", json::optional_usize(self.meta.caller_workspace_bytes)),
            ("scratch_bytes", json::optional_usize(self.meta.scratch_bytes)),
            ("output_bytes", json::optional_usize(self.meta.output_bytes)),
            ("observed_checksum", Json::Unsigned(self.observed_checksum)),
            ("comparisons", Json::Array(comparisons)),
            ("samples_ns", Json::Array(samples)),
            ("instruction_counter", Json::Null),
            ("samples_instructions", Json::Null),
            ("median_instructions", Json::Null),
            ("median_ns", Json::Unsigned(self.summary.median)),
            ("min_ns", Json::Unsigned(self.summary.minimum)),
            ("max_ns", Json::Unsigned(self.summary.maximum)),
            ("median_absolute_deviation_ns", Json::Unsigned(self.summary.mad)),
            ("amortized_median_ns_per_operation", Json::Unsigned(amortized)),
        ])
    }
}

/// Prevents the optimizer from constant-folding or discarding a benchmark input or result.
#[expect(
    clippy::disallowed_methods,
    reason = "PERF-7: benchmark barrier keeps measured inputs and outputs opaque to the optimizer"
)]
pub(crate) fn opaque<T>(value: T) -> T {
    hint::black_box(value)
}

/// Computes the standard byte observation checksum: `len + first + last` (wrapping).
pub(crate) fn observe_bytes(bytes: &[u8]) -> u64 {
    let Some((&first, _)) = bytes.split_first() else { return 0 };
    let Some((&last, _)) = bytes.split_last() else { return 0 };
    let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    len.wrapping_add(u64::from(first)).wrapping_add(u64::from(last))
}

/// Mixes one numeric `System.Account` leaf into `checksum`, matching the comparator formula.
pub(crate) const fn mix_system_account_leaf(checksum: u64, value: u128) -> u64 {
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] =
        value.to_le_bytes();
    let low = u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7]);
    let high = u64::from_le_bytes([b8, b9, b10, b11, b12, b13, b14, b15]);
    let mixed =
        (checksum.rotate_left(MIX_ROTATE_FIRST) ^ low).wrapping_mul(SYSTEM_ACCOUNT_MIX_MULTIPLIER);
    mixed.rotate_left(MIX_ROTATE_SECOND) ^ high
}

/// Computes the expected checksum over `count` synthetic `System.Account` payloads.
pub(crate) fn expected_system_account_checksum(count: usize) -> u64 {
    let mut checksum = SYSTEM_ACCOUNT_CHECKSUM_SEED;
    for index in 0..count {
        let base = u128::try_from(index).unwrap_or(u128::MAX);
        for offset in [3_u128, 1, 2, 3, 4, 5, 6] {
            checksum = mix_system_account_leaf(checksum, base.wrapping_add(offset));
        }
        let flags = (1_u128 << FLAG_TOP_BIT) | base.wrapping_add(7);
        checksum = mix_system_account_leaf(checksum, flags);
    }
    checksum
}

/// Summarizes a non-empty slice of nanosecond samples with median, bounds and MAD.
pub(crate) fn summarize_samples(samples: &[u64]) -> Result<SampleSummary, BenchError> {
    let mut sorted = Vec::from(samples);
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    let &minimum = sorted.first().ok_or(BenchError::InvalidClockSample)?;
    let &maximum = sorted.last().ok_or(BenchError::InvalidClockSample)?;
    let &median = sorted.get(middle).ok_or(BenchError::InvalidClockSample)?;
    let mut deviations: Vec<u64> = samples.iter().map(|&sample| sample.abs_diff(median)).collect();
    deviations.sort_unstable();
    let &mad = deviations.get(middle).ok_or(BenchError::InvalidClockSample)?;
    Ok(SampleSummary { median, minimum, maximum, mad })
}

/// Executes one reference run and `sample_count` timed runs of `operation`, checking determinism.
pub(crate) fn case<C: Clock, F: FnMut() -> Result<u64, BenchError>>(
    meta: &CaseMeta,
    sample_count: NonZero<usize>,
    clock: &mut C,
    mut operation: F,
) -> Result<Measurement, BenchError> {
    if meta.operations == 0 {
        return Err(BenchError::InvalidOperationCount);
    }
    let reference = opaque(operation()?);
    if let Some(expected) = meta.expected_observation
        && reference != expected
    {
        return Err(BenchError::OutputMismatch);
    }
    let mut samples_ns = Vec::with_capacity(sample_count.get());
    for _ in 0..sample_count.get() {
        let start = clock.now_nanos()?;
        let observation = opaque(operation()?);
        let end = clock.now_nanos()?;
        if observation != reference {
            return Err(BenchError::OutputMismatch);
        }
        let elapsed = end.checked_sub(start).ok_or(BenchError::InvalidClockSample)?;
        samples_ns.push(elapsed);
    }
    let summary = summarize_samples(&samples_ns)?;
    Ok(Measurement { meta: *meta, observed_checksum: reference, samples_ns, summary })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic clock advancing by 10 nanoseconds per reading.
    struct SteppingClock {
        /// Current nanosecond reading.
        nanos: u64,
    }

    impl Clock for SteppingClock {
        fn now_nanos(&mut self) -> Result<u64, BenchError> {
            let current = self.nanos;
            self.nanos = self.nanos.saturating_add(10);
            Ok(current)
        }
    }

    #[test]
    fn summarize_samples_computes_median_bounds_and_mad_for_31_samples() {
        let samples: Vec<u64> = (1_u64..=31).rev().collect();
        let summary = summarize_samples(&samples).unwrap();
        assert_eq!(summary, SampleSummary { median: 16, minimum: 1, maximum: 31, mad: 8 });
    }

    #[test]
    fn case_runs_one_reference_plus_requested_samples() {
        let mut runs = 0_usize;
        let meta = CaseMeta::base("probe", "constant").with_expected(7);
        let mut clock = SteppingClock { nanos: 0 };
        let measurement = case(&meta, NonZero::new(SAMPLE_COUNT).unwrap(), &mut clock, || {
            runs += 1;
            Ok(7)
        })
        .unwrap();
        assert_eq!(runs, 1 + SAMPLE_COUNT);
        assert_eq!(measurement.samples_ns.len(), SAMPLE_COUNT);
        assert_eq!(measurement.observed_checksum, 7);
        assert_eq!(measurement.summary.median, 10);
    }
}
