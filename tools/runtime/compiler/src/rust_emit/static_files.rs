//! Static package files for the generated standalone `interface/` crate:
//! `Cargo.toml`, `src/lib.rs`, `src/runtime.rs`, `src/error.rs`, and `src/cursor.rs`.

use core::fmt::Write as _;

use crate::model::Model;
use crate::names::RuntimeName;
use crate::rust::{self, DependencySource};
use crate::rust_emit::EmitError;

/// Core Bittensor crates depended upon by the generated standalone `interface/` package.
const INTERFACE_CORE_DEPS: [(&str, &str); 6] = [
    ("bittensor-crypto", "crypto"),
    ("bittensor-metadata", "metadata"),
    ("bittensor-runtime", "runtime"),
    ("bittensor-scale", "scale"),
    ("bittensor-subtensor", "subtensor"),
    ("bittensor-weights", "weight_types"),
];

/// Pinned `zeroize` dependency matching the workspace lockfile.
const ZEROIZE_DEP: &str = "zeroize = { version = \"1.9.1\", default-features = false }\n";

/// Standalone release profile matching the workspace release and panic-abort profile.
const RELEASE_PROFILE: &str = "\n[profile.release]\ncodegen-units = 1\ndebug = \"line-tables-only\"\nincremental = false\nlto = \"fat\"\nopt-level = 3\noverflow-checks = true\npanic = \"abort\"\n";

/// Renders `interface/Cargo.toml` as a standalone `#![no_std]` Cargo package.
pub(crate) fn manifest(
    model: &Model<'_>,
    runtime_name: &RuntimeName,
    deps: &DependencySource,
) -> Result<String, EmitError> {
    let spec_name = spec_name_text(model)?;
    let pkg = &runtime_name.crate_name;
    let mut output = String::new();
    writeln!(output, "[workspace]\n")?;
    writeln!(output, "[package]")?;
    writeln!(output, "name = \"{pkg}\"")?;
    writeln!(output, "version = \"0.2.1\"")?;
    writeln!(
        output,
        "description = \"Generated Rust interface for runtime {spec_name} from Metadata V16.\""
    )?;
    writeln!(output, "edition = \"2024\"")?;
    writeln!(output, "rust-version = \"1.100.0\"")?;
    writeln!(output, "license = \"MIT\"")?;
    writeln!(output, "publish = false\n")?;
    writeln!(output, "[dependencies]")?;
    for (crate_name, subdir) in INTERFACE_CORE_DEPS {
        rust::write_toml_dep(crate_name, subdir, deps, &mut output)?;
    }
    output.push_str(ZEROIZE_DEP);
    output.push_str(RELEASE_PROFILE);
    Ok(output)
}

/// Renders `interface/src/lib.rs`.
pub(crate) fn lib_rs(model: &Model<'_>, runtime_name: &RuntimeName) -> Result<String, EmitError> {
    let spec_name = spec_name_text(model)?;
    let mut output = String::new();
    writeln!(
        output,
        "//! Generated `#![no_std]` Rust interface for runtime `{spec_name}` (`{}`, spec version {}).",
        runtime_name.crate_name, model.identity.spec_version
    )?;
    writeln!(output, "//!")?;
    writeln!(
        output,
        "//! Generated directly from Metadata V16 with zero allocation, zero `unsafe`, and zero runtime dispatch tables.\n"
    )?;
    writeln!(output, "#![no_std]")?;
    writeln!(output, "#![forbid(unsafe_code)]\n")?;
    writeln!(output, "pub mod apis;")?;
    writeln!(output, "pub mod calls;")?;
    writeln!(output, "pub(crate) mod codec;")?;
    writeln!(output, "pub mod constants;")?;
    writeln!(output, "pub mod cursor;")?;
    writeln!(output, "pub mod custom;")?;
    writeln!(output, "pub mod error;")?;
    writeln!(output, "pub mod errors;")?;
    writeln!(output, "pub mod events;")?;
    writeln!(output, "pub mod extensions;")?;
    writeln!(output, "pub mod extrinsic;")?;
    writeln!(output, "pub mod runtime;")?;
    writeln!(output, "pub mod storage;")?;
    writeln!(output, "pub mod types;")?;
    writeln!(output, "pub mod views;")?;
    Ok(output)
}

