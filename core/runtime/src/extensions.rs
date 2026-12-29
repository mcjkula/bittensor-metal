//! The extension and implicit values of a transaction, encoded in metadata order from values
//! named by extension identifier.

use core::error::Error;
use core::fmt;

use bittensor_metadata::decode::open::{Metadata, MetadataView};
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::value::{WalkError, walk};

/// One transaction extension's values, named by its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdentifiedExtension<'bytes> {
    /// The extension's identifier.
    pub identifier: &'bytes [u8],
    /// Its explicit value.
    pub extension: &'bytes [u8],
    /// Its implicit value.
    pub implicit: &'bytes [u8],
}

/// A sequence of identified extension values.
pub trait IdentifiedExtensions<'bytes> {
    /// Returns the number of values.
    fn count(&self) -> usize;

    /// Returns the value at `index`, or `None` from [`Self::count`] on.
    fn at(&self, index: usize) -> Option<IdentifiedExtension<'bytes>>;
}

impl<'bytes> IdentifiedExtensions<'bytes> for [IdentifiedExtension<'bytes>] {
    fn count(&self) -> usize {
        self.len()
    }

    fn at(&self, index: usize) -> Option<IdentifiedExtension<'bytes>> {
        self.get(index).copied()
    }
}

/// The lengths of the encoded extension and implicit values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Encoded {
    /// Bytes of the explicit values.
    pub extension: usize,
    /// Bytes of the implicit values.
    pub implicit: usize,
}

/// Reasons the extension values are not encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// A transaction extension of the metadata is unreadable.
    InvalidExtension(ViewError),
    /// A value does not match its type.
    InvalidValue(WalkError),
    /// An output is shorter than its values.
    OutputTooSmall(Encoded),
    /// The total length of the values overflows.
    TooLarge,
    /// An extension has no value, or more than one, or a value names no extension.
    UnknownTransactionExtension,
    /// The metadata has no transaction extensions for extrinsic version 4.
    UnsupportedExtrinsicVersion,
}

impl From<ViewError> for EncodeError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: ViewError) -> Self {
        Self::InvalidExtension(source)
    }
}

impl From<WalkError> for EncodeError {
    // laws: unverified -- wraps foreign bittensor_metadata error type
    fn from(source: WalkError) -> Self {
        Self::InvalidValue(source)
    }
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidExtension(_) => {
                f.write_str("metadata transaction extension is unreadable")
            }
            Self::InvalidValue(_) => {
                f.write_str("transaction extension value does not match its type")
            }
            Self::OutputTooSmall(required) => write!(
                f,
                "transaction extension output requires {} explicit and {} implicit bytes",
                required.extension, required.implicit
            ),
            Self::TooLarge => {
                f.write_str("transaction extension total byte length overflows usize")
            }
            Self::UnknownTransactionExtension => {
                f.write_str("transaction extension set does not match metadata extensions")
            }
            Self::UnsupportedExtrinsicVersion => {
                f.write_str("metadata has no transaction extensions for extrinsic version 4")
            }
        }
    }
}

impl Error for EncodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidExtension(source) => Some(source),
            Self::InvalidValue(source) => Some(source),
            Self::OutputTooSmall(_)
            | Self::TooLarge
            | Self::UnknownTransactionExtension
            | Self::UnsupportedExtrinsicVersion => None,
        }
    }
}

// laws: unverified -- validates and copies extensions via generic trait and foreign metadata
/// Writes the explicit values of `values` to `extension_output` and the implicit ones to
/// `implicit_output`, each in the metadata's extension order, and returns their lengths.
///
/// Every extension has exactly one value of its types, and every value names an extension.
pub fn encode<'bytes, V: IdentifiedExtensions<'bytes> + ?Sized>(
    metadata: &Metadata<'_>,
    values: &V,
    extension_output: &mut [u8],
    implicit_output: &mut [u8],
) -> Result<Encoded, EncodeError> {
    encode_in_view(&metadata.view(), values, extension_output, implicit_output)
}

