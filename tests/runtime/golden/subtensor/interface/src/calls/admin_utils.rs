//! Call encoders for pallet `AdminUtils` (index 19).

/// Call `AdminUtils::SwapLegacyAuthorities` (pallet 19, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwapLegacyAuthorities<'a> {
    pub new_authorities: &'a [[u8; 32]],
}

impl<'a> SwapLegacyAuthorities<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_347(&self.new_authorities, child, sink)?;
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

impl<'a> From<SwapLegacyAuthorities<'a>> for Call<'a> {
    fn from(value: SwapLegacyAuthorities<'a>) -> Self {
        Self::SwapLegacyAuthorities(value)
    }
}

impl<'a> From<SwapLegacyAuthorities<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapLegacyAuthorities<'a>) -> Self {
        Self::AdminUtils(Call::SwapLegacyAuthorities(value))
    }
}

/// Call `AdminUtils::ScheduleLegacyGrandpaChange` (pallet 19, call 59).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScheduleLegacyGrandpaChange<'a> {
    pub next_authorities: &'a [(crate::types::SpConsensusGrandpaPublic, u64)],
    pub in_blocks: u32,
    pub forced: Option<u32>,
}

impl<'a> ScheduleLegacyGrandpaChange<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 59;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_349(&self.next_authorities, child, sink)?;
        crate::codec::encode::encode_type_4(&self.in_blocks, child, sink)?;
        crate::codec::encode::encode_type_57(&self.forced, child, sink)?;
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

impl<'a> From<ScheduleLegacyGrandpaChange<'a>> for Call<'a> {
    fn from(value: ScheduleLegacyGrandpaChange<'a>) -> Self {
        Self::ScheduleLegacyGrandpaChange(value)
    }
}

impl<'a> From<ScheduleLegacyGrandpaChange<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ScheduleLegacyGrandpaChange<'a>) -> Self {
        Self::AdminUtils(Call::ScheduleLegacyGrandpaChange(value))
    }
}

/// Call `AdminUtils::SwapAuthorities` (pallet 19, call 138).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwapAuthorities<'a> {
    pub new_authorities: &'a [crate::types::PqAuthorityId<'a>],
}

impl<'a> SwapAuthorities<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 138;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_352(&self.new_authorities, child, sink)?;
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

impl<'a> From<SwapAuthorities<'a>> for Call<'a> {
    fn from(value: SwapAuthorities<'a>) -> Self {
        Self::SwapAuthorities(value)
    }
}

impl<'a> From<SwapAuthorities<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapAuthorities<'a>) -> Self {
        Self::AdminUtils(Call::SwapAuthorities(value))
    }
}

/// Call `AdminUtils::SudoSetDefaultTake` (pallet 19, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetDefaultTake {
    pub default_take: crate::types::PerU16,
}

impl SudoSetDefaultTake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_47(&self.default_take, child, sink)?;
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

impl<'a> From<SudoSetDefaultTake> for Call<'a> {
    fn from(value: SudoSetDefaultTake) -> Self {
        Self::SudoSetDefaultTake(value)
    }
}

impl<'a> From<SudoSetDefaultTake> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetDefaultTake) -> Self {
        Self::AdminUtils(Call::SudoSetDefaultTake(value))
    }
}

/// Call `AdminUtils::SudoSetTxRateLimit` (pallet 19, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTxRateLimit {
    pub tx_rate_limit: u64,
}

impl SudoSetTxRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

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
        crate::codec::encode::encode_type_7(&self.tx_rate_limit, child, sink)?;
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

impl<'a> From<SudoSetTxRateLimit> for Call<'a> {
    fn from(value: SudoSetTxRateLimit) -> Self {
        Self::SudoSetTxRateLimit(value)
    }
}

impl<'a> From<SudoSetTxRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTxRateLimit) -> Self {
        Self::AdminUtils(Call::SudoSetTxRateLimit(value))
    }
}

/// Call `AdminUtils::SudoSetServingRateLimit` (pallet 19, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetServingRateLimit {
    pub netuid: crate::types::NetUid,
    pub serving_rate_limit: u64,
}

impl SudoSetServingRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.serving_rate_limit, child, sink)?;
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

impl<'a> From<SudoSetServingRateLimit> for Call<'a> {
    fn from(value: SudoSetServingRateLimit) -> Self {
        Self::SudoSetServingRateLimit(value)
    }
}

impl<'a> From<SudoSetServingRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetServingRateLimit) -> Self {
        Self::AdminUtils(Call::SudoSetServingRateLimit(value))
    }
}

/// Call `AdminUtils::SudoSetMinDifficulty` (pallet 19, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMinDifficulty {
    pub netuid: crate::types::NetUid,
    pub min_difficulty: u64,
}

impl SudoSetMinDifficulty {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.min_difficulty, child, sink)?;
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

impl<'a> From<SudoSetMinDifficulty> for Call<'a> {
    fn from(value: SudoSetMinDifficulty) -> Self {
        Self::SudoSetMinDifficulty(value)
    }
}

impl<'a> From<SudoSetMinDifficulty> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinDifficulty) -> Self {
        Self::AdminUtils(Call::SudoSetMinDifficulty(value))
    }
}

/// Call `AdminUtils::SudoSetMaxDifficulty` (pallet 19, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMaxDifficulty {
    pub netuid: crate::types::NetUid,
    pub max_difficulty: u64,
}

impl SudoSetMaxDifficulty {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.max_difficulty, child, sink)?;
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

impl<'a> From<SudoSetMaxDifficulty> for Call<'a> {
    fn from(value: SudoSetMaxDifficulty) -> Self {
        Self::SudoSetMaxDifficulty(value)
    }
}

impl<'a> From<SudoSetMaxDifficulty> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxDifficulty) -> Self {
        Self::AdminUtils(Call::SudoSetMaxDifficulty(value))
    }
}

/// Call `AdminUtils::SudoSetWeightsVersionKey` (pallet 19, call 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetWeightsVersionKey {
    pub netuid: crate::types::NetUid,
    pub weights_version_key: u64,
}

impl SudoSetWeightsVersionKey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.weights_version_key, child, sink)?;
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

impl<'a> From<SudoSetWeightsVersionKey> for Call<'a> {
    fn from(value: SudoSetWeightsVersionKey) -> Self {
        Self::SudoSetWeightsVersionKey(value)
    }
}

impl<'a> From<SudoSetWeightsVersionKey> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetWeightsVersionKey) -> Self {
        Self::AdminUtils(Call::SudoSetWeightsVersionKey(value))
    }
}

/// Call `AdminUtils::SudoSetWeightsSetRateLimit` (pallet 19, call 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetWeightsSetRateLimit {
    pub netuid: crate::types::NetUid,
    pub weights_set_rate_limit: u64,
}

impl SudoSetWeightsSetRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.weights_set_rate_limit, child, sink)?;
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

impl<'a> From<SudoSetWeightsSetRateLimit> for Call<'a> {
    fn from(value: SudoSetWeightsSetRateLimit) -> Self {
        Self::SudoSetWeightsSetRateLimit(value)
    }
}

impl<'a> From<SudoSetWeightsSetRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetWeightsSetRateLimit) -> Self {
        Self::AdminUtils(Call::SudoSetWeightsSetRateLimit(value))
    }
}

/// Call `AdminUtils::SudoSetAdjustmentInterval` (pallet 19, call 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetAdjustmentInterval {
    pub netuid: crate::types::NetUid,
    pub adjustment_interval: u16,
}

impl SudoSetAdjustmentInterval {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.adjustment_interval, child, sink)?;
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

impl<'a> From<SudoSetAdjustmentInterval> for Call<'a> {
    fn from(value: SudoSetAdjustmentInterval) -> Self {
        Self::SudoSetAdjustmentInterval(value)
    }
}

impl<'a> From<SudoSetAdjustmentInterval> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetAdjustmentInterval) -> Self {
        Self::AdminUtils(Call::SudoSetAdjustmentInterval(value))
    }
}

/// Call `AdminUtils::SudoSetAdjustmentAlpha` (pallet 19, call 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetAdjustmentAlpha {
    pub netuid: crate::types::NetUid,
    pub adjustment_alpha: u64,
}

impl SudoSetAdjustmentAlpha {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.adjustment_alpha, child, sink)?;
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

impl<'a> From<SudoSetAdjustmentAlpha> for Call<'a> {
    fn from(value: SudoSetAdjustmentAlpha) -> Self {
        Self::SudoSetAdjustmentAlpha(value)
    }
}

impl<'a> From<SudoSetAdjustmentAlpha> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetAdjustmentAlpha) -> Self {
        Self::AdminUtils(Call::SudoSetAdjustmentAlpha(value))
    }
}

/// Call `AdminUtils::SudoSetImmunityPeriod` (pallet 19, call 13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetImmunityPeriod {
    pub netuid: crate::types::NetUid,
    pub immunity_period: u16,
}

impl SudoSetImmunityPeriod {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 13;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.immunity_period, child, sink)?;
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

impl<'a> From<SudoSetImmunityPeriod> for Call<'a> {
    fn from(value: SudoSetImmunityPeriod) -> Self {
        Self::SudoSetImmunityPeriod(value)
    }
}

impl<'a> From<SudoSetImmunityPeriod> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetImmunityPeriod) -> Self {
        Self::AdminUtils(Call::SudoSetImmunityPeriod(value))
    }
}

/// Call `AdminUtils::SudoSetMinAllowedWeights` (pallet 19, call 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMinAllowedWeights {
    pub netuid: crate::types::NetUid,
    pub min_allowed_weights: u16,
}

impl SudoSetMinAllowedWeights {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 14;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.min_allowed_weights, child, sink)?;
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

impl<'a> From<SudoSetMinAllowedWeights> for Call<'a> {
    fn from(value: SudoSetMinAllowedWeights) -> Self {
        Self::SudoSetMinAllowedWeights(value)
    }
}

impl<'a> From<SudoSetMinAllowedWeights> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinAllowedWeights) -> Self {
        Self::AdminUtils(Call::SudoSetMinAllowedWeights(value))
    }
}

/// Call `AdminUtils::SudoSetMaxAllowedUids` (pallet 19, call 15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMaxAllowedUids {
    pub netuid: crate::types::NetUid,
    pub max_allowed_uids: u16,
}

impl SudoSetMaxAllowedUids {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 15;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.max_allowed_uids, child, sink)?;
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

impl<'a> From<SudoSetMaxAllowedUids> for Call<'a> {
    fn from(value: SudoSetMaxAllowedUids) -> Self {
        Self::SudoSetMaxAllowedUids(value)
    }
}

impl<'a> From<SudoSetMaxAllowedUids> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxAllowedUids) -> Self {
        Self::AdminUtils(Call::SudoSetMaxAllowedUids(value))
    }
}

/// Call `AdminUtils::SudoSetKappa` (pallet 19, call 16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetKappa {
    pub netuid: crate::types::NetUid,
    pub kappa: u16,
}

impl SudoSetKappa {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 16;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.kappa, child, sink)?;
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

impl<'a> From<SudoSetKappa> for Call<'a> {
    fn from(value: SudoSetKappa) -> Self {
        Self::SudoSetKappa(value)
    }
}

impl<'a> From<SudoSetKappa> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetKappa) -> Self {
        Self::AdminUtils(Call::SudoSetKappa(value))
    }
}

/// Call `AdminUtils::SudoSetRho` (pallet 19, call 17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetRho {
    pub netuid: crate::types::NetUid,
    pub rho: u16,
}

impl SudoSetRho {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 17;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.rho, child, sink)?;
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

impl<'a> From<SudoSetRho> for Call<'a> {
    fn from(value: SudoSetRho) -> Self {
        Self::SudoSetRho(value)
    }
}

impl<'a> From<SudoSetRho> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetRho) -> Self {
        Self::AdminUtils(Call::SudoSetRho(value))
    }
}

/// Call `AdminUtils::SudoSetActivityCutoff` (pallet 19, call 18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetActivityCutoff {
    pub netuid: crate::types::NetUid,
    pub activity_cutoff: u16,
}

impl SudoSetActivityCutoff {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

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
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.activity_cutoff, child, sink)?;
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

impl<'a> From<SudoSetActivityCutoff> for Call<'a> {
    fn from(value: SudoSetActivityCutoff) -> Self {
        Self::SudoSetActivityCutoff(value)
    }
}

impl<'a> From<SudoSetActivityCutoff> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetActivityCutoff) -> Self {
        Self::AdminUtils(Call::SudoSetActivityCutoff(value))
    }
}

/// Call `AdminUtils::SudoSetActivityCutoffFactor` (pallet 19, call 97).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetActivityCutoffFactor {
    pub netuid: crate::types::NetUid,
    pub factor_milli: u32,
}

impl SudoSetActivityCutoffFactor {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 97;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_4(&self.factor_milli, child, sink)?;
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

impl<'a> From<SudoSetActivityCutoffFactor> for Call<'a> {
    fn from(value: SudoSetActivityCutoffFactor) -> Self {
        Self::SudoSetActivityCutoffFactor(value)
    }
}

impl<'a> From<SudoSetActivityCutoffFactor> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetActivityCutoffFactor) -> Self {
        Self::AdminUtils(Call::SudoSetActivityCutoffFactor(value))
    }
}

/// Call `AdminUtils::SudoSetNetworkRegistrationAllowed` (pallet 19, call 19).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetNetworkRegistrationAllowed {
    pub netuid: crate::types::NetUid,
    pub registration_allowed: bool,
}

impl SudoSetNetworkRegistrationAllowed {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 19;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_10(&self.registration_allowed, child, sink)?;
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

impl<'a> From<SudoSetNetworkRegistrationAllowed> for Call<'a> {
    fn from(value: SudoSetNetworkRegistrationAllowed) -> Self {
        Self::SudoSetNetworkRegistrationAllowed(value)
    }
}

impl<'a> From<SudoSetNetworkRegistrationAllowed> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetNetworkRegistrationAllowed) -> Self {
        Self::AdminUtils(Call::SudoSetNetworkRegistrationAllowed(value))
    }
}

