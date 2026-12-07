//! Captures the rows of a constant-time firmware.
//!
//! The program sends `<samples> <seed>` and a line feed. The firmware
//! answers with a JSON header, then for each row a line `row <name>
//! <samples>` and nine bytes per sample, then a JSON completion report. Each
//! row is written to `<prefix>-<name>.bin`, a file that must not exist.

use core::str;
use core::time::Duration;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::parser::{self, ParseError};
use crate::receiver::{self, ReceiveError, Receiver};
use crate::tool::Digest;
use crate::value::{self, Json, Member};

/// Most rows of one capture.
const MAX_ROWS: usize = 16;

/// Bytes of one sample: its class and eight bytes of cycles.
const SAMPLE_BYTES: usize = 9;

/// The start of a row line.
const ROW_PREFIX: &[u8] = b"row ";

/// Schema of the completion report.
const COMPLETION_SCHEMA: i128 = 1;

/// Members of the summary: the header, the report and the rows.
const SUMMARY_MEMBERS: usize = 3;

/// Members of the summary of one row: its observations and its digest.
const ROW_MEMBERS: usize = 2;

/// Reasons the rows of a constant-time firmware are not captured.
#[derive(Debug)]
pub(crate) enum ConstantTimeError {
    /// A row file cannot be created.
    Create(io::Error),
    /// A row is sent twice.
    DuplicateRow,
    /// The header differs from the request and the ELF.
    HeaderMismatch,
    /// The completion report differs from the request and the ELF.
    InvalidCompletion,
    /// A row line is not `row <name> <samples>`.
    InvalidRowHeader,
    /// The header or the completion report is not JSON.
    MalformedJson(ParseError),
    /// A message of the firmware is not received.
    Receive(ReceiveError),
    /// The request cannot be sent.
    Request(io::Error),
    /// The firmware sends more than [`MAX_ROWS`] rows.
    TooManyRows,
    /// The firmware sends bytes after the completion report.
    UnexpectedData,
    /// A row file cannot be written.
    Write(io::Error),
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(
    failure: &ConstantTimeError,
    diagnostics: &mut W,
) -> io::Result<()> {
    match failure {
        ConstantTimeError::Create(source) => {
            write!(diagnostics, "cannot create a constant-time row file: {source}")
        }
        ConstantTimeError::DuplicateRow => diagnostics.write_all(b"duplicate constant-time row"),
        ConstantTimeError::HeaderMismatch => {
            diagnostics.write_all(b"constant-time header mismatch")
        }
        ConstantTimeError::InvalidCompletion => {
            diagnostics.write_all(b"invalid constant-time completion")
        }
        ConstantTimeError::InvalidRowHeader => {
            diagnostics.write_all(b"invalid constant-time row header")
        }
        ConstantTimeError::MalformedJson(source) => {
            diagnostics.write_all(b"constant-time message is not JSON: ")?;
            parser::describe(*source, diagnostics)
        }
        ConstantTimeError::Receive(source) => {
            diagnostics.write_all(b"constant-time message is not received: ")?;
            receiver::describe(source, diagnostics)
        }
        ConstantTimeError::Request(source) => {
            write!(diagnostics, "cannot send the constant-time request: {source}")
        }
        ConstantTimeError::TooManyRows => diagnostics.write_all(b"excessive constant-time rows"),
        ConstantTimeError::UnexpectedData => {
            diagnostics.write_all(b"trailing constant-time stream data")
        }
        ConstantTimeError::Write(source) => {
            write!(diagnostics, "cannot write a constant-time row file: {source}")
        }
    }
}

/// What the firmware must agree with: the request and the ELF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Agreement {
    /// The build digest of the ELF.
    pub build_id: Digest,
    /// Samples per row.
    pub samples: u16,
    /// The seed.
    pub seed: u64,
    /// The digest of the firmware source.
    pub source_sha256: Digest,
}

impl Agreement {
    /// Returns whether the header is `{"build_id", "samples_per_row", "seed"}`
    /// of this request, as Python's `==` compares them.
    fn accepts_header(&self, header: &Json) -> bool {
        let build = header.member("build_id").is_some_and(|value| self.is_build(value));
        let samples = header.member("samples_per_row").is_some_and(|value| self.is_samples(value));
        let seed = header.member("seed").is_some_and(|value| self.is_seed(value));
        let agrees = build && samples && seed;
        header.has_keys(&["build_id", "samples_per_row", "seed"]) && agrees
    }

