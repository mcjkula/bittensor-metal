//! The programs that the measurement runs, each with its standard output and standard error
//! captured as text, and the SHA-256 digests of files.

use std::fs::{File, OpenOptions};
use std::io::Read as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use bittensor_crypto::hash::sha2::{self, Sha256};

use crate::json::{Json, Members};
use crate::{Location, RunError, text};

/// Most bytes of text that one file or one captured stream may hold, exclusive.
const MAX_TEXT_BYTES: u64 = 1 << 30;

/// Chunk size used when streaming a file into SHA-256.
const DIGEST_BUFFER_BYTES: usize = 4096;

/// Hexadecimal digits of a SHA-256 digest.
const DIGEST_DIGITS: usize = 64;

/// Lowercase hexadecimal digits.
const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";

/// Name of the file in the work directory that receives the standard output of a program.
const STDOUT_NAME: &str = "command-stdout.txt";

/// Name of the file in the work directory that receives the standard error of a program.
const STDERR_NAME: &str = "command-stderr.txt";

/// A program and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandLine {
    /// The arguments after the program.
    pub arguments: Vec<String>,
    /// The program, a path or a name looked up in `PATH`.
    pub program: String,
}

impl CommandLine {
    /// The command line of `program` followed by `arguments`.
    pub(crate) fn new(program: &str, arguments: &[&str]) -> Self {
        let mut line = Self { arguments: Vec::new(), program: String::from(program) };
        line.push_all(arguments);
        line
    }

    /// Appends `arguments`.
    pub(crate) fn push_all(&mut self, arguments: &[&str]) {
        self.arguments.extend(arguments.iter().copied().map(String::from));
    }

    /// Appends the arguments of `others`, in order.
    pub(crate) fn extend_from(&mut self, others: &[String]) {
        self.arguments.extend_from_slice(others);
    }
}

/// One program that has run, as the report records it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    /// The program and its arguments.
    command: CommandLine,
    /// Python's `returncode`: the exit code, or the negated signal that ended the program.
    exit_code: i32,
    /// The standard error, its line ends translated.
    stderr: String,
    /// The standard output, its line ends translated.
    stdout: String,
}

/// Runs programs in one working directory and records each.
#[derive(Debug)]
pub(crate) struct Shell<'work> {
    /// The directory in which every program runs.
    directory: &'work Path,
    /// The text of `directory` in the report.
    directory_text: String,
    /// The programs run so far, in order.
    records: Vec<Record>,
}

impl<'work> Shell<'work> {
    /// A shell that runs programs in `directory`, which the report names `directory_text`.
    pub(crate) const fn new(directory: &'work Path, directory_text: String) -> Self {
        Self { directory, directory_text, records: Vec::new() }
    }

    /// The directory in which every program runs.
    pub(crate) const fn directory(&self) -> &'work Path {
        self.directory
    }

    /// The programs run so far as the report lists them.
    pub(crate) fn to_json(&self) -> Json {
        let mut commands = Vec::new();
        for record in &self.records {
            let mut argv = Vec::new();
            argv.push(Json::Text(record.command.program.clone()));
            argv.extend(record.command.arguments.iter().cloned().map(Json::Text));
            let members: Members = vec![
                (String::from("argv"), Json::Array(argv)),
                (String::from("cwd"), Json::Text(self.directory_text.clone())),
                (String::from("exit_code"), Json::Integer(i128::from(record.exit_code))),
                (String::from("stdout"), Json::Text(record.stdout.clone())),
                (String::from("stderr"), Json::Text(record.stderr.clone())),
            ];
            commands.push(Json::Object(members));
        }
        Json::Array(commands)
    }

    /// Runs `command`, records it, and returns its standard output.
    pub(crate) fn run(&mut self, command: CommandLine) -> Result<String, RunError> {
        let stdout_path = self.directory.join(STDOUT_NAME);
        let stderr_path = self.directory.join(STDERR_NAME);
        let mut process = Command::new(&command.program);
        let _: &mut Command = process.args(&command.arguments).current_dir(self.directory);
        let _: &mut Command = process.stdout(capture(&stdout_path)?).stderr(capture(&stderr_path)?);
        let status = process.status().map_err(RunError::Spawn)?;
        let stdout = read_text(&stdout_path, Location::CommandOutput)?;
        let stderr = read_text(&stderr_path, Location::CommandOutput)?;
        let exit_code = return_code(status)?;
        self.records.push(Record { command, exit_code, stderr, stdout: stdout.clone() });
        if exit_code != 0_i32 {
            return Err(RunError::CommandExited { exit_code, commands: self.to_json() });
        }
        Ok(stdout)
    }
}

/// A new, empty file at `path` that receives an output stream of a program.
fn capture(path: &Path) -> Result<Stdio, RunError> {
    let mut options = OpenOptions::new();
    let _: &mut OpenOptions = options.write(true).create(true).truncate(true);
    match options.open(path) {
        Ok(file) => Ok(Stdio::from(file)),
        Err(source) => Err(RunError::Create { location: Location::CommandOutput, source }),
    }
}

/// Python's `returncode` of `status`: the exit code, or the negated number of the signal that
/// ended the program.
fn return_code(status: ExitStatus) -> Result<i32, RunError> {
    match (status.code(), status.signal()) {
        (Some(code), _) => Ok(code),
        // reason: a signal number is positive, so its negation is exact.
        (None, Some(signal)) => Ok(signal.saturating_neg()),
        (None, None) => Err(RunError::UnknownStatus),
    }
}

/// The UTF-8 text of the file at `path`, which `location` names, read as Python reads text: each
/// `\r\n` and lone `\r` becomes `\n`.
pub(crate) fn read_text(path: &Path, location: Location) -> Result<String, RunError> {
    read_bounded_text(path, location, MAX_TEXT_BYTES)
}