/// Call `AdminUtils::SudoSetNetworkPowRegistrationAllowed` (pallet 19, call 20).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetNetworkPowRegistrationAllowed {
    pub netuid: crate::types::NetUid,
    pub registration_allowed: bool,
}

impl SudoSetNetworkPowRegistrationAllowed {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 20;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_10(&self.registration_allowed, child, sink)?;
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

impl<'a> From<SudoSetNetworkPowRegistrationAllowed> for Call<'a> {
    fn from(value: SudoSetNetworkPowRegistrationAllowed) -> Self {
        Self::SudoSetNetworkPowRegistrationAllowed(value)
    }
}

impl<'a> From<SudoSetNetworkPowRegistrationAllowed> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetNetworkPowRegistrationAllowed) -> Self {
        Self::AdminUtils(Call::SudoSetNetworkPowRegistrationAllowed(value))
    }
}

/// Call `AdminUtils::SudoSetTargetRegistrationsPerInterval` (pallet 19, call 21).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetTargetRegistrationsPerInterval {
    pub netuid: crate::types::NetUid,
    pub target_registrations_per_interval: u16,
}

impl SudoSetTargetRegistrationsPerInterval {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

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
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.target_registrations_per_interval, child, sink)?;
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

impl<'a> From<SudoSetTargetRegistrationsPerInterval> for Call<'a> {
    fn from(value: SudoSetTargetRegistrationsPerInterval) -> Self {
        Self::SudoSetTargetRegistrationsPerInterval(value)
    }
}

impl<'a> From<SudoSetTargetRegistrationsPerInterval> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTargetRegistrationsPerInterval) -> Self {
        Self::AdminUtils(Call::SudoSetTargetRegistrationsPerInterval(value))
    }
}

/// Call `AdminUtils::SudoSetMinBurn` (pallet 19, call 22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMinBurn {
    pub netuid: crate::types::NetUid,
    pub min_burn: crate::types::TaoBalance,
}

impl SudoSetMinBurn {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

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
        crate::codec::encode::encode_type_6(&self.min_burn, child, sink)?;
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

impl<'a> From<SudoSetMinBurn> for Call<'a> {
    fn from(value: SudoSetMinBurn) -> Self {
        Self::SudoSetMinBurn(value)
    }
}

impl<'a> From<SudoSetMinBurn> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinBurn) -> Self {
        Self::AdminUtils(Call::SudoSetMinBurn(value))
    }
}

/// Call `AdminUtils::SudoSetMaxBurn` (pallet 19, call 23).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMaxBurn {
    pub netuid: crate::types::NetUid,
    pub max_burn: crate::types::TaoBalance,
}

impl SudoSetMaxBurn {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 23;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetMaxBurn> for Call<'a> {
    fn from(value: SudoSetMaxBurn) -> Self {
        Self::SudoSetMaxBurn(value)
    }
}

impl<'a> From<SudoSetMaxBurn> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxBurn) -> Self {
        Self::AdminUtils(Call::SudoSetMaxBurn(value))
    }
}

/// Call `AdminUtils::SudoSetDifficulty` (pallet 19, call 24).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetDifficulty {
    pub netuid: crate::types::NetUid,
    pub difficulty: u64,
}

impl SudoSetDifficulty {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 24;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.difficulty, child, sink)?;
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

impl<'a> From<SudoSetDifficulty> for Call<'a> {
    fn from(value: SudoSetDifficulty) -> Self {
        Self::SudoSetDifficulty(value)
    }
}

impl<'a> From<SudoSetDifficulty> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetDifficulty) -> Self {
        Self::AdminUtils(Call::SudoSetDifficulty(value))
    }
}

/// Call `AdminUtils::SudoSetMaxAllowedValidators` (pallet 19, call 25).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMaxAllowedValidators {
    pub netuid: crate::types::NetUid,
    pub max_allowed_validators: u16,
}

impl SudoSetMaxAllowedValidators {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 25;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.max_allowed_validators, child, sink)?;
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

impl<'a> From<SudoSetMaxAllowedValidators> for Call<'a> {
    fn from(value: SudoSetMaxAllowedValidators) -> Self {
        Self::SudoSetMaxAllowedValidators(value)
    }
}

impl<'a> From<SudoSetMaxAllowedValidators> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxAllowedValidators) -> Self {
        Self::AdminUtils(Call::SudoSetMaxAllowedValidators(value))
    }
}

/// Call `AdminUtils::SudoSetBondsMovingAverage` (pallet 19, call 26).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetBondsMovingAverage {
    pub netuid: crate::types::NetUid,
    pub bonds_moving_average: u64,
}

impl SudoSetBondsMovingAverage {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 26;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.bonds_moving_average, child, sink)?;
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

impl<'a> From<SudoSetBondsMovingAverage> for Call<'a> {
    fn from(value: SudoSetBondsMovingAverage) -> Self {
        Self::SudoSetBondsMovingAverage(value)
    }
}

impl<'a> From<SudoSetBondsMovingAverage> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBondsMovingAverage) -> Self {
        Self::AdminUtils(Call::SudoSetBondsMovingAverage(value))
    }
}

/// Call `AdminUtils::SudoSetBondsPenalty` (pallet 19, call 60).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetBondsPenalty {
    pub netuid: crate::types::NetUid,
    pub bonds_penalty: u16,
}

impl SudoSetBondsPenalty {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 60;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.bonds_penalty, child, sink)?;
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

impl<'a> From<SudoSetBondsPenalty> for Call<'a> {
    fn from(value: SudoSetBondsPenalty) -> Self {
        Self::SudoSetBondsPenalty(value)
    }
}

impl<'a> From<SudoSetBondsPenalty> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBondsPenalty) -> Self {
        Self::AdminUtils(Call::SudoSetBondsPenalty(value))
    }
}

/// Call `AdminUtils::SudoSetMaxRegistrationsPerBlock` (pallet 19, call 27).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMaxRegistrationsPerBlock {
    pub netuid: crate::types::NetUid,
    pub max_registrations_per_block: u16,
}

impl SudoSetMaxRegistrationsPerBlock {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 27;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.max_registrations_per_block, child, sink)?;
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

impl<'a> From<SudoSetMaxRegistrationsPerBlock> for Call<'a> {
    fn from(value: SudoSetMaxRegistrationsPerBlock) -> Self {
        Self::SudoSetMaxRegistrationsPerBlock(value)
    }
}

impl<'a> From<SudoSetMaxRegistrationsPerBlock> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxRegistrationsPerBlock) -> Self {
        Self::AdminUtils(Call::SudoSetMaxRegistrationsPerBlock(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetOwnerCut` (pallet 19, call 28).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetSubnetOwnerCut {
    pub subnet_owner_cut: u16,
}

impl SudoSetSubnetOwnerCut {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 28;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.subnet_owner_cut, child, sink)?;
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

impl<'a> From<SudoSetSubnetOwnerCut> for Call<'a> {
    fn from(value: SudoSetSubnetOwnerCut) -> Self {
        Self::SudoSetSubnetOwnerCut(value)
    }
}

impl<'a> From<SudoSetSubnetOwnerCut> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetOwnerCut) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetOwnerCut(value))
    }
}

/// Call `AdminUtils::SudoSetNetworkRateLimit` (pallet 19, call 29).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetNetworkRateLimit {
    pub rate_limit: u64,
}

impl SudoSetNetworkRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 29;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.rate_limit, child, sink)?;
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

impl<'a> From<SudoSetNetworkRateLimit> for Call<'a> {
    fn from(value: SudoSetNetworkRateLimit) -> Self {
        Self::SudoSetNetworkRateLimit(value)
    }
}

impl<'a> From<SudoSetNetworkRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetNetworkRateLimit) -> Self {
        Self::AdminUtils(Call::SudoSetNetworkRateLimit(value))
    }
}

/// Call `AdminUtils::SudoSetTempo` (pallet 19, call 30).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetTempo {
    pub netuid: crate::types::NetUid,
    pub tempo: u16,
}

impl SudoSetTempo {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 30;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.tempo, child, sink)?;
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

impl<'a> From<SudoSetTempo> for Call<'a> {
    fn from(value: SudoSetTempo) -> Self {
        Self::SudoSetTempo(value)
    }
}

impl<'a> From<SudoSetTempo> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTempo) -> Self {
        Self::AdminUtils(Call::SudoSetTempo(value))
    }
}

/// Call `AdminUtils::SudoSetTotalIssuance` (pallet 19, call 33).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTotalIssuance {
    pub total_issuance: crate::types::TaoBalance,
}

impl SudoSetTotalIssuance {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 33;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_6(&self.total_issuance, child, sink)?;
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

impl<'a> From<SudoSetTotalIssuance> for Call<'a> {
    fn from(value: SudoSetTotalIssuance) -> Self {
        Self::SudoSetTotalIssuance(value)
    }
}

impl<'a> From<SudoSetTotalIssuance> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTotalIssuance) -> Self {
        Self::AdminUtils(Call::SudoSetTotalIssuance(value))
    }
}

/// Call `AdminUtils::SudoSetNetworkImmunityPeriod` (pallet 19, call 35).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetNetworkImmunityPeriod {
    pub immunity_period: u64,
}

impl SudoSetNetworkImmunityPeriod {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 35;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.immunity_period, child, sink)?;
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

impl<'a> From<SudoSetNetworkImmunityPeriod> for Call<'a> {
    fn from(value: SudoSetNetworkImmunityPeriod) -> Self {
        Self::SudoSetNetworkImmunityPeriod(value)
    }
}

impl<'a> From<SudoSetNetworkImmunityPeriod> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetNetworkImmunityPeriod) -> Self {
        Self::AdminUtils(Call::SudoSetNetworkImmunityPeriod(value))
    }
}

/// Call `AdminUtils::SudoSetNetworkMinLockCost` (pallet 19, call 36).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetNetworkMinLockCost {
    pub lock_cost: crate::types::TaoBalance,
}

impl SudoSetNetworkMinLockCost {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 36;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_6(&self.lock_cost, child, sink)?;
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

impl<'a> From<SudoSetNetworkMinLockCost> for Call<'a> {
    fn from(value: SudoSetNetworkMinLockCost) -> Self {
        Self::SudoSetNetworkMinLockCost(value)
    }
}

impl<'a> From<SudoSetNetworkMinLockCost> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetNetworkMinLockCost) -> Self {
        Self::AdminUtils(Call::SudoSetNetworkMinLockCost(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetLimit` (pallet 19, call 37).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetSubnetLimit {
    pub max_subnets: u16,
}

impl SudoSetSubnetLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 37;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.max_subnets, child, sink)?;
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

impl<'a> From<SudoSetSubnetLimit> for Call<'a> {
    fn from(value: SudoSetSubnetLimit) -> Self {
        Self::SudoSetSubnetLimit(value)
    }
}

impl<'a> From<SudoSetSubnetLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetLimit) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetLimit(value))
    }
}

/// Call `AdminUtils::SudoSetLockReductionInterval` (pallet 19, call 38).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetLockReductionInterval {
    pub interval: u64,
}

impl SudoSetLockReductionInterval {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 38;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.interval, child, sink)?;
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

impl<'a> From<SudoSetLockReductionInterval> for Call<'a> {
    fn from(value: SudoSetLockReductionInterval) -> Self {
        Self::SudoSetLockReductionInterval(value)
    }
}

impl<'a> From<SudoSetLockReductionInterval> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetLockReductionInterval) -> Self {
        Self::AdminUtils(Call::SudoSetLockReductionInterval(value))
    }
}

/// Call `AdminUtils::SudoSetRaoRecycled` (pallet 19, call 39).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetRaoRecycled {
    pub netuid: crate::types::NetUid,
    pub rao_recycled: crate::types::TaoBalance,
}

impl SudoSetRaoRecycled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 39;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_6(&self.rao_recycled, child, sink)?;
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

impl<'a> From<SudoSetRaoRecycled> for Call<'a> {
    fn from(value: SudoSetRaoRecycled) -> Self {
        Self::SudoSetRaoRecycled(value)
    }
}

impl<'a> From<SudoSetRaoRecycled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetRaoRecycled) -> Self {
        Self::AdminUtils(Call::SudoSetRaoRecycled(value))
    }
}

/// Call `AdminUtils::SudoSetStakeThreshold` (pallet 19, call 42).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetStakeThreshold {
    pub min_stake: u64,
}

impl SudoSetStakeThreshold {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 42;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.min_stake, child, sink)?;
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

impl<'a> From<SudoSetStakeThreshold> for Call<'a> {
    fn from(value: SudoSetStakeThreshold) -> Self {
        Self::SudoSetStakeThreshold(value)
    }
}

impl<'a> From<SudoSetStakeThreshold> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetStakeThreshold) -> Self {
        Self::AdminUtils(Call::SudoSetStakeThreshold(value))
    }
}

/// Call `AdminUtils::SudoSetNominatorMinRequiredStake` (pallet 19, call 43).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetNominatorMinRequiredStake {
    pub min_stake: u64,
}

impl SudoSetNominatorMinRequiredStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 43;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.min_stake, child, sink)?;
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

impl<'a> From<SudoSetNominatorMinRequiredStake> for Call<'a> {
    fn from(value: SudoSetNominatorMinRequiredStake) -> Self {
        Self::SudoSetNominatorMinRequiredStake(value)
    }
}

impl<'a> From<SudoSetNominatorMinRequiredStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetNominatorMinRequiredStake) -> Self {
        Self::AdminUtils(Call::SudoSetNominatorMinRequiredStake(value))
    }
}

/// Call `AdminUtils::SudoSetTxDelegateTakeRateLimit` (pallet 19, call 45).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTxDelegateTakeRateLimit {
    pub tx_rate_limit: u64,
}

impl SudoSetTxDelegateTakeRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 45;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.tx_rate_limit, child, sink)?;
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

