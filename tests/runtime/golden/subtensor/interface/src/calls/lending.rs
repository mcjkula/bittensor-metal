//! Call encoders for pallet `Lending` (index 35).

/// Call `Lending::OpenShort` (pallet 35, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenShort {
    pub netuid: crate::types::NetUid,
    pub q: u64,
    pub collateral: u64,
    pub min_tao_out: u64,
}

impl OpenShort {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 28;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.q, child, sink)?;
        crate::codec::encode::encode_type_7(&self.collateral, child, sink)?;
        crate::codec::encode::encode_type_7(&self.min_tao_out, child, sink)?;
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

impl From<OpenShort> for Call {
    fn from(value: OpenShort) -> Self {
        Self::OpenShort(value)
    }
}

impl<'a> From<OpenShort> for crate::calls::RuntimeCall<'a> {
    fn from(value: OpenShort) -> Self {
        Self::Lending(Call::OpenShort(value))
    }
}

/// Call `Lending::CloseShort` (pallet 35, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloseShort {
    pub netuid: crate::types::NetUid,
    pub max_tao_in: u64,
}

impl CloseShort {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.max_tao_in, child, sink)?;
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

impl From<CloseShort> for Call {
    fn from(value: CloseShort) -> Self {
        Self::CloseShort(value)
    }
}

impl<'a> From<CloseShort> for crate::calls::RuntimeCall<'a> {
    fn from(value: CloseShort) -> Self {
        Self::Lending(Call::CloseShort(value))
    }
}

/// Call `Lending::OpenLong` (pallet 35, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenLong {
    pub netuid: crate::types::NetUid,
    pub lifted_tao: u64,
    pub collateral_alpha: u64,
    pub hotkey: crate::types::AccountId32,
}

impl OpenLong {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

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
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.lifted_tao, child, sink)?;
        crate::codec::encode::encode_type_7(&self.collateral_alpha, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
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

impl From<OpenLong> for Call {
    fn from(value: OpenLong) -> Self {
        Self::OpenLong(value)
    }
}

impl<'a> From<OpenLong> for crate::calls::RuntimeCall<'a> {
    fn from(value: OpenLong) -> Self {
        Self::Lending(Call::OpenLong(value))
    }
}

/// Call `Lending::CloseLong` (pallet 35, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloseLong {
    pub netuid: crate::types::NetUid,
}

impl CloseLong {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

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

impl From<CloseLong> for Call {
    fn from(value: CloseLong) -> Self {
        Self::CloseLong(value)
    }
}

impl<'a> From<CloseLong> for crate::calls::RuntimeCall<'a> {
    fn from(value: CloseLong) -> Self {
        Self::Lending(Call::CloseLong(value))
    }
}

/// Call `Lending::SetIsShortingEnabled` (pallet 35, call 10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetIsShortingEnabled {
    pub enabled: bool,
}

impl SetIsShortingEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 10;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_10(&self.enabled, child, sink)?;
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

impl From<SetIsShortingEnabled> for Call {
    fn from(value: SetIsShortingEnabled) -> Self {
        Self::SetIsShortingEnabled(value)
    }
}

impl<'a> From<SetIsShortingEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetIsShortingEnabled) -> Self {
        Self::Lending(Call::SetIsShortingEnabled(value))
    }
}

/// Call `Lending::SetShortParams` (pallet 35, call 11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetShortParams {
    pub params: crate::types::ShortParams,
}

impl SetShortParams {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 11;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 14;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_136(&self.params, child, sink)?;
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

impl From<SetShortParams> for Call {
    fn from(value: SetShortParams) -> Self {
        Self::SetShortParams(value)
    }
}

impl<'a> From<SetShortParams> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetShortParams) -> Self {
        Self::Lending(Call::SetShortParams(value))
    }
}

/// Call `Lending::SetLendingParams` (pallet 35, call 12).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetLendingParams {
    pub params: crate::types::LendingParams,
}

impl SetLendingParams {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 12;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 26;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_137(&self.params, child, sink)?;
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

impl From<SetLendingParams> for Call {
    fn from(value: SetLendingParams) -> Self {
        Self::SetLendingParams(value)
    }
}

impl<'a> From<SetLendingParams> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetLendingParams) -> Self {
        Self::Lending(Call::SetLendingParams(value))
    }
}

