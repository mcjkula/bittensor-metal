//! Checks the Pico 2 firmware ELFs, flashes a firmware, and captures the
//! reports the firmwares send over USB serial.
//!
//! The program runs from the checkout root: it finds the pinned GNU Arm
//! tools, the firmware sources and the C header there. A capture does not
//! flash: `--flash` starts the firmware first.

#![forbid(unsafe_code)]

use core::time::Duration;
use std::backtrace::Backtrace;
use std::env;
use std::ffi::OsString;
use std::io::{self, BufReader, BufWriter, Write};
use std::panic::{self, PanicHookInfo};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use crate::checkout::{Checkout, Firmware};
use crate::command_line::{Arguments, ArgumentsError, ConstantTime, Device};
use crate::constant_time::{Agreement, ConstantTimeError};
use crate::elf::{CheckedElf, ElfError};
use crate::flash::FlashError;
use crate::header::HeaderError;
use crate::port::{Access, PortError};
use crate::receiver::{ReceiveError, Receiver};
use crate::report::{ArtifactDigests, Expected, ReportError};
use crate::staging::ReplaceError;
use crate::tool::DigestError;
use crate::value::Json;
use crate::writer::{Layout, WriteError};

mod bounded_read;
mod cast;
mod checkout;
mod command_line;
mod constant_time;
mod elf;
mod flash;
mod header;
mod name;
mod parser;
mod port;
mod receiver;
mod report;
mod staging;
mod tool;
mod value;
mod writer;

/// Exit code when the command line is rejected.
const EXIT_USAGE: u8 = 2;

/// Extension of the UF2 image beside a firmware ELF.
const UF2_EXTENSION: &str = "uf2";

/// The checkout root: the directory the program runs from.
const CHECKOUT_ROOT: &str = ".";

/// Reasons the program fails.
#[derive(Debug)]
enum RunError {
    /// The command line is rejected.
    Arguments(ArgumentsError),
    /// The C header of the checkout cannot be read.
    Checkout(HeaderError),
    /// The constant-time rows are not captured.
    ConstantTime(ConstantTimeError),
    /// A file cannot be digested.
    Digest(DigestError),
    /// The firmware ELF is rejected.
    Elf(ElfError),
    /// The JSON text cannot be written.
    Encode(WriteError),
    /// The firmware is not flashed and started.
    Flash(FlashError),
    /// Standard output cannot be written.
    Output(io::Error),
    /// The serial device cannot be used.
    Port(PortError),
    /// The report is not received.
    Receive(ReceiveError),
    /// The report file cannot be replaced.
    Replace(ReplaceError),
    /// The report is rejected.
    Report(ReportError),
}

fn main() -> ExitCode {
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone sets the crash report"
    )]
    panic::set_hook(Box::new(crash_report));
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the command line"
    )]
    let raw: Vec<OsString> = env::args_os().skip(1).collect();
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone opens standard output"
    )]
    let mut output = BufWriter::new(io::stdout().lock());
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: it alone reads the clock"
    )]
    let origin = Instant::now();
    match run(&raw, Path::new(CHECKOUT_ROOT), &mut || elapsed(origin), &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            #[expect(
                clippy::disallowed_methods,
                reason = "main is the composition root: it alone opens standard error"
            )]
            let mut diagnostics = io::stderr().lock();
            report(&failure, &mut diagnostics)
        }
    }
}

/// Writes the message and the place of a crash, and the calls that led to
/// it, to standard error.
fn crash_report(crash: &PanicHookInfo<'_>) {
    let trace = Backtrace::force_capture();
    #[expect(
        clippy::disallowed_methods,
        reason = "a panic hook has no caller to hand it a stream, so it opens standard error itself"
    )]
    let mut diagnostics = io::stderr().lock();
    // reason: the process aborts after this line, and standard error is the last channel.
    writeln!(diagnostics, "crash: {crash}\n{trace}").unwrap_or(());
}

