//! Call encoders for pallet `BaseFee` (index 25).

/// Call `BaseFee::SetBaseFeePerGas` (pallet 25, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetBaseFeePerGas {
    pub fee: crate::types::U256,
}

impl SetBaseFeePerGas {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 25;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_114(&self.fee, child, sink)?;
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

impl From<SetBaseFeePerGas> for Call {
    fn from(value: SetBaseFeePerGas) -> Self {
        Self::SetBaseFeePerGas(value)
    }
}

impl<'a> From<SetBaseFeePerGas> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetBaseFeePerGas) -> Self {
        Self::BaseFee(Call::SetBaseFeePerGas(value))
    }
}

/// Call `BaseFee::SetElasticity` (pallet 25, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetElasticity {
    pub elasticity: crate::types::Permill,
}

impl SetElasticity {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 25;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_116(&self.elasticity, child, sink)?;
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

impl From<SetElasticity> for Call {
    fn from(value: SetElasticity) -> Self {
        Self::SetElasticity(value)
    }
}

impl<'a> From<SetElasticity> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetElasticity) -> Self {
        Self::BaseFee(Call::SetElasticity(value))
    }
}

/// All calls of pallet `BaseFee`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    SetBaseFeePerGas(SetBaseFeePerGas),
    SetElasticity(SetElasticity),
}

impl<'a> From<Call> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call) -> Self {
        Self::BaseFee(value)
    }
}
