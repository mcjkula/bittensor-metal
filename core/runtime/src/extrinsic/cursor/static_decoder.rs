//! Extrinsic parts typed by an admitted, generated registry.

use metadata::registry::TypeId;
use metadata::registry::static_registry::StaticRegistry;

use crate::extrinsic::cursor::{
    self, CursorError, Decode, Decoded, ExtensionDecoded, ExtrinsicCursor, Part, SignerPart,
};
use crate::extrinsic::message;

/// An explicit transaction extension in the runtime's signed extension order.
#[derive(Debug, Clone, Copy)]
pub struct Extension {
    /// The C name of the extension.
    pub identifier: &'static [u8],
    /// The original metadata id of the explicit value.
    pub type_id: TypeId,
}

/// The admitted type and version data of a generated extrinsic.
#[derive(Debug, Clone, Copy)]
pub struct StaticDecoder {
    /// The runtime's supported extrinsic versions.
    pub versions: &'static [u8],
    /// The runtime's signed transaction extensions, in encoding order.
    pub extensions: &'static [Extension],
    /// The original id of the address.
    pub address: TypeId,
    /// The original id of the signature.
    pub signature: TypeId,
    /// The original id of the outer call.
    pub call: TypeId,
    /// The definitions reachable from the encoded parts.
    pub registry: &'static StaticRegistry<'static>,
}

impl Decode<'_> for &StaticDecoder {
    fn extension_count(self) -> Result<usize, CursorError> {
        Ok(self.extensions.len())
    }

    fn supports_version(self, version: u8) -> Result<bool, CursorError> {
        Ok(message::supports_version(self.versions, version))
    }

    fn signer_part(self, kind: SignerPart, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        let type_id = match kind {
            SignerPart::Address => self.address,
            SignerPart::Signature => self.signature,
        };
        cursor::decode_value(self.registry, type_id, encoded)
    }

    fn extension(
        self,
        index: u32,
        encoded: &[u8],
    ) -> Result<ExtensionDecoded<'static, '_>, CursorError> {
        let Ok(index) = usize::try_from(index) else {
            return Err(CursorError::MalformedExtrinsic);
        };
        let extension = self.extensions.get(index).ok_or(CursorError::MalformedExtrinsic)?;
        let decoded = cursor::decode_value(self.registry, extension.type_id, encoded)?;
        Ok(ExtensionDecoded {
            identifier: extension.identifier,
            type_id: decoded.type_id,
            encoded: decoded.encoded,
        })
    }

    fn call(self, encoded: &[u8]) -> Result<Decoded<'_>, CursorError> {
        cursor::decode_value(self.registry, self.call, encoded)
    }
}

impl StaticDecoder {
    /// Opens a cursor over an extrinsic of this runtime.
    pub fn open(&self, encoded: &[u8]) -> Result<ExtrinsicCursor, CursorError> {
        ExtrinsicCursor::start(self, encoded)
    }

    /// Returns the next part from the retained extrinsic, or `None` after the call.
    pub fn next<'input>(
        &self,
        encoded: &'input [u8],
        cursor: &mut ExtrinsicCursor,
    ) -> Result<Option<Part<'input>>, CursorError> {
        cursor.advance(self, encoded)
    }
}
