//! Call encoders for pallet `Commitments` (index 18).

/// Call `Commitments::SetCommitment` (pallet 18, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetCommitment<'a> {
    pub netuid: crate::types::NetUid,
    pub info: crate::types::CommitmentInfo<'a>,
}

impl<'a> SetCommitment<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 18;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_41(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_200(&self.info, child, sink)?;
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

impl<'a> From<SetCommitment<'a>> for Call<'a> {
    fn from(value: SetCommitment<'a>) -> Self {
        Self::SetCommitment(value)
    }
}

impl<'a> From<SetCommitment<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetCommitment<'a>) -> Self {
        Self::Commitments(Call::SetCommitment(value))
    }
}

/// Call `Commitments::SetMaxSpace` (pallet 18, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetMaxSpace {
    pub new_limit: u32,
}

impl SetMaxSpace {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 18;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.new_limit, child, sink)?;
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

impl<'a> From<SetMaxSpace> for Call<'a> {
    fn from(value: SetMaxSpace) -> Self {
        Self::SetMaxSpace(value)
    }
}

impl<'a> From<SetMaxSpace> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMaxSpace) -> Self {
        Self::Commitments(Call::SetMaxSpace(value))
    }
}

/// Call `Commitments::SetCommitmentTo` (pallet 18, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetCommitmentTo<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub channel: u8,
    pub hotkey: crate::types::AccountId32,
    pub info: crate::types::CommitmentInfo<'a>,
    pub max_burn: crate::types::TaoBalance,
}

impl<'a> SetCommitmentTo<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 18;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_41(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_79(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_2(&self.channel, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_200(&self.info, child, sink)?;
        crate::codec::encode::encode_type_6(&self.max_burn, child, sink)?;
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

impl<'a> From<SetCommitmentTo<'a>> for Call<'a> {
    fn from(value: SetCommitmentTo<'a>) -> Self {
        Self::SetCommitmentTo(value)
    }
}

impl<'a> From<SetCommitmentTo<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetCommitmentTo<'a>) -> Self {
        Self::Commitments(Call::SetCommitmentTo(value))
    }
}

/// All calls of pallet `Commitments`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    SetCommitment(SetCommitment<'a>),
    SetMaxSpace(SetMaxSpace),
    SetCommitmentTo(SetCommitmentTo<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Commitments(value)
    }
}