/// Returns the time since `origin`: the clock of the program.
fn elapsed(origin: Instant) -> Duration {
    #[expect(
        clippy::disallowed_methods,
        reason = "main is the composition root: its clock is the one place that reads the time"
    )]
    origin.elapsed()
}

/// Does what the command line `raw` asks for, with the checkout at `root` and
/// the time since a fixed origin from `clock`.
/// The JSON a capture prints goes to `output`.
fn run<W: Write, C: FnMut() -> Duration>(
    raw: &[OsString],
    root: &Path,
    clock: &mut C,
    output: &mut W,
) -> Result<(), RunError> {
    let arguments = Arguments::parse(raw).map_err(RunError::Arguments)?;
    if arguments == Arguments::Help {
        writeln!(output, "{}", command_line::USAGE).map_err(RunError::Output)?;
        return output.flush().map_err(RunError::Output);
    }
    let checkout = Checkout::read(root).map_err(RunError::Checkout)?;
    match arguments {
        Arguments::Help => {}
        Arguments::Flash(device) => flash::flash(&device, clock).map_err(RunError::Flash)?,
        Arguments::CheckElf { elf } => {
            let _: CheckedElf = check(&checkout, &elf, Firmware::Measurement)?;
        }
        Arguments::CheckCAbiElf { elf } => {
            let _: CheckedElf = check(&checkout, &elf, Firmware::CAbi)?;
        }
        Arguments::CheckConstantTimeElf { elf } => {
            let _: CheckedElf = check(&checkout, &elf, Firmware::ConstantTime)?;
        }
        Arguments::CaptureCAbi(device) => {
            let report = capture_c_abi(&checkout, &device, clock)?;
            print(&report, Layout::Compact, output)?;
        }
        Arguments::CaptureConstantTime(request) => {
            let summary = capture_constant_time(&checkout, &request, clock)?;
            print(&summary, Layout::Spaced, output)?;
        }
        Arguments::CaptureReport { device, output: path } => {
            capture_report(&checkout, &device, &path, clock)?;
        }
    }
    output.flush().map_err(RunError::Output)
}

/// Checks the ELF of `firmware`.
fn check(checkout: &Checkout, elf: &Path, firmware: Firmware) -> Result<CheckedElf, RunError> {
    elf::check(&checkout.toolchain(), elf, &checkout.source(firmware)).map_err(RunError::Elf)
}

/// Captures the report of the C ABI firmware from the device and validates
/// it.
fn capture_c_abi<C: FnMut() -> Duration>(
    checkout: &Checkout,
    device: &Device,
    clock: &mut C,
) -> Result<Json, RunError> {
    let checked = check(checkout, &device.elf, Firmware::CAbi)?;
    let port = port::open(&device.path, Access::Read).map_err(RunError::Port)?;
    let report = receiver::read_report(&mut BufReader::new(port), device.timeout, clock)
        .map_err(RunError::Receive)?;
    report::validate_c_abi(&report, &checked.build_id, &checked.source_sha256)
        .map_err(RunError::Report)?;
    Ok(report)
}

/// Captures the rows of a constant-time firmware and returns their summary.
fn capture_constant_time<C: FnMut() -> Duration>(
    checkout: &Checkout,
    request: &ConstantTime,
    clock: &mut C,
) -> Result<Json, RunError> {
    let checked = check(checkout, &request.device.elf, Firmware::ConstantTime)?;
    let agreement = Agreement {
        build_id: checked.build_id,
        samples: request.samples,
        seed: request.seed,
        source_sha256: checked.source_sha256,
    };
    let port = port::open(&request.device.path, Access::ReadWrite).map_err(RunError::Port)?;
    let mut reader = BufReader::new(&port);
    let mut sender = &port;
    let mut receiver = Receiver::start(&mut reader, request.device.timeout, clock);
    let capture = constant_time::capture(&mut receiver, &mut sender, &agreement, &request.prefix)
        .map_err(RunError::ConstantTime)?;
    capture.summary(request.samples, digest)
}

