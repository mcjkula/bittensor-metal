//! Call encoders for pallet `Timestamp` (index 2).

/// Call `Timestamp::Set` (pallet 2, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Set {
    pub now: u64,
}

impl Set {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 2;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_13(&self.now, child, sink)?;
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

impl From<Set> for Call {
    fn from(value: Set) -> Self {
        Self::Set(value)
    }
}

impl<'a> From<Set> for crate::calls::RuntimeCall<'a> {
    fn from(value: Set) -> Self {
        Self::Timestamp(Call::Set(value))
    }
}

/// All calls of pallet `Timestamp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    Set(Set),
}

impl<'a> From<Call> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call) -> Self {
        Self::Timestamp(value)
    }
}
