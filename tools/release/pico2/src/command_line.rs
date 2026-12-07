//! The command line of `pico2`.
//!
//! The options are those of `pico2.py`, without its `--test` mode, whose
//! cases are the unit tests of this package, and with `--flash`. Each option
//! is given at most once, as `--name value`.

use core::str::FromStr;
use core::time::Duration;
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

/// The usage line.
pub(crate) const USAGE: &str = "usage: pico2 [--check-elf | --check-c-abi-elf | --capture-c-abi | \
--check-constant-time-elf | --capture-constant-time | --flash] [--device DEVICE] [--elf ELF] \
[--output OUTPUT] [--samples SAMPLES] [--seed SEED] [--timeout SECONDS]";

/// Seconds a capture or a flash waits when `--timeout` is not given.
const DEFAULT_TIMEOUT_SECONDS: u64 = 30;

/// Most samples per row of a constant-time capture.
pub(crate) const MAX_SAMPLES: u16 = 8192;

/// Digits of the nanoseconds of a timeout.
const NANOSECOND_DIGITS: u32 = 9;

/// Radix of the numbers on the command line.
const DECIMAL_RADIX: u64 = 10;

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Arguments {
    /// Capture the report of the C ABI firmware and print it.
    CaptureCAbi(Device),
    /// Capture the rows of a constant-time firmware and print the summary.
    CaptureConstantTime(ConstantTime),
    /// Capture the measurement report and write it to a file.
    CaptureReport {
        /// The device and the firmware.
        device: Device,
        /// The file the report is written to.
        output: PathBuf,
    },
    /// Check the C ABI firmware ELF.
    CheckCAbiElf {
        /// The ELF.
        elf: PathBuf,
    },
    /// Check a constant-time firmware ELF.
    CheckConstantTimeElf {
        /// The ELF.
        elf: PathBuf,
    },
    /// Check the measurement firmware ELF.
    CheckElf {
        /// The ELF.
        elf: PathBuf,
    },
    /// Flash a firmware and wait for its serial device.
    Flash(Device),
    /// Print the usage line.
    Help,
}

/// A serial device, the firmware it runs, and how long to wait for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Device {
    /// The firmware ELF.
    pub elf: PathBuf,
    /// The path of the serial device.
    pub path: PathBuf,
    /// How long to wait.
    pub timeout: Duration,
}

/// The arguments of a constant-time capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConstantTime {
    /// The device and the firmware.
    pub device: Device,
    /// The prefix of the capture files.
    pub prefix: PathBuf,
    /// Samples per row, from 1 to [`MAX_SAMPLES`].
    pub samples: u16,
    /// The seed of the firmware's inputs.
    pub seed: u64,
}

/// Reasons a command line is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArgumentsError {
    /// Two modes are given.
    DuplicateMode {
        /// One-based position of the second mode.
        position: usize,
    },
    /// An option is given twice.
    DuplicateOption {
        /// One-based position of the second occurrence.
        position: usize,
    },
    /// An argument is not Unicode text.
    InvalidEncoding {
        /// One-based position of the argument.
        position: usize,
    },
    /// A value is not a number in the range of its option.
    InvalidNumber {
        /// One-based position of the value.
        position: usize,
    },
    /// `--samples` is not from 1 to [`MAX_SAMPLES`].
    InvalidSamples,
    /// The mode needs an option that is not given.
    MissingOption {
        /// The option.
        option: Parameter,
    },
    /// An option has no value after it.
    MissingValue {
        /// One-based position of the option.
        position: usize,
    },
    /// An argument is not an option.
    UnexpectedArgument {
        /// One-based position of the argument.
        position: usize,
    },
    /// An option is not known.
    UnknownOption {
        /// One-based position of the option.
        position: usize,
    },
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(
    failure: ArgumentsError,
    diagnostics: &mut W,
) -> io::Result<()> {
    match failure {
        ArgumentsError::DuplicateMode { position } => {
            write!(diagnostics, "argument {position} is a second mode")
        }
        ArgumentsError::DuplicateOption { position } => {
            write!(diagnostics, "argument {position} repeats an option")
        }
        ArgumentsError::InvalidEncoding { position } => {
            write!(diagnostics, "argument {position} is not Unicode text")
        }
        ArgumentsError::InvalidNumber { position } => {
            write!(diagnostics, "argument {position} is not a number in range")
        }
        ArgumentsError::InvalidSamples => {
            write!(diagnostics, "--samples is not from 1 to {MAX_SAMPLES}")
        }
        ArgumentsError::MissingOption { option } => {
            write!(diagnostics, "the mode requires {}", option.flag())
        }
        ArgumentsError::MissingValue { position } => {
            write!(diagnostics, "argument {position} needs a value")
        }
        ArgumentsError::UnexpectedArgument { position } => {
            write!(diagnostics, "argument {position} is not an option")
        }
        ArgumentsError::UnknownOption { position } => {
            write!(diagnostics, "argument {position} is not a known option")
        }
    }
}