impl<'a> From<SudoSetTxDelegateTakeRateLimit> for Call<'a> {
    fn from(value: SudoSetTxDelegateTakeRateLimit) -> Self {
        Self::SudoSetTxDelegateTakeRateLimit(value)
    }
}

impl<'a> From<SudoSetTxDelegateTakeRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTxDelegateTakeRateLimit) -> Self {
        Self::AdminUtils(Call::SudoSetTxDelegateTakeRateLimit(value))
    }
}

/// Call `AdminUtils::SudoSetMinDelegateTake` (pallet 19, call 46).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetMinDelegateTake {
    pub take: crate::types::PerU16,
}

impl SudoSetMinDelegateTake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 46;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_47(&self.take, child, sink)?;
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

impl<'a> From<SudoSetMinDelegateTake> for Call<'a> {
    fn from(value: SudoSetMinDelegateTake) -> Self {
        Self::SudoSetMinDelegateTake(value)
    }
}

impl<'a> From<SudoSetMinDelegateTake> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinDelegateTake) -> Self {
        Self::AdminUtils(Call::SudoSetMinDelegateTake(value))
    }
}

/// Call `AdminUtils::SudoSetMinChildkeyTakePerSubnet` (pallet 19, call 93).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMinChildkeyTakePerSubnet {
    pub netuid: crate::types::NetUid,
    pub take: crate::types::PerU16,
}

impl SudoSetMinChildkeyTakePerSubnet {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 93;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_47(&self.take, child, sink)?;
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

impl<'a> From<SudoSetMinChildkeyTakePerSubnet> for Call<'a> {
    fn from(value: SudoSetMinChildkeyTakePerSubnet) -> Self {
        Self::SudoSetMinChildkeyTakePerSubnet(value)
    }
}

impl<'a> From<SudoSetMinChildkeyTakePerSubnet> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinChildkeyTakePerSubnet) -> Self {
        Self::AdminUtils(Call::SudoSetMinChildkeyTakePerSubnet(value))
    }
}

/// Call `AdminUtils::SudoSetCommitRevealWeightsEnabled` (pallet 19, call 49).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCommitRevealWeightsEnabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetCommitRevealWeightsEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 49;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetCommitRevealWeightsEnabled> for Call<'a> {
    fn from(value: SudoSetCommitRevealWeightsEnabled) -> Self {
        Self::SudoSetCommitRevealWeightsEnabled(value)
    }
}

impl<'a> From<SudoSetCommitRevealWeightsEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitRevealWeightsEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetCommitRevealWeightsEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetLiquidAlphaEnabled` (pallet 19, call 50).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetLiquidAlphaEnabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetLiquidAlphaEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 50;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetLiquidAlphaEnabled> for Call<'a> {
    fn from(value: SudoSetLiquidAlphaEnabled) -> Self {
        Self::SudoSetLiquidAlphaEnabled(value)
    }
}

impl<'a> From<SudoSetLiquidAlphaEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetLiquidAlphaEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetLiquidAlphaEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetAlphaValues` (pallet 19, call 51).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetAlphaValues {
    pub netuid: crate::types::NetUid,
    pub alpha_low: u16,
    pub alpha_high: u16,
}

impl SudoSetAlphaValues {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 51;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.alpha_low, child, sink)?;
        crate::codec::encode::encode_type_43(&self.alpha_high, child, sink)?;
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

impl<'a> From<SudoSetAlphaValues> for Call<'a> {
    fn from(value: SudoSetAlphaValues) -> Self {
        Self::SudoSetAlphaValues(value)
    }
}

impl<'a> From<SudoSetAlphaValues> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetAlphaValues) -> Self {
        Self::AdminUtils(Call::SudoSetAlphaValues(value))
    }
}

/// Call `AdminUtils::SudoSetLiquidAlphaConsensusMode` (pallet 19, call 104).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetLiquidAlphaConsensusMode {
    pub netuid: crate::types::NetUid,
    pub mode: crate::types::ConsensusMode,
}

impl SudoSetLiquidAlphaConsensusMode {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 104;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_72(&self.mode, child, sink)?;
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

impl<'a> From<SudoSetLiquidAlphaConsensusMode> for Call<'a> {
    fn from(value: SudoSetLiquidAlphaConsensusMode) -> Self {
        Self::SudoSetLiquidAlphaConsensusMode(value)
    }
}

impl<'a> From<SudoSetLiquidAlphaConsensusMode> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetLiquidAlphaConsensusMode) -> Self {
        Self::AdminUtils(Call::SudoSetLiquidAlphaConsensusMode(value))
    }
}

/// Call `AdminUtils::SudoSetEpochConsensus` (pallet 19, call 111).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetEpochConsensus {
    pub netuid: crate::types::NetUid,
    pub mode: crate::types::EpochConsensus,
}

impl SudoSetEpochConsensus {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 111;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_73(&self.mode, child, sink)?;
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

impl<'a> From<SudoSetEpochConsensus> for Call<'a> {
    fn from(value: SudoSetEpochConsensus) -> Self {
        Self::SudoSetEpochConsensus(value)
    }
}

impl<'a> From<SudoSetEpochConsensus> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetEpochConsensus) -> Self {
        Self::AdminUtils(Call::SudoSetEpochConsensus(value))
    }
}

/// Call `AdminUtils::SudoSetDissolveNetworkScheduleDuration` (pallet 19, call 55).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetDissolveNetworkScheduleDuration {
    pub duration: u32,
}

impl SudoSetDissolveNetworkScheduleDuration {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 55;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.duration, child, sink)?;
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

impl<'a> From<SudoSetDissolveNetworkScheduleDuration> for Call<'a> {
    fn from(value: SudoSetDissolveNetworkScheduleDuration) -> Self {
        Self::SudoSetDissolveNetworkScheduleDuration(value)
    }
}

impl<'a> From<SudoSetDissolveNetworkScheduleDuration> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetDissolveNetworkScheduleDuration) -> Self {
        Self::AdminUtils(Call::SudoSetDissolveNetworkScheduleDuration(value))
    }
}

/// Call `AdminUtils::SudoSetCommitRevealWeightsInterval` (pallet 19, call 57).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCommitRevealWeightsInterval {
    pub netuid: crate::types::NetUid,
    pub interval: u64,
}

impl SudoSetCommitRevealWeightsInterval {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 57;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.interval, child, sink)?;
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

impl<'a> From<SudoSetCommitRevealWeightsInterval> for Call<'a> {
    fn from(value: SudoSetCommitRevealWeightsInterval) -> Self {
        Self::SudoSetCommitRevealWeightsInterval(value)
    }
}

impl<'a> From<SudoSetCommitRevealWeightsInterval> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitRevealWeightsInterval) -> Self {
        Self::AdminUtils(Call::SudoSetCommitRevealWeightsInterval(value))
    }
}

/// Call `AdminUtils::SudoSetEvmChainId` (pallet 19, call 58).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetEvmChainId {
    pub chain_id: u64,
}

impl SudoSetEvmChainId {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 58;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.chain_id, child, sink)?;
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

impl<'a> From<SudoSetEvmChainId> for Call<'a> {
    fn from(value: SudoSetEvmChainId) -> Self {
        Self::SudoSetEvmChainId(value)
    }
}

impl<'a> From<SudoSetEvmChainId> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetEvmChainId) -> Self {
        Self::AdminUtils(Call::SudoSetEvmChainId(value))
    }
}

/// Call `AdminUtils::ScheduleGrandpaChange` (pallet 19, call 139).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScheduleGrandpaChange<'a> {
    pub next_authorities: &'a [(crate::types::PqAuthorityId<'a>, u64)],
    pub in_blocks: u32,
    pub forced: Option<u32>,
}

impl<'a> ScheduleGrandpaChange<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 139;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_34(&self.next_authorities, child, sink)?;
        crate::codec::encode::encode_type_4(&self.in_blocks, child, sink)?;
        crate::codec::encode::encode_type_57(&self.forced, child, sink)?;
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

impl<'a> From<ScheduleGrandpaChange<'a>> for Call<'a> {
    fn from(value: ScheduleGrandpaChange<'a>) -> Self {
        Self::ScheduleGrandpaChange(value)
    }
}

impl<'a> From<ScheduleGrandpaChange<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ScheduleGrandpaChange<'a>) -> Self {
        Self::AdminUtils(Call::ScheduleGrandpaChange(value))
    }
}

/// Call `AdminUtils::SudoSetToggleTransfer` (pallet 19, call 61).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetToggleTransfer {
    pub netuid: crate::types::NetUid,
    pub toggle: bool,
}

impl SudoSetToggleTransfer {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 61;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_10(&self.toggle, child, sink)?;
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

impl<'a> From<SudoSetToggleTransfer> for Call<'a> {
    fn from(value: SudoSetToggleTransfer) -> Self {
        Self::SudoSetToggleTransfer(value)
    }
}

impl<'a> From<SudoSetToggleTransfer> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetToggleTransfer) -> Self {
        Self::AdminUtils(Call::SudoSetToggleTransfer(value))
    }
}

/// Call `AdminUtils::SudoSetRecycleOrBurn` (pallet 19, call 80).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetRecycleOrBurn {
    pub netuid: crate::types::NetUid,
    pub recycle_or_burn: crate::types::RecycleOrBurnEnum,
}

impl SudoSetRecycleOrBurn {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 80;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_354(&self.recycle_or_burn, child, sink)?;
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

impl<'a> From<SudoSetRecycleOrBurn> for Call<'a> {
    fn from(value: SudoSetRecycleOrBurn) -> Self {
        Self::SudoSetRecycleOrBurn(value)
    }
}

impl<'a> From<SudoSetRecycleOrBurn> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetRecycleOrBurn) -> Self {
        Self::AdminUtils(Call::SudoSetRecycleOrBurn(value))
    }
}

/// Call `AdminUtils::SudoToggleEvmPrecompile` (pallet 19, call 62).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoToggleEvmPrecompile {
    pub precompile_id: crate::types::PrecompileEnum,
    pub enabled: bool,
}

impl SudoToggleEvmPrecompile {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 62;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_97(&self.precompile_id, child, sink)?;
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

impl<'a> From<SudoToggleEvmPrecompile> for Call<'a> {
    fn from(value: SudoToggleEvmPrecompile) -> Self {
        Self::SudoToggleEvmPrecompile(value)
    }
}

impl<'a> From<SudoToggleEvmPrecompile> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoToggleEvmPrecompile) -> Self {
        Self::AdminUtils(Call::SudoToggleEvmPrecompile(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetMovingAlpha` (pallet 19, call 63).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetSubnetMovingAlpha {
    pub alpha: crate::types::FixedI128,
}

impl SudoSetSubnetMovingAlpha {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 63;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_355(&self.alpha, child, sink)?;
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

impl<'a> From<SudoSetSubnetMovingAlpha> for Call<'a> {
    fn from(value: SudoSetSubnetMovingAlpha) -> Self {
        Self::SudoSetSubnetMovingAlpha(value)
    }
}

impl<'a> From<SudoSetSubnetMovingAlpha> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetMovingAlpha) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetMovingAlpha(value))
    }
}

/// Call `AdminUtils::SudoSetEmaPriceHalvingPeriod` (pallet 19, call 65).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetEmaPriceHalvingPeriod {
    pub netuid: crate::types::NetUid,
    pub ema_halving: u64,
}

impl SudoSetEmaPriceHalvingPeriod {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 65;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.ema_halving, child, sink)?;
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

impl<'a> From<SudoSetEmaPriceHalvingPeriod> for Call<'a> {
    fn from(value: SudoSetEmaPriceHalvingPeriod) -> Self {
        Self::SudoSetEmaPriceHalvingPeriod(value)
    }
}

impl<'a> From<SudoSetEmaPriceHalvingPeriod> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetEmaPriceHalvingPeriod) -> Self {
        Self::AdminUtils(Call::SudoSetEmaPriceHalvingPeriod(value))
    }
}

/// Call `AdminUtils::SudoSetAlphaSigmoidSteepness` (pallet 19, call 68).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetAlphaSigmoidSteepness {
    pub netuid: crate::types::NetUid,
    pub steepness: i16,
}

impl SudoSetAlphaSigmoidSteepness {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 68;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_46(&self.steepness, child, sink)?;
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

impl<'a> From<SudoSetAlphaSigmoidSteepness> for Call<'a> {
    fn from(value: SudoSetAlphaSigmoidSteepness) -> Self {
        Self::SudoSetAlphaSigmoidSteepness(value)
    }
}

impl<'a> From<SudoSetAlphaSigmoidSteepness> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetAlphaSigmoidSteepness) -> Self {
        Self::AdminUtils(Call::SudoSetAlphaSigmoidSteepness(value))
    }
}

/// Call `AdminUtils::SudoSetYuma3Enabled` (pallet 19, call 69).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetYuma3Enabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetYuma3Enabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 69;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetYuma3Enabled> for Call<'a> {
    fn from(value: SudoSetYuma3Enabled) -> Self {
        Self::SudoSetYuma3Enabled(value)
    }
}

impl<'a> From<SudoSetYuma3Enabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetYuma3Enabled) -> Self {
        Self::AdminUtils(Call::SudoSetYuma3Enabled(value))
    }
}

/// Call `AdminUtils::SudoSetBondsResetEnabled` (pallet 19, call 70).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetBondsResetEnabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetBondsResetEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 70;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetBondsResetEnabled> for Call<'a> {
    fn from(value: SudoSetBondsResetEnabled) -> Self {
        Self::SudoSetBondsResetEnabled(value)
    }
}

impl<'a> From<SudoSetBondsResetEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBondsResetEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetBondsResetEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetSnOwnerHotkey` (pallet 19, call 67).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetSnOwnerHotkey {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
}

impl SudoSetSnOwnerHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 67;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 36;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetSnOwnerHotkey> for Call<'a> {
    fn from(value: SudoSetSnOwnerHotkey) -> Self {
        Self::SudoSetSnOwnerHotkey(value)
    }
}

impl<'a> From<SudoSetSnOwnerHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSnOwnerHotkey) -> Self {
        Self::AdminUtils(Call::SudoSetSnOwnerHotkey(value))
    }
}

