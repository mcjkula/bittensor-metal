//! Opens the serial device of the Pico 2.
//!
//! The device is opened as a file, and `stty` is run with that open file as
//! its standard input, so its settings belong to the open file description
//! and hold while the file stays open: raw mode, 115200 baud, and reads that
//! return what has arrived, or nothing after a tenth of a second.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

/// The program that sets the terminal modes.
const STTY: &str = "stty";

/// The modes: raw, 115200 baud, and a read returns after at most one tenth
/// of a second, with whatever has arrived.
const STTY_MODES: [&str; 6] = ["raw", "115200", "min", "0", "time", "1"];

/// Reasons the serial device cannot be used.
#[derive(Debug)]
pub(crate) enum PortError {
    /// `stty` cannot be started on the device.
    Configure(io::Error),
    /// The device cannot be shared with `stty`.
    Duplicate(io::Error),
    /// The device cannot be opened.
    Open(io::Error),
    /// `stty` rejected the modes.
    UnexpectedStatus,
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: &PortError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        PortError::Configure(source) => {
            write!(diagnostics, "cannot run stty on the serial device: {source}")
        }
        PortError::Duplicate(source) => {
            write!(diagnostics, "cannot hand the serial device to stty: {source}")
        }
        PortError::Open(source) => {
            write!(diagnostics, "cannot open the serial device: {source}")
        }
        PortError::UnexpectedStatus => diagnostics.write_all(b"stty rejected the serial modes"),
    }
}

/// What the program does with the serial device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    /// Reads the reports.
    Read,
    /// Sends a request and reads the answer.
    ReadWrite,
}

/// Opens the serial device at `device` for reading, and for writing when
/// `access` says so, and sets its modes.
pub(crate) fn open(device: &Path, access: Access) -> Result<File, PortError> {
    let file = OpenOptions::new()
        .read(true)
        .write(access == Access::ReadWrite)
        .open(device)
        .map_err(PortError::Open)?;
    let shared = file.try_clone().map_err(PortError::Duplicate)?;
    let mut command = Command::new(STTY);
    let _: &mut Command = command
        .args(STTY_MODES)
        .stdin(Stdio::from(shared))
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let status = command.status().map_err(PortError::Configure)?;
    if !status.success() {
        return Err(PortError::UnexpectedStatus);
    }
    Ok(file)
}