/// The options that take a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Parameter {
    /// `--device`.
    Device,
    /// `--elf`.
    Elf,
    /// `--output`.
    Output,
    /// `--samples`.
    Samples,
    /// `--seed`.
    Seed,
    /// `--timeout`.
    Timeout,
}

impl Parameter {
    /// Returns the flag of the option.
    pub(crate) const fn flag(self) -> &'static str {
        match self {
            Self::Device => "--device",
            Self::Elf => "--elf",
            Self::Output => "--output",
            Self::Samples => "--samples",
            Self::Seed => "--seed",
            Self::Timeout => "--timeout",
        }
    }

    /// Returns the option that `flag` names, or `None`.
    fn named(flag: &str) -> Option<Self> {
        match flag {
            "--device" => Some(Self::Device),
            "--elf" => Some(Self::Elf),
            "--output" => Some(Self::Output),
            "--samples" => Some(Self::Samples),
            "--seed" => Some(Self::Seed),
            "--timeout" => Some(Self::Timeout),
            _ => None,
        }
    }
}

/// The modes of the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `--capture-c-abi`.
    CaptureCAbi,
    /// `--capture-constant-time`.
    CaptureConstantTime,
    /// No mode option: the measurement capture.
    CaptureReport,
    /// `--check-c-abi-elf`.
    CheckCAbiElf,
    /// `--check-constant-time-elf`.
    CheckConstantTimeElf,
    /// `--check-elf`.
    CheckElf,
    /// `--flash`.
    Flash,
}

impl Mode {
    /// Returns the mode `flag` selects, or `None` when it selects none.
    fn named(flag: &str) -> Option<Self> {
        match flag {
            "--check-elf" => Some(Self::CheckElf),
            "--check-c-abi-elf" => Some(Self::CheckCAbiElf),
            "--capture-c-abi" => Some(Self::CaptureCAbi),
            "--check-constant-time-elf" => Some(Self::CheckConstantTimeElf),
            "--capture-constant-time" => Some(Self::CaptureConstantTime),
            "--flash" => Some(Self::Flash),
            _ => None,
        }
    }
}

/// The options as they were given.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Options {
    /// `--device`.
    device: Option<PathBuf>,
    /// `--elf`.
    elf: Option<PathBuf>,
    /// The mode option.
    mode: Option<Mode>,
    /// `--output`.
    output: Option<PathBuf>,
    /// `--samples`.
    samples: Option<u16>,
    /// `--seed`.
    seed: Option<u64>,
    /// `--timeout`.
    timeout: Option<Duration>,
}

impl Options {
    /// No option given.
    const EMPTY: Self = Self {
        device: None,
        elf: None,
        mode: None,
        output: None,
        samples: None,
        seed: None,
        timeout: None,
    };

    /// Stores `value`, at `position`, as the value of `parameter`.
    fn store(
        &mut self,
        parameter: Parameter,
        value: &OsString,
        position: usize,
    ) -> Result<(), ArgumentsError> {
        let duplicate = ArgumentsError::DuplicateOption { position: position.saturating_sub(1) };
        match parameter {
            Parameter::Device => set(&mut self.device, PathBuf::from(value), duplicate),
            Parameter::Elf => set(&mut self.elf, PathBuf::from(value), duplicate),
            Parameter::Output => set(&mut self.output, PathBuf::from(value), duplicate),
            Parameter::Samples => set(&mut self.samples, number(value, position)?, duplicate),
            Parameter::Seed => set(&mut self.seed, number(value, position)?, duplicate),
            Parameter::Timeout => set(&mut self.timeout, seconds(value, position)?, duplicate),
        }
    }

