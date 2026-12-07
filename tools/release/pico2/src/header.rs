//! Validates the C header and provides the Shield scratch size.

use core::str;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

use crate::bounded_read::{self, ReadError};

/// Most bytes of the C header read.
const MAX_HEADER_BYTES: u64 = 16 * 1024 * 1024;

/// Declaration fragment identifying the Shield scratch length query in the C header.
const DECLARATION: &str = "bittensor_metal_shield_scratch_len(void);";

/// Reasons the C header check fails.
#[derive(Debug)]
pub(crate) enum HeaderError {
    /// The header is not UTF-8.
    InvalidEncoding,
    /// The scratch size does not fit in 128 bits.
    InvalidSize,
    /// No line declares the Shield scratch length query.
    MissingDeclaration,
    /// The header cannot be opened.
    Open(io::Error),
    /// The header cannot be read whole.
    Read(ReadError),
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: &HeaderError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        HeaderError::InvalidEncoding => diagnostics.write_all(b"C header is not UTF-8"),
        HeaderError::InvalidSize => {
            diagnostics.write_all(b"Shield scratch size does not fit in 128 bits")
        }
        HeaderError::MissingDeclaration => {
            diagnostics.write_all(b"C header does not declare bittensor_metal_shield_scratch_len")
        }
        HeaderError::Open(source) => write!(diagnostics, "cannot open the C header: {source}"),
        HeaderError::Read(source) => {
            diagnostics.write_all(b"cannot read the C header: ")?;
            bounded_read::describe(source, diagnostics)
        }
    }
}

/// Checks the C header at `path` and returns the Shield scratch size in bytes.
pub(crate) fn shield_scratch_bytes(path: &Path) -> Result<i128, HeaderError> {
    let file = File::open(path).map_err(HeaderError::Open)?;
    let mut content = Vec::new();
    bounded_read::read_all(&mut BufReader::new(file), MAX_HEADER_BYTES, &mut content)
        .map_err(HeaderError::Read)?;
    let Ok(text) = str::from_utf8(&content) else { return Err(HeaderError::InvalidEncoding) };
    declaration(text)
}

/// Confirms the header declares `bittensor_metal_shield_scratch_len(void);` and returns the
/// Shield scratch size.
///
/// Properties: totality, for every text the function returns `Ok` or
/// `Err`. No fuzz target exists: the workspace has not set up `cargo fuzz`.
fn declaration(text: &str) -> Result<i128, HeaderError> {
    if !text.split('\n').any(|line| line.trim_end_matches('\r').contains(DECLARATION)) {
        return Err(HeaderError::MissingDeclaration);
    }
    let Ok(size) = i128::try_from(size_of::<shield::ciphertext::Scratch>()) else {
        return Err(HeaderError::InvalidSize);
    };
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{self, Generator};

    #[test]
    fn declaration_accepts_a_header_declaring_the_query() {
        let text = "BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t \
                    bittensor_metal_shield_scratch_len(void);\n";
        assert_eq!(
            declaration(text).unwrap(),
            i128::try_from(size_of::<shield::ciphertext::Scratch>()).unwrap(),
        );
    }

    #[test]
    fn declaration_rejects_a_header_without_the_query() {
        let failure = declaration("/* empty header */\n").unwrap_err();
        assert!(matches!(failure, HeaderError::MissingDeclaration));
    }

    #[test]
    fn declaration_returns_for_every_generated_text() {
        let pieces: [&str; 6] = [
            "size_t ",
            "bittensor_metal_shield_scratch_len(void);",
            "\n",
            "\r",
            " ",
            "BITTENSOR_METAL_API ",
        ];
        let mut generator = Generator::new(0x4845_4144_4552_0001);
        for _ in 0..tests::DRAWS {
            let bytes = generator.joined(&pieces.map(str::as_bytes), 10);
            let Ok(size) = declaration(str::from_utf8(&bytes).unwrap()) else { continue };
            assert!(size >= 0, "{bytes:?}");
        }
    }
}