/// Call `AdminUtils::SudoSetSubtokenEnabled` (pallet 19, call 66).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetSubtokenEnabled {
    pub netuid: crate::types::NetUid,
    pub subtoken_enabled: bool,
}

impl SudoSetSubtokenEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 66;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_10(&self.subtoken_enabled, child, sink)?;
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

impl<'a> From<SudoSetSubtokenEnabled> for Call<'a> {
    fn from(value: SudoSetSubtokenEnabled) -> Self {
        Self::SudoSetSubtokenEnabled(value)
    }
}

impl<'a> From<SudoSetSubtokenEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubtokenEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetSubtokenEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetCommitRevealVersion` (pallet 19, call 71).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetCommitRevealVersion {
    pub version: u16,
}

impl SudoSetCommitRevealVersion {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 71;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.version, child, sink)?;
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

impl<'a> From<SudoSetCommitRevealVersion> for Call<'a> {
    fn from(value: SudoSetCommitRevealVersion) -> Self {
        Self::SudoSetCommitRevealVersion(value)
    }
}

impl<'a> From<SudoSetCommitRevealVersion> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitRevealVersion) -> Self {
        Self::AdminUtils(Call::SudoSetCommitRevealVersion(value))
    }
}

/// Call `AdminUtils::SudoSetOwnerImmuneNeuronLimit` (pallet 19, call 72).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetOwnerImmuneNeuronLimit {
    pub netuid: crate::types::NetUid,
    pub immune_neurons: u16,
}

impl SudoSetOwnerImmuneNeuronLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 72;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.immune_neurons, child, sink)?;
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

impl<'a> From<SudoSetOwnerImmuneNeuronLimit> for Call<'a> {
    fn from(value: SudoSetOwnerImmuneNeuronLimit) -> Self {
        Self::SudoSetOwnerImmuneNeuronLimit(value)
    }
}

impl<'a> From<SudoSetOwnerImmuneNeuronLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetOwnerImmuneNeuronLimit) -> Self {
        Self::AdminUtils(Call::SudoSetOwnerImmuneNeuronLimit(value))
    }
}

/// Call `AdminUtils::SudoSetCkBurn` (pallet 19, call 73).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetCkBurn {
    pub burn: u64,
}

impl SudoSetCkBurn {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 73;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.burn, child, sink)?;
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

impl<'a> From<SudoSetCkBurn> for Call<'a> {
    fn from(value: SudoSetCkBurn) -> Self {
        Self::SudoSetCkBurn(value)
    }
}

impl<'a> From<SudoSetCkBurn> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCkBurn) -> Self {
        Self::AdminUtils(Call::SudoSetCkBurn(value))
    }
}

/// Call `AdminUtils::SudoSetAdminFreezeWindow` (pallet 19, call 74).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetAdminFreezeWindow {
    pub window: u16,
}

impl SudoSetAdminFreezeWindow {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 74;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.window, child, sink)?;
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

impl<'a> From<SudoSetAdminFreezeWindow> for Call<'a> {
    fn from(value: SudoSetAdminFreezeWindow) -> Self {
        Self::SudoSetAdminFreezeWindow(value)
    }
}

impl<'a> From<SudoSetAdminFreezeWindow> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetAdminFreezeWindow) -> Self {
        Self::AdminUtils(Call::SudoSetAdminFreezeWindow(value))
    }
}

/// Call `AdminUtils::SudoSetOwnerHparamRateLimit` (pallet 19, call 75).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetOwnerHparamRateLimit {
    pub epochs: u16,
}

impl SudoSetOwnerHparamRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 75;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.epochs, child, sink)?;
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

impl<'a> From<SudoSetOwnerHparamRateLimit> for Call<'a> {
    fn from(value: SudoSetOwnerHparamRateLimit) -> Self {
        Self::SudoSetOwnerHparamRateLimit(value)
    }
}

impl<'a> From<SudoSetOwnerHparamRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetOwnerHparamRateLimit) -> Self {
        Self::AdminUtils(Call::SudoSetOwnerHparamRateLimit(value))
    }
}

/// Call `AdminUtils::SudoSetMechanismCount` (pallet 19, call 76).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMechanismCount {
    pub netuid: crate::types::NetUid,
    pub mechanism_count: crate::types::MechId,
}

impl SudoSetMechanismCount {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 76;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mechanism_count, child, sink)?;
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

impl<'a> From<SudoSetMechanismCount> for Call<'a> {
    fn from(value: SudoSetMechanismCount) -> Self {
        Self::SudoSetMechanismCount(value)
    }
}

impl<'a> From<SudoSetMechanismCount> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMechanismCount) -> Self {
        Self::AdminUtils(Call::SudoSetMechanismCount(value))
    }
}

/// Call `AdminUtils::SudoSetMechanismEmissionSplit` (pallet 19, call 77).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMechanismEmissionSplit<'a> {
    pub netuid: crate::types::NetUid,
    pub maybe_split: Option<&'a [u16]>,
}

impl<'a> SudoSetMechanismEmissionSplit<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 77;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_357(&self.maybe_split, child, sink)?;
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

impl<'a> From<SudoSetMechanismEmissionSplit<'a>> for Call<'a> {
    fn from(value: SudoSetMechanismEmissionSplit<'a>) -> Self {
        Self::SudoSetMechanismEmissionSplit(value)
    }
}

impl<'a> From<SudoSetMechanismEmissionSplit<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMechanismEmissionSplit<'a>) -> Self {
        Self::AdminUtils(Call::SudoSetMechanismEmissionSplit(value))
    }
}

/// Call `AdminUtils::SudoTrimToMaxAllowedUids` (pallet 19, call 78).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoTrimToMaxAllowedUids {
    pub netuid: crate::types::NetUid,
    pub max_n: u16,
}

impl SudoTrimToMaxAllowedUids {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 78;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.max_n, child, sink)?;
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

impl<'a> From<SudoTrimToMaxAllowedUids> for Call<'a> {
    fn from(value: SudoTrimToMaxAllowedUids) -> Self {
        Self::SudoTrimToMaxAllowedUids(value)
    }
}

impl<'a> From<SudoTrimToMaxAllowedUids> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoTrimToMaxAllowedUids) -> Self {
        Self::AdminUtils(Call::SudoTrimToMaxAllowedUids(value))
    }
}

/// Call `AdminUtils::SudoTrimNullUidsBatch` (pallet 19, call 112).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoTrimNullUidsBatch {
    pub netuid: crate::types::NetUid,
    pub target: u16,
}

impl SudoTrimNullUidsBatch {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 112;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.target, child, sink)?;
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

impl<'a> From<SudoTrimNullUidsBatch> for Call<'a> {
    fn from(value: SudoTrimNullUidsBatch) -> Self {
        Self::SudoTrimNullUidsBatch(value)
    }
}

impl<'a> From<SudoTrimNullUidsBatch> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoTrimNullUidsBatch) -> Self {
        Self::AdminUtils(Call::SudoTrimNullUidsBatch(value))
    }
}

/// Call `AdminUtils::SudoSetMinAllowedUids` (pallet 19, call 79).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMinAllowedUids {
    pub netuid: crate::types::NetUid,
    pub min_allowed_uids: u16,
}

impl SudoSetMinAllowedUids {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 79;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.min_allowed_uids, child, sink)?;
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

impl<'a> From<SudoSetMinAllowedUids> for Call<'a> {
    fn from(value: SudoSetMinAllowedUids) -> Self {
        Self::SudoSetMinAllowedUids(value)
    }
}

impl<'a> From<SudoSetMinAllowedUids> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinAllowedUids) -> Self {
        Self::AdminUtils(Call::SudoSetMinAllowedUids(value))
    }
}

/// Call `AdminUtils::SudoSetTaoFlowCutoff` (pallet 19, call 81).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTaoFlowCutoff {
    pub flow_cutoff: crate::types::FixedI128,
}

impl SudoSetTaoFlowCutoff {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 81;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_358(&self.flow_cutoff, child, sink)?;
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

impl<'a> From<SudoSetTaoFlowCutoff> for Call<'a> {
    fn from(value: SudoSetTaoFlowCutoff) -> Self {
        Self::SudoSetTaoFlowCutoff(value)
    }
}

impl<'a> From<SudoSetTaoFlowCutoff> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTaoFlowCutoff) -> Self {
        Self::AdminUtils(Call::SudoSetTaoFlowCutoff(value))
    }
}

/// Call `AdminUtils::SudoSetTaoFlowNormalizationExponent` (pallet 19, call 82).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTaoFlowNormalizationExponent {
    pub exponent: crate::types::SubstrateFixedU128,
}

impl SudoSetTaoFlowNormalizationExponent {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 82;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_59(&self.exponent, child, sink)?;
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

impl<'a> From<SudoSetTaoFlowNormalizationExponent> for Call<'a> {
    fn from(value: SudoSetTaoFlowNormalizationExponent) -> Self {
        Self::SudoSetTaoFlowNormalizationExponent(value)
    }
}

impl<'a> From<SudoSetTaoFlowNormalizationExponent> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTaoFlowNormalizationExponent) -> Self {
        Self::AdminUtils(Call::SudoSetTaoFlowNormalizationExponent(value))
    }
}

/// Call `AdminUtils::SudoSetEmissionBarQuantile` (pallet 19, call 100).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetEmissionBarQuantile {
    pub quantile: crate::types::SubstrateFixedU128,
}

impl SudoSetEmissionBarQuantile {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 100;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_59(&self.quantile, child, sink)?;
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

impl<'a> From<SudoSetEmissionBarQuantile> for Call<'a> {
    fn from(value: SudoSetEmissionBarQuantile) -> Self {
        Self::SudoSetEmissionBarQuantile(value)
    }
}

impl<'a> From<SudoSetEmissionBarQuantile> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetEmissionBarQuantile) -> Self {
        Self::AdminUtils(Call::SudoSetEmissionBarQuantile(value))
    }
}

/// Call `AdminUtils::SudoSetEmissionBarRank` (pallet 19, call 102).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetEmissionBarRank {
    pub rank: u16,
}

impl SudoSetEmissionBarRank {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 102;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.rank, child, sink)?;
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

impl<'a> From<SudoSetEmissionBarRank> for Call<'a> {
    fn from(value: SudoSetEmissionBarRank) -> Self {
        Self::SudoSetEmissionBarRank(value)
    }
}

impl<'a> From<SudoSetEmissionBarRank> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetEmissionBarRank) -> Self {
        Self::AdminUtils(Call::SudoSetEmissionBarRank(value))
    }
}

/// Call `AdminUtils::SudoEnableFlowGate` (pallet 19, call 143).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoEnableFlowGate;

impl SudoEnableFlowGate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 143;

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

impl<'a> From<SudoEnableFlowGate> for Call<'a> {
    fn from(value: SudoEnableFlowGate) -> Self {
        Self::SudoEnableFlowGate(value)
    }
}

impl<'a> From<SudoEnableFlowGate> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoEnableFlowGate) -> Self {
        Self::AdminUtils(Call::SudoEnableFlowGate(value))
    }
}

/// Call `AdminUtils::SudoSetFlowDecayRate` (pallet 19, call 144).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowDecayRate {
    pub blocks: u64,
}

impl SudoSetFlowDecayRate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 144;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.blocks, child, sink)?;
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

impl<'a> From<SudoSetFlowDecayRate> for Call<'a> {
    fn from(value: SudoSetFlowDecayRate) -> Self {
        Self::SudoSetFlowDecayRate(value)
    }
}

impl<'a> From<SudoSetFlowDecayRate> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowDecayRate) -> Self {
        Self::AdminUtils(Call::SudoSetFlowDecayRate(value))
    }
}

/// Call `AdminUtils::SudoSetFlowMaturityRate` (pallet 19, call 145).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowMaturityRate {
    pub value: u64,
}

impl SudoSetFlowMaturityRate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 145;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowMaturityRate> for Call<'a> {
    fn from(value: SudoSetFlowMaturityRate) -> Self {
        Self::SudoSetFlowMaturityRate(value)
    }
}

impl<'a> From<SudoSetFlowMaturityRate> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowMaturityRate) -> Self {
        Self::AdminUtils(Call::SudoSetFlowMaturityRate(value))
    }
}

/// Call `AdminUtils::SudoSetFlowCoverCapBps` (pallet 19, call 148).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowCoverCapBps {
    pub value: u64,
}

impl SudoSetFlowCoverCapBps {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 148;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowCoverCapBps> for Call<'a> {
    fn from(value: SudoSetFlowCoverCapBps) -> Self {
        Self::SudoSetFlowCoverCapBps(value)
    }
}

impl<'a> From<SudoSetFlowCoverCapBps> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowCoverCapBps) -> Self {
        Self::AdminUtils(Call::SudoSetFlowCoverCapBps(value))
    }
}

/// Call `AdminUtils::SudoSetFlowShortMinHold` (pallet 19, call 149).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowShortMinHold {
    pub value: u64,
}

impl SudoSetFlowShortMinHold {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 149;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowShortMinHold> for Call<'a> {
    fn from(value: SudoSetFlowShortMinHold) -> Self {
        Self::SudoSetFlowShortMinHold(value)
    }
}

impl<'a> From<SudoSetFlowShortMinHold> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowShortMinHold) -> Self {
        Self::AdminUtils(Call::SudoSetFlowShortMinHold(value))
    }
}

/// Call `AdminUtils::SudoSetFlowPendingCoverBps` (pallet 19, call 150).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowPendingCoverBps {
    pub value: u64,
}

impl SudoSetFlowPendingCoverBps {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 150;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowPendingCoverBps> for Call<'a> {
    fn from(value: SudoSetFlowPendingCoverBps) -> Self {
        Self::SudoSetFlowPendingCoverBps(value)
    }
}

impl<'a> From<SudoSetFlowPendingCoverBps> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowPendingCoverBps) -> Self {
        Self::AdminUtils(Call::SudoSetFlowPendingCoverBps(value))
    }
}