    /// Builds the arguments of the mode from the options it needs.
    fn into_arguments(self) -> Result<Arguments, ArgumentsError> {
        let elf = required(self.elf, Parameter::Elf);
        match self.mode.unwrap_or(Mode::CaptureReport) {
            Mode::CheckElf => Ok(Arguments::CheckElf { elf: elf? }),
            Mode::CheckCAbiElf => Ok(Arguments::CheckCAbiElf { elf: elf? }),
            Mode::CheckConstantTimeElf => Ok(Arguments::CheckConstantTimeElf { elf: elf? }),
            Mode::CaptureCAbi => {
                Ok(Arguments::CaptureCAbi(device(self.device, elf?, self.timeout)?))
            }
            Mode::Flash => Ok(Arguments::Flash(device(self.device, elf?, self.timeout)?)),
            Mode::CaptureReport => {
                let device = device(self.device, elf?, self.timeout)?;
                let output = required(self.output, Parameter::Output)?;
                Ok(Arguments::CaptureReport { device, output })
            }
            Mode::CaptureConstantTime => {
                let device = device(self.device, elf?, self.timeout)?;
                let prefix = required(self.output, Parameter::Output)?;
                let samples = required(self.samples, Parameter::Samples)?;
                if !(1..=MAX_SAMPLES).contains(&samples) {
                    return Err(ArgumentsError::InvalidSamples);
                }
                let seed = required(self.seed, Parameter::Seed)?;
                Ok(Arguments::CaptureConstantTime(ConstantTime { device, prefix, samples, seed }))
            }
        }
    }
}

impl Arguments {
    /// Parses the arguments that follow the program name.
    ///
    /// Properties: totality, for every command line the function returns
    /// `Ok` or `Err`. No fuzz target exists: the workspace has not set up `cargo fuzz`.
    pub(crate) fn parse(raw: &[OsString]) -> Result<Self, ArgumentsError> {
        let mut options = Options::EMPTY;
        let mut arguments = (1_usize..).zip(raw);
        // Bound: each pass takes one or two arguments, and the loop ends after the last.
        while let Some((position, argument)) = arguments.next() {
            let text = argument.to_str().ok_or(ArgumentsError::InvalidEncoding { position })?;
            if matches!(text, "-h" | "--help") {
                return Ok(Self::Help);
            }
            if let Some(mode) = Mode::named(text) {
                set(&mut options.mode, mode, ArgumentsError::DuplicateMode { position })?;
                continue;
            }
            let Some(parameter) = Parameter::named(text) else {
                return Err(rejected(text, position));
            };
            let Some((value_position, value)) = arguments.next() else {
                return Err(ArgumentsError::MissingValue { position });
            };
            options.store(parameter, value, value_position)?;
        }
        options.into_arguments()
    }
}

/// Returns why the argument `text` at `position`, which is neither a mode
/// nor an option, is rejected.
fn rejected(text: &str, position: usize) -> ArgumentsError {
    if text.starts_with('-') {
        return ArgumentsError::UnknownOption { position };
    }
    ArgumentsError::UnexpectedArgument { position }
}

/// Returns the value of an option the mode needs.
fn required<T>(value: Option<T>, parameter: Parameter) -> Result<T, ArgumentsError> {
    value.ok_or(ArgumentsError::MissingOption { option: parameter })
}

/// Builds the device of a mode that talks to the Pico 2.
fn device(
    path: Option<PathBuf>,
    elf: PathBuf,
    timeout: Option<Duration>,
) -> Result<Device, ArgumentsError> {
    let path = required(path, Parameter::Device)?;
    let timeout = timeout.unwrap_or(Duration::from_secs(DEFAULT_TIMEOUT_SECONDS));
    Ok(Device { elf, path, timeout })
}

/// Stores `value` in an option that is not yet given, or returns `duplicate`.
fn set<T>(slot: &mut Option<T>, value: T, duplicate: ArgumentsError) -> Result<(), ArgumentsError> {
    if slot.is_some() {
        return Err(duplicate);
    }
    *slot = Some(value);
    Ok(())
}

