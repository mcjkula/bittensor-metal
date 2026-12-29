//! Runs the external programs the checks rely on and keeps what they print.

use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, BufReader, Read as _};
use std::path::Path;
use std::process::{Command, Stdio};

use bittensor_crypto::hash::sha2::{self, Sha256};

use crate::bounded_read::{self, ReadError};

/// Most bytes of standard output kept from one program: `nm -n` of a large
/// firmware prints a few hundred kilobytes.
pub(crate) const MAX_OUTPUT_BYTES: u64 = 64 * 1024 * 1024;

/// Chunk size used when streaming a file into SHA-256.
const DIGEST_BUFFER_BYTES: usize = 4096;

/// Lowercase hexadecimal digits.
const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";

/// Hex digits of a SHA-256 digest.
pub(crate) const DIGEST_HEX_BYTES: usize = 64;

/// The runs of external programs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// `readelf -AW`: the attributes.
    Attributes,
    /// `readelf -dW`: the dynamic section.
    Dynamic,
    /// `readelf -hW`: the ELF header.
    Header,
    /// `objcopy --dump-section`: the identity section.
    Identity,
    /// `readelf -lW`: the program headers.
    ProgramHeaders,
    /// `readelf -SW`: the section table.
    Sections,
    /// `nm -n`: the symbols.
    Symbols,
    /// `nm -u`: the undefined symbols.
    Undefined,
}

impl Step {
    /// Returns the command of the step, as a diagnostic names it.
    const fn command(self) -> &'static str {
        match self {
            Self::Attributes => "readelf -AW",
            Self::Dynamic => "readelf -dW",
            Self::Header => "readelf -hW",
            Self::Identity => "objcopy --dump-section",
            Self::ProgramHeaders => "readelf -lW",
            Self::Sections => "readelf -SW",
            Self::Symbols => "nm -n",
            Self::Undefined => "nm -u",
        }
    }
}

/// Reasons a program's output is not available.
#[derive(Debug)]
pub(crate) enum ToolError {
    /// The program's output cannot be read whole.
    Read {
        /// The run.
        step: Step,
        /// The failure of the read.
        source: ReadError,
    },
    /// The program, or the pipe for its output, cannot be started.
    Spawn {
        /// The run.
        step: Step,
        /// The failure of the start.
        source: io::Error,
    },
    /// The program ended with a status other than success.
    UnexpectedStatus {
        /// The run.
        step: Step,
    },
    /// The end of the program cannot be awaited.
    Wait {
        /// The run.
        step: Step,
        /// The failure of the wait.
        source: io::Error,
    },
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: &ToolError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        ToolError::Read { step, source } => {
            write!(diagnostics, "cannot read the output of {}: ", step.command())?;
            bounded_read::describe(source, diagnostics)
        }
        ToolError::Spawn { step, source } => {
            write!(diagnostics, "cannot start {}: {source}", step.command())
        }
        ToolError::UnexpectedStatus { step } => {
            write!(diagnostics, "{} reported a failure", step.command())
        }
        ToolError::Wait { step, source } => {
            write!(diagnostics, "cannot await the end of {}: {source}", step.command())
        }
    }
}

/// Reasons a SHA-256 digest is not available.
#[derive(Debug)]
pub(crate) enum DigestError {
    /// The file cannot be opened.
    Open(io::Error),
    /// The file cannot be read.
    Read(io::Error),
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe_digest<W: io::Write>(
    failure: &DigestError,
    diagnostics: &mut W,
) -> io::Result<()> {
    match failure {
        DigestError::Open(source) => {
            write!(diagnostics, "cannot open the file for SHA-256: {source}")
        }
        DigestError::Read(source) => {
            write!(diagnostics, "cannot read the file for SHA-256: {source}")
        }
    }
}

/// A SHA-256 digest as 64 lowercase hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Digest {
    /// The hex digits, as ASCII.
    hex: [u8; DIGEST_HEX_BYTES],
}

impl Digest {
    /// Accepts 64 lowercase hex digits.
    pub(crate) fn parse(hex: &[u8; DIGEST_HEX_BYTES]) -> Option<Self> {
        if !hex.iter().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) {
            return None;
        }
        Some(Self { hex: *hex })
    }

    /// Returns the hex digits, as ASCII.
    pub(crate) const fn as_bytes(&self) -> &[u8; DIGEST_HEX_BYTES] {
        &self.hex
    }
}