/// Returns the SHA-256 digest of the file at `path`.
fn digest(path: &Path) -> Result<tool::Digest, RunError> {
    tool::sha256(path).map_err(RunError::Digest)
}

/// Captures the measurement report from the device, validates it, adds the
/// evidence of the ELF, and replaces `output` with it: `indent=2` JSON and a
/// line feed.
fn capture_report<C: FnMut() -> Duration>(
    checkout: &Checkout,
    device: &Device,
    output: &Path,
    clock: &mut C,
) -> Result<(), RunError> {
    let checked = check(checkout, &device.elf, Firmware::Measurement)?;
    let port = port::open(&device.path, Access::Read).map_err(RunError::Port)?;
    let mut report = receiver::read_report(&mut BufReader::new(port), device.timeout, clock)
        .map_err(RunError::Receive)?;
    let expected = Expected {
        build_id: checked.build_id,
        shield_scratch_bytes: checkout.shield_scratch_bytes(),
        source_sha256: checked.source_sha256,
    };
    report::validate(&report, &expected).map_err(RunError::Report)?;
    let digests = ArtifactDigests {
        elf: digest(&device.elf)?,
        uf2: digest(&device.elf.with_extension(UF2_EXTENSION))?,
    };
    report::add_artifact_evidence(&mut report, &checked.sizes, &digests)
        .map_err(RunError::Report)?;
    let mut content: Vec<u8> = Vec::new();
    writer::write(&report, Layout::Indented, &mut content).map_err(RunError::Encode)?;
    content.push(b'\n');
    staging::replace(output, &content).map_err(RunError::Replace)
}

/// Writes `value` in `layout` and a line feed, as Python's `print` does.
fn print<W: Write>(value: &Json, layout: Layout, output: &mut W) -> Result<(), RunError> {
    writer::write(value, layout, output).map_err(RunError::Encode)?;
    writeln!(output).map_err(RunError::Output)
}

/// Describes `failure` and its causes on `diagnostics` and returns the exit
/// code for it.
fn report<W: Write>(failure: &RunError, diagnostics: &mut W) -> ExitCode {
    // reason: standard error is the last channel; a failed write has nowhere to be reported.
    describe(failure, diagnostics).unwrap_or(());
    if matches!(failure, RunError::Arguments(_)) {
        ExitCode::from(EXIT_USAGE)
    } else {
        ExitCode::FAILURE
    }
}