/// Parses the value at `position` as a decimal number.
fn number<T: FromStr>(raw: &OsString, position: usize) -> Result<T, ArgumentsError> {
    let Some(text) = raw.to_str() else { return Err(ArgumentsError::InvalidEncoding { position }) };
    if !is_digits(text) {
        return Err(ArgumentsError::InvalidNumber { position });
    }
    let Ok(value) = text.parse() else { return Err(ArgumentsError::InvalidNumber { position }) };
    Ok(value)
}

/// Parses the value at `position` as decimal seconds, such as `30` or
/// `2.5`; digits past the nanosecond are dropped.
fn seconds(raw: &OsString, position: usize) -> Result<Duration, ArgumentsError> {
    let invalid = ArgumentsError::InvalidNumber { position };
    let Some(text) = raw.to_str() else { return Err(ArgumentsError::InvalidEncoding { position }) };
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let empty = whole.is_empty() && fraction.is_empty();
    if empty || !is_digits(whole) || !is_digits(fraction) {
        return Err(invalid);
    }
    let seconds: u64 = if whole.is_empty() {
        0
    } else {
        let Ok(parsed) = whole.parse() else { return Err(invalid) };
        parsed
    };
    let mut digits = fraction.bytes();
    let mut nanoseconds: u64 = 0;
    for _ in 0..NANOSECOND_DIGITS {
        let digit = digits.next().unwrap_or(b'0').saturating_sub(b'0');
        nanoseconds = nanoseconds.saturating_mul(DECIMAL_RADIX).saturating_add(u64::from(digit));
    }
    Duration::from_secs(seconds).checked_add(Duration::from_nanos(nanoseconds)).ok_or(invalid)
}

