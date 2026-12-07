//! Reads what a firmware sends over the serial device, against a deadline.
//!
//! A read of the device returns what has arrived, or nothing after a tenth
//! of a second, so a loop of reads observes the clock between them. The
//! clock is a function that returns the time since a fixed origin.

use core::time::Duration;
use std::io;

use crate::parser::{self, ParseError};
use crate::value::Json;

/// Most bytes of one report or one line.
pub(crate) const MAX_REPORT_BYTES: usize = 64 * 1024;

/// How long the reader keeps reading after the first line feed of a report,
/// so that trailing data is seen.
const SETTLE: Duration = Duration::from_millis(100);

/// Reasons a firmware's message is not received.
#[derive(Debug)]
pub(crate) enum ReceiveError {
    /// The deadline passed before the message was complete.
    DeadlineExpired,
    /// The report is not JSON.
    MalformedJson(ParseError),
    /// The report is not one line ended by a line feed.
    MalformedRecord,
    /// The device cannot be read.
    Read(io::Error),
    /// The report or the line is longer than [`MAX_REPORT_BYTES`].
    RecordTooLong,
    /// The report is JSON but not an object.
    UnexpectedValue,
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(
    failure: &ReceiveError,
    diagnostics: &mut W,
) -> io::Result<()> {
    match failure {
        ReceiveError::DeadlineExpired => {
            diagnostics.write_all(b"no complete Pico 2 report received")
        }
        ReceiveError::MalformedJson(source) => {
            diagnostics.write_all(b"Pico 2 emitted malformed JSON: ")?;
            parser::describe(*source, diagnostics)
        }
        ReceiveError::MalformedRecord => {
            diagnostics.write_all(b"Pico 2 emitted trailing or incomplete data")
        }
        ReceiveError::Read(source) => {
            write!(diagnostics, "cannot read the serial device: {source}")
        }
        ReceiveError::RecordTooLong => diagnostics.write_all(b"Pico 2 report exceeds 64 KiB"),
        ReceiveError::UnexpectedValue => diagnostics.write_all(b"Pico 2 report is not an object"),
    }
}

/// Reads lines and fixed-size records from a device against one deadline.
#[derive(Debug)]
pub(crate) struct Receiver<'port, R, C> {
    /// The clock.
    clock: &'port mut C,
    /// The end of the time the receiver may wait.
    deadline: Duration,
    /// The device.
    port: &'port mut R,
}

impl<'port, R: io::BufRead, C: FnMut() -> Duration> Receiver<'port, R, C> {
    /// Starts a receiver that waits until `timeout` from now.
    pub(crate) fn start(port: &'port mut R, timeout: Duration, clock: &'port mut C) -> Self {
        let deadline = clock().saturating_add(timeout);
        Self { clock, deadline, port }
    }

    /// Appends the next line, its line feed included, to `line`.
    pub(crate) fn line(&mut self, line: &mut Vec<u8>) -> Result<(), ReceiveError> {
        // Bound: each pass consumes what has arrived, and the line ends at MAX_REPORT_BYTES or the deadline.
        loop {
            let chunk = self.chunk()?;
            let line_feed = chunk.iter().position(|&byte| byte == b'\n');
            let taken = match line_feed {
                Some(end) => end.saturating_add(1),
                None => chunk.len(),
            };
            if line_feed.is_none() && line.len().saturating_add(taken) > MAX_REPORT_BYTES {
                return Err(ReceiveError::RecordTooLong);
            }
            line.extend(chunk.iter().take(taken));
            self.port.consume(taken);
            if line_feed.is_some() {
                return Ok(());
            }
        }
    }

    /// Appends the next `size` bytes to `record`.
    pub(crate) fn exact(&mut self, size: usize, record: &mut Vec<u8>) -> Result<(), ReceiveError> {
        let mut missing = size;
        // Bound: each pass consumes what has arrived, at most `missing` bytes, and ends at the deadline.
        while missing > 0 {
            let chunk = self.chunk()?;
            let taken = missing.min(chunk.len());
            record.extend(chunk.iter().take(taken));
            self.port.consume(taken);
            missing = missing.saturating_sub(taken);
        }
        Ok(())
    }

    /// Returns whether bytes arrive within one more read.
    pub(crate) fn has_trailing_data(&mut self) -> Result<bool, ReceiveError> {
        let chunk = self.port.fill_buf().map_err(ReceiveError::Read)?;
        Ok(!chunk.is_empty())
    }

