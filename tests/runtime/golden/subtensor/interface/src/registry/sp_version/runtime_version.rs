//! The type `RuntimeVersion`.

use scale::sequence;

use crate::fixed;
use crate::results::DecodeError;
use crate::sequence::sp_version_runtime_version_apis::Cursor;

/// The decoded value of `RuntimeVersion`.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeVersion<'input> {
    /// The upstream `spec_name` field.
    pub spec_name: &'input str,
    /// The upstream `impl_name` field.
    pub impl_name: &'input str,
    /// The upstream `authoring_version` field.
    pub authoring_version: u32,
    /// The upstream `spec_version` field.
    pub spec_version: u32,
    /// The upstream `impl_version` field.
    pub impl_version: u32,
    /// The upstream `apis` field.
    pub apis: Cursor<'input>,
    /// The upstream `transaction_version` field.
    pub transaction_version: u32,
    /// The upstream `system_version` field.
    pub system_version: u8,
}

impl<'input> RuntimeVersion<'input> {
    /// Decodes the whole record.
    pub(crate) fn read(encoded: &'input [u8]) -> Result<Self, DecodeError> {
        let rest = encoded;
        let (decoded_spec_name, rest) = sequence::decode_str(rest).map_err(DecodeError::Text)?;
        let (decoded_impl_name, rest) = sequence::decode_str(rest).map_err(DecodeError::Text)?;
        let (decoded_authoring_version, rest) =
            fixed::scalar::<u32>(rest).map_err(DecodeError::Fixed)?;
        let (decoded_spec_version, rest) =
            fixed::scalar::<u32>(rest).map_err(DecodeError::Fixed)?;
        let (decoded_impl_version, rest) =
            fixed::scalar::<u32>(rest).map_err(DecodeError::Fixed)?;
        let (decoded_apis, rest) = Cursor::read_prefix(rest).map_err(DecodeError::Items)?;
        let (decoded_transaction_version, rest) =
            fixed::scalar::<u32>(rest).map_err(DecodeError::Fixed)?;
        let (decoded_system_version, rest) =
            fixed::scalar::<u8>(rest).map_err(DecodeError::Fixed)?;
        if !rest.is_empty() {
            return Err(DecodeError::UnexpectedTrailingBytes);
        }
        Ok(Self {
            spec_name: decoded_spec_name,
            impl_name: decoded_impl_name,
            authoring_version: decoded_authoring_version,
            spec_version: decoded_spec_version,
            impl_version: decoded_impl_version,
            apis: decoded_apis,
            transaction_version: decoded_transaction_version,
            system_version: decoded_system_version,
        })
    }
}
