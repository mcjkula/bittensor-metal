//! The capture files of the timing harness: one file per process and row, named
//! `<prefix>-<row>.bin`, each a sequence of 9-byte observations.

use core::fmt;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::RunError;
use crate::row::{self, Row};

/// Bytes of one observation: the class byte, then the duration in nanoseconds as a little-endian
/// `u64`.
const RECORD_BYTES: usize = 9;

/// Separator between the prefix and the row in the name of a capture file.
const ROW_SEPARATOR: &str = "-";

/// Extension of a capture file.
const CAPTURE_EXTENSION: &str = ".bin";

/// One capture file: the process that wrote it and the row it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Capture {
    /// Position of the process prefix on the command line, counted from 1.
    pub process: u8,
    /// The row of the capture.
    pub row: Row,
}

impl fmt::Display for Capture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} capture of process {}", self.row, self.process)
    }
}

/// The durations of one row, split by the class of each observation.
#[derive(Debug)]
pub(crate) struct Classes {
    /// Durations of the observations of class 0, in nanoseconds, in the order read.
    pub zero: Vec<u64>,
    /// Durations of the observations of class 1, in nanoseconds, in the order read.
    pub one: Vec<u64>,
}

/// A process prefix: the directory of its capture files and the start of their names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Prefix {
    /// The directory of the capture files, with every symbolic link resolved.
    pub directory: PathBuf,
    /// The start of each capture file name, before the separator and the row.
    pub name: OsString,
}

impl Prefix {
    /// Resolves the prefix `path`, relative to `root` when it is relative.
    pub(crate) fn resolve(root: &Path, path: &Path, position: usize) -> Result<Self, RunError> {
        let Some(name) = path.file_name() else {
            return Err(RunError::UnsupportedPrefix { position });
        };
        let Some(parent) = path.parent() else {
            return Err(RunError::UnsupportedPrefix { position });
        };
        let directory = fs::canonicalize(root.join(parent)).map_err(RunError::Resolve)?;
        Ok(Self { directory, name: OsString::from(name) })
    }

    /// The path of the capture file of `row`.
    pub(crate) fn capture_path(&self, row: Row) -> PathBuf {
        let mut name = self.name.clone();
        name.push(ROW_SEPARATOR);
        name.push(row.name());
        name.push(CAPTURE_EXTENSION);
        self.directory.join(name)
    }

    /// Whether `name` starts with this prefix and the separator, and ends with the extension.
    fn claims(&self, name: &OsStr) -> bool {
        let bytes = name.as_encoded_bytes();
        let start = self.name.as_encoded_bytes();
        let Some(after_prefix) = bytes.strip_prefix(start) else { return false };
        after_prefix.starts_with(ROW_SEPARATOR.as_bytes())
            && bytes.ends_with(CAPTURE_EXTENSION.as_bytes())
    }

    /// Whether `name` is the name of the capture file of one of the rows.
    fn names_row(&self, name: &OsStr) -> bool {
        let Some(row_name) = name
            .as_encoded_bytes()
            .strip_prefix(self.name.as_encoded_bytes())
            .and_then(|rest| rest.strip_prefix(ROW_SEPARATOR.as_bytes()))
            .and_then(|rest| rest.strip_suffix(CAPTURE_EXTENSION.as_bytes()))
        else {
            return false;
        };
        row::ROWS.iter().any(|row| row.name().as_bytes() == row_name)
    }
}

/// Checks that the directory of every prefix holds no capture file of a row that is not known.
///
/// A file belongs to a prefix when its name starts with the prefix and the separator and ends with
/// the extension. Each such file must be the capture of a known row of some prefix in the same
/// directory.
pub(crate) fn check_rows(prefixes: &[Prefix], limit: usize) -> Result<(), RunError> {
    // reason: at most five prefixes reach this loop, far below the 255 positions of the range.
    for (process, prefix) in (1..=u8::MAX).zip(prefixes) {
        for (listed, entry) in fs::read_dir(&prefix.directory).map_err(RunError::List)?.enumerate()
        {
            if listed >= limit {
                return Err(RunError::TooManyEntries);
            }
            let name = entry.map_err(RunError::List)?.file_name();
            check_name(prefixes, prefix, process, &name)?;
        }
    }
    Ok(())
}