/// Call `Lending::SetIsLongingEnabled` (pallet 35, call 14).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetIsLongingEnabled {
    pub enabled: bool,
}

impl SetIsLongingEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 14;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_10(&self.enabled, child, sink)?;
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

impl From<SetIsLongingEnabled> for Call {
    fn from(value: SetIsLongingEnabled) -> Self {
        Self::SetIsLongingEnabled(value)
    }
}

impl<'a> From<SetIsLongingEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetIsLongingEnabled) -> Self {
        Self::Lending(Call::SetIsLongingEnabled(value))
    }
}

/// Call `Lending::SetLongParams` (pallet 35, call 15).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetLongParams {
    pub params: crate::types::LongParams,
}

impl SetLongParams {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 15;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 22;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_138(&self.params, child, sink)?;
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

impl From<SetLongParams> for Call {
    fn from(value: SetLongParams) -> Self {
        Self::SetLongParams(value)
    }
}

impl<'a> From<SetLongParams> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetLongParams) -> Self {
        Self::Lending(Call::SetLongParams(value))
    }
}

/// Call `Lending::OpenBuyLong` (pallet 35, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenBuyLong {
    pub netuid: crate::types::NetUid,
    pub lifted_tao: u64,
    pub collateral_alpha: u64,
    pub hotkey: crate::types::AccountId32,
    pub min_alpha_out: u64,
}

impl OpenBuyLong {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 60;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.lifted_tao, child, sink)?;
        crate::codec::encode::encode_type_7(&self.collateral_alpha, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_7(&self.min_alpha_out, child, sink)?;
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

impl From<OpenBuyLong> for Call {
    fn from(value: OpenBuyLong) -> Self {
        Self::OpenBuyLong(value)
    }
}

impl<'a> From<OpenBuyLong> for crate::calls::RuntimeCall<'a> {
    fn from(value: OpenBuyLong) -> Self {
        Self::Lending(Call::OpenBuyLong(value))
    }
}

/// Call `Lending::CloseBuyLong` (pallet 35, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloseBuyLong {
    pub netuid: crate::types::NetUid,
}

impl CloseBuyLong {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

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

impl From<CloseBuyLong> for Call {
    fn from(value: CloseBuyLong) -> Self {
        Self::CloseBuyLong(value)
    }
}

impl<'a> From<CloseBuyLong> for crate::calls::RuntimeCall<'a> {
    fn from(value: CloseBuyLong) -> Self {
        Self::Lending(Call::CloseBuyLong(value))
    }
}

/// Call `Lending::CloseBuyLongV2` (pallet 35, call 22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloseBuyLongV2 {
    pub netuid: crate::types::NetUid,
    pub max_tao_in: u64,
}

impl CloseBuyLongV2 {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 22;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.max_tao_in, child, sink)?;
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

impl From<CloseBuyLongV2> for Call {
    fn from(value: CloseBuyLongV2) -> Self {
        Self::CloseBuyLongV2(value)
    }
}

impl<'a> From<CloseBuyLongV2> for crate::calls::RuntimeCall<'a> {
    fn from(value: CloseBuyLongV2) -> Self {
        Self::Lending(Call::CloseBuyLongV2(value))
    }
}

/// Call `Lending::SetIsBuyLongingEnabled` (pallet 35, call 16).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetIsBuyLongingEnabled {
    pub enabled: bool,
}

impl SetIsBuyLongingEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 16;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_10(&self.enabled, child, sink)?;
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

impl From<SetIsBuyLongingEnabled> for Call {
    fn from(value: SetIsBuyLongingEnabled) -> Self {
        Self::SetIsBuyLongingEnabled(value)
    }
}

impl<'a> From<SetIsBuyLongingEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetIsBuyLongingEnabled) -> Self {
        Self::Lending(Call::SetIsBuyLongingEnabled(value))
    }
}

/// Call `Lending::SetShortFunding` (pallet 35, call 17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetShortFunding {
    pub kind: crate::types::ShortKind,
}