/// Returns whether `text` holds ASCII digits only.
fn is_digits(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use std::os::unix::ffi::OsStringExt as _;

    use super::*;
    use crate::tests::{self, Generator};

    /// Parses the command line `raw`.
    fn parse(raw: &[&str]) -> Result<Arguments, ArgumentsError> {
        let raw: Vec<OsString> = raw.iter().map(OsString::from).collect();
        Arguments::parse(&raw)
    }

    #[test]
    fn parse_reads_a_constant_time_capture() {
        let arguments = parse(&[
            "--capture-constant-time",
            "--device",
            "/dev/tty",
            "--elf",
            "ct.elf",
            "--output",
            "out/process-1",
            "--samples",
            "256",
            "--seed",
            "18050255383575043442",
            "--timeout",
            "2.5",
        ]);
        let device = Device {
            elf: PathBuf::from("ct.elf"),
            path: PathBuf::from("/dev/tty"),
            timeout: Duration::from_millis(2500),
        };
        let expected = ConstantTime {
            device,
            prefix: PathBuf::from("out/process-1"),
            samples: 256,
            seed: 18_050_255_383_575_043_442,
        };
        assert_eq!(arguments, Ok(Arguments::CaptureConstantTime(expected)));
    }

    #[test]
    fn parse_defaults_to_the_measurement_capture_with_thirty_seconds() {
        let arguments = parse(&["--elf", "a.elf", "--device", "d", "--output", "r.json"]);
        let device = Device {
            elf: PathBuf::from("a.elf"),
            path: PathBuf::from("d"),
            timeout: Duration::from_secs(30),
        };
        assert_eq!(
            arguments,
            Ok(Arguments::CaptureReport { device, output: PathBuf::from("r.json") })
        );
    }

    #[test]
    fn parse_reads_the_check_modes_and_help() {
        assert_eq!(
            parse(&["--check-elf", "--elf", "e"]),
            Ok(Arguments::CheckElf { elf: PathBuf::from("e") })
        );
        assert_eq!(
            parse(&["--check-c-abi-elf", "--elf", "e"]),
            Ok(Arguments::CheckCAbiElf { elf: PathBuf::from("e") })
        );
        assert_eq!(
            parse(&["--elf", "e", "--check-constant-time-elf"]),
            Ok(Arguments::CheckConstantTimeElf { elf: PathBuf::from("e") })
        );
        assert_eq!(
            parse(&["--bogus", "--help"]),
            Err(ArgumentsError::UnknownOption { position: 1 })
        );
        assert_eq!(parse(&["--elf", "e", "-h"]), Ok(Arguments::Help));
    }

    #[test]
    fn parse_rejects_each_malformed_command_line() {
        let cases: [(&[&str], ArgumentsError); 12] = [
            (
                &["--check-elf", "--flash", "--elf", "e"],
                ArgumentsError::DuplicateMode { position: 2 },
            ),
            (&["--elf", "a", "--elf", "b"], ArgumentsError::DuplicateOption { position: 3 }),
            (&["--timeout", "1e3"], ArgumentsError::InvalidNumber { position: 2 }),
            (&["--timeout", "."], ArgumentsError::InvalidNumber { position: 2 }),
            (&["--samples", "-1"], ArgumentsError::InvalidNumber { position: 2 }),
            (&["--samples", "65536"], ArgumentsError::InvalidNumber { position: 2 }),
            (&["--seed", "18446744073709551616"], ArgumentsError::InvalidNumber { position: 2 }),
            (&["--check-elf"], ArgumentsError::MissingOption { option: Parameter::Elf }),
            (
                &["--elf", "e", "--output", "o"],
                ArgumentsError::MissingOption { option: Parameter::Device },
            ),
            (&["--elf"], ArgumentsError::MissingValue { position: 1 }),
            (&["stray"], ArgumentsError::UnexpectedArgument { position: 1 }),
            (&["--elf=e"], ArgumentsError::UnknownOption { position: 1 }),
        ];
        for (raw, expected) in cases {
            assert_eq!(parse(raw), Err(expected), "{raw:?}");
        }
    }

    #[test]
    fn parse_rejects_a_sample_count_out_of_range_and_a_missing_seed() {
        let base = ["--capture-constant-time", "--device", "d", "--elf", "e", "--output", "p"];
        for samples in ["0", "8193"] {
            let mut raw = Vec::from(base);
            raw.extend(["--samples", samples, "--seed", "1"]);
            assert_eq!(parse(&raw), Err(ArgumentsError::InvalidSamples), "{samples}");
        }
        let mut raw = Vec::from(base);
        raw.extend(["--samples", "1"]);
        assert_eq!(parse(&raw), Err(ArgumentsError::MissingOption { option: Parameter::Seed }));
    }

    #[test]
    fn parse_rejects_an_argument_that_is_not_unicode() {
        let raw = [OsString::from("--elf"), OsString::from_vec(vec![0xFF])];
        assert_eq!(Arguments::parse(&raw[..1]), Err(ArgumentsError::MissingValue { position: 1 }));
        let undecodable = [OsString::from_vec(vec![0xFF])];
        assert_eq!(
            Arguments::parse(&undecodable),
            Err(ArgumentsError::InvalidEncoding { position: 1 })
        );
    }

    #[test]
    fn seconds_reads_a_fraction_to_the_nanosecond() {
        assert_eq!(seconds(&OsString::from(".5"), 1), Ok(Duration::from_millis(500)));
        assert_eq!(
            seconds(&OsString::from("1.0000000019"), 1),
            Ok(Duration::from_nanos(1_000_000_001))
        );
        assert_eq!(seconds(&OsString::from("3."), 1), Ok(Duration::from_secs(3)));
    }

    #[test]
    fn parse_returns_for_every_generated_command_line() {
        let pieces = [
            "--device",
            "--elf",
            "--output",
            "--samples",
            "--seed",
            "--timeout",
            "--flash",
            "--check-elf",
            "--check-c-abi-elf",
            "--check-constant-time-elf",
            "--capture-c-abi",
            "--capture-constant-time",
            "-h",
            "--help",
            "x",
            "0",
            "1",
            "8192",
            "8193",
            "1.5",
            "",
            "-",
        ];
        let mut generator = Generator::new(0x4152_4755_4D45_0001);
        for _ in 0..tests::DRAWS {
            let mut raw = Vec::new();
            for _ in 0..generator.below(9) {
                raw.push(OsString::from(pieces[generator.below(pieces.len())]));
            }
            let Ok(Arguments::CaptureConstantTime(request)) = Arguments::parse(&raw) else {
                continue;
            };
            assert!((1..=MAX_SAMPLES).contains(&request.samples), "{raw:?}");
        }
    }
}
