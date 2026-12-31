//! Call encoders for pallet `Ethereum` (index 21).

/// Call `Ethereum::Transact` (pallet 21, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transact<'a> {
    pub transaction: crate::types::TransactionV3<'a>,
}

impl<'a> Transact<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 21;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_370(&self.transaction, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Transact<'a>> for Call<'a> {
    fn from(value: Transact<'a>) -> Self {
        Self::Transact(value)
    }
}

impl<'a> From<Transact<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Transact<'a>) -> Self {
        Self::Ethereum(Call::Transact(value))
    }
}

/// All calls of pallet `Ethereum`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Transact(Transact<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Ethereum(value)
    }
}
