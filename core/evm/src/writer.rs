//! A writer that fills an output from the front and refuses to write past its end.

use core::mem;

/// Reasons a write is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WriteError {
    /// The output has fewer bytes left than the write holds; nothing is written.
    OutputTooSmall,
}

/// The unwritten bytes of an output.
#[derive(Debug)]
pub(crate) struct Writer<'output> {
    /// The bytes after the last write.
    rest: &'output mut [u8],
}

impl<'output> Writer<'output> {
    /// A writer at the front of `output`.
    pub(crate) const fn new(output: &'output mut [u8]) -> Self {
        Self { rest: output }
    }

    /// Copies `bytes` to the front of the unwritten bytes.
    pub(crate) fn put(&mut self, bytes: &[u8]) -> Result<(), WriteError> {
        if bytes.len() > self.rest.len() {
            return Err(WriteError::OutputTooSmall);
        }
        let rest = mem::take(&mut self.rest);
        let Some((head, tail)) = rest.split_at_mut_checked(bytes.len()) else {
            return Err(WriteError::OutputTooSmall);
        };
        // reason: `head` holds exactly as many bytes as `bytes`.
        for (slot, byte) in head.iter_mut().zip(bytes) {
            *slot = *byte;
        }
        self.rest = tail;
        Ok(())
    }
}