/// Checks that `name`, an entry of the directory of `prefix`, the prefix at position `process` of
/// `prefixes`, is not a capture file of `prefix` for a row that no prefix in the directory records.
fn check_name(
    prefixes: &[Prefix],
    prefix: &Prefix,
    process: u8,
    name: &OsStr,
) -> Result<(), RunError> {
    if prefix.claims(name) && !is_expected(prefixes, &prefix.directory, name) {
        return Err(RunError::UnknownRow { process });
    }
    Ok(())
}

/// Whether `name` in `directory` is the capture file of a known row of one of `prefixes`.
fn is_expected(prefixes: &[Prefix], directory: &Path, name: &OsStr) -> bool {
    prefixes.iter().any(|prefix| prefix.directory == directory && prefix.names_row(name))
}

/// Reads the observations of `source`, the file of `capture`, and appends them to `classes`.
pub(crate) fn read<R: io::BufRead>(
    source: &mut R,
    capture: Capture,
    limit: usize,
    classes: &mut Classes,
) -> Result<(), RunError> {
    let mut record = [0_u8; RECORD_BYTES];
    for _ in 0..limit {
        if source.fill_buf().map_err(RunError::Read)?.is_empty() {
            return Ok(());
        }
        read_record(source, &mut record, capture)?;
        let [class, duration @ ..] = record;
        let value = u64::from_le_bytes(duration);
        match class {
            0 => classes.zero.push(value),
            1 => classes.one.push(value),
            _ => return Err(RunError::InvalidClass { capture, class }),
        }
    }
    if source.fill_buf().map_err(RunError::Read)?.is_empty() {
        return Ok(());
    }
    Err(RunError::CaptureTooLong(capture))
}

