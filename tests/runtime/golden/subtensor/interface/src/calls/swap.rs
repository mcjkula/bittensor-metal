//! Call encoders for pallet `Swap` (index 28).

/// Call `Swap::SetFeeRate` (pallet 28, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetFeeRate {
    pub netuid: crate::types::NetUid,
    pub rate: u16,
}

impl SetFeeRate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.rate, child, sink)?;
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

impl From<SetFeeRate> for Call {
    fn from(value: SetFeeRate) -> Self {
        Self::SetFeeRate(value)
    }
}

impl<'a> From<SetFeeRate> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetFeeRate) -> Self {
        Self::Swap(Call::SetFeeRate(value))
    }
}

/// Call `Swap::SetDefaultFeeRate` (pallet 28, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetDefaultFeeRate {
    pub rate: u16,
}

impl SetDefaultFeeRate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.rate, child, sink)?;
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

impl From<SetDefaultFeeRate> for Call {
    fn from(value: SetDefaultFeeRate) -> Self {
        Self::SetDefaultFeeRate(value)
    }
}

impl<'a> From<SetDefaultFeeRate> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetDefaultFeeRate) -> Self {
        Self::Swap(Call::SetDefaultFeeRate(value))
    }
}

/// Call `Swap::ClearFeeRate` (pallet 28, call 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearFeeRate {
    pub netuid: crate::types::NetUid,
}

impl ClearFeeRate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl From<ClearFeeRate> for Call {
    fn from(value: ClearFeeRate) -> Self {
        Self::ClearFeeRate(value)
    }
}

impl<'a> From<ClearFeeRate> for crate::calls::RuntimeCall<'a> {
    fn from(value: ClearFeeRate) -> Self {
        Self::Swap(Call::ClearFeeRate(value))
    }
}

/// Call `Swap::ToggleUserLiquidity` (pallet 28, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToggleUserLiquidity {
    pub netuid: crate::types::NetUid,
    pub enable: bool,
}

impl ToggleUserLiquidity {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_10(&self.enable, child, sink)?;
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

impl From<ToggleUserLiquidity> for Call {
    fn from(value: ToggleUserLiquidity) -> Self {
        Self::ToggleUserLiquidity(value)
    }
}

impl<'a> From<ToggleUserLiquidity> for crate::calls::RuntimeCall<'a> {
    fn from(value: ToggleUserLiquidity) -> Self {
        Self::Swap(Call::ToggleUserLiquidity(value))
    }
}

/// Call `Swap::AddLiquidity` (pallet 28, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddLiquidity {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub tick_low: crate::types::TickIndex,
    pub tick_high: crate::types::TickIndex,
    pub liquidity: u64,
}

impl AddLiquidity {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 52;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_409(&self.tick_low, child, sink)?;
        crate::codec::encode::encode_type_409(&self.tick_high, child, sink)?;
        crate::codec::encode::encode_type_7(&self.liquidity, child, sink)?;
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

impl From<AddLiquidity> for Call {
    fn from(value: AddLiquidity) -> Self {
        Self::AddLiquidity(value)
    }
}

impl<'a> From<AddLiquidity> for crate::calls::RuntimeCall<'a> {
    fn from(value: AddLiquidity) -> Self {
        Self::Swap(Call::AddLiquidity(value))
    }
}

/// Call `Swap::RemoveLiquidity` (pallet 28, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveLiquidity {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub position_id: crate::types::PositionId,
}

impl RemoveLiquidity {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 52;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_411(&self.position_id, child, sink)?;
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

impl From<RemoveLiquidity> for Call {
    fn from(value: RemoveLiquidity) -> Self {
        Self::RemoveLiquidity(value)
    }
}

impl<'a> From<RemoveLiquidity> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveLiquidity) -> Self {
        Self::Swap(Call::RemoveLiquidity(value))
    }
}

/// Call `Swap::ModifyPosition` (pallet 28, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModifyPosition {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub position_id: crate::types::PositionId,
    pub liquidity_delta: i64,
}

impl ModifyPosition {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 60;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_411(&self.position_id, child, sink)?;
        crate::codec::encode::encode_type_412(&self.liquidity_delta, child, sink)?;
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

impl From<ModifyPosition> for Call {
    fn from(value: ModifyPosition) -> Self {
        Self::ModifyPosition(value)
    }
}

impl<'a> From<ModifyPosition> for crate::calls::RuntimeCall<'a> {
    fn from(value: ModifyPosition) -> Self {
        Self::Swap(Call::ModifyPosition(value))
    }
}

/// Call `Swap::DisableLp` (pallet 28, call 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DisableLp;

impl DisableLp {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 28;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let _ = (depth, sink);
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

impl From<DisableLp> for Call {
    fn from(value: DisableLp) -> Self {
        Self::DisableLp(value)
    }
}

impl<'a> From<DisableLp> for crate::calls::RuntimeCall<'a> {
    fn from(value: DisableLp) -> Self {
        Self::Swap(Call::DisableLp(value))
    }
}

/// All calls of pallet `Swap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    SetFeeRate(SetFeeRate),
    SetDefaultFeeRate(SetDefaultFeeRate),
    ClearFeeRate(ClearFeeRate),
    ToggleUserLiquidity(ToggleUserLiquidity),
    AddLiquidity(AddLiquidity),
    RemoveLiquidity(RemoveLiquidity),
    ModifyPosition(ModifyPosition),
    DisableLp(DisableLp),
}

impl<'a> From<Call> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call) -> Self {
        Self::Swap(value)
    }
}