    /// Returns whether the completion report is complete and agrees with
    /// the request and the ELF, as Python's `==` compares them.
    fn accepts_completion(&self, report: &Json) -> bool {
        let schema =
            report.member("schema").is_some_and(|value| value.equals_number(COMPLETION_SCHEMA));
        let completed = matches!(report.member("completed"), Some(Json::Boolean(true)));
        let build = report.member("build_id").is_some_and(|value| self.is_build(value));
        let source = report.member("source_sha256").is_some_and(|value| self.is_source(value));
        let samples = report.member("samples_per_row").is_some_and(|value| self.is_samples(value));
        let functional =
            report.member("functional_cases").is_some_and(|value| value.equals_number(0));
        let identified = schema && completed && build;
        let current = source && samples && functional;
        identified && current
    }

    /// Returns whether `value` is the build digest of the ELF.
    fn is_build(&self, value: &Json) -> bool {
        value.is_ascii_bytes(self.build_id.as_bytes())
    }

    /// Returns whether `value` is the digest of the firmware source.
    fn is_source(&self, value: &Json) -> bool {
        value.is_ascii_bytes(self.source_sha256.as_bytes())
    }

    /// Returns whether `value` equals the samples per row.
    fn is_samples(&self, value: &Json) -> bool {
        value.equals_number(i128::from(self.samples))
    }

    /// Returns whether `value` equals the seed.
    fn is_seed(&self, value: &Json) -> bool {
        value.equals_number(i128::from(self.seed))
    }
}

/// A captured row: its name and the file that holds its samples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    /// The name of the row, `[a-z0-9_]+`.
    pub name: String,
    /// The file of the samples.
    pub path: PathBuf,
}

/// What a capture received: the header, the completion report and the rows.
#[derive(Debug)]
pub(crate) struct Capture {
    /// The header.
    pub header: Json,
    /// The completion report.
    pub report: Json,
    /// The rows, in the order they arrived.
    pub rows: Vec<Row>,
}

impl Capture {
    /// Returns `{"header": .., "report": .., "rows": {name: {"observations",
    /// "sha256"}}}`, with the digest of each row file from `digest`.
    pub(crate) fn summary<D: FnMut(&Path) -> Result<Digest, E>, E>(
        self,
        samples: u16,
        mut digest: D,
    ) -> Result<Json, E> {
        let mut rows = Vec::with_capacity(self.rows.len());
        for row in &self.rows {
            let file_digest = digest(&row.path)?;
            let mut members = Vec::with_capacity(ROW_MEMBERS);
            let observations = Json::Integer(i128::from(samples));
            members.push(Member { key: value::units("observations"), value: observations });
            let sha256 = Json::ascii(file_digest.as_bytes());
            members.push(Member { key: value::units("sha256"), value: sha256 });
            rows.push(Member { key: value::units(&row.name), value: Json::Object(members) });
        }
        let mut summary = Vec::with_capacity(SUMMARY_MEMBERS);
        summary.push(Member { key: value::units("header"), value: self.header });
        summary.push(Member { key: value::units("report"), value: self.report });
        summary.push(Member { key: value::units("rows"), value: Json::Object(rows) });
        Ok(Json::Object(summary))
    }
}

/// Sends the request to the firmware, receives its header, its rows and its
/// completion report, and writes each row to `<prefix>-<name>.bin`.
pub(crate) fn capture<R: io::BufRead, W: io::Write, C: FnMut() -> Duration>(
    receiver: &mut Receiver<'_, R, C>,
    sender: &mut W,
    agreement: &Agreement,
    prefix: &Path,
) -> Result<Capture, ConstantTimeError> {
    writeln!(sender, "{} {}", agreement.samples, agreement.seed)
        .map_err(ConstantTimeError::Request)?;
    sender.flush().map_err(ConstantTimeError::Request)?;
    let mut line = Vec::new();
    let header = next_json(receiver, &mut line)?;
    if !agreement.accepts_header(&header) {
        return Err(ConstantTimeError::HeaderMismatch);
    }
    let mut rows: Vec<Row> = Vec::new();
    let row_bytes = usize::from(agreement.samples).saturating_mul(SAMPLE_BYTES);
    let mut row_data = Vec::with_capacity(row_bytes);
    // Bound: each pass stores one row, and the pass after MAX_ROWS rows fails.
    let report = loop {
        line.clear();
        receiver.line(&mut line).map_err(ConstantTimeError::Receive)?;
        if !line.starts_with(ROW_PREFIX) {
            break parser::parse(&line).map_err(ConstantTimeError::MalformedJson)?;
        }
        let name = row_name(&line, agreement.samples).ok_or(ConstantTimeError::InvalidRowHeader)?;
        if rows.iter().any(|row| row.name == name) {
            return Err(ConstantTimeError::DuplicateRow);
        }
        if rows.len() >= MAX_ROWS {
            return Err(ConstantTimeError::TooManyRows);
        }
        let path = row_path(prefix, name);
        receive_row(receiver, row_bytes, &mut row_data, &path)?;
        rows.push(Row { name: String::from(name), path });
    };
    if !agreement.accepts_completion(&report) {
        return Err(ConstantTimeError::InvalidCompletion);
    }
    if receiver.has_trailing_data().map_err(ConstantTimeError::Receive)? {
        return Err(ConstantTimeError::UnexpectedData);
    }
    Ok(Capture { header, report, rows })
}