/// Call `AdminUtils::SudoSetFlowBurnBonusBps` (pallet 19, call 151).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowBurnBonusBps {
    pub value: u64,
}

impl SudoSetFlowBurnBonusBps {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 151;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowBurnBonusBps> for Call<'a> {
    fn from(value: SudoSetFlowBurnBonusBps) -> Self {
        Self::SudoSetFlowBurnBonusBps(value)
    }
}

impl<'a> From<SudoSetFlowBurnBonusBps> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowBurnBonusBps) -> Self {
        Self::AdminUtils(Call::SudoSetFlowBurnBonusBps(value))
    }
}

/// Call `AdminUtils::SudoSetFlowGateTemperature` (pallet 19, call 153).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowGateTemperature {
    pub value: crate::types::SubstrateFixedU128,
}

impl SudoSetFlowGateTemperature {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 153;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_59(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowGateTemperature> for Call<'a> {
    fn from(value: SudoSetFlowGateTemperature) -> Self {
        Self::SudoSetFlowGateTemperature(value)
    }
}

impl<'a> From<SudoSetFlowGateTemperature> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowGateTemperature) -> Self {
        Self::AdminUtils(Call::SudoSetFlowGateTemperature(value))
    }
}

/// Call `AdminUtils::SudoSetFlowPriceMaturityLambda` (pallet 19, call 154).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowPriceMaturityLambda {
    pub value: crate::types::SubstrateFixedU128,
}

impl SudoSetFlowPriceMaturityLambda {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 154;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_59(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowPriceMaturityLambda> for Call<'a> {
    fn from(value: SudoSetFlowPriceMaturityLambda) -> Self {
        Self::SudoSetFlowPriceMaturityLambda(value)
    }
}

impl<'a> From<SudoSetFlowPriceMaturityLambda> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowPriceMaturityLambda) -> Self {
        Self::AdminUtils(Call::SudoSetFlowPriceMaturityLambda(value))
    }
}

/// Call `AdminUtils::SudoSetPriceGateEnabled` (pallet 19, call 155).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetPriceGateEnabled {
    pub enabled: bool,
}

impl SudoSetPriceGateEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 155;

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

impl<'a> From<SudoSetPriceGateEnabled> for Call<'a> {
    fn from(value: SudoSetPriceGateEnabled) -> Self {
        Self::SudoSetPriceGateEnabled(value)
    }
}

impl<'a> From<SudoSetPriceGateEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetPriceGateEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetPriceGateEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetFlowLockBonusBps` (pallet 19, call 156).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowLockBonusBps {
    pub value: u64,
}

impl SudoSetFlowLockBonusBps {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 156;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowLockBonusBps> for Call<'a> {
    fn from(value: SudoSetFlowLockBonusBps) -> Self {
        Self::SudoSetFlowLockBonusBps(value)
    }
}

impl<'a> From<SudoSetFlowLockBonusBps> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowLockBonusBps) -> Self {
        Self::AdminUtils(Call::SudoSetFlowLockBonusBps(value))
    }
}

/// Call `AdminUtils::SudoSetFlowPriceLiquidityK` (pallet 19, call 164).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetFlowPriceLiquidityK {
    pub value: u64,
}

impl SudoSetFlowPriceLiquidityK {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 164;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SudoSetFlowPriceLiquidityK> for Call<'a> {
    fn from(value: SudoSetFlowPriceLiquidityK) -> Self {
        Self::SudoSetFlowPriceLiquidityK(value)
    }
}

impl<'a> From<SudoSetFlowPriceLiquidityK> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetFlowPriceLiquidityK) -> Self {
        Self::AdminUtils(Call::SudoSetFlowPriceLiquidityK(value))
    }
}

/// Call `AdminUtils::SudoSetEmissionGateExponent` (pallet 19, call 101).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetEmissionGateExponent {
    pub exponent: crate::types::SubstrateFixedU128,
}

impl SudoSetEmissionGateExponent {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 101;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_59(&self.exponent, child, sink)?;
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

impl<'a> From<SudoSetEmissionGateExponent> for Call<'a> {
    fn from(value: SudoSetEmissionGateExponent) -> Self {
        Self::SudoSetEmissionGateExponent(value)
    }
}

impl<'a> From<SudoSetEmissionGateExponent> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetEmissionGateExponent) -> Self {
        Self::AdminUtils(Call::SudoSetEmissionGateExponent(value))
    }
}

/// Call `AdminUtils::SudoSetTaoFlowSmoothingFactor` (pallet 19, call 83).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTaoFlowSmoothingFactor {
    pub smoothing_factor: u64,
}

impl SudoSetTaoFlowSmoothingFactor {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 83;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.smoothing_factor, child, sink)?;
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

impl<'a> From<SudoSetTaoFlowSmoothingFactor> for Call<'a> {
    fn from(value: SudoSetTaoFlowSmoothingFactor) -> Self {
        Self::SudoSetTaoFlowSmoothingFactor(value)
    }
}

impl<'a> From<SudoSetTaoFlowSmoothingFactor> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTaoFlowSmoothingFactor) -> Self {
        Self::AdminUtils(Call::SudoSetTaoFlowSmoothingFactor(value))
    }
}

/// Call `AdminUtils::SudoSetNetTaoFlowEnabled` (pallet 19, call 91).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetNetTaoFlowEnabled {
    pub enabled: bool,
}

impl SudoSetNetTaoFlowEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 91;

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

impl<'a> From<SudoSetNetTaoFlowEnabled> for Call<'a> {
    fn from(value: SudoSetNetTaoFlowEnabled) -> Self {
        Self::SudoSetNetTaoFlowEnabled(value)
    }
}

impl<'a> From<SudoSetNetTaoFlowEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetNetTaoFlowEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetNetTaoFlowEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetMaxMechanismCount` (pallet 19, call 88).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetMaxMechanismCount {
    pub max_mechanism_count: crate::types::MechId,
}

impl SudoSetMaxMechanismCount {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 88;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_80(&self.max_mechanism_count, child, sink)?;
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

impl<'a> From<SudoSetMaxMechanismCount> for Call<'a> {
    fn from(value: SudoSetMaxMechanismCount) -> Self {
        Self::SudoSetMaxMechanismCount(value)
    }
}

impl<'a> From<SudoSetMaxMechanismCount> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxMechanismCount) -> Self {
        Self::AdminUtils(Call::SudoSetMaxMechanismCount(value))
    }
}

/// Call `AdminUtils::SudoSetMinNonImmuneUids` (pallet 19, call 84).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMinNonImmuneUids {
    pub netuid: crate::types::NetUid,
    pub min: u16,
}

impl SudoSetMinNonImmuneUids {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 84;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.min, child, sink)?;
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

impl<'a> From<SudoSetMinNonImmuneUids> for Call<'a> {
    fn from(value: SudoSetMinNonImmuneUids) -> Self {
        Self::SudoSetMinNonImmuneUids(value)
    }
}

impl<'a> From<SudoSetMinNonImmuneUids> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinNonImmuneUids) -> Self {
        Self::AdminUtils(Call::SudoSetMinNonImmuneUids(value))
    }
}

/// Call `AdminUtils::SudoSetStartCallDelay` (pallet 19, call 85).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetStartCallDelay {
    pub delay: u64,
}

impl SudoSetStartCallDelay {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 85;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.delay, child, sink)?;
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

impl<'a> From<SudoSetStartCallDelay> for Call<'a> {
    fn from(value: SudoSetStartCallDelay) -> Self {
        Self::SudoSetStartCallDelay(value)
    }
}

impl<'a> From<SudoSetStartCallDelay> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetStartCallDelay) -> Self {
        Self::AdminUtils(Call::SudoSetStartCallDelay(value))
    }
}

/// Call `AdminUtils::SudoSetColdkeySwapAnnouncementDelay` (pallet 19, call 86).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetColdkeySwapAnnouncementDelay {
    pub duration: u32,
}

impl SudoSetColdkeySwapAnnouncementDelay {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 86;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.duration, child, sink)?;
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

impl<'a> From<SudoSetColdkeySwapAnnouncementDelay> for Call<'a> {
    fn from(value: SudoSetColdkeySwapAnnouncementDelay) -> Self {
        Self::SudoSetColdkeySwapAnnouncementDelay(value)
    }
}

impl<'a> From<SudoSetColdkeySwapAnnouncementDelay> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetColdkeySwapAnnouncementDelay) -> Self {
        Self::AdminUtils(Call::SudoSetColdkeySwapAnnouncementDelay(value))
    }
}

/// Call `AdminUtils::SudoSetColdkeySwapReannouncementDelay` (pallet 19, call 87).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetColdkeySwapReannouncementDelay {
    pub duration: u32,
}

impl SudoSetColdkeySwapReannouncementDelay {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 87;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.duration, child, sink)?;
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

impl<'a> From<SudoSetColdkeySwapReannouncementDelay> for Call<'a> {
    fn from(value: SudoSetColdkeySwapReannouncementDelay) -> Self {
        Self::SudoSetColdkeySwapReannouncementDelay(value)
    }
}

impl<'a> From<SudoSetColdkeySwapReannouncementDelay> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetColdkeySwapReannouncementDelay) -> Self {
        Self::AdminUtils(Call::SudoSetColdkeySwapReannouncementDelay(value))
    }
}

/// Call `AdminUtils::SudoSetBurnHalfLife` (pallet 19, call 89).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetBurnHalfLife {
    pub netuid: crate::types::NetUid,
    pub burn_half_life: u16,
}

impl SudoSetBurnHalfLife {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 89;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.burn_half_life, child, sink)?;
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

impl<'a> From<SudoSetBurnHalfLife> for Call<'a> {
    fn from(value: SudoSetBurnHalfLife) -> Self {
        Self::SudoSetBurnHalfLife(value)
    }
}

impl<'a> From<SudoSetBurnHalfLife> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBurnHalfLife) -> Self {
        Self::AdminUtils(Call::SudoSetBurnHalfLife(value))
    }
}

/// Call `AdminUtils::SudoSetBurnIncreaseMult` (pallet 19, call 90).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetBurnIncreaseMult {
    pub netuid: crate::types::NetUid,
    pub burn_increase_mult: crate::types::SubstrateFixedU128,
}

impl SudoSetBurnIncreaseMult {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 90;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 20;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_59(&self.burn_increase_mult, child, sink)?;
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

impl<'a> From<SudoSetBurnIncreaseMult> for Call<'a> {
    fn from(value: SudoSetBurnIncreaseMult) -> Self {
        Self::SudoSetBurnIncreaseMult(value)
    }
}

impl<'a> From<SudoSetBurnIncreaseMult> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBurnIncreaseMult) -> Self {
        Self::AdminUtils(Call::SudoSetBurnIncreaseMult(value))
    }
}

/// Call `AdminUtils::SudoSetOwnerCutEnabled` (pallet 19, call 92).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetOwnerCutEnabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetOwnerCutEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 92;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetOwnerCutEnabled> for Call<'a> {
    fn from(value: SudoSetOwnerCutEnabled) -> Self {
        Self::SudoSetOwnerCutEnabled(value)
    }
}

impl<'a> From<SudoSetOwnerCutEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetOwnerCutEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetOwnerCutEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetOwnerCutAutoLockEnabled` (pallet 19, call 95).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetOwnerCutAutoLockEnabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetOwnerCutAutoLockEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 95;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetOwnerCutAutoLockEnabled> for Call<'a> {
    fn from(value: SudoSetOwnerCutAutoLockEnabled) -> Self {
        Self::SudoSetOwnerCutAutoLockEnabled(value)
    }
}

impl<'a> From<SudoSetOwnerCutAutoLockEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetOwnerCutAutoLockEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetOwnerCutAutoLockEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetEmissionEnabled` (pallet 19, call 94).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetSubnetEmissionEnabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetSubnetEmissionEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 94;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetSubnetEmissionEnabled> for Call<'a> {
    fn from(value: SudoSetSubnetEmissionEnabled) -> Self {
        Self::SudoSetSubnetEmissionEnabled(value)
    }
}

impl<'a> From<SudoSetSubnetEmissionEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetEmissionEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetEmissionEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetCollateralLockShare` (pallet 19, call 98).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCollateralLockShare {
    pub netuid: crate::types::NetUid,
    pub lock_share: u16,
}

impl SudoSetCollateralLockShare {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 98;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_43(&self.lock_share, child, sink)?;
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

impl<'a> From<SudoSetCollateralLockShare> for Call<'a> {
    fn from(value: SudoSetCollateralLockShare) -> Self {
        Self::SudoSetCollateralLockShare(value)
    }
}

impl<'a> From<SudoSetCollateralLockShare> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCollateralLockShare) -> Self {
        Self::AdminUtils(Call::SudoSetCollateralLockShare(value))
    }
}

/// Call `AdminUtils::SudoSetCollateralDrainRatio` (pallet 19, call 99).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCollateralDrainRatio {
    pub netuid: crate::types::NetUid,
    pub drain_ratio: crate::types::SubstrateFixedU128,
}

impl SudoSetCollateralDrainRatio {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 99;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 20;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_59(&self.drain_ratio, child, sink)?;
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

impl<'a> From<SudoSetCollateralDrainRatio> for Call<'a> {
    fn from(value: SudoSetCollateralDrainRatio) -> Self {
        Self::SudoSetCollateralDrainRatio(value)
    }
}

impl<'a> From<SudoSetCollateralDrainRatio> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCollateralDrainRatio) -> Self {
        Self::AdminUtils(Call::SudoSetCollateralDrainRatio(value))
    }
}

/// Call `AdminUtils::SudoSetBasketMinTradeTao` (pallet 19, call 113).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketMinTradeTao {
    pub min_trade_rao: u64,
}

impl SudoSetBasketMinTradeTao {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 113;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.min_trade_rao, child, sink)?;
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

impl<'a> From<SudoSetBasketMinTradeTao> for Call<'a> {
    fn from(value: SudoSetBasketMinTradeTao) -> Self {
        Self::SudoSetBasketMinTradeTao(value)
    }
}