/// The text of the file at `path` as [`read_text`] reads it, which must be shorter than `limit`
/// bytes.
fn read_bounded_text(path: &Path, location: Location, limit: u64) -> Result<String, RunError> {
    let mut contents = String::new();
    let read = File::open(path).and_then(|file| file.take(limit).read_to_string(&mut contents));
    let length = read.map_err(|source| RunError::Read { location, source })?;
    match u64::try_from(length) {
        Ok(length) if length < limit => Ok(text::translate_newlines(contents)),
        Ok(_) | Err(_) => Err(RunError::TextTooLong(location)),
    }
}

/// The SHA-256 digest of the file at `path`, which `location` names, in lowercase hexadecimal.
pub(crate) fn sha256(path: &Path, location: Location) -> Result<String, RunError> {
    let Ok(mut file) = File::open(path) else { return Err(RunError::Digest(location)) };
    let mut hasher = Sha256::default();
    let mut buffer = [0_u8; DIGEST_BUFFER_BYTES];
    // Bound: each pass reads bytes from `file` until end of file.
    loop {
        let Ok(read) = file.read(&mut buffer) else { return Err(RunError::Digest(location)) };
        if read == 0 {
            break;
        }
        let Some(chunk) = buffer.get(..read) else { break };
        hasher.update_public(chunk);
    }
    let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hasher.finalize_public(&mut digest);
    let mut hex = [b'0'; DIGEST_DIGITS];
    let (pairs, _) = hex.as_chunks_mut::<2>();
    // reason: `pairs` holds 32 two-byte slots and `digest` holds 32 bytes.
    for (pair, &byte) in pairs.iter_mut().zip(&digest) {
        let high = usize::from(byte >> 4_u8);
        let low = usize::from(byte & 0x0F_u8);
        *pair = [
            HEX_DIGITS.get(high).copied().unwrap_or(b'0'),
            HEX_DIGITS.get(low).copied().unwrap_or(b'0'),
        ];
    }
    String::from_utf8(Vec::from(hex)).map_err(|_not_utf8| RunError::Digest(location))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write as _;

    use super::*;
    use crate::json;

    #[test]
    fn return_code_is_the_exit_code_or_the_negated_signal() {
        assert!(matches!(return_code(ExitStatus::from_raw(0x0300)), Ok(3_i32)));
        assert!(matches!(return_code(ExitStatus::from_raw(9)), Ok(-9_i32)));
    }

    #[test]
    fn return_code_rejects_a_stopped_status() {
        let stopped = ExitStatus::from_raw(0x137F);
        assert!(matches!(return_code(stopped), Err(RunError::UnknownStatus)));
    }

    #[test]
    fn read_text_accepts_a_file_one_byte_below_the_limit() {
        let path = Path::new("/tmp/measure-test-limit");
        let mut file =
            OpenOptions::new().write(true).create(true).truncate(true).open(path).unwrap();
        file.write_all(b"abc").unwrap();
        drop(file);
        assert_eq!(read_bounded_text(path, Location::LinkerMap, 4).unwrap(), "abc");
        let result = read_bounded_text(path, Location::LinkerMap, 3);
        assert!(matches!(result, Err(RunError::TextTooLong(Location::LinkerMap))));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn sha256_digests_a_file() {
        let digest = sha256(Path::new("/dev/null"), Location::Archive).unwrap();
        assert_eq!(digest, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[test]
    fn sha256_reports_a_file_that_does_not_exist() {
        let result = sha256(Path::new("/nonexistent"), Location::Archive);
        assert!(matches!(result, Err(RunError::Digest(Location::Archive))));
    }

    #[test]
    fn read_text_reports_a_file_that_does_not_exist() {
        let result = read_text(Path::new("/nonexistent"), Location::LinkerMap);
        assert!(matches!(result, Err(RunError::Read { location: Location::LinkerMap, source: _ })));
    }

    #[test]
    fn shell_records_each_program_and_stops_at_a_failure() {
        let work = Path::new("/tmp/measure-test-shell");
        fs::create_dir_all(work).unwrap();
        let mut shell = Shell::new(work, String::from("<work>"));
        let first = CommandLine::new("/bin/sh", &["-c", "printf 'a\\r\\nb'; printf e >&2"]);
        assert_eq!(shell.run(first).unwrap(), "a\nb");
        let second = CommandLine::new("/bin/sh", &["-c", "exit 7"]);
        let Err(RunError::CommandExited { exit_code: 7_i32, commands }) = shell.run(second) else {
            panic!("the second program must exit with 7");
        };
        let mut sink: Vec<u8> = Vec::new();
        json::write_document(&mut sink, &commands).unwrap();
        let text = String::from_utf8(sink).unwrap();
        assert!(text.contains("\"stdout\": \"a\\nb\",\n    \"stderr\": \"e\""));
        assert!(text.contains("\"exit_code\": 7"));
        assert!(text.contains("\"cwd\": \"<work>\""));
        fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn shell_reports_a_program_that_cannot_be_started() {
        let work = Path::new("/tmp/measure-test-spawn");
        fs::create_dir_all(work).unwrap();
        let mut shell = Shell::new(work, String::from("<work>"));
        let command = CommandLine::new("/nonexistent", &[]);
        assert!(matches!(shell.run(command), Err(RunError::Spawn(_))));
        fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn shell_reports_output_that_cannot_be_captured() {
        let mut shell = Shell::new(Path::new("/nonexistent"), String::from("<work>"));
        let command = CommandLine::new("/bin/sh", &["-c", "true"]);
        let result = shell.run(command);
        assert!(matches!(
            result,
            Err(RunError::Create { location: Location::CommandOutput, source: _ })
        ));
    }
}
