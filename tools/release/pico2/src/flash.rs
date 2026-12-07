//! Flashes a firmware with `picotool` and waits for its serial device.
//!
//! `picotool load -x -f` reboots the board into its boot loader through the
//! reset interface of the running firmware's USB serial, writes the ELF, and
//! starts it. The serial device then disappears and returns when the new
//! firmware has started its USB stack.

use core::time::Duration;
use std::process::{Command, Stdio};
use std::{io, thread};

use crate::command_line::Device;

/// The program that flashes the board.
const PICOTOOL: &str = "picotool";

/// The arguments before the ELF: load, execute, and force the reboot.
const LOAD_ARGUMENTS: [&str; 3] = ["load", "-x", "-f"];

/// Time between two looks for the serial device.
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Reasons a firmware is not flashed and started.
#[derive(Debug)]
pub(crate) enum FlashError {
    /// The serial device did not return before the deadline.
    DeadlineExpired,
    /// The presence of the serial device cannot be determined.
    Inspect(io::Error),
    /// `picotool` cannot be started.
    Spawn(io::Error),
    /// `picotool` reported a failure.
    UnexpectedStatus,
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: &FlashError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        FlashError::DeadlineExpired => {
            diagnostics.write_all(b"the serial device did not return before the deadline")
        }
        FlashError::Inspect(source) => {
            write!(diagnostics, "cannot look for the serial device: {source}")
        }
        FlashError::Spawn(source) => write!(diagnostics, "cannot start picotool: {source}"),
        FlashError::UnexpectedStatus => diagnostics.write_all(b"picotool reported a failure"),
    }
}

/// Flashes and starts the ELF of `device`, then waits until its serial
/// device exists, at most `device.timeout` after `picotool` ends.
pub(crate) fn flash<C: FnMut() -> Duration>(
    device: &Device,
    clock: &mut C,
) -> Result<(), FlashError> {
    let mut command = Command::new(PICOTOOL);
    let _: &mut Command =
        command.args(LOAD_ARGUMENTS).arg(&device.elf).stdin(Stdio::null()).stdout(Stdio::null());
    let status = command.status().map_err(FlashError::Spawn)?;
    if !status.success() {
        return Err(FlashError::UnexpectedStatus);
    }
    let deadline = clock().saturating_add(device.timeout);
    // Bound: each pass waits at most POLL_INTERVAL, and the loop ends at the deadline.
    loop {
        if device.path.try_exists().map_err(FlashError::Inspect)? {
            return Ok(());
        }
        let remaining = deadline.saturating_sub(clock());
        if remaining.is_zero() {
            return Err(FlashError::DeadlineExpired);
        }
        #[expect(
            clippy::disallowed_methods,
            reason = "no event announces a new device node; the pause paces the look for it until the deadline"
        )]
        thread::sleep(POLL_INTERVAL.min(remaining));
    }
}