impl<'a> From<SudoSetBasketMinTradeTao> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketMinTradeTao) -> Self {
        Self::AdminUtils(Call::SudoSetBasketMinTradeTao(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetEmissionWeights` (pallet 19, call 114).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetSubnetEmissionWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub uids: &'a [u16],
    pub values: &'a [u64],
}

impl<'a> SudoSetSubnetEmissionWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 114;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_186(&self.uids, child, sink)?;
        crate::codec::encode::encode_type_74(&self.values, child, sink)?;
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

impl<'a> From<SudoSetSubnetEmissionWeights<'a>> for Call<'a> {
    fn from(value: SudoSetSubnetEmissionWeights<'a>) -> Self {
        Self::SudoSetSubnetEmissionWeights(value)
    }
}

impl<'a> From<SudoSetSubnetEmissionWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetEmissionWeights<'a>) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetEmissionWeights(value))
    }
}

/// Call `AdminUtils::SudoSetBasketConcentrationCap` (pallet 19, call 105).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketConcentrationCap {
    pub cap: u16,
}

impl SudoSetBasketConcentrationCap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 105;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.cap, child, sink)?;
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

impl<'a> From<SudoSetBasketConcentrationCap> for Call<'a> {
    fn from(value: SudoSetBasketConcentrationCap) -> Self {
        Self::SudoSetBasketConcentrationCap(value)
    }
}

impl<'a> From<SudoSetBasketConcentrationCap> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketConcentrationCap) -> Self {
        Self::AdminUtils(Call::SudoSetBasketConcentrationCap(value))
    }
}

/// Call `AdminUtils::SudoSetBasketTradingEnabled` (pallet 19, call 106).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketTradingEnabled {
    pub enabled: bool,
}

impl SudoSetBasketTradingEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 106;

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

impl<'a> From<SudoSetBasketTradingEnabled> for Call<'a> {
    fn from(value: SudoSetBasketTradingEnabled) -> Self {
        Self::SudoSetBasketTradingEnabled(value)
    }
}

impl<'a> From<SudoSetBasketTradingEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketTradingEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetBasketTradingEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetBasketTradingFrozen` (pallet 19, call 107).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketTradingFrozen {
    pub hotkey: crate::types::AccountId32,
    pub frozen: bool,
}

impl SudoSetBasketTradingFrozen {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 107;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 35;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_10(&self.frozen, child, sink)?;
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

impl<'a> From<SudoSetBasketTradingFrozen> for Call<'a> {
    fn from(value: SudoSetBasketTradingFrozen) -> Self {
        Self::SudoSetBasketTradingFrozen(value)
    }
}

impl<'a> From<SudoSetBasketTradingFrozen> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketTradingFrozen) -> Self {
        Self::AdminUtils(Call::SudoSetBasketTradingFrozen(value))
    }
}

/// Call `AdminUtils::SudoSetBasketDailyTurnoverCap` (pallet 19, call 108).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketDailyTurnoverCap {
    pub cap: u16,
}

impl SudoSetBasketDailyTurnoverCap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 108;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.cap, child, sink)?;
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

impl<'a> From<SudoSetBasketDailyTurnoverCap> for Call<'a> {
    fn from(value: SudoSetBasketDailyTurnoverCap) -> Self {
        Self::SudoSetBasketDailyTurnoverCap(value)
    }
}

impl<'a> From<SudoSetBasketDailyTurnoverCap> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketDailyTurnoverCap) -> Self {
        Self::AdminUtils(Call::SudoSetBasketDailyTurnoverCap(value))
    }
}

/// Call `AdminUtils::SudoSetBasketLiquidityCap` (pallet 19, call 109).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketLiquidityCap {
    pub cap: u16,
}

impl SudoSetBasketLiquidityCap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 109;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.cap, child, sink)?;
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

impl<'a> From<SudoSetBasketLiquidityCap> for Call<'a> {
    fn from(value: SudoSetBasketLiquidityCap) -> Self {
        Self::SudoSetBasketLiquidityCap(value)
    }
}

impl<'a> From<SudoSetBasketLiquidityCap> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketLiquidityCap) -> Self {
        Self::AdminUtils(Call::SudoSetBasketLiquidityCap(value))
    }
}

/// Call `AdminUtils::SudoSetBasketClaimDust` (pallet 19, call 110).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketClaimDust {
    pub row_cap_rao: u64,
    pub row_bps: u16,
    pub slice_rao: u64,
    pub forfeit_cap_rao: u64,
}

impl SudoSetBasketClaimDust {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 110;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 28;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.row_cap_rao, child, sink)?;
        crate::codec::encode::encode_type_43(&self.row_bps, child, sink)?;
        crate::codec::encode::encode_type_7(&self.slice_rao, child, sink)?;
        crate::codec::encode::encode_type_7(&self.forfeit_cap_rao, child, sink)?;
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

impl<'a> From<SudoSetBasketClaimDust> for Call<'a> {
    fn from(value: SudoSetBasketClaimDust) -> Self {
        Self::SudoSetBasketClaimDust(value)
    }
}

impl<'a> From<SudoSetBasketClaimDust> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketClaimDust) -> Self {
        Self::AdminUtils(Call::SudoSetBasketClaimDust(value))
    }
}

/// Call `AdminUtils::SudoSetHashedAccountsEnabled` (pallet 19, call 115).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetHashedAccountsEnabled {
    pub enabled: bool,
}

impl SudoSetHashedAccountsEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 115;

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

impl<'a> From<SudoSetHashedAccountsEnabled> for Call<'a> {
    fn from(value: SudoSetHashedAccountsEnabled) -> Self {
        Self::SudoSetHashedAccountsEnabled(value)
    }
}

impl<'a> From<SudoSetHashedAccountsEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetHashedAccountsEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetHashedAccountsEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetMaxEpochsPerBlock` (pallet 19, call 96).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetMaxEpochsPerBlock {
    pub max_epochs_per_block: u8,
}

impl SudoSetMaxEpochsPerBlock {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 96;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_2(&self.max_epochs_per_block, child, sink)?;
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

impl<'a> From<SudoSetMaxEpochsPerBlock> for Call<'a> {
    fn from(value: SudoSetMaxEpochsPerBlock) -> Self {
        Self::SudoSetMaxEpochsPerBlock(value)
    }
}

impl<'a> From<SudoSetMaxEpochsPerBlock> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxEpochsPerBlock) -> Self {
        Self::AdminUtils(Call::SudoSetMaxEpochsPerBlock(value))
    }
}

/// Call `AdminUtils::SudoSetTaoUsdPriceOracle` (pallet 19, call 116).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTaoUsdPriceOracle {
    pub oracle: Option<crate::types::AccountId32>,
}

impl SudoSetTaoUsdPriceOracle {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 116;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_81(&self.oracle, child, sink)?;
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

impl<'a> From<SudoSetTaoUsdPriceOracle> for Call<'a> {
    fn from(value: SudoSetTaoUsdPriceOracle) -> Self {
        Self::SudoSetTaoUsdPriceOracle(value)
    }
}

impl<'a> From<SudoSetTaoUsdPriceOracle> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTaoUsdPriceOracle) -> Self {
        Self::AdminUtils(Call::SudoSetTaoUsdPriceOracle(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetGammaEnabled` (pallet 19, call 117).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetSubnetGammaEnabled {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SudoSetSubnetGammaEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 117;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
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

impl<'a> From<SudoSetSubnetGammaEnabled> for Call<'a> {
    fn from(value: SudoSetSubnetGammaEnabled) -> Self {
        Self::SudoSetSubnetGammaEnabled(value)
    }
}

impl<'a> From<SudoSetSubnetGammaEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetGammaEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetGammaEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetGammaEnabled` (pallet 19, call 118).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetGammaEnabled {
    pub enabled: bool,
}

impl SudoSetGammaEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 118;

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

impl<'a> From<SudoSetGammaEnabled> for Call<'a> {
    fn from(value: SudoSetGammaEnabled) -> Self {
        Self::SudoSetGammaEnabled(value)
    }
}

impl<'a> From<SudoSetGammaEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetGammaEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetGammaEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetHashedAccountRegistrationDeposit` (pallet 19, call 119).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetHashedAccountRegistrationDeposit {
    pub value: crate::types::TaoBalance,
}

impl SudoSetHashedAccountRegistrationDeposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 119;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_6(&self.value, child, sink)?;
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

impl<'a> From<SudoSetHashedAccountRegistrationDeposit> for Call<'a> {
    fn from(value: SudoSetHashedAccountRegistrationDeposit) -> Self {
        Self::SudoSetHashedAccountRegistrationDeposit(value)
    }
}

impl<'a> From<SudoSetHashedAccountRegistrationDeposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetHashedAccountRegistrationDeposit) -> Self {
        Self::AdminUtils(Call::SudoSetHashedAccountRegistrationDeposit(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetEmissionWeightsV2` (pallet 19, call 120).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetSubnetEmissionWeightsV2<'a> {
    pub netuid: crate::types::NetUid,
    pub split: &'a [(crate::types::EmissionSlot, u64)],
}

impl<'a> SudoSetSubnetEmissionWeightsV2<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 120;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_359(&self.split, child, sink)?;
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

impl<'a> From<SudoSetSubnetEmissionWeightsV2<'a>> for Call<'a> {
    fn from(value: SudoSetSubnetEmissionWeightsV2<'a>) -> Self {
        Self::SudoSetSubnetEmissionWeightsV2(value)
    }
}

impl<'a> From<SudoSetSubnetEmissionWeightsV2<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetEmissionWeightsV2<'a>) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetEmissionWeightsV2(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetGammaEmissionWhitelisted` (pallet 19, call 121).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetSubnetGammaEmissionWhitelisted {
    pub netuid: crate::types::NetUid,
    pub whitelisted: bool,
}

impl SudoSetSubnetGammaEmissionWhitelisted {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 121;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_10(&self.whitelisted, child, sink)?;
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

impl<'a> From<SudoSetSubnetGammaEmissionWhitelisted> for Call<'a> {
    fn from(value: SudoSetSubnetGammaEmissionWhitelisted) -> Self {
        Self::SudoSetSubnetGammaEmissionWhitelisted(value)
    }
}

impl<'a> From<SudoSetSubnetGammaEmissionWhitelisted> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetGammaEmissionWhitelisted) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetGammaEmissionWhitelisted(value))
    }
}

/// Call `AdminUtils::SudoSetMaxTimelockedCommitsPerHotkey` (pallet 19, call 122).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetMaxTimelockedCommitsPerHotkey {
    pub netuid: crate::types::NetUid,
    pub max_commits: u8,
}

impl SudoSetMaxTimelockedCommitsPerHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 122;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_2(&self.max_commits, child, sink)?;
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

impl<'a> From<SudoSetMaxTimelockedCommitsPerHotkey> for Call<'a> {
    fn from(value: SudoSetMaxTimelockedCommitsPerHotkey) -> Self {
        Self::SudoSetMaxTimelockedCommitsPerHotkey(value)
    }
}

impl<'a> From<SudoSetMaxTimelockedCommitsPerHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxTimelockedCommitsPerHotkey) -> Self {
        Self::AdminUtils(Call::SudoSetMaxTimelockedCommitsPerHotkey(value))
    }
}

/// Call `AdminUtils::SudoSetBasketTradeMaxSlippageBps` (pallet 19, call 128).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketTradeMaxSlippageBps {
    pub bps: u16,
}

impl SudoSetBasketTradeMaxSlippageBps {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 128;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.bps, child, sink)?;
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

impl<'a> From<SudoSetBasketTradeMaxSlippageBps> for Call<'a> {
    fn from(value: SudoSetBasketTradeMaxSlippageBps) -> Self {
        Self::SudoSetBasketTradeMaxSlippageBps(value)
    }
}

impl<'a> From<SudoSetBasketTradeMaxSlippageBps> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketTradeMaxSlippageBps) -> Self {
        Self::AdminUtils(Call::SudoSetBasketTradeMaxSlippageBps(value))
    }
}

/// Call `AdminUtils::SudoSetBasketTradeRefillBlocks` (pallet 19, call 129).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetBasketTradeRefillBlocks {
    pub blocks: u64,
}

impl SudoSetBasketTradeRefillBlocks {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 129;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.blocks, child, sink)?;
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

impl<'a> From<SudoSetBasketTradeRefillBlocks> for Call<'a> {
    fn from(value: SudoSetBasketTradeRefillBlocks) -> Self {
        Self::SudoSetBasketTradeRefillBlocks(value)
    }
}

impl<'a> From<SudoSetBasketTradeRefillBlocks> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketTradeRefillBlocks) -> Self {
        Self::AdminUtils(Call::SudoSetBasketTradeRefillBlocks(value))
    }
}

/// Call `AdminUtils::SudoSetBasketTradePriceReference` (pallet 19, call 130).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetBasketTradePriceReference {
    pub reference: crate::types::BasketTradePriceReference,
}

impl SudoSetBasketTradePriceReference {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 130;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_98(&self.reference, child, sink)?;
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

impl<'a> From<SudoSetBasketTradePriceReference> for Call<'a> {
    fn from(value: SudoSetBasketTradePriceReference) -> Self {
        Self::SudoSetBasketTradePriceReference(value)
    }
}

impl<'a> From<SudoSetBasketTradePriceReference> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetBasketTradePriceReference) -> Self {
        Self::AdminUtils(Call::SudoSetBasketTradePriceReference(value))
    }
}

/// Call `AdminUtils::SudoSetCommitBurnEnabled` (pallet 19, call 123).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCommitBurnEnabled {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub channel: u8,
    pub enabled: bool,
}

impl SudoSetCommitBurnEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 123;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_2(&self.channel, child, sink)?;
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

impl<'a> From<SudoSetCommitBurnEnabled> for Call<'a> {
    fn from(value: SudoSetCommitBurnEnabled) -> Self {
        Self::SudoSetCommitBurnEnabled(value)
    }
}