/// Reads the next line as JSON, reusing `line`.
fn next_json<R: io::BufRead, C: FnMut() -> Duration>(
    receiver: &mut Receiver<'_, R, C>,
    line: &mut Vec<u8>,
) -> Result<Json, ConstantTimeError> {
    line.clear();
    receiver.line(line).map_err(ConstantTimeError::Receive)?;
    parser::parse(line).map_err(ConstantTimeError::MalformedJson)
}

/// Returns the name of a row line `row <name> <samples>` whose name is
/// `[a-z0-9_]+` and whose sample count equals `samples`, as Python's
/// `rb"row ([a-z0-9_]+) ([0-9]+)\n"` reads it.
///
/// Properties: totality, for every line the function returns a name or
/// `None`. No fuzz target exists: the workspace has not set up `cargo fuzz`.
fn row_name(line: &[u8], samples: u16) -> Option<&str> {
    let fields = line.strip_prefix(ROW_PREFIX)?.strip_suffix(b"\n")?;
    let (name, count) = str::from_utf8(fields).ok()?.split_once(' ')?;
    if name.is_empty() || !name.bytes().all(is_name_byte) {
        return None;
    }
    if count.is_empty() || !count.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let count: u64 = count.parse().ok()?;
    if count != u64::from(samples) {
        return None;
    }
    Some(name)
}

/// Returns whether a row name may hold `byte`: `[a-z0-9_]`.
const fn is_name_byte(byte: u8) -> bool {
    matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_')
}

/// Returns `<prefix>-<name>.bin`.
fn row_path(prefix: &Path, name: &str) -> PathBuf {
    let mut path = OsString::from(prefix.as_os_str());
    path.push("-");
    path.push(name);
    path.push(".bin");
    PathBuf::from(path)
}