impl SetShortFunding {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 17;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_139(&self.kind, child, sink)?;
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

impl From<SetShortFunding> for Call {
    fn from(value: SetShortFunding) -> Self {
        Self::SetShortFunding(value)
    }
}

impl<'a> From<SetShortFunding> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetShortFunding) -> Self {
        Self::Lending(Call::SetShortFunding(value))
    }
}

/// Call `Lending::SetMaxPositionsPerHolder` (pallet 35, call 21).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetMaxPositionsPerHolder {
    pub limit: u32,
}

impl SetMaxPositionsPerHolder {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 21;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.limit, child, sink)?;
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

impl From<SetMaxPositionsPerHolder> for Call {
    fn from(value: SetMaxPositionsPerHolder) -> Self {
        Self::SetMaxPositionsPerHolder(value)
    }
}

impl<'a> From<SetMaxPositionsPerHolder> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMaxPositionsPerHolder) -> Self {
        Self::Lending(Call::SetMaxPositionsPerHolder(value))
    }
}

/// Call `Lending::SetShortYieldPerRootProportion` (pallet 35, call 18).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetShortYieldPerRootProportion {
    pub multiplier: u32,
}

impl SetShortYieldPerRootProportion {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 18;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.multiplier, child, sink)?;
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

impl From<SetShortYieldPerRootProportion> for Call {
    fn from(value: SetShortYieldPerRootProportion) -> Self {
        Self::SetShortYieldPerRootProportion(value)
    }
}

impl<'a> From<SetShortYieldPerRootProportion> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetShortYieldPerRootProportion) -> Self {
        Self::Lending(Call::SetShortYieldPerRootProportion(value))
    }
}

/// Call `Lending::SetLongYieldPerRootProportion` (pallet 35, call 19).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetLongYieldPerRootProportion {
    pub multiplier: u32,
}

impl SetLongYieldPerRootProportion {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 19;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.multiplier, child, sink)?;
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

impl From<SetLongYieldPerRootProportion> for Call {
    fn from(value: SetLongYieldPerRootProportion) -> Self {
        Self::SetLongYieldPerRootProportion(value)
    }
}

impl<'a> From<SetLongYieldPerRootProportion> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetLongYieldPerRootProportion) -> Self {
        Self::Lending(Call::SetLongYieldPerRootProportion(value))
    }
}

/// Call `Lending::OpenShortWithRootStake` (pallet 35, call 20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenShortWithRootStake {
    pub netuid: crate::types::NetUid,
    pub q: u64,
    pub collateral: u64,
    pub min_tao_out: u64,
    pub hotkey: crate::types::AccountId32,
}

impl OpenShortWithRootStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 35;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 20;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 60;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.q, child, sink)?;
        crate::codec::encode::encode_type_7(&self.collateral, child, sink)?;
        crate::codec::encode::encode_type_7(&self.min_tao_out, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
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

impl From<OpenShortWithRootStake> for Call {
    fn from(value: OpenShortWithRootStake) -> Self {
        Self::OpenShortWithRootStake(value)
    }
}

impl<'a> From<OpenShortWithRootStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: OpenShortWithRootStake) -> Self {
        Self::Lending(Call::OpenShortWithRootStake(value))
    }
}

/// All calls of pallet `Lending`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    OpenShort(OpenShort),
    CloseShort(CloseShort),
    OpenLong(OpenLong),
    CloseLong(CloseLong),
    SetIsShortingEnabled(SetIsShortingEnabled),
    SetShortParams(SetShortParams),
    SetLendingParams(SetLendingParams),
    SetIsLongingEnabled(SetIsLongingEnabled),
    SetLongParams(SetLongParams),
    OpenBuyLong(OpenBuyLong),
    CloseBuyLong(CloseBuyLong),
    CloseBuyLongV2(CloseBuyLongV2),
    SetIsBuyLongingEnabled(SetIsBuyLongingEnabled),
    SetShortFunding(SetShortFunding),
    SetMaxPositionsPerHolder(SetMaxPositionsPerHolder),
    SetShortYieldPerRootProportion(SetShortYieldPerRootProportion),
    SetLongYieldPerRootProportion(SetLongYieldPerRootProportion),
    OpenShortWithRootStake(OpenShortWithRootStake),
}

impl<'a> From<Call> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call) -> Self {
        Self::Lending(value)
    }
}
