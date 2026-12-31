//! Call encoders for pallet `Drand` (index 26).

/// Call `Drand::WritePulse` (pallet 26, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WritePulse<'a> {
    pub pulses_payload: crate::types::PulsesPayload<'a>,
    pub signature: Option<crate::types::SubtensorSignature<'a>>,
}

impl<'a> WritePulse<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 26;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_391(&self.pulses_payload, child, sink)?;
        crate::codec::encode::encode_type_397(&self.signature, child, sink)?;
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

impl<'a> From<WritePulse<'a>> for Call<'a> {
    fn from(value: WritePulse<'a>) -> Self {
        Self::WritePulse(value)
    }
}

impl<'a> From<WritePulse<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: WritePulse<'a>) -> Self {
        Self::Drand(Call::WritePulse(value))
    }
}

/// Call `Drand::SetBeaconConfig` (pallet 26, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetBeaconConfig<'a> {
    pub config_payload: crate::types::BeaconConfigurationPayload<'a>,
    pub signature: Option<crate::types::SubtensorSignature<'a>>,
}

impl<'a> SetBeaconConfig<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 26;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_402(&self.config_payload, child, sink)?;
        crate::codec::encode::encode_type_397(&self.signature, child, sink)?;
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

impl<'a> From<SetBeaconConfig<'a>> for Call<'a> {
    fn from(value: SetBeaconConfig<'a>) -> Self {
        Self::SetBeaconConfig(value)
    }
}

impl<'a> From<SetBeaconConfig<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetBeaconConfig<'a>) -> Self {
        Self::Drand(Call::SetBeaconConfig(value))
    }
}

/// Call `Drand::SetOldestStoredRound` (pallet 26, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetOldestStoredRound {
    pub oldest_round: u64,
}

impl SetOldestStoredRound {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 26;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.oldest_round, child, sink)?;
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

impl<'a> From<SetOldestStoredRound> for Call<'a> {
    fn from(value: SetOldestStoredRound) -> Self {
        Self::SetOldestStoredRound(value)
    }
}

impl<'a> From<SetOldestStoredRound> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetOldestStoredRound) -> Self {
        Self::Drand(Call::SetOldestStoredRound(value))
    }
}

/// All calls of pallet `Drand`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    WritePulse(WritePulse<'a>),
    SetBeaconConfig(SetBeaconConfig<'a>),
    SetOldestStoredRound(SetOldestStoredRound),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Drand(value)
    }
}