/// Renders `interface/src/runtime.rs`.
pub(crate) fn runtime_rs(model: &Model<'_>) -> Result<String, EmitError> {
    let spec_name = spec_name_text(model)?;
    let mut hash_hex = String::new();
    for (index, &byte) in model.identity.metadata_hash.iter().enumerate() {
        if index != 0 {
            hash_hex.push_str(", ");
        }
        write!(hash_hex, "0x{byte:02X}")?;
    }
    let mut output = String::new();
    writeln!(output, "//! Runtime identity bound to the exact Metadata V16.\n")?;
    writeln!(output, "/// Runtime `spec_name`.")?;
    writeln!(output, "pub const NAME: &str = \"{spec_name}\";\n")?;
    writeln!(output, "/// Runtime `spec_version`.")?;
    writeln!(output, "pub const SPEC_VERSION: u32 = {};\n", model.identity.spec_version)?;
    writeln!(output, "/// Runtime `transaction_version`.")?;
    writeln!(
        output,
        "pub const TRANSACTION_VERSION: u32 = {};\n",
        model.identity.transaction_version
    )?;
    writeln!(output, "/// BLAKE2b-256 digest of the exact Metadata V16 bytes.")?;
    writeln!(output, "pub const METADATA_HASH: [u8; 32] = [{hash_hex}];")?;
    Ok(output)
}

/// Renders `interface/src/error.rs`.
pub(crate) fn error_rs() -> String {
    String::from(ERROR_RS_SOURCE)
}

/// Renders `interface/src/cursor.rs`.
pub(crate) fn cursor_rs() -> String {
    String::from(CURSOR_RS_SOURCE)
}

/// Extracts and validates printable ASCII `spec_name` from `model.identity`.
pub(crate) fn spec_name_text(model: &Model<'_>) -> Result<String, EmitError> {
    let text: String = model.identity.runtime_name.iter().copied().map(char::from).collect();
    if text.is_empty()
        || !text.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(EmitError::Malformed);
    }
    Ok(text)
}

/// Static contents of `interface/src/error.rs`.
const ERROR_RS_SOURCE: &str = r#"//! Encoding, decoding, and extrinsic signing error types.

/// Reasons SCALE encoding fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// A value violates wire encoding invariants.
    InvalidValue,
    /// A sequence length or total encoded size overflows the SCALE bound.
    LengthOverflow,
    /// Value nesting exceeded the metadata depth limit.
    NestingTooDeep,
    /// Output buffer is shorter than the encoded byte length.
    OutputTooSmall {
        /// Total encoded bytes required.
        required: usize,
    },
}

impl core::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::InvalidValue => f.write_str("value violates wire encoding invariants"),
            Self::LengthOverflow => f.write_str("encoded length overflows the SCALE bound"),
            Self::NestingTooDeep => f.write_str("value nesting exceeds metadata depth limit"),
            Self::OutputTooSmall { required } => {
                write!(f, "output buffer requires {required} bytes")
            }
        }
    }
}

impl core::error::Error for EncodeError {}

/// Reasons SCALE decoding fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Wire bytes are truncated, non-canonical, invalid UTF-8, or carry an unknown discriminant.
    Malformed,
    /// Value nesting exceeded the metadata depth limit.
    NestingTooDeep,
    /// Extra unread bytes follow a complete decoded value.
    TrailingBytes,
    /// Extrinsic version or kind is unsupported by this runtime.
    UnsupportedExtrinsicVersion,
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "wire bytes are malformed or truncated",
            Self::NestingTooDeep => "value nesting exceeds metadata depth limit",
            Self::TrailingBytes => "trailing bytes follow decoded value",
            Self::UnsupportedExtrinsicVersion => "extrinsic version is unsupported by this runtime",
        })
    }
}

impl core::error::Error for DecodeError {}

/// Reasons extrinsic signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// ECDSA signing failed.
    Ecdsa(bittensor_crypto::secp256k1::ecdsa::SignError),
    /// Ed25519 signing failed.
    Ed25519(bittensor_crypto::ed25519::SignError),
    /// Encoding the call, extensions, or signed frame failed.
    Encode(EncodeError),
    /// sr25519 signing failed.
    Sr25519(bittensor_crypto::sr25519::SignError),
}

impl From<bittensor_crypto::secp256k1::ecdsa::SignError> for SignError {
    fn from(source: bittensor_crypto::secp256k1::ecdsa::SignError) -> Self {
        Self::Ecdsa(source)
    }
}