impl<'a> From<SudoSetCommitBurnEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitBurnEnabled) -> Self {
        Self::AdminUtils(Call::SudoSetCommitBurnEnabled(value))
    }
}

/// Call `AdminUtils::SudoSetCommitBurnMin` (pallet 19, call 124).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCommitBurnMin {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub channel: u8,
    pub value: crate::types::TaoBalance,
}

impl SudoSetCommitBurnMin {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 124;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 14;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_2(&self.channel, child, sink)?;
        crate::codec::encode::encode_type_6(&self.value, child, sink)?;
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

impl<'a> From<SudoSetCommitBurnMin> for Call<'a> {
    fn from(value: SudoSetCommitBurnMin) -> Self {
        Self::SudoSetCommitBurnMin(value)
    }
}

impl<'a> From<SudoSetCommitBurnMin> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitBurnMin) -> Self {
        Self::AdminUtils(Call::SudoSetCommitBurnMin(value))
    }
}

/// Call `AdminUtils::SudoSetCommitBurnMax` (pallet 19, call 125).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCommitBurnMax {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub channel: u8,
    pub value: crate::types::TaoBalance,
}

impl SudoSetCommitBurnMax {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 125;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 14;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_2(&self.channel, child, sink)?;
        crate::codec::encode::encode_type_6(&self.value, child, sink)?;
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

impl<'a> From<SudoSetCommitBurnMax> for Call<'a> {
    fn from(value: SudoSetCommitBurnMax) -> Self {
        Self::SudoSetCommitBurnMax(value)
    }
}

impl<'a> From<SudoSetCommitBurnMax> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitBurnMax) -> Self {
        Self::AdminUtils(Call::SudoSetCommitBurnMax(value))
    }
}

/// Call `AdminUtils::SudoSetCommitBurnHalfLife` (pallet 19, call 126).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCommitBurnHalfLife {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub channel: u8,
    pub value: u16,
}

impl SudoSetCommitBurnHalfLife {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 126;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_2(&self.channel, child, sink)?;
        crate::codec::encode::encode_type_43(&self.value, child, sink)?;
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

impl<'a> From<SudoSetCommitBurnHalfLife> for Call<'a> {
    fn from(value: SudoSetCommitBurnHalfLife) -> Self {
        Self::SudoSetCommitBurnHalfLife(value)
    }
}

impl<'a> From<SudoSetCommitBurnHalfLife> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitBurnHalfLife) -> Self {
        Self::AdminUtils(Call::SudoSetCommitBurnHalfLife(value))
    }
}

/// Call `AdminUtils::SudoSetCommitBurnIncreaseMult` (pallet 19, call 127).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetCommitBurnIncreaseMult {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub channel: u8,
    pub value: crate::types::SubstrateFixedU128,
}

impl SudoSetCommitBurnIncreaseMult {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 127;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 22;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_2(&self.channel, child, sink)?;
        crate::codec::encode::encode_type_59(&self.value, child, sink)?;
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

impl<'a> From<SudoSetCommitBurnIncreaseMult> for Call<'a> {
    fn from(value: SudoSetCommitBurnIncreaseMult) -> Self {
        Self::SudoSetCommitBurnIncreaseMult(value)
    }
}

impl<'a> From<SudoSetCommitBurnIncreaseMult> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetCommitBurnIncreaseMult) -> Self {
        Self::AdminUtils(Call::SudoSetCommitBurnIncreaseMult(value))
    }
}

/// Call `AdminUtils::SudoSetSubnetEmissionWeightsRateLimit` (pallet 19, call 131).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetSubnetEmissionWeightsRateLimit {
    pub rate_limit: u64,
}

impl SudoSetSubnetEmissionWeightsRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 131;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.rate_limit, child, sink)?;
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

impl<'a> From<SudoSetSubnetEmissionWeightsRateLimit> for Call<'a> {
    fn from(value: SudoSetSubnetEmissionWeightsRateLimit) -> Self {
        Self::SudoSetSubnetEmissionWeightsRateLimit(value)
    }
}

impl<'a> From<SudoSetSubnetEmissionWeightsRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetSubnetEmissionWeightsRateLimit) -> Self {
        Self::AdminUtils(Call::SudoSetSubnetEmissionWeightsRateLimit(value))
    }
}

/// Call `AdminUtils::RegisterPqAuthority` (pallet 19, call 132).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterPqAuthority<'a> {
    pub account: crate::types::AccountId32,
    pub aura: crate::types::PqAuthorityId<'a>,
    pub aura_pop: &'a [u8],
    pub grandpa: crate::types::PqAuthorityId<'a>,
    pub grandpa_pop: &'a [u8],
}

impl<'a> RegisterPqAuthority<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 132;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.account, child, sink)?;
        crate::codec::encode::encode_type_36(&self.aura, child, sink)?;
        crate::codec::encode::encode_type_363(&self.aura_pop, child, sink)?;
        crate::codec::encode::encode_type_36(&self.grandpa, child, sink)?;
        crate::codec::encode::encode_type_363(&self.grandpa_pop, child, sink)?;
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

impl<'a> From<RegisterPqAuthority<'a>> for Call<'a> {
    fn from(value: RegisterPqAuthority<'a>) -> Self {
        Self::RegisterPqAuthority(value)
    }
}

impl<'a> From<RegisterPqAuthority<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RegisterPqAuthority<'a>) -> Self {
        Self::AdminUtils(Call::RegisterPqAuthority(value))
    }
}

/// Call `AdminUtils::ActivatePqConsensus` (pallet 19, call 133).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ActivatePqConsensus<'a> {
    pub aura_from_slot: crate::types::Slot,
    pub grandpa_change_delay: u32,
    pub expected_authorities: &'a [(
        crate::types::AccountId32,
        crate::types::PqAuthorityId<'a>,
        crate::types::PqAuthorityId<'a>,
    )],
}

impl<'a> ActivatePqConsensus<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 133;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_99(&self.aura_from_slot, child, sink)?;
        crate::codec::encode::encode_type_4(&self.grandpa_change_delay, child, sink)?;
        crate::codec::encode::encode_type_364(&self.expected_authorities, child, sink)?;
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

impl<'a> From<ActivatePqConsensus<'a>> for Call<'a> {
    fn from(value: ActivatePqConsensus<'a>) -> Self {
        Self::ActivatePqConsensus(value)
    }
}

impl<'a> From<ActivatePqConsensus<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ActivatePqConsensus<'a>) -> Self {
        Self::AdminUtils(Call::ActivatePqConsensus(value))
    }
}

/// Call `AdminUtils::CancelPqConsensusActivation` (pallet 19, call 134).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CancelPqConsensusActivation;

impl CancelPqConsensusActivation {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 134;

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

impl<'a> From<CancelPqConsensusActivation> for Call<'a> {
    fn from(value: CancelPqConsensusActivation) -> Self {
        Self::CancelPqConsensusActivation(value)
    }
}

impl<'a> From<CancelPqConsensusActivation> for crate::calls::RuntimeCall<'a> {
    fn from(value: CancelPqConsensusActivation) -> Self {
        Self::AdminUtils(Call::CancelPqConsensusActivation(value))
    }
}

/// Call `AdminUtils::ForceActivatePqConsensus` (pallet 19, call 135).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForceActivatePqConsensus<'a> {
    pub aura_from_slot: crate::types::Slot,
    pub grandpa_change_delay: u32,
    pub median_last_finalized: u32,
    pub expected_authorities: &'a [(
        crate::types::AccountId32,
        crate::types::PqAuthorityId<'a>,
        crate::types::PqAuthorityId<'a>,
    )],
}

impl<'a> ForceActivatePqConsensus<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 135;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_99(&self.aura_from_slot, child, sink)?;
        crate::codec::encode::encode_type_4(&self.grandpa_change_delay, child, sink)?;
        crate::codec::encode::encode_type_4(&self.median_last_finalized, child, sink)?;
        crate::codec::encode::encode_type_364(&self.expected_authorities, child, sink)?;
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

impl<'a> From<ForceActivatePqConsensus<'a>> for Call<'a> {
    fn from(value: ForceActivatePqConsensus<'a>) -> Self {
        Self::ForceActivatePqConsensus(value)
    }
}

impl<'a> From<ForceActivatePqConsensus<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceActivatePqConsensus<'a>) -> Self {
        Self::AdminUtils(Call::ForceActivatePqConsensus(value))
    }
}

/// Call `AdminUtils::ClearPqAuthorityRegistrations` (pallet 19, call 136).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClearPqAuthorityRegistrations;

impl ClearPqAuthorityRegistrations {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 136;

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

impl<'a> From<ClearPqAuthorityRegistrations> for Call<'a> {
    fn from(value: ClearPqAuthorityRegistrations) -> Self {
        Self::ClearPqAuthorityRegistrations(value)
    }
}

impl<'a> From<ClearPqAuthorityRegistrations> for crate::calls::RuntimeCall<'a> {
    fn from(value: ClearPqAuthorityRegistrations) -> Self {
        Self::AdminUtils(Call::ClearPqAuthorityRegistrations(value))
    }
}

/// Call `AdminUtils::RemovePqAuthority` (pallet 19, call 137).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemovePqAuthority<'a> {
    pub aura: crate::types::PqAuthorityId<'a>,
}

impl<'a> RemovePqAuthority<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 137;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_36(&self.aura, child, sink)?;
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

impl<'a> From<RemovePqAuthority<'a>> for Call<'a> {
    fn from(value: RemovePqAuthority<'a>) -> Self {
        Self::RemovePqAuthority(value)
    }
}

impl<'a> From<RemovePqAuthority<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemovePqAuthority<'a>) -> Self {
        Self::AdminUtils(Call::RemovePqAuthority(value))
    }
}

/// Call `AdminUtils::SudoSetPoolLiquidityTaxBps` (pallet 19, call 140).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetPoolLiquidityTaxBps {
    pub bps: u16,
}

impl SudoSetPoolLiquidityTaxBps {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 140;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.bps, child, sink)?;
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

impl<'a> From<SudoSetPoolLiquidityTaxBps> for Call<'a> {
    fn from(value: SudoSetPoolLiquidityTaxBps) -> Self {
        Self::SudoSetPoolLiquidityTaxBps(value)
    }
}

impl<'a> From<SudoSetPoolLiquidityTaxBps> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetPoolLiquidityTaxBps) -> Self {
        Self::AdminUtils(Call::SudoSetPoolLiquidityTaxBps(value))
    }
}

/// Call `AdminUtils::SudoSetStakerYieldHalfLifeBlocks` (pallet 19, call 141).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetStakerYieldHalfLifeBlocks {
    pub blocks: u64,
}

impl SudoSetStakerYieldHalfLifeBlocks {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 141;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.blocks, child, sink)?;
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

impl<'a> From<SudoSetStakerYieldHalfLifeBlocks> for Call<'a> {
    fn from(value: SudoSetStakerYieldHalfLifeBlocks) -> Self {
        Self::SudoSetStakerYieldHalfLifeBlocks(value)
    }
}

impl<'a> From<SudoSetStakerYieldHalfLifeBlocks> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetStakerYieldHalfLifeBlocks) -> Self {
        Self::AdminUtils(Call::SudoSetStakerYieldHalfLifeBlocks(value))
    }
}

/// Call `AdminUtils::SudoSetTaoRemovalMode` (pallet 19, call 142).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetTaoRemovalMode {
    pub mode: crate::types::TaoRemovalMode,
}

impl SudoSetTaoRemovalMode {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 142;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_82(&self.mode, child, sink)?;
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

impl<'a> From<SudoSetTaoRemovalMode> for Call<'a> {
    fn from(value: SudoSetTaoRemovalMode) -> Self {
        Self::SudoSetTaoRemovalMode(value)
    }
}

impl<'a> From<SudoSetTaoRemovalMode> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTaoRemovalMode) -> Self {
        Self::AdminUtils(Call::SudoSetTaoRemovalMode(value))
    }
}

/// Call `AdminUtils::SudoSetWeightFee` (pallet 19, call 157).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetWeightFee {
    pub parts: u32,
}

impl SudoSetWeightFee {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 157;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.parts, child, sink)?;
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

impl<'a> From<SudoSetWeightFee> for Call<'a> {
    fn from(value: SudoSetWeightFee) -> Self {
        Self::SudoSetWeightFee(value)
    }
}

impl<'a> From<SudoSetWeightFee> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetWeightFee) -> Self {
        Self::AdminUtils(Call::SudoSetWeightFee(value))
    }
}

/// Call `AdminUtils::SudoSetLengthFee` (pallet 19, call 158).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetLengthFee {
    pub parts: u32,
}

impl SudoSetLengthFee {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 158;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.parts, child, sink)?;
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

impl<'a> From<SudoSetLengthFee> for Call<'a> {
    fn from(value: SudoSetLengthFee) -> Self {
        Self::SudoSetLengthFee(value)
    }
}

impl<'a> From<SudoSetLengthFee> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetLengthFee) -> Self {
        Self::AdminUtils(Call::SudoSetLengthFee(value))
    }
}

/// Call `AdminUtils::SudoSetMinimumFeeMultiplier` (pallet 19, call 160).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetMinimumFeeMultiplier {
    pub multiplier: crate::types::FixedPointFixedU128,
}

impl SudoSetMinimumFeeMultiplier {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 160;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 18;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_367(&self.multiplier, child, sink)?;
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

impl<'a> From<SudoSetMinimumFeeMultiplier> for Call<'a> {
    fn from(value: SudoSetMinimumFeeMultiplier) -> Self {
        Self::SudoSetMinimumFeeMultiplier(value)
    }
}

impl<'a> From<SudoSetMinimumFeeMultiplier> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinimumFeeMultiplier) -> Self {
        Self::AdminUtils(Call::SudoSetMinimumFeeMultiplier(value))
    }
}

/// Call `AdminUtils::SudoSetDefaultSwapFeeRate` (pallet 19, call 161).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetDefaultSwapFeeRate {
    pub rate: u16,
}