    /// Returns the bytes that have arrived, reading until some arrive or the
    /// deadline passes.
    fn chunk(&mut self) -> Result<&[u8], ReceiveError> {
        // Bound: each pass reads for at most a tenth of a second, and the loop ends at the deadline.
        loop {
            if !self.port.fill_buf().map_err(ReceiveError::Read)?.is_empty() {
                // The borrow of the first call cannot leave the loop; this call returns the bytes it buffered
                // without a read.
                return self.port.fill_buf().map_err(ReceiveError::Read);
            }
            if (self.clock)() >= self.deadline {
                return Err(ReceiveError::DeadlineExpired);
            }
        }
    }
}

/// Reads one report from `port` within `timeout`: every byte that arrives
/// until a tenth of a second after the first line feed, which must be one
/// line of a JSON object.
pub(crate) fn read_report<R: io::BufRead, C: FnMut() -> Duration>(
    port: &mut R,
    timeout: Duration,
    clock: &mut C,
) -> Result<Json, ReceiveError> {
    let deadline = clock().saturating_add(timeout);
    let mut pending: Vec<u8> = Vec::new();
    let mut complete_at: Option<Duration> = None;
    // Bound: each pass reads for at most a tenth of a second, and the loop ends at the deadline.
    loop {
        let now = clock();
        if now >= deadline {
            break;
        }
        if complete_at.is_some_and(|complete| now >= complete) {
            return parse_record(&pending);
        }
        let chunk = port.fill_buf().map_err(ReceiveError::Read)?;
        if chunk.is_empty() {
            continue;
        }
        pending.extend_from_slice(chunk);
        let has_line_feed = chunk.contains(&b'\n');
        let consumed = chunk.len();
        port.consume(consumed);
        if pending.len() > MAX_REPORT_BYTES {
            return Err(ReceiveError::RecordTooLong);
        }
        if has_line_feed && complete_at.is_none() {
            complete_at = Some(clock().saturating_add(SETTLE));
        }
    }
    if complete_at.is_some() {
        return parse_record(&pending);
    }
    Err(ReceiveError::DeadlineExpired)
}

