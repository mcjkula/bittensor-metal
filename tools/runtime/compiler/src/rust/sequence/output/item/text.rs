//! The borrowed value returned by the typed variant reader.

/// The complete decoded item, including its SCALE tag.
pub(crate) const PAYLOAD: &str =
    "/// One decoded variant and the original tag that selects its payload.
#[derive(Debug, Clone, Copy)]
pub struct Variant<'input> {
    /// The upstream SCALE variant index.
    pub tag: u8,
    /// The borrowed fields of the variant.
    pub payload: Payload<'input>,
}

/// The data carried by an admitted variant.
#[derive(Debug, Clone, Copy)]
pub enum Payload<'input> {
    /// The variant has no fields.
    Empty,
    /// The complete payload is a byte sequence.
    Bytes(&'input [u8]),
    /// A fixed consensus engine identifier precedes the bytes.
    Engine {
        /// The bytes of the consensus engine identifier.
        engine_id: [u8; 4],
        /// The bytes of the engine's payload.
        bytes: &'input [u8],
    },
}

";