impl From<bittensor_crypto::ed25519::SignError> for SignError {
    fn from(source: bittensor_crypto::ed25519::SignError) -> Self {
        Self::Ed25519(source)
    }
}

impl From<EncodeError> for SignError {
    fn from(source: EncodeError) -> Self {
        Self::Encode(source)
    }
}

impl From<bittensor_crypto::sr25519::SignError> for SignError {
    fn from(source: bittensor_crypto::sr25519::SignError) -> Self {
        Self::Sr25519(source)
    }
}

impl core::fmt::Display for SignError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Ecdsa(source) => core::fmt::Display::fmt(source, f),
            Self::Ed25519(source) => core::fmt::Display::fmt(source, f),
            Self::Encode(source) => core::fmt::Display::fmt(source, f),
            Self::Sr25519(source) => core::fmt::Display::fmt(source, f),
        }
    }
}

impl core::error::Error for SignError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Ecdsa(source) => Some(source),
            Self::Ed25519(source) => Some(source),
            Self::Encode(source) => Some(source),
            Self::Sr25519(source) => Some(source),
        }
    }
}
"#;

/// Static contents of `interface/src/cursor.rs`.
const CURSOR_RS_SOURCE: &str = r#"//! Zero-copy decoded sequence cursor and bit-sequence carrier.

use bittensor_metadata::depth::Depth;

use crate::error::DecodeError;

/// Decoder function pointer used by [`Cursor`] for one concrete wire element encoding.
pub(crate) type ElementDecode<'a, T> =
    fn(&'a [u8], Depth) -> Result<(T, &'a [u8]), DecodeError>;

/// Sentinel element decoder for empty default cursors (never called because `remaining == 0`).
fn empty_decode<'a, T>(_input: &'a [u8], _depth: Depth) -> Result<(T, &'a [u8]), DecodeError> {
    Err(DecodeError::Malformed)
}

/// Zero-copy iterator over a SCALE-encoded sequence or variable-size array.
pub struct Cursor<'a, T> {
    bytes: &'a [u8],
    remaining: usize,
    depth: Depth,
    decode: ElementDecode<'a, T>,
}

impl<'a, T> Cursor<'a, T> {
    /// Constructs a cursor over validated sequence element bytes.
    pub(crate) const fn new(
        bytes: &'a [u8],
        remaining: usize,
        depth: Depth,
        decode: ElementDecode<'a, T>,
    ) -> Self {
        Self { bytes, remaining, depth, decode }
    }

    /// Returns the number of unread elements remaining in this cursor.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.remaining
    }

    /// Returns whether no unread elements remain.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.remaining == 0
    }

    /// Returns the remaining unread SCALE element bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

impl<T> Clone for Cursor<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Cursor<'_, T> {}

impl<T> Default for Cursor<'_, T> {
    fn default() -> Self {
        Self { bytes: &[], remaining: 0, depth: Depth::ROOT, decode: empty_decode }
    }
}

impl<T> core::fmt::Debug for Cursor<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Cursor")
            .field("remaining", &self.remaining)
            .field("bytes_len", &self.bytes.len())
            .finish()
    }
}

impl<T> PartialEq for Cursor<'_, T> {
    fn eq(&self, other: &Self) -> bool {
        self.remaining == other.remaining
            && self.bytes == other.bytes
            && core::ptr::fn_addr_eq(self.decode, other.decode)
    }
}

impl<T> Eq for Cursor<'_, T> {}

impl<'a, T> Iterator for Cursor<'a, T> {
    type Item = Result<T, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        match (self.decode)(self.bytes, self.depth) {
            Ok((value, rest)) => {
                if self.remaining == 1 && !rest.is_empty() {
                    self.remaining = 0;
                    self.bytes = &[];
                    return Some(Err(DecodeError::TrailingBytes));
                }
                self.bytes = rest;
                self.remaining = self.remaining.saturating_sub(1);
                Some(Ok(value))
            }
            Err(error) => {
                self.remaining = 0;
                self.bytes = &[];
                Some(Err(error))
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

/// Borrowed SCALE bit sequence (`bit_len` logical bits packed into `bytes`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BitSequence<'a> {
    /// Logical bit count.
    pub bit_len: usize,
    /// Backing storage bytes in the metadata's bit-store and bit-order format.
    pub bytes: &'a [u8],
}
"#;