/// Runs `program` with `arguments` as `step` and returns what it printed on
/// standard output. Standard error is discarded.
pub(crate) fn output(
    program: &Path,
    arguments: &[&OsStr],
    step: Step,
) -> Result<Vec<u8>, ToolError> {
    let (reader, writer) = io::pipe().map_err(|source| ToolError::Spawn { step, source })?;
    let mut command = Command::new(program);
    let _: &mut Command =
        command.args(arguments).stdin(Stdio::null()).stdout(writer).stderr(Stdio::null());
    let mut child = command.spawn().map_err(|source| ToolError::Spawn { step, source })?;
    drop(command);
    let mut printed = Vec::new();
    let read = bounded_read::read_all(&mut BufReader::new(reader), MAX_OUTPUT_BYTES, &mut printed);
    if read.is_err() {
        // reason: the read already failed; the kill only keeps the child from blocking on a full pipe.
        child.kill().unwrap_or(());
    }
    let status = child.wait().map_err(|source| ToolError::Wait { step, source })?;
    read.map_err(|source| ToolError::Read { step, source })?;
    if !status.success() {
        return Err(ToolError::UnexpectedStatus { step });
    }
    Ok(printed)
}

/// Returns the SHA-256 digest of the file at `path`.
pub(crate) fn sha256(path: &Path) -> Result<Digest, DigestError> {
    let mut file = File::open(path).map_err(DigestError::Open)?;
    let mut hasher = Sha256::default();
    let mut buffer = [0_u8; DIGEST_BUFFER_BYTES];
    // Bound: each pass reads bytes from `file` until end of file.
    loop {
        let read = file.read(&mut buffer).map_err(DigestError::Read)?;
        if read == 0 {
            break;
        }
        let Some(chunk) = buffer.get(..read) else { break };
        hasher.update_public(chunk);
    }
    let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hasher.finalize_public(&mut digest);
    let mut hex = [b'0'; DIGEST_HEX_BYTES];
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
    Ok(Digest { hex })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Scratch;

    /// The SHA-256 digest of no bytes.
    const EMPTY_SHA256: &[u8; 64] =
        b"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    /// The SHA-256 digest of `b"abc"`.
    const ABC_SHA256: &[u8; 64] =
        b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    #[test]
    fn parse_accepts_lowercase_hex_only() {
        assert!(Digest::parse(EMPTY_SHA256).is_some());
        assert!(Digest::parse(&[b'A'; 64]).is_none());
        assert!(Digest::parse(&[b'g'; 64]).is_none());
    }

    #[test]
    fn sha256_digests_files_and_reports_missing_paths() {
        assert_eq!(sha256(Path::new("/dev/null")).unwrap().as_bytes(), EMPTY_SHA256);
        let scratch = Scratch::new("tool-sha256");
        let path = scratch.write("abc.bin", b"abc");
        let digest = sha256(&path).unwrap();
        let missing = sha256(&scratch.path("missing.bin"));
        scratch.remove();
        assert_eq!(digest.as_bytes(), ABC_SHA256);
        assert!(matches!(missing, Err(DigestError::Open(_))), "{missing:?}");
    }

    #[test]
    fn output_returns_what_the_program_prints() {
        let arguments = [OsStr::new("%s"), OsStr::new("printed")];
        let printed = output(Path::new("printf"), &arguments, Step::Header).unwrap();
        assert_eq!(printed.as_slice(), b"printed");
    }

    #[test]
    fn output_reports_a_program_that_fails() {
        let failure = output(Path::new("false"), &[], Step::Symbols).unwrap_err();
        assert!(
            matches!(failure, ToolError::UnexpectedStatus { step: Step::Symbols }),
            "{failure:?}"
        );
    }

    #[test]
    fn output_reports_a_program_that_cannot_start() {
        let program = Path::new("/nonexistent/pico2-tool");
        let failure = output(program, &[], Step::Dynamic).unwrap_err();
        assert!(
            matches!(failure, ToolError::Spawn { step: Step::Dynamic, source: _ }),
            "{failure:?}"
        );
    }
}