impl SudoSetDefaultSwapFeeRate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 161;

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

impl<'a> From<SudoSetDefaultSwapFeeRate> for Call<'a> {
    fn from(value: SudoSetDefaultSwapFeeRate) -> Self {
        Self::SudoSetDefaultSwapFeeRate(value)
    }
}

impl<'a> From<SudoSetDefaultSwapFeeRate> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetDefaultSwapFeeRate) -> Self {
        Self::AdminUtils(Call::SudoSetDefaultSwapFeeRate(value))
    }
}

/// Call `AdminUtils::SudoSetColdkeySwapCost` (pallet 19, call 162).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetColdkeySwapCost {
    pub cost: crate::types::TaoBalance,
}

impl SudoSetColdkeySwapCost {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 162;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_6(&self.cost, child, sink)?;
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

impl<'a> From<SudoSetColdkeySwapCost> for Call<'a> {
    fn from(value: SudoSetColdkeySwapCost) -> Self {
        Self::SudoSetColdkeySwapCost(value)
    }
}

impl<'a> From<SudoSetColdkeySwapCost> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetColdkeySwapCost) -> Self {
        Self::AdminUtils(Call::SudoSetColdkeySwapCost(value))
    }
}

/// Call `AdminUtils::SudoSetHotkeySwapCost` (pallet 19, call 163).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetHotkeySwapCost {
    pub cost: crate::types::TaoBalance,
}

impl SudoSetHotkeySwapCost {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 19;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 163;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_6(&self.cost, child, sink)?;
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

impl<'a> From<SudoSetHotkeySwapCost> for Call<'a> {
    fn from(value: SudoSetHotkeySwapCost) -> Self {
        Self::SudoSetHotkeySwapCost(value)
    }
}

impl<'a> From<SudoSetHotkeySwapCost> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetHotkeySwapCost) -> Self {
        Self::AdminUtils(Call::SudoSetHotkeySwapCost(value))
    }
}

/// All calls of pallet `AdminUtils`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    SwapLegacyAuthorities(SwapLegacyAuthorities<'a>),
    ScheduleLegacyGrandpaChange(ScheduleLegacyGrandpaChange<'a>),
    SwapAuthorities(SwapAuthorities<'a>),
    SudoSetDefaultTake(SudoSetDefaultTake),
    SudoSetTxRateLimit(SudoSetTxRateLimit),
    SudoSetServingRateLimit(SudoSetServingRateLimit),
    SudoSetMinDifficulty(SudoSetMinDifficulty),
    SudoSetMaxDifficulty(SudoSetMaxDifficulty),
    SudoSetWeightsVersionKey(SudoSetWeightsVersionKey),
    SudoSetWeightsSetRateLimit(SudoSetWeightsSetRateLimit),
    SudoSetAdjustmentInterval(SudoSetAdjustmentInterval),
    SudoSetAdjustmentAlpha(SudoSetAdjustmentAlpha),
    SudoSetImmunityPeriod(SudoSetImmunityPeriod),
    SudoSetMinAllowedWeights(SudoSetMinAllowedWeights),
    SudoSetMaxAllowedUids(SudoSetMaxAllowedUids),
    SudoSetKappa(SudoSetKappa),
    SudoSetRho(SudoSetRho),
    SudoSetActivityCutoff(SudoSetActivityCutoff),
    SudoSetActivityCutoffFactor(SudoSetActivityCutoffFactor),
    SudoSetNetworkRegistrationAllowed(SudoSetNetworkRegistrationAllowed),
    SudoSetNetworkPowRegistrationAllowed(SudoSetNetworkPowRegistrationAllowed),
    SudoSetTargetRegistrationsPerInterval(SudoSetTargetRegistrationsPerInterval),
    SudoSetMinBurn(SudoSetMinBurn),
    SudoSetMaxBurn(SudoSetMaxBurn),
    SudoSetDifficulty(SudoSetDifficulty),
    SudoSetMaxAllowedValidators(SudoSetMaxAllowedValidators),
    SudoSetBondsMovingAverage(SudoSetBondsMovingAverage),
    SudoSetBondsPenalty(SudoSetBondsPenalty),
    SudoSetMaxRegistrationsPerBlock(SudoSetMaxRegistrationsPerBlock),
    SudoSetSubnetOwnerCut(SudoSetSubnetOwnerCut),
    SudoSetNetworkRateLimit(SudoSetNetworkRateLimit),
    SudoSetTempo(SudoSetTempo),
    SudoSetTotalIssuance(SudoSetTotalIssuance),
    SudoSetNetworkImmunityPeriod(SudoSetNetworkImmunityPeriod),
    SudoSetNetworkMinLockCost(SudoSetNetworkMinLockCost),
    SudoSetSubnetLimit(SudoSetSubnetLimit),
    SudoSetLockReductionInterval(SudoSetLockReductionInterval),
    SudoSetRaoRecycled(SudoSetRaoRecycled),
    SudoSetStakeThreshold(SudoSetStakeThreshold),
    SudoSetNominatorMinRequiredStake(SudoSetNominatorMinRequiredStake),
    SudoSetTxDelegateTakeRateLimit(SudoSetTxDelegateTakeRateLimit),
    SudoSetMinDelegateTake(SudoSetMinDelegateTake),
    SudoSetMinChildkeyTakePerSubnet(SudoSetMinChildkeyTakePerSubnet),
    SudoSetCommitRevealWeightsEnabled(SudoSetCommitRevealWeightsEnabled),
    SudoSetLiquidAlphaEnabled(SudoSetLiquidAlphaEnabled),
    SudoSetAlphaValues(SudoSetAlphaValues),
    SudoSetLiquidAlphaConsensusMode(SudoSetLiquidAlphaConsensusMode),
    SudoSetEpochConsensus(SudoSetEpochConsensus),
    SudoSetDissolveNetworkScheduleDuration(SudoSetDissolveNetworkScheduleDuration),
    SudoSetCommitRevealWeightsInterval(SudoSetCommitRevealWeightsInterval),
    SudoSetEvmChainId(SudoSetEvmChainId),
    ScheduleGrandpaChange(ScheduleGrandpaChange<'a>),
    SudoSetToggleTransfer(SudoSetToggleTransfer),
    SudoSetRecycleOrBurn(SudoSetRecycleOrBurn),
    SudoToggleEvmPrecompile(SudoToggleEvmPrecompile),
    SudoSetSubnetMovingAlpha(SudoSetSubnetMovingAlpha),
    SudoSetEmaPriceHalvingPeriod(SudoSetEmaPriceHalvingPeriod),
    SudoSetAlphaSigmoidSteepness(SudoSetAlphaSigmoidSteepness),
    SudoSetYuma3Enabled(SudoSetYuma3Enabled),
    SudoSetBondsResetEnabled(SudoSetBondsResetEnabled),
    SudoSetSnOwnerHotkey(SudoSetSnOwnerHotkey),
    SudoSetSubtokenEnabled(SudoSetSubtokenEnabled),
    SudoSetCommitRevealVersion(SudoSetCommitRevealVersion),
    SudoSetOwnerImmuneNeuronLimit(SudoSetOwnerImmuneNeuronLimit),
    SudoSetCkBurn(SudoSetCkBurn),
    SudoSetAdminFreezeWindow(SudoSetAdminFreezeWindow),
    SudoSetOwnerHparamRateLimit(SudoSetOwnerHparamRateLimit),
    SudoSetMechanismCount(SudoSetMechanismCount),
    SudoSetMechanismEmissionSplit(SudoSetMechanismEmissionSplit<'a>),
    SudoTrimToMaxAllowedUids(SudoTrimToMaxAllowedUids),
    SudoTrimNullUidsBatch(SudoTrimNullUidsBatch),
    SudoSetMinAllowedUids(SudoSetMinAllowedUids),
    SudoSetTaoFlowCutoff(SudoSetTaoFlowCutoff),
    SudoSetTaoFlowNormalizationExponent(SudoSetTaoFlowNormalizationExponent),
    SudoSetEmissionBarQuantile(SudoSetEmissionBarQuantile),
    SudoSetEmissionBarRank(SudoSetEmissionBarRank),
    SudoEnableFlowGate(SudoEnableFlowGate),
    SudoSetFlowDecayRate(SudoSetFlowDecayRate),
    SudoSetFlowMaturityRate(SudoSetFlowMaturityRate),
    SudoSetFlowCoverCapBps(SudoSetFlowCoverCapBps),
    SudoSetFlowShortMinHold(SudoSetFlowShortMinHold),
    SudoSetFlowPendingCoverBps(SudoSetFlowPendingCoverBps),
    SudoSetFlowBurnBonusBps(SudoSetFlowBurnBonusBps),
    SudoSetFlowGateTemperature(SudoSetFlowGateTemperature),
    SudoSetFlowPriceMaturityLambda(SudoSetFlowPriceMaturityLambda),
    SudoSetPriceGateEnabled(SudoSetPriceGateEnabled),
    SudoSetFlowLockBonusBps(SudoSetFlowLockBonusBps),
    SudoSetFlowPriceLiquidityK(SudoSetFlowPriceLiquidityK),
    SudoSetEmissionGateExponent(SudoSetEmissionGateExponent),
    SudoSetTaoFlowSmoothingFactor(SudoSetTaoFlowSmoothingFactor),
    SudoSetNetTaoFlowEnabled(SudoSetNetTaoFlowEnabled),
    SudoSetMaxMechanismCount(SudoSetMaxMechanismCount),
    SudoSetMinNonImmuneUids(SudoSetMinNonImmuneUids),
    SudoSetStartCallDelay(SudoSetStartCallDelay),
    SudoSetColdkeySwapAnnouncementDelay(SudoSetColdkeySwapAnnouncementDelay),
    SudoSetColdkeySwapReannouncementDelay(SudoSetColdkeySwapReannouncementDelay),
    SudoSetBurnHalfLife(SudoSetBurnHalfLife),
    SudoSetBurnIncreaseMult(SudoSetBurnIncreaseMult),
    SudoSetOwnerCutEnabled(SudoSetOwnerCutEnabled),
    SudoSetOwnerCutAutoLockEnabled(SudoSetOwnerCutAutoLockEnabled),
    SudoSetSubnetEmissionEnabled(SudoSetSubnetEmissionEnabled),
    SudoSetCollateralLockShare(SudoSetCollateralLockShare),
    SudoSetCollateralDrainRatio(SudoSetCollateralDrainRatio),
    SudoSetBasketMinTradeTao(SudoSetBasketMinTradeTao),
    SudoSetSubnetEmissionWeights(SudoSetSubnetEmissionWeights<'a>),
    SudoSetBasketConcentrationCap(SudoSetBasketConcentrationCap),
    SudoSetBasketTradingEnabled(SudoSetBasketTradingEnabled),
    SudoSetBasketTradingFrozen(SudoSetBasketTradingFrozen),
    SudoSetBasketDailyTurnoverCap(SudoSetBasketDailyTurnoverCap),
    SudoSetBasketLiquidityCap(SudoSetBasketLiquidityCap),
    SudoSetBasketClaimDust(SudoSetBasketClaimDust),
    SudoSetHashedAccountsEnabled(SudoSetHashedAccountsEnabled),
    SudoSetMaxEpochsPerBlock(SudoSetMaxEpochsPerBlock),
    SudoSetTaoUsdPriceOracle(SudoSetTaoUsdPriceOracle),
    SudoSetSubnetGammaEnabled(SudoSetSubnetGammaEnabled),
    SudoSetGammaEnabled(SudoSetGammaEnabled),
    SudoSetHashedAccountRegistrationDeposit(SudoSetHashedAccountRegistrationDeposit),
    SudoSetSubnetEmissionWeightsV2(SudoSetSubnetEmissionWeightsV2<'a>),
    SudoSetSubnetGammaEmissionWhitelisted(SudoSetSubnetGammaEmissionWhitelisted),
    SudoSetMaxTimelockedCommitsPerHotkey(SudoSetMaxTimelockedCommitsPerHotkey),
    SudoSetBasketTradeMaxSlippageBps(SudoSetBasketTradeMaxSlippageBps),
    SudoSetBasketTradeRefillBlocks(SudoSetBasketTradeRefillBlocks),
    SudoSetBasketTradePriceReference(SudoSetBasketTradePriceReference),
    SudoSetCommitBurnEnabled(SudoSetCommitBurnEnabled),
    SudoSetCommitBurnMin(SudoSetCommitBurnMin),
    SudoSetCommitBurnMax(SudoSetCommitBurnMax),
    SudoSetCommitBurnHalfLife(SudoSetCommitBurnHalfLife),
    SudoSetCommitBurnIncreaseMult(SudoSetCommitBurnIncreaseMult),
    SudoSetSubnetEmissionWeightsRateLimit(SudoSetSubnetEmissionWeightsRateLimit),
    RegisterPqAuthority(RegisterPqAuthority<'a>),
    ActivatePqConsensus(ActivatePqConsensus<'a>),
    CancelPqConsensusActivation(CancelPqConsensusActivation),
    ForceActivatePqConsensus(ForceActivatePqConsensus<'a>),
    ClearPqAuthorityRegistrations(ClearPqAuthorityRegistrations),
    RemovePqAuthority(RemovePqAuthority<'a>),
    SudoSetPoolLiquidityTaxBps(SudoSetPoolLiquidityTaxBps),
    SudoSetStakerYieldHalfLifeBlocks(SudoSetStakerYieldHalfLifeBlocks),
    SudoSetTaoRemovalMode(SudoSetTaoRemovalMode),
    SudoSetWeightFee(SudoSetWeightFee),
    SudoSetLengthFee(SudoSetLengthFee),
    SudoSetMinimumFeeMultiplier(SudoSetMinimumFeeMultiplier),
    SudoSetDefaultSwapFeeRate(SudoSetDefaultSwapFeeRate),
    SudoSetColdkeySwapCost(SudoSetColdkeySwapCost),
    SudoSetHotkeySwapCost(SudoSetHotkeySwapCost),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::AdminUtils(value)
    }
}