/// Receives `size` bytes of one row into `data` and writes them to a new file at `path`.
fn receive_row<R: io::BufRead, C: FnMut() -> Duration>(
    receiver: &mut Receiver<'_, R, C>,
    size: usize,
    data: &mut Vec<u8>,
    path: &Path,
) -> Result<(), ConstantTimeError> {
    data.clear();
    receiver.exact(size, data).map_err(ConstantTimeError::Receive)?;
    let mut file = File::create_new(path).map_err(ConstantTimeError::Create)?;
    file.write_all(data).map_err(ConstantTimeError::Write)
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::tests::{self, Broken, Generator, Scratch};
    use crate::writer::{self, Layout};

    /// Samples per row in the tests: two samples of nine bytes.
    const SAMPLES: u16 = 2;

    /// Time a capture waits in the tests.
    const TIMEOUT: Duration = Duration::from_secs(1);

    /// The header of a firmware that agrees with `agreement()`.
    const HEADER: &str = concat!(
        r#"{"build_id": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "#,
        r#""samples_per_row": 2, "seed": 7}"#,
        "\n",
    );

    /// The completion of a firmware that agrees with `agreement()`.
    const COMPLETION: &str = concat!(
        r#"{"schema": 1, "completed": true, "#,
        r#""build_id": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "#,
        r#""source_sha256": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "#,
        r#""samples_per_row": 2, "functional_cases": 0}"#,
        "\n",
    );

    /// A row of two samples.
    const ROW_DATA: &[u8; 18] = b"012345678abcdefghi";

    /// The request the tests send: two samples, seed 7.
    fn agreement() -> Agreement {
        Agreement {
            build_id: tests::digest(b'a'),
            samples: SAMPLES,
            seed: 7,
            source_sha256: tests::digest(b'b'),
        }
    }

    /// Returns the row line of `name` and its samples.
    fn row(name: &str) -> Vec<u8> {
        let mut row = format!("row {name} 2\n").into_bytes();
        row.extend(ROW_DATA);
        row
    }

    /// Returns what a firmware sends for `rows`: the header, the rows and
    /// the completion.
    fn stream(rows: &[&str]) -> Vec<u8> {
        let mut stream = Vec::from(HEADER);
        for name in rows {
            stream.extend(row(name));
        }
        stream.extend(COMPLETION.bytes());
        stream
    }

    /// Captures `data` with the request of `agreement()`, writing rows to
    /// `prefix`.
    fn captured(data: &[u8], prefix: &Path) -> Result<Capture, ConstantTimeError> {
        let mut device = data;
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut device, TIMEOUT, &mut clock);
        capture(&mut receiver, &mut Vec::new(), &agreement(), prefix)
    }

    #[test]
    fn capture_sends_the_request_and_writes_each_row_to_its_file() {
        let scratch = Scratch::new("ct-rows");
        let mut device = &stream(&["timing_safe_eql", "positive_control"])[..];
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut device, TIMEOUT, &mut clock);
        let mut request = Vec::new();
        let capture =
            capture(&mut receiver, &mut request, &agreement(), &scratch.path("process-1")).unwrap();
        assert_eq!(request, b"2 7\n");
        let names: Vec<&str> = capture.rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["timing_safe_eql", "positive_control"]);
        let path = scratch.path("process-1-positive_control.bin");
        assert_eq!(capture.rows[1].path, path);
        assert_eq!(tests::content(&path), ROW_DATA);
        scratch.remove();
    }

    #[test]
    fn summary_writes_what_pico2_py_writes() {
        let scratch = Scratch::new("ct-summary");
        let capture = captured(&stream(&["b_row", "a_row"]), &scratch.path("process-1")).unwrap();
        let summary = capture.summary(SAMPLES, |_| Ok::<Digest, ()>(tests::digest(b'c'))).unwrap();
        let mut output = Vec::new();
        writer::write(&summary, Layout::Spaced, &mut output).unwrap();
        let row = format!(r#"{{"observations": 2, "sha256": "{}"}}"#, "c".repeat(64));
        let expected = format!(
            r#"{{"header": {}, "report": {}, "rows": {{"b_row": {row}, "a_row": {row}}}}}"#,
            HEADER.trim_ascii_end(),
            COMPLETION.trim_ascii_end(),
        );
        assert_eq!(String::from_utf8(output).unwrap(), expected);
        scratch.remove();
    }

    #[test]
    fn summary_returns_the_failure_of_the_digest() {
        let scratch = Scratch::new("ct-digest");
        let capture = captured(&stream(&["a_row"]), &scratch.path("process-1")).unwrap();
        assert_eq!(capture.summary(SAMPLES, |_| Err::<Digest, u8>(9)).unwrap_err(), 9);
        scratch.remove();
    }

    #[test]
    fn capture_reports_a_request_that_cannot_be_sent() {
        let scratch = Scratch::new("ct-request");
        let mut device = &stream(&[])[..];
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut device, TIMEOUT, &mut clock);
        let failure = capture(&mut receiver, &mut Broken, &agreement(), &scratch.path("process-1"))
            .unwrap_err();
        assert!(matches!(failure, ConstantTimeError::Request(_)), "{failure:?}");
        scratch.remove();
    }

    #[test]
    fn capture_rejects_a_header_that_is_not_json() {
        let scratch = Scratch::new("ct-json");
        let failure = captured(b"header\n", &scratch.path("process-1")).unwrap_err();
        assert!(matches!(failure, ConstantTimeError::MalformedJson(_)), "{failure:?}");
        scratch.remove();
    }

    #[test]
    fn capture_rejects_a_header_of_another_build_count_or_seed() {
        let scratch = Scratch::new("ct-header");
        let headers = [
            HEADER.replace("\"seed\": 7", "\"seed\": 8"),
            HEADER.replace("\"samples_per_row\": 2", "\"samples_per_row\": 3"),
            HEADER.replace("aaaa", "cccc"),
            HEADER.replace('}', ", \"extra\": 0}"),
        ];
        for header in headers {
            let mut changed = header.into_bytes();
            changed.extend(COMPLETION.bytes());
            let failure = captured(&changed, &scratch.path("process-1")).unwrap_err();
            assert!(matches!(failure, ConstantTimeError::HeaderMismatch), "{failure:?}");
        }
        scratch.remove();
    }

    #[test]
    fn capture_rejects_an_invalid_row_header() {
        let scratch = Scratch::new("ct-row-header");
        for line in ["row Bad 2\n", "row a 3\n", "row a 2 \n", "row  2\n", "row a +2\n", "row a\n"]
        {
            let mut data = Vec::from(HEADER);
            data.extend(line.bytes());
            let failure = captured(&data, &scratch.path("process-1")).unwrap_err();
            assert!(matches!(failure, ConstantTimeError::InvalidRowHeader), "{line:?}");
        }
        scratch.remove();
    }

    #[test]
    fn capture_rejects_a_duplicate_row() {
        let scratch = Scratch::new("ct-duplicate");
        let failure = captured(&stream(&["a", "b", "a"]), &scratch.path("process-1")).unwrap_err();
        assert!(matches!(failure, ConstantTimeError::DuplicateRow), "{failure:?}");
        scratch.remove();
    }

    #[test]
    fn capture_accepts_the_most_rows() {
        let scratch = Scratch::new("ct-most");
        let names: Vec<String> = (0..MAX_ROWS).map(|index| format!("row_{index}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let capture = captured(&stream(&names), &scratch.path("process-1")).unwrap();
        assert_eq!(capture.rows.len(), MAX_ROWS);
        scratch.remove();
    }

    #[test]
    fn capture_rejects_a_row_past_the_most() {
        let scratch = Scratch::new("ct-excess");
        let names: Vec<String> = (0..=MAX_ROWS).map(|index| format!("row_{index}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let failure = captured(&stream(&names), &scratch.path("process-1")).unwrap_err();
        assert!(matches!(failure, ConstantTimeError::TooManyRows), "{failure:?}");
        scratch.remove();
    }

    #[test]
    fn capture_refuses_to_replace_a_row_file() {
        let scratch = Scratch::new("ct-exists");
        drop(File::create_new(scratch.path("process-1-a.bin")).unwrap());
        let failure = captured(&stream(&["a"]), &scratch.path("process-1")).unwrap_err();
        assert!(matches!(failure, ConstantTimeError::Create(_)), "{failure:?}");
        scratch.remove();
    }

    #[test]
    fn capture_rejects_a_short_row() {
        let scratch = Scratch::new("ct-short");
        let mut data = Vec::from(HEADER);
        data.extend(b"row a 2\n0123");
        let failure = captured(&data, &scratch.path("process-1")).unwrap_err();
        assert!(
            matches!(failure, ConstantTimeError::Receive(ReceiveError::DeadlineExpired)),
            "{failure:?}"
        );
        scratch.remove();
    }

    #[test]
    fn capture_rejects_a_completion_that_differs_from_the_agreement() {
        let scratch = Scratch::new("ct-completion");
        let completions = [
            COMPLETION.replace("\"schema\": 1", "\"schema\": 2"),
            COMPLETION.replace("true", "false"),
            COMPLETION.replace("aaaa", "cccc"),
            COMPLETION.replace("bbbb", "cccc"),
            COMPLETION.replace("\"samples_per_row\": 2", "\"samples_per_row\": 3"),
            COMPLETION.replace("\"functional_cases\": 0", "\"functional_cases\": 1"),
        ];
        for completion in completions {
            let mut data = Vec::from(HEADER);
            data.extend(completion.bytes());
            let failure = captured(&data, &scratch.path("process-1")).unwrap_err();
            assert!(matches!(failure, ConstantTimeError::InvalidCompletion), "{completion}");
        }
        scratch.remove();
    }

    #[test]
    fn capture_rejects_data_after_the_completion() {
        let scratch = Scratch::new("ct-trailing");
        let mut data = stream(&[]);
        data.push(b'x');
        let failure = captured(&data, &scratch.path("process-1")).unwrap_err();
        assert!(matches!(failure, ConstantTimeError::UnexpectedData), "{failure:?}");
        scratch.remove();
    }

    #[test]
    fn row_name_returns_for_every_generated_line() {
        let pieces: [&[u8]; 9] =
            [b"row ", b"a_1", b"B", b" ", b"2", b"99999999999999999999999", b"\n", b"+", b"\xff"];
        let mut generator = Generator::new(0x524F_574E_414D_0001);
        for _ in 0..tests::DRAWS {
            let line = generator.joined(&pieces, 8);
            let Some(name) = row_name(&line, SAMPLES) else { continue };
            assert!(line.starts_with(format!("row {name} ").as_bytes()), "{line:?}");
        }
    }
}