/// Parses a report that must be exactly one line holding a JSON object.
///
/// Properties: totality, for every input the function returns `Ok` or
/// `Err`; bounded memory, it reads at most `MAX_REPORT_BYTES`. No fuzz target exists: the workspace has not set up `cargo fuzz`.
pub(crate) fn parse_record(data: &[u8]) -> Result<Json, ReceiveError> {
    if data.len() > MAX_REPORT_BYTES {
        return Err(ReceiveError::RecordTooLong);
    }
    let Some(line) = data.strip_suffix(b"\n") else { return Err(ReceiveError::MalformedRecord) };
    if line.contains(&b'\n') {
        return Err(ReceiveError::MalformedRecord);
    }
    let report = parser::parse(line).map_err(ReceiveError::MalformedJson)?;
    if !matches!(report, Json::Object(_)) {
        return Err(ReceiveError::UnexpectedValue);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;
    use crate::tests::{self, Broken, Generator};

    /// Time a receiver waits in the tests.
    const TIMEOUT: Duration = Duration::from_secs(1);

    /// Reads a report from `data` with the test clock.
    fn report_of(data: &[u8]) -> Result<Json, ReceiveError> {
        read_report(&mut &data[..], TIMEOUT, &mut tests::ticking())
    }

    /// Returns a line of `size` bytes: an empty object, spaces and a line
    /// feed.
    fn line_of(size: usize) -> Vec<u8> {
        let mut data = Vec::from(*b"{}");
        data.resize(size.checked_sub(1).unwrap(), b' ');
        data.push(b'\n');
        data
    }

    #[test]
    fn read_report_returns_the_object_of_one_line() {
        let report = report_of(b"{\"schema\": 1}\n").unwrap();
        assert_eq!(report.member("schema").and_then(Json::integer), Some(1));
    }

    #[test]
    fn read_report_waits_until_the_deadline_without_a_line_feed() {
        let failure = report_of(b"{\"schema\": 1}").unwrap_err();
        assert!(matches!(failure, ReceiveError::DeadlineExpired), "{failure:?}");
    }

    #[test]
    fn read_report_rejects_data_after_the_line() {
        let failure = report_of(b"{}\ntrailing\n").unwrap_err();
        assert!(matches!(failure, ReceiveError::MalformedRecord), "{failure:?}");
    }

    #[test]
    fn read_report_reports_a_device_that_cannot_be_read() {
        let failure = read_report(&mut Broken, TIMEOUT, &mut tests::ticking()).unwrap_err();
        assert!(matches!(failure, ReceiveError::Read(_)), "{failure:?}");
    }

    #[test]
    fn read_report_accepts_the_longest_report() {
        assert!(matches!(report_of(&line_of(MAX_REPORT_BYTES)), Ok(Json::Object(_))));
    }

    #[test]
    fn read_report_rejects_a_report_past_the_longest() {
        let failure = report_of(&line_of(MAX_REPORT_BYTES + 1)).unwrap_err();
        assert!(matches!(failure, ReceiveError::RecordTooLong), "{failure:?}");
    }

    #[test]
    fn parse_record_rejects_what_pico2_py_rejects() {
        let mut long = vec![b' '; MAX_REPORT_BYTES];
        long.push(b'\n');
        let cases: [(&[u8], &str); 5] = [
            (b"not-json\n", "MalformedJson"),
            (b"{}\ntrailing\n", "MalformedRecord"),
            (b"{}", "MalformedRecord"),
            (b"[]\n", "UnexpectedValue"),
            (&long, "RecordTooLong"),
        ];
        for (data, expected) in cases {
            let failure = parse_record(data).unwrap_err();
            let name = match failure {
                ReceiveError::DeadlineExpired => "DeadlineExpired",
                ReceiveError::MalformedJson(_) => "MalformedJson",
                ReceiveError::MalformedRecord => "MalformedRecord",
                ReceiveError::Read(_) => "Read",
                ReceiveError::RecordTooLong => "RecordTooLong",
                ReceiveError::UnexpectedValue => "UnexpectedValue",
            };
            assert_eq!(name, expected, "{:?}", data.get(..16));
        }
    }

    #[test]
    fn receiver_reads_lines_records_and_sees_trailing_data() {
        let mut data = &b"header\nrow\n123456789more"[..];
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut data, TIMEOUT, &mut clock);
        let mut line: Vec<u8> = Vec::new();
        receiver.line(&mut line).unwrap();
        receiver.line(&mut line).unwrap();
        assert_eq!(line, b"header\nrow\n");
        let mut record: Vec<u8> = Vec::new();
        receiver.exact(9, &mut record).unwrap();
        assert_eq!(record, b"123456789");
        assert!(receiver.has_trailing_data().unwrap());
    }

    #[test]
    fn receiving_the_next_line_reuses_the_warmed_buffer() {
        let mut data = &b"header\nrow\n"[..];
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut data, TIMEOUT, &mut clock);
        let mut line = Vec::new();
        receiver.line(&mut line).unwrap();
        line.clear();
        let before = CountingSystem::counts();
        receiver.line(&mut line).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(line, b"row\n");
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn receiving_exact_samples_reuses_the_warmed_buffer() {
        let mut data = &b"012345678abcdefghi"[..];
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut data, TIMEOUT, &mut clock);
        let mut record = Vec::new();
        receiver.exact(9, &mut record).unwrap();
        record.clear();
        let before = CountingSystem::counts();
        receiver.exact(9, &mut record).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(record, b"abcdefghi");
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn receiver_line_waits_until_the_deadline() {
        let mut data = &b"no line feed"[..];
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut data, TIMEOUT, &mut clock);
        let mut line: Vec<u8> = Vec::new();
        let failure = receiver.line(&mut line).unwrap_err();
        assert!(matches!(failure, ReceiveError::DeadlineExpired), "{failure:?}");
        assert!(!receiver.has_trailing_data().unwrap());
    }

    #[test]
    fn receiver_line_accepts_the_longest_text_before_its_line_feed() {
        let data = line_of(MAX_REPORT_BYTES + 1);
        let mut device = io::BufReader::with_capacity(1024, &data[..]);
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut device, TIMEOUT, &mut clock);
        let mut line: Vec<u8> = Vec::new();
        receiver.line(&mut line).unwrap();
        assert_eq!(line.len(), MAX_REPORT_BYTES + 1);
    }

    #[test]
    fn receiver_line_rejects_text_past_the_longest_without_a_line_feed() {
        let data = vec![b' '; MAX_REPORT_BYTES + 1];
        let mut device = io::BufReader::with_capacity(1024, &data[..]);
        let mut clock = tests::ticking();
        let mut receiver = Receiver::start(&mut device, TIMEOUT, &mut clock);
        let mut line: Vec<u8> = Vec::new();
        let failure = receiver.line(&mut line).unwrap_err();
        assert!(matches!(failure, ReceiveError::RecordTooLong), "{failure:?}");
    }

    #[test]
    fn parse_record_returns_for_every_generated_input() {
        let pieces: [&[u8]; 8] = [b"{", b"}", b"\n", b"\"a\": 1", b"[]", b" ", b"x", b"\xff"];
        let mut generator = Generator::new(0x5245_434F_5244_0001);
        for _ in 0..tests::DRAWS {
            let data = generator.joined(&pieces, 12);
            let Ok(report) = parse_record(&data) else { continue };
            assert!(matches!(report, Json::Object(_)), "{data:?}");
        }
    }
}