/// Reads one whole observation of `capture` from `source` into `record`.
fn read_record<R: io::BufRead>(
    source: &mut R,
    record: &mut [u8; RECORD_BYTES],
    capture: Capture,
) -> Result<(), RunError> {
    let Err(failure) = source.read_exact(record) else { return Ok(()) };
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "`io::ErrorKind` is foreign and non-exhaustive: every kind but the early end is a failed read"
    )]
    match failure.kind() {
        io::ErrorKind::UnexpectedEof => Err(RunError::MalformedCapture(capture)),
        _ => Err(RunError::Read(failure)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::BufReader;

    use allocators::{AllocationCounts, CountingSystem};

    use super::*;

    /// The capture that the tests read.
    const CAPTURE: Capture = Capture { process: 2, row: Row::TimingSafeEql };

    /// Empty classes.
    fn empty() -> Classes {
        Classes { zero: Vec::new(), one: Vec::new() }
    }

    /// The bytes of one observation.
    fn record(class: u8, duration: u64) -> Vec<u8> {
        let mut bytes = vec![class];
        bytes.extend_from_slice(&duration.to_le_bytes());
        bytes
    }

    /// A prefix in the directory `/captures`.
    fn prefix(name: &str) -> Prefix {
        Prefix { directory: PathBuf::from("/captures"), name: OsString::from(name) }
    }

    #[test]
    fn read_splits_the_observations_by_class() {
        let mut bytes = record(1, 500);
        bytes.extend(record(0, 7));
        bytes.extend(record(1, u64::MAX));
        let mut classes = empty();
        read(&mut bytes.as_slice(), CAPTURE, 3, &mut classes).unwrap();
        assert_eq!(classes.zero, [7]);
        assert_eq!(classes.one, [500, u64::MAX]);
    }

    #[test]
    fn reading_the_next_capture_reuses_both_class_buffers() {
        let first = [record(0, 4), record(1, 7)].concat();
        let next = [record(1, 11), record(0, 9)].concat();
        let mut classes = empty();
        read(&mut first.as_slice(), CAPTURE, 2, &mut classes).unwrap();
        classes.zero.clear();
        classes.one.clear();
        let before = CountingSystem::counts();
        read(&mut next.as_slice(), CAPTURE, 2, &mut classes).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(classes.zero, [9]);
        assert_eq!(classes.one, [11]);
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn read_accepts_the_limit() {
        let bytes = [record(0, 1), record(1, 2)].concat();
        let mut classes = empty();
        read(&mut bytes.as_slice(), CAPTURE, 2, &mut classes).unwrap();
        assert_eq!((classes.zero.len(), classes.one.len()), (1, 1));
    }

    #[test]
    fn read_rejects_one_observation_beyond_the_limit() {
        let bytes = [record(0, 1), record(1, 2), record(0, 3)].concat();
        let result = read(&mut bytes.as_slice(), CAPTURE, 2, &mut empty());
        assert!(matches!(result, Err(RunError::CaptureTooLong(CAPTURE))));
    }

    #[test]
    fn read_rejects_a_truncated_observation() {
        let mut bytes = record(0, 1);
        bytes.extend(&record(1, 2)[..8]);
        let result = read(&mut bytes.as_slice(), CAPTURE, 4, &mut empty());
        assert!(matches!(result, Err(RunError::MalformedCapture(CAPTURE))));
    }

    #[test]
    fn read_rejects_a_class_other_than_zero_or_one() {
        let bytes = [record(0, 1), record(2, 2)].concat();
        let result = read(&mut bytes.as_slice(), CAPTURE, 4, &mut empty());
        assert!(matches!(result, Err(RunError::InvalidClass { capture: CAPTURE, class: 2 })));
    }

    #[test]
    fn read_reports_a_source_that_cannot_be_read() {
        let mut directory = BufReader::new(File::open("/").unwrap());
        let result = read(&mut directory, CAPTURE, 4, &mut empty());
        assert!(matches!(result, Err(RunError::Read(_))));
    }

    #[test]
    fn capture_path_appends_the_row_and_the_extension() {
        let path = prefix("process-1").capture_path(Row::PositiveControl);
        assert_eq!(path, Path::new("/captures/process-1-positive_control.bin"));
    }

    #[test]
    fn a_prefix_claims_its_files_and_those_of_a_longer_prefix() {
        let short = prefix("p");
        assert!(short.claims(OsStr::new("p-timing_safe_eql.bin")));
        assert!(short.claims(OsStr::new("p-x-timing_safe_eql.bin")));
        assert!(short.claims(OsStr::new("p-.bin")));
        assert!(!short.claims(OsStr::new("p.bin")));
        assert!(!short.claims(OsStr::new("p-timing_safe_eql.txt")));
    }

    #[test]
    fn is_expected_accepts_the_rows_of_any_prefix_in_the_directory() {
        let prefixes = [prefix("p"), prefix("p-x")];
        let directory = Path::new("/captures");
        assert!(is_expected(&prefixes, directory, OsStr::new("p-x-timing_safe_eql.bin")));
        assert!(!is_expected(&prefixes, directory, OsStr::new("p-sixth_row.bin")));
        assert!(!is_expected(&prefixes, Path::new("/other"), OsStr::new("p-timing_safe_eql.bin")));
    }

    #[test]
    fn resolve_rejects_a_prefix_without_a_file_name() {
        let result = Prefix::resolve(Path::new("/"), Path::new(".."), 3);
        assert!(matches!(result, Err(RunError::UnsupportedPrefix { position: 3 })));
    }

    #[test]
    fn resolve_reports_a_directory_that_does_not_exist() {
        let result = Prefix::resolve(Path::new("/"), Path::new("/nonexistent/directory/p"), 1);
        assert!(matches!(result, Err(RunError::Resolve(_))));
    }

    #[test]
    fn check_rows_reports_a_directory_that_cannot_be_listed() {
        let prefixes =
            [Prefix { directory: PathBuf::from("/nonexistent"), name: OsString::from("p") }];
        assert!(matches!(check_rows(&prefixes, 8), Err(RunError::List(_))));
    }

    #[test]
    fn check_rows_rejects_a_directory_beyond_the_limit() {
        let prefixes = [Prefix { directory: PathBuf::from("/"), name: OsString::from("p") }];
        assert!(matches!(check_rows(&prefixes, 0), Err(RunError::TooManyEntries)));
    }
}
