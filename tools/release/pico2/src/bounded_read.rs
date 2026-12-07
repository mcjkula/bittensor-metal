//! Reads a whole source up to a limit.

use std::io::{self, BufRead as _, Read as _};

/// Reasons a source is not read whole.
#[derive(Debug)]
pub(crate) enum ReadError {
    /// The source cannot be read.
    Read(io::Error),
    /// The source is longer than its limit.
    SourceTooLong,
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: &ReadError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        ReadError::Read(source) => write!(diagnostics, "cannot read the source: {source}"),
        ReadError::SourceTooLong => diagnostics.write_all(b"source is longer than its limit"),
    }
}

/// Appends the whole of `source` to `content`, when it holds at most `limit`
/// bytes.
pub(crate) fn read_all<R: io::BufRead>(
    source: &mut R,
    limit: u64,
    content: &mut Vec<u8>,
) -> Result<(), ReadError> {
    let mut bounded = source.take(limit.saturating_add(1));
    // Bound: each pass consumes the bytes it copies, and `take` ends the source after the limit.
    loop {
        let block = bounded.fill_buf().map_err(ReadError::Read)?;
        if block.is_empty() {
            break;
        }
        content.extend_from_slice(block);
        let copied = block.len();
        bounded.consume(copied);
    }
    if bounded.limit() == 0 {
        return Err(ReadError::SourceTooLong);
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::tests::Broken;

    /// Reads `source` through a buffer of three bytes, with `limit`, and
    /// returns the result and what was read.
    fn read(source: &[u8], limit: u64) -> (Result<(), ReadError>, Vec<u8>) {
        let mut content: Vec<u8> = Vec::new();
        let mut source = io::BufReader::with_capacity(3, source);
        let result = read_all(&mut source, limit, &mut content);
        (result, Vec::from(content.as_slice()))
    }

    #[test]
    fn read_all_accepts_a_source_at_the_limit() {
        let (result, content) = read(b"0123456789", 10);
        assert!(matches!(result, Ok(())), "{result:?}");
        assert_eq!(content, b"0123456789");
    }

    #[test]
    fn read_all_rejects_a_source_past_the_limit() {
        let (result, _) = read(b"0123456789", 9);
        assert!(matches!(result, Err(ReadError::SourceTooLong)), "{result:?}");
    }

    #[test]
    fn read_all_reports_a_source_that_cannot_be_read() {
        let mut content: Vec<u8> = Vec::new();
        let mut source = Broken;
        let result = read_all(&mut source, 1, &mut content);
        assert!(matches!(result, Err(ReadError::Read(_))), "{result:?}");
    }
}