/// Writes the operation that failed and the reason on one line.
fn describe<W: Write>(failure: &RunError, diagnostics: &mut W) -> io::Result<()> {
    diagnostics.write_all(b"pico2: ")?;
    match failure {
        RunError::Arguments(source) => {
            write!(diagnostics, "{}: ", command_line::USAGE)?;
            command_line::describe(*source, diagnostics)?;
        }
        RunError::Checkout(source) => {
            diagnostics.write_all(b"cannot read the checkout: ")?;
            header::describe(source, diagnostics)?;
        }
        RunError::ConstantTime(source) => {
            diagnostics.write_all(b"constant-time capture failed: ")?;
            constant_time::describe(source, diagnostics)?;
        }
        RunError::Digest(source) => {
            diagnostics.write_all(b"cannot digest a file: ")?;
            tool::describe_digest(source, diagnostics)?;
        }
        RunError::Elf(source) => {
            diagnostics.write_all(b"ELF check failed: ")?;
            elf::describe(source, diagnostics)?;
        }
        RunError::Encode(source) => {
            diagnostics.write_all(b"cannot write the JSON text: ")?;
            writer::describe(source, diagnostics)?;
        }
        RunError::Flash(source) => {
            diagnostics.write_all(b"flash failed: ")?;
            flash::describe(source, diagnostics)?;
        }
        RunError::Output(source) => {
            write!(diagnostics, "cannot write to standard output: {source}")?
        }
        RunError::Port(source) => {
            diagnostics.write_all(b"cannot use the serial device: ")?;
            port::describe(source, diagnostics)?;
        }
        RunError::Receive(source) => {
            diagnostics.write_all(b"the Pico 2 report is not received: ")?;
            receiver::describe(source, diagnostics)?;
        }
        RunError::Replace(source) => {
            diagnostics.write_all(b"cannot write the report file: ")?;
            staging::describe(source, diagnostics)?;
        }
        RunError::Report(source) => {
            diagnostics.write_all(b"the Pico 2 report is rejected: ")?;
            report::describe(*source, diagnostics)?;
        }
    }
    writeln!(diagnostics)
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io::Read as _;
    use std::path::PathBuf;
    use std::process;

    use allocators::CountingSystem;

    use super::*;
    use crate::tool::Digest;

    /// The checkout the tests run in, from the package directory.
    const CHECKOUT: &str = "../../..";

    /// Inputs a generated test draws.
    pub(crate) const DRAWS: u32 = 20_000;

    /// A directory under the temporary directory, named after its test and the
    /// test process.
    pub(crate) struct Scratch {
        /// The directory.
        directory: PathBuf,
    }

    impl Scratch {
        /// Creates the directory of the test `name`.
        pub(crate) fn new(name: &str) -> Self {
            #[expect(
                clippy::disallowed_methods,
                reason = "the tools under test read and write files, so a test needs a directory"
            )]
            let base = env::temp_dir();
            #[expect(
                clippy::disallowed_methods,
                reason = "the process number keeps the files of two test runs apart"
            )]
            let process = process::id();
            let directory = base.join(format!("pico2-{process}-{name}"));
            fs::create_dir_all(&directory).unwrap();
            Self { directory }
        }

        /// Returns the path of `name` in the directory.
        pub(crate) fn path(&self, name: &str) -> PathBuf {
            self.directory.join(name)
        }

        /// Creates the file `name` with `content` and returns its path.
        pub(crate) fn write(&self, name: &str, content: &[u8]) -> PathBuf {
            let path = self.path(name);
            File::create_new(&path).unwrap().write_all(content).unwrap();
            path
        }

        /// Removes the directory and its files.
        pub(crate) fn remove(self) {
            fs::remove_dir_all(&self.directory).unwrap();
        }
    }

    /// Inputs drawn from a seed written in the test: `SplitMix64`, so a test
    /// sees the same inputs on every run.
    pub(crate) struct Generator {
        /// The state, advanced by the golden-ratio increment at each draw.
        state: u64,
    }

    impl Generator {
        /// Starts the sequence of `seed`.
        pub(crate) const fn new(seed: u64) -> Self {
            Self { state: seed }
        }

        /// Returns the next value of the sequence.
        pub(crate) const fn next(&mut self) -> u64 {
            // reason: the SplitMix64 algorithm is defined over arithmetic modulo 2^64.
            self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            // reason: the SplitMix64 algorithm is defined over arithmetic modulo 2^64.
            let mixed = (self.state ^ (self.state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            // reason: the SplitMix64 algorithm is defined over arithmetic modulo 2^64.
            let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            mixed ^ (mixed >> 31)
        }

        /// Returns a value below `bound`, which is not zero.
        pub(crate) fn below(&mut self, bound: usize) -> usize {
            usize::try_from(self.next().checked_rem(u64::try_from(bound).unwrap()).unwrap())
                .unwrap()
        }

        /// Returns up to `most` pieces of `pieces`, drawn one after another
        /// and joined.
        pub(crate) fn joined(&mut self, pieces: &[&[u8]], most: usize) -> Vec<u8> {
            let mut joined = Vec::new();
            for _ in 0..self.below(most.checked_add(1).unwrap()) {
                joined.extend_from_slice(pieces[self.below(pieces.len())]);
            }
            joined
        }
    }

    /// A device or a stream that fails every read and every write.
    pub(crate) struct Broken;

    impl io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }
    }

    impl io::BufRead for Broken {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }

        fn consume(&mut self, _: usize) {}
    }

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::from(io::ErrorKind::BrokenPipe))
        }
    }

    /// Returns the content of the file at `path`.
    pub(crate) fn content(path: &Path) -> Vec<u8> {
        let mut content = Vec::new();
        let _: usize = File::open(path).unwrap().read_to_end(&mut content).unwrap();
        content
    }

    /// Returns the digest of 64 times `letter`.
    pub(crate) fn digest(letter: u8) -> Digest {
        Digest::parse(&[letter; 64]).unwrap()
    }

    /// A clock that advances by ten milliseconds at each reading.
    pub(crate) fn ticking() -> impl FnMut() -> Duration {
        let mut ticks = (1_u32..).map(|tick| Duration::from_millis(10).saturating_mul(tick));
        move || ticks.next().unwrap()
    }

    /// Runs the command line `raw` with the checkout at `root`, and returns
    /// the result and what it printed.
    fn ran(raw: &[&str], root: &Path) -> (Result<(), RunError>, Vec<u8>) {
        let raw: Vec<OsString> = raw.iter().map(OsString::from).collect();
        let mut output = Vec::new();
        let result = run(&raw, root, &mut stopped, &mut output);
        (result, output)
    }

    /// A clock that stays at its origin.
    const fn stopped() -> Duration {
        Duration::ZERO
    }

    /// Returns the line `report` writes for `failure`.
    fn described(failure: &RunError) -> String {
        let mut diagnostics = Vec::new();
        describe(failure, &mut diagnostics).unwrap();
        String::from_utf8(diagnostics).unwrap()
    }

    #[test]
    fn run_prints_the_usage_without_reading_the_checkout() {
        let scratch = Scratch::new("run-help");
        let (result, output) = ran(&["--help"], &scratch.path("absent"));
        scratch.remove();
        assert!(matches!(result, Ok(())), "{result:?}");
        assert_eq!(output, format!("{}\n", command_line::USAGE).as_bytes());
    }

    #[test]
    fn run_rejects_an_unknown_option_with_the_usage_exit_code() {
        let (result, output) = ran(&["--test"], Path::new(CHECKOUT));
        let failure = result.unwrap_err();
        assert!(matches!(failure, RunError::Arguments(_)), "{failure:?}");
        assert_eq!(report(&failure, &mut io::sink()), ExitCode::from(EXIT_USAGE));
        assert_eq!(output, b"");
    }

    #[test]
    fn run_reports_a_checkout_without_the_header() {
        let scratch = Scratch::new("run-checkout");
        let (result, _) = ran(&["--check-elf", "--elf", "a.elf"], &scratch.path("absent"));
        scratch.remove();
        let failure = result.unwrap_err();
        assert!(matches!(failure, RunError::Checkout(HeaderError::Open(_))), "{failure:?}");
        assert_eq!(report(&failure, &mut io::sink()), ExitCode::FAILURE);
    }

    #[test]
    fn run_checks_an_elf_and_reports_the_failed_tool() {
        let scratch = Scratch::new("run-check");
        let elf = scratch.write("broken.elf", b"not an ELF");
        let (result, output) =
            ran(&["--check-elf", "--elf", elf.to_str().unwrap()], Path::new(CHECKOUT));
        scratch.remove();
        let failure = result.unwrap_err();
        assert!(matches!(failure, RunError::Elf(_)), "{failure:?}");
        assert_eq!(output, b"");
        assert_eq!(
            described(&failure),
            "pico2: ELF check failed: cannot inspect the ELF: readelf -hW reported a failure\n"
        );
    }

    #[global_allocator]
    static HEAP: CountingSystem = CountingSystem;
}