// laws: unverified -- validates and copies extensions via generic trait and foreign metadata
/// Writes the explicit and implicit extension values against a compact [`MetadataView`].
pub fn encode_in_view<'bytes, V: IdentifiedExtensions<'bytes> + ?Sized>(
    metadata: &MetadataView<'_, '_>,
    values: &V,
    extension_output: &mut [u8],
    implicit_output: &mut [u8],
) -> Result<Encoded, EncodeError> {
    let Ok(mut extensions) = metadata.transaction_extension_cursor() else {
        return Err(EncodeError::UnsupportedExtrinsicVersion);
    };
    let mut lengths = Encoded { extension: 0, implicit: 0 };
    let mut count: usize = 0;
    // Bound: each pass consumes one transaction extension from `extensions` until empty.
    while let Some(item) = extensions.next_in_view(metadata)? {
        let value = identified(values, item.identifier)?;
        validated(metadata, item.ty, value.extension)?;
        validated(metadata, item.implicit, value.implicit)?;
        lengths.extension =
            lengths.extension.checked_add(value.extension.len()).ok_or(EncodeError::TooLarge)?;
        lengths.implicit =
            lengths.implicit.checked_add(value.implicit.len()).ok_or(EncodeError::TooLarge)?;
        count = count.saturating_add(1);
    }
    if count != values.count() {
        return Err(EncodeError::UnknownTransactionExtension);
    }
    if extension_output.len() < lengths.extension || implicit_output.len() < lengths.implicit {
        return Err(EncodeError::OutputTooSmall(lengths));
    }
    let Ok(mut copies) = metadata.transaction_extension_cursor() else {
        return Err(EncodeError::UnsupportedExtrinsicVersion);
    };
    let mut extension_rest = extension_output;
    let mut implicit_rest = implicit_output;
    // Bound: each pass consumes one transaction extension from `copies` until empty.
    while let Some(item) = copies.next_in_view(metadata)? {
        let value = identified(values, item.identifier)?;
        extension_rest = put(value.extension, lengths, extension_rest)?;
        implicit_rest = put(value.implicit, lengths, implicit_rest)?;
    }
    Ok(lengths)
}

/// Checks that `value` is one whole value of `ty`.
// reason: not generic, so the walk is the one instance the other transaction writers use, not a
// second one in the caller's crate: Cortex-M33 module/runtime 151,195 -> 147,635 bytes.
fn validated(metadata: &MetadataView<'_, '_>, ty: TypeId, value: &[u8]) -> Result<(), EncodeError> {
    walk::validate(metadata, ty, value)?;
    Ok(())
}

/// Returns the one value of `values` named `identifier`.
fn identified<'bytes, V: IdentifiedExtensions<'bytes> + ?Sized>(
    values: &V,
    identifier: &[u8],
) -> Result<IdentifiedExtension<'bytes>, EncodeError> {
    let mut found = None;
    for index in 0..values.count() {
        let Some(value) = values.at(index) else { break };
        if value.identifier != identifier {
            continue;
        }
        if found.is_some() {
            return Err(EncodeError::UnknownTransactionExtension);
        }
        found = Some(value);
    }
    found.ok_or(EncodeError::UnknownTransactionExtension)
}

/// Copies `value` to the front of `output` and returns the rest, or the lengths that the output
/// lacks room for.
const fn put<'output>(
    value: &[u8],
    lengths: Encoded,
    output: &'output mut [u8],
) -> Result<&'output mut [u8], EncodeError> {
    let Some((head, tail)) = output.split_at_mut_checked(value.len()) else {
        return Err(EncodeError::OutputTooSmall(lengths));
    };
    #[expect(clippy::disallowed_methods, reason = "the head was cut to the value's length")]
    head.copy_from_slice(value);
    Ok(tail)
}
