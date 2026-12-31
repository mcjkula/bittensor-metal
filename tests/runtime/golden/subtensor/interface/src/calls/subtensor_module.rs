//! Call encoders for pallet `SubtensorModule` (index 7).

/// Call `SubtensorModule::SetWeights` (pallet 7, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub dests: &'a [u16],
    pub weights: &'a [u16],
    pub version_key: u64,
}

impl<'a> SetWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_186(&self.dests, child, sink)?;
        crate::codec::encode::encode_type_186(&self.weights, child, sink)?;
        crate::codec::encode::encode_type_7(&self.version_key, child, sink)?;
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

impl<'a> From<SetWeights<'a>> for Call<'a> {
    fn from(value: SetWeights<'a>) -> Self {
        Self::SetWeights(value)
    }
}

impl<'a> From<SetWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetWeights<'a>) -> Self {
        Self::SubtensorModule(Call::SetWeights(value))
    }
}

/// Call `SubtensorModule::SetMechanismWeights` (pallet 7, call 119).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetMechanismWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub dests: &'a [u16],
    pub weights: &'a [u16],
    pub version_key: u64,
}

impl<'a> SetMechanismWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 119;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_186(&self.dests, child, sink)?;
        crate::codec::encode::encode_type_186(&self.weights, child, sink)?;
        crate::codec::encode::encode_type_7(&self.version_key, child, sink)?;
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

impl<'a> From<SetMechanismWeights<'a>> for Call<'a> {
    fn from(value: SetMechanismWeights<'a>) -> Self {
        Self::SetMechanismWeights(value)
    }
}

impl<'a> From<SetMechanismWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMechanismWeights<'a>) -> Self {
        Self::SubtensorModule(Call::SetMechanismWeights(value))
    }
}

/// Call `SubtensorModule::BatchSetWeights` (pallet 7, call 80).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatchSetWeights<'a> {
    pub netuids: &'a [crate::types::NetUid],
    pub weights: &'a [&'a [(u16, u16)]],
    pub version_keys: &'a [u64],
}

impl<'a> BatchSetWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 80;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_53(&self.netuids, child, sink)?;
        crate::codec::encode::encode_type_187(&self.weights, child, sink)?;
        crate::codec::encode::encode_type_191(&self.version_keys, child, sink)?;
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

impl<'a> From<BatchSetWeights<'a>> for Call<'a> {
    fn from(value: BatchSetWeights<'a>) -> Self {
        Self::BatchSetWeights(value)
    }
}

impl<'a> From<BatchSetWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: BatchSetWeights<'a>) -> Self {
        Self::SubtensorModule(Call::BatchSetWeights(value))
    }
}

/// Call `SubtensorModule::CommitWeights` (pallet 7, call 96).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitWeights {
    pub netuid: crate::types::NetUid,
    pub commit_hash: crate::types::H256,
}

impl CommitWeights {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 96;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 36;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_14(&self.commit_hash, child, sink)?;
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

impl<'a> From<CommitWeights> for Call<'a> {
    fn from(value: CommitWeights) -> Self {
        Self::CommitWeights(value)
    }
}

impl<'a> From<CommitWeights> for crate::calls::RuntimeCall<'a> {
    fn from(value: CommitWeights) -> Self {
        Self::SubtensorModule(Call::CommitWeights(value))
    }
}

/// Call `SubtensorModule::CommitMechanismWeights` (pallet 7, call 115).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitMechanismWeights {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub commit_hash: crate::types::H256,
}

impl CommitMechanismWeights {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 115;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 37;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_14(&self.commit_hash, child, sink)?;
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

impl<'a> From<CommitMechanismWeights> for Call<'a> {
    fn from(value: CommitMechanismWeights) -> Self {
        Self::CommitMechanismWeights(value)
    }
}

impl<'a> From<CommitMechanismWeights> for crate::calls::RuntimeCall<'a> {
    fn from(value: CommitMechanismWeights) -> Self {
        Self::SubtensorModule(Call::CommitMechanismWeights(value))
    }
}

/// Call `SubtensorModule::BatchCommitWeights` (pallet 7, call 100).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatchCommitWeights<'a> {
    pub netuids: &'a [crate::types::NetUid],
    pub commit_hashes: &'a [crate::types::H256],
}

impl<'a> BatchCommitWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 100;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_53(&self.netuids, child, sink)?;
        crate::codec::encode::encode_type_52(&self.commit_hashes, child, sink)?;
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

impl<'a> From<BatchCommitWeights<'a>> for Call<'a> {
    fn from(value: BatchCommitWeights<'a>) -> Self {
        Self::BatchCommitWeights(value)
    }
}

impl<'a> From<BatchCommitWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: BatchCommitWeights<'a>) -> Self {
        Self::SubtensorModule(Call::BatchCommitWeights(value))
    }
}

/// Call `SubtensorModule::RevealWeights` (pallet 7, call 97).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevealWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub uids: &'a [u16],
    pub values: &'a [u16],
    pub salt: &'a [u16],
    pub version_key: u64,
}

impl<'a> RevealWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 97;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_186(&self.uids, child, sink)?;
        crate::codec::encode::encode_type_186(&self.values, child, sink)?;
        crate::codec::encode::encode_type_186(&self.salt, child, sink)?;
        crate::codec::encode::encode_type_7(&self.version_key, child, sink)?;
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

impl<'a> From<RevealWeights<'a>> for Call<'a> {
    fn from(value: RevealWeights<'a>) -> Self {
        Self::RevealWeights(value)
    }
}

impl<'a> From<RevealWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RevealWeights<'a>) -> Self {
        Self::SubtensorModule(Call::RevealWeights(value))
    }
}

/// Call `SubtensorModule::RevealMechanismWeights` (pallet 7, call 116).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevealMechanismWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub uids: &'a [u16],
    pub values: &'a [u16],
    pub salt: &'a [u16],
    pub version_key: u64,
}

impl<'a> RevealMechanismWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 116;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_186(&self.uids, child, sink)?;
        crate::codec::encode::encode_type_186(&self.values, child, sink)?;
        crate::codec::encode::encode_type_186(&self.salt, child, sink)?;
        crate::codec::encode::encode_type_7(&self.version_key, child, sink)?;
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

impl<'a> From<RevealMechanismWeights<'a>> for Call<'a> {
    fn from(value: RevealMechanismWeights<'a>) -> Self {
        Self::RevealMechanismWeights(value)
    }
}

impl<'a> From<RevealMechanismWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RevealMechanismWeights<'a>) -> Self {
        Self::SubtensorModule(Call::RevealMechanismWeights(value))
    }
}

/// Call `SubtensorModule::CommitCrv3MechanismWeights` (pallet 7, call 117).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitCrv3MechanismWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub commit: &'a [u8],
    pub reveal_round: u64,
}

impl<'a> CommitCrv3MechanismWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 117;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_192(&self.commit, child, sink)?;
        crate::codec::encode::encode_type_7(&self.reveal_round, child, sink)?;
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

impl<'a> From<CommitCrv3MechanismWeights<'a>> for Call<'a> {
    fn from(value: CommitCrv3MechanismWeights<'a>) -> Self {
        Self::CommitCrv3MechanismWeights(value)
    }
}

impl<'a> From<CommitCrv3MechanismWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CommitCrv3MechanismWeights<'a>) -> Self {
        Self::SubtensorModule(Call::CommitCrv3MechanismWeights(value))
    }
}

/// Call `SubtensorModule::BatchRevealWeights` (pallet 7, call 98).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchRevealWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub uids_list: &'a [&'a [u16]],
    pub values_list: &'a [&'a [u16]],
    pub salts_list: &'a [&'a [u16]],
    pub version_keys: &'a [u64],
}

impl<'a> BatchRevealWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 98;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_193(&self.uids_list, child, sink)?;
        crate::codec::encode::encode_type_193(&self.values_list, child, sink)?;
        crate::codec::encode::encode_type_193(&self.salts_list, child, sink)?;
        crate::codec::encode::encode_type_74(&self.version_keys, child, sink)?;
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

impl<'a> From<BatchRevealWeights<'a>> for Call<'a> {
    fn from(value: BatchRevealWeights<'a>) -> Self {
        Self::BatchRevealWeights(value)
    }
}

impl<'a> From<BatchRevealWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: BatchRevealWeights<'a>) -> Self {
        Self::SubtensorModule(Call::BatchRevealWeights(value))
    }
}

/// Call `SubtensorModule::DecreaseTake` (pallet 7, call 65).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DecreaseTake {
    pub hotkey: crate::types::AccountId32,
    pub take: crate::types::PerU16,
}

impl DecreaseTake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 65;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 36;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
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

impl<'a> From<DecreaseTake> for Call<'a> {
    fn from(value: DecreaseTake) -> Self {
        Self::DecreaseTake(value)
    }
}

impl<'a> From<DecreaseTake> for crate::calls::RuntimeCall<'a> {
    fn from(value: DecreaseTake) -> Self {
        Self::SubtensorModule(Call::DecreaseTake(value))
    }
}

/// Call `SubtensorModule::IncreaseTake` (pallet 7, call 66).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IncreaseTake {
    pub hotkey: crate::types::AccountId32,
    pub take: crate::types::PerU16,
}

impl IncreaseTake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 66;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 36;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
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

impl<'a> From<IncreaseTake> for Call<'a> {
    fn from(value: IncreaseTake) -> Self {
        Self::IncreaseTake(value)
    }
}

impl<'a> From<IncreaseTake> for crate::calls::RuntimeCall<'a> {
    fn from(value: IncreaseTake) -> Self {
        Self::SubtensorModule(Call::IncreaseTake(value))
    }
}

/// Call `SubtensorModule::AddStake` (pallet 7, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddStake {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount_staked: crate::types::TaoBalance,
}

impl AddStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_6(&self.amount_staked, child, sink)?;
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

impl<'a> From<AddStake> for Call<'a> {
    fn from(value: AddStake) -> Self {
        Self::AddStake(value)
    }
}

impl<'a> From<AddStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: AddStake) -> Self {
        Self::SubtensorModule(Call::AddStake(value))
    }
}

/// Call `SubtensorModule::RemoveStake` (pallet 7, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveStake {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount_unstaked: crate::types::AlphaBalance,
}

impl RemoveStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.amount_unstaked, child, sink)?;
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

impl<'a> From<RemoveStake> for Call<'a> {
    fn from(value: RemoveStake) -> Self {
        Self::RemoveStake(value)
    }
}

impl<'a> From<RemoveStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveStake) -> Self {
        Self::SubtensorModule(Call::RemoveStake(value))
    }
}

/// Call `SubtensorModule::ServeAxon` (pallet 7, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServeAxon {
    pub netuid: crate::types::NetUid,
    pub version: u32,
    pub ip: u128,
    pub port: u16,
    pub ip_type: u8,
    pub protocol: u8,
    pub placeholder1: u8,
    pub placeholder2: u8,
}

impl ServeAxon {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 30;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_4(&self.version, child, sink)?;
        crate::codec::encode::encode_type_9(&self.ip, child, sink)?;
        crate::codec::encode::encode_type_43(&self.port, child, sink)?;
        crate::codec::encode::encode_type_2(&self.ip_type, child, sink)?;
        crate::codec::encode::encode_type_2(&self.protocol, child, sink)?;
        crate::codec::encode::encode_type_2(&self.placeholder1, child, sink)?;
        crate::codec::encode::encode_type_2(&self.placeholder2, child, sink)?;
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

impl<'a> From<ServeAxon> for Call<'a> {
    fn from(value: ServeAxon) -> Self {
        Self::ServeAxon(value)
    }
}

impl<'a> From<ServeAxon> for crate::calls::RuntimeCall<'a> {
    fn from(value: ServeAxon) -> Self {
        Self::SubtensorModule(Call::ServeAxon(value))
    }
}

/// Call `SubtensorModule::ServeAxonTls` (pallet 7, call 40).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServeAxonTls<'a> {
    pub netuid: crate::types::NetUid,
    pub version: u32,
    pub ip: u128,
    pub port: u16,
    pub ip_type: u8,
    pub protocol: u8,
    pub placeholder1: u8,
    pub placeholder2: u8,
    pub certificate: &'a [u8],
}

impl<'a> ServeAxonTls<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 40;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_4(&self.version, child, sink)?;
        crate::codec::encode::encode_type_9(&self.ip, child, sink)?;
        crate::codec::encode::encode_type_43(&self.port, child, sink)?;
        crate::codec::encode::encode_type_2(&self.ip_type, child, sink)?;
        crate::codec::encode::encode_type_2(&self.protocol, child, sink)?;
        crate::codec::encode::encode_type_2(&self.placeholder1, child, sink)?;
        crate::codec::encode::encode_type_2(&self.placeholder2, child, sink)?;
        crate::codec::encode::encode_type_15(&self.certificate, child, sink)?;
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

impl<'a> From<ServeAxonTls<'a>> for Call<'a> {
    fn from(value: ServeAxonTls<'a>) -> Self {
        Self::ServeAxonTls(value)
    }
}

impl<'a> From<ServeAxonTls<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ServeAxonTls<'a>) -> Self {
        Self::SubtensorModule(Call::ServeAxonTls(value))
    }
}

/// Call `SubtensorModule::ServePrometheus` (pallet 7, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServePrometheus {
    pub netuid: crate::types::NetUid,
    pub version: u32,
    pub ip: u128,
    pub port: u16,
    pub ip_type: u8,
}

impl ServePrometheus {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 27;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_4(&self.version, child, sink)?;
        crate::codec::encode::encode_type_9(&self.ip, child, sink)?;
        crate::codec::encode::encode_type_43(&self.port, child, sink)?;
        crate::codec::encode::encode_type_2(&self.ip_type, child, sink)?;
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

impl<'a> From<ServePrometheus> for Call<'a> {
    fn from(value: ServePrometheus) -> Self {
        Self::ServePrometheus(value)
    }
}

impl<'a> From<ServePrometheus> for crate::calls::RuntimeCall<'a> {
    fn from(value: ServePrometheus) -> Self {
        Self::SubtensorModule(Call::ServePrometheus(value))
    }
}

/// Call `SubtensorModule::Register` (pallet 7, call 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register<'a> {
    pub netuid: crate::types::NetUid,
    pub block_number: u64,
    pub nonce: u64,
    pub work: &'a [u8],
    pub hotkey: crate::types::AccountId32,
    pub coldkey: crate::types::AccountId32,
}

impl<'a> Register<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.block_number, child, sink)?;
        crate::codec::encode::encode_type_7(&self.nonce, child, sink)?;
        crate::codec::encode::encode_type_15(&self.work, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.coldkey, child, sink)?;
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

impl<'a> From<Register<'a>> for Call<'a> {
    fn from(value: Register<'a>) -> Self {
        Self::Register(value)
    }
}

impl<'a> From<Register<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Register<'a>) -> Self {
        Self::SubtensorModule(Call::Register(value))
    }
}

/// Call `SubtensorModule::RootRegister` (pallet 7, call 62).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RootRegister {
    pub hotkey: crate::types::AccountId32,
}

impl RootRegister {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 62;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<RootRegister> for Call<'a> {
    fn from(value: RootRegister) -> Self {
        Self::RootRegister(value)
    }
}

impl<'a> From<RootRegister> for crate::calls::RuntimeCall<'a> {
    fn from(value: RootRegister) -> Self {
        Self::SubtensorModule(Call::RootRegister(value))
    }
}

/// Call `SubtensorModule::BurnedRegister` (pallet 7, call 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BurnedRegister {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
}

impl BurnedRegister {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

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

impl<'a> From<BurnedRegister> for Call<'a> {
    fn from(value: BurnedRegister) -> Self {
        Self::BurnedRegister(value)
    }
}

impl<'a> From<BurnedRegister> for crate::calls::RuntimeCall<'a> {
    fn from(value: BurnedRegister) -> Self {
        Self::SubtensorModule(Call::BurnedRegister(value))
    }
}

/// Call `SubtensorModule::PowRegister` (pallet 7, call 152).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowRegister {
    pub netuid: crate::types::NetUid,
    pub work_block: u64,
    pub nonce: u64,
    pub work: [u8; 32],
    pub hotkey: crate::types::AccountId32,
}

impl PowRegister {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 152;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 84;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.work_block, child, sink)?;
        crate::codec::encode::encode_type_7(&self.nonce, child, sink)?;
        crate::codec::encode::encode_type_1(&self.work, child, sink)?;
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

impl<'a> From<PowRegister> for Call<'a> {
    fn from(value: PowRegister) -> Self {
        Self::PowRegister(value)
    }
}

impl<'a> From<PowRegister> for crate::calls::RuntimeCall<'a> {
    fn from(value: PowRegister) -> Self {
        Self::SubtensorModule(Call::PowRegister(value))
    }
}

/// Call `SubtensorModule::SwapHotkey` (pallet 7, call 70).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwapHotkey {
    pub hotkey: crate::types::AccountId32,
    pub new_hotkey: crate::types::AccountId32,
    pub netuid: Option<crate::types::NetUid>,
}

impl SwapHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 70;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.new_hotkey, child, sink)?;
        crate::codec::encode::encode_type_194(&self.netuid, child, sink)?;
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

impl<'a> From<SwapHotkey> for Call<'a> {
    fn from(value: SwapHotkey) -> Self {
        Self::SwapHotkey(value)
    }
}

impl<'a> From<SwapHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapHotkey) -> Self {
        Self::SubtensorModule(Call::SwapHotkey(value))
    }
}

/// Call `SubtensorModule::SwapHotkeyV2` (pallet 7, call 72).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwapHotkeyV2 {
    pub hotkey: crate::types::AccountId32,
    pub new_hotkey: crate::types::AccountId32,
    pub netuid: Option<crate::types::NetUid>,
    pub keep_stake: bool,
}

impl SwapHotkeyV2 {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 72;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.new_hotkey, child, sink)?;
        crate::codec::encode::encode_type_194(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_10(&self.keep_stake, child, sink)?;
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

impl<'a> From<SwapHotkeyV2> for Call<'a> {
    fn from(value: SwapHotkeyV2) -> Self {
        Self::SwapHotkeyV2(value)
    }
}

impl<'a> From<SwapHotkeyV2> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapHotkeyV2) -> Self {
        Self::SubtensorModule(Call::SwapHotkeyV2(value))
    }
}

/// Call `SubtensorModule::SwapColdkey` (pallet 7, call 200).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwapColdkey {
    pub destination_coldkey: crate::types::AccountId32,
}

impl SwapColdkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 200;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.destination_coldkey, child, sink)?;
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

impl<'a> From<SwapColdkey> for Call<'a> {
    fn from(value: SwapColdkey) -> Self {
        Self::SwapColdkey(value)
    }
}

impl<'a> From<SwapColdkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapColdkey) -> Self {
        Self::SubtensorModule(Call::SwapColdkey(value))
    }
}

/// Call `SubtensorModule::SetChildkeyTake` (pallet 7, call 75).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetChildkeyTake {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub take: crate::types::PerU16,
}

impl SetChildkeyTake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 75;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 38;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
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

impl<'a> From<SetChildkeyTake> for Call<'a> {
    fn from(value: SetChildkeyTake) -> Self {
        Self::SetChildkeyTake(value)
    }
}

impl<'a> From<SetChildkeyTake> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetChildkeyTake) -> Self {
        Self::SubtensorModule(Call::SetChildkeyTake(value))
    }
}

/// Call `SubtensorModule::SudoSetTxChildkeyTakeRateLimit` (pallet 7, call 69).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetTxChildkeyTakeRateLimit {
    pub tx_rate_limit: u64,
}

impl SudoSetTxChildkeyTakeRateLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 69;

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

impl<'a> From<SudoSetTxChildkeyTakeRateLimit> for Call<'a> {
    fn from(value: SudoSetTxChildkeyTakeRateLimit) -> Self {
        Self::SudoSetTxChildkeyTakeRateLimit(value)
    }
}

impl<'a> From<SudoSetTxChildkeyTakeRateLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetTxChildkeyTakeRateLimit) -> Self {
        Self::SubtensorModule(Call::SudoSetTxChildkeyTakeRateLimit(value))
    }
}

/// Call `SubtensorModule::SudoSetMinChildkeyTake` (pallet 7, call 76).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetMinChildkeyTake {
    pub take: crate::types::PerU16,
}

impl SudoSetMinChildkeyTake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 76;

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

impl<'a> From<SudoSetMinChildkeyTake> for Call<'a> {
    fn from(value: SudoSetMinChildkeyTake) -> Self {
        Self::SudoSetMinChildkeyTake(value)
    }
}

impl<'a> From<SudoSetMinChildkeyTake> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMinChildkeyTake) -> Self {
        Self::SubtensorModule(Call::SudoSetMinChildkeyTake(value))
    }
}

/// Call `SubtensorModule::SudoSetMaxChildkeyTake` (pallet 7, call 77).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SudoSetMaxChildkeyTake {
    pub take: crate::types::PerU16,
}

impl SudoSetMaxChildkeyTake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 77;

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

impl<'a> From<SudoSetMaxChildkeyTake> for Call<'a> {
    fn from(value: SudoSetMaxChildkeyTake) -> Self {
        Self::SudoSetMaxChildkeyTake(value)
    }
}

impl<'a> From<SudoSetMaxChildkeyTake> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetMaxChildkeyTake) -> Self {
        Self::SubtensorModule(Call::SudoSetMaxChildkeyTake(value))
    }
}

/// Call `SubtensorModule::RegisterNetwork` (pallet 7, call 59).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegisterNetwork {
    pub hotkey: crate::types::AccountId32,
}

impl RegisterNetwork {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 59;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<RegisterNetwork> for Call<'a> {
    fn from(value: RegisterNetwork) -> Self {
        Self::RegisterNetwork(value)
    }
}

impl<'a> From<RegisterNetwork> for crate::calls::RuntimeCall<'a> {
    fn from(value: RegisterNetwork) -> Self {
        Self::SubtensorModule(Call::RegisterNetwork(value))
    }
}

/// Call `SubtensorModule::DissolveNetwork` (pallet 7, call 61).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DissolveNetwork {
    pub coldkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
}

impl DissolveNetwork {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 61;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 36;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.coldkey, child, sink)?;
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

impl<'a> From<DissolveNetwork> for Call<'a> {
    fn from(value: DissolveNetwork) -> Self {
        Self::DissolveNetwork(value)
    }
}

impl<'a> From<DissolveNetwork> for crate::calls::RuntimeCall<'a> {
    fn from(value: DissolveNetwork) -> Self {
        Self::SubtensorModule(Call::DissolveNetwork(value))
    }
}

/// Call `SubtensorModule::SetChildren` (pallet 7, call 67).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetChildren<'a> {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub children: &'a [(u64, crate::types::AccountId32)],
}

impl<'a> SetChildren<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 67;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_50(&self.children, child, sink)?;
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

impl<'a> From<SetChildren<'a>> for Call<'a> {
    fn from(value: SetChildren<'a>) -> Self {
        Self::SetChildren(value)
    }
}

impl<'a> From<SetChildren<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetChildren<'a>) -> Self {
        Self::SubtensorModule(Call::SetChildren(value))
    }
}

/// Call `SubtensorModule::ScheduleSwapColdkey` (pallet 7, call 73).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScheduleSwapColdkey {
    pub new_coldkey: crate::types::AccountId32,
}

impl ScheduleSwapColdkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 73;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.new_coldkey, child, sink)?;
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

impl<'a> From<ScheduleSwapColdkey> for Call<'a> {
    fn from(value: ScheduleSwapColdkey) -> Self {
        Self::ScheduleSwapColdkey(value)
    }
}

impl<'a> From<ScheduleSwapColdkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: ScheduleSwapColdkey) -> Self {
        Self::SubtensorModule(Call::ScheduleSwapColdkey(value))
    }
}

/// Call `SubtensorModule::SetIdentity` (pallet 7, call 68).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetIdentity<'a> {
    pub name: &'a [u8],
    pub url: &'a [u8],
    pub github_repo: &'a [u8],
    pub image: &'a [u8],
    pub discord: &'a [u8],
    pub description: &'a [u8],
    pub additional: &'a [u8],
}

impl<'a> SetIdentity<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 68;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.name, child, sink)?;
        crate::codec::encode::encode_type_15(&self.url, child, sink)?;
        crate::codec::encode::encode_type_15(&self.github_repo, child, sink)?;
        crate::codec::encode::encode_type_15(&self.image, child, sink)?;
        crate::codec::encode::encode_type_15(&self.discord, child, sink)?;
        crate::codec::encode::encode_type_15(&self.description, child, sink)?;
        crate::codec::encode::encode_type_15(&self.additional, child, sink)?;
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

impl<'a> From<SetIdentity<'a>> for Call<'a> {
    fn from(value: SetIdentity<'a>) -> Self {
        Self::SetIdentity(value)
    }
}

impl<'a> From<SetIdentity<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetIdentity<'a>) -> Self {
        Self::SubtensorModule(Call::SetIdentity(value))
    }
}

/// Call `SubtensorModule::SetSubnetIdentity` (pallet 7, call 78).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetSubnetIdentity<'a> {
    pub netuid: crate::types::NetUid,
    pub subnet_name: &'a [u8],
    pub github_repo: &'a [u8],
    pub subnet_contact: &'a [u8],
    pub subnet_url: &'a [u8],
    pub discord: &'a [u8],
    pub description: &'a [u8],
    pub logo_url: &'a [u8],
    pub additional: &'a [u8],
}

impl<'a> SetSubnetIdentity<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 78;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_15(&self.subnet_name, child, sink)?;
        crate::codec::encode::encode_type_15(&self.github_repo, child, sink)?;
        crate::codec::encode::encode_type_15(&self.subnet_contact, child, sink)?;
        crate::codec::encode::encode_type_15(&self.subnet_url, child, sink)?;
        crate::codec::encode::encode_type_15(&self.discord, child, sink)?;
        crate::codec::encode::encode_type_15(&self.description, child, sink)?;
        crate::codec::encode::encode_type_15(&self.logo_url, child, sink)?;
        crate::codec::encode::encode_type_15(&self.additional, child, sink)?;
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

impl<'a> From<SetSubnetIdentity<'a>> for Call<'a> {
    fn from(value: SetSubnetIdentity<'a>) -> Self {
        Self::SetSubnetIdentity(value)
    }
}

impl<'a> From<SetSubnetIdentity<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetSubnetIdentity<'a>) -> Self {
        Self::SubtensorModule(Call::SetSubnetIdentity(value))
    }
}

/// Call `SubtensorModule::RegisterNetworkWithIdentity` (pallet 7, call 79).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegisterNetworkWithIdentity<'a> {
    pub hotkey: crate::types::AccountId32,
    pub identity: Option<crate::types::SubnetIdentityV3<'a>>,
}

impl<'a> RegisterNetworkWithIdentity<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 79;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_70(&self.identity, child, sink)?;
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

impl<'a> From<RegisterNetworkWithIdentity<'a>> for Call<'a> {
    fn from(value: RegisterNetworkWithIdentity<'a>) -> Self {
        Self::RegisterNetworkWithIdentity(value)
    }
}

impl<'a> From<RegisterNetworkWithIdentity<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RegisterNetworkWithIdentity<'a>) -> Self {
        Self::SubtensorModule(Call::RegisterNetworkWithIdentity(value))
    }
}

/// Call `SubtensorModule::UnstakeAll` (pallet 7, call 83).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnstakeAll {
    pub hotkey: crate::types::AccountId32,
}

impl UnstakeAll {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 83;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<UnstakeAll> for Call<'a> {
    fn from(value: UnstakeAll) -> Self {
        Self::UnstakeAll(value)
    }
}

impl<'a> From<UnstakeAll> for crate::calls::RuntimeCall<'a> {
    fn from(value: UnstakeAll) -> Self {
        Self::SubtensorModule(Call::UnstakeAll(value))
    }
}

/// Call `SubtensorModule::UnstakeAllAlpha` (pallet 7, call 84).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnstakeAllAlpha {
    pub hotkey: crate::types::AccountId32,
}

impl UnstakeAllAlpha {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 84;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<UnstakeAllAlpha> for Call<'a> {
    fn from(value: UnstakeAllAlpha) -> Self {
        Self::UnstakeAllAlpha(value)
    }
}

impl<'a> From<UnstakeAllAlpha> for crate::calls::RuntimeCall<'a> {
    fn from(value: UnstakeAllAlpha) -> Self {
        Self::SubtensorModule(Call::UnstakeAllAlpha(value))
    }
}

/// Call `SubtensorModule::MoveStake` (pallet 7, call 85).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveStake {
    pub origin_hotkey: crate::types::AccountId32,
    pub destination_hotkey: crate::types::AccountId32,
    pub origin_netuid: crate::types::NetUid,
    pub destination_netuid: crate::types::NetUid,
    pub alpha_amount: crate::types::AlphaBalance,
}

impl MoveStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 85;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 78;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.origin_hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.destination_hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.origin_netuid, child, sink)?;
        crate::codec::encode::encode_type_42(&self.destination_netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha_amount, child, sink)?;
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

impl<'a> From<MoveStake> for Call<'a> {
    fn from(value: MoveStake) -> Self {
        Self::MoveStake(value)
    }
}

impl<'a> From<MoveStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: MoveStake) -> Self {
        Self::SubtensorModule(Call::MoveStake(value))
    }
}

/// Call `SubtensorModule::TransferStake` (pallet 7, call 86).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferStake {
    pub destination_coldkey: crate::types::AccountId32,
    pub hotkey: crate::types::AccountId32,
    pub origin_netuid: crate::types::NetUid,
    pub destination_netuid: crate::types::NetUid,
    pub alpha_amount: crate::types::AlphaBalance,
}

impl TransferStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 86;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 78;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.destination_coldkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.origin_netuid, child, sink)?;
        crate::codec::encode::encode_type_42(&self.destination_netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha_amount, child, sink)?;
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

impl<'a> From<TransferStake> for Call<'a> {
    fn from(value: TransferStake) -> Self {
        Self::TransferStake(value)
    }
}

impl<'a> From<TransferStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: TransferStake) -> Self {
        Self::SubtensorModule(Call::TransferStake(value))
    }
}

/// Call `SubtensorModule::SwapStake` (pallet 7, call 87).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwapStake {
    pub hotkey: crate::types::AccountId32,
    pub origin_netuid: crate::types::NetUid,
    pub destination_netuid: crate::types::NetUid,
    pub alpha_amount: crate::types::AlphaBalance,
}

impl SwapStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 87;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 46;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.origin_netuid, child, sink)?;
        crate::codec::encode::encode_type_42(&self.destination_netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha_amount, child, sink)?;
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

impl<'a> From<SwapStake> for Call<'a> {
    fn from(value: SwapStake) -> Self {
        Self::SwapStake(value)
    }
}

impl<'a> From<SwapStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapStake) -> Self {
        Self::SubtensorModule(Call::SwapStake(value))
    }
}

/// Call `SubtensorModule::AddStakeLimit` (pallet 7, call 88).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddStakeLimit {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount_staked: crate::types::TaoBalance,
    pub limit_price: crate::types::TaoBalance,
    pub allow_partial: bool,
}

impl AddStakeLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 88;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 53;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_6(&self.amount_staked, child, sink)?;
        crate::codec::encode::encode_type_6(&self.limit_price, child, sink)?;
        crate::codec::encode::encode_type_10(&self.allow_partial, child, sink)?;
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

impl<'a> From<AddStakeLimit> for Call<'a> {
    fn from(value: AddStakeLimit) -> Self {
        Self::AddStakeLimit(value)
    }
}

impl<'a> From<AddStakeLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: AddStakeLimit) -> Self {
        Self::SubtensorModule(Call::AddStakeLimit(value))
    }
}

/// Call `SubtensorModule::RemoveStakeLimit` (pallet 7, call 89).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveStakeLimit {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount_unstaked: crate::types::AlphaBalance,
    pub limit_price: crate::types::TaoBalance,
    pub allow_partial: bool,
}

impl RemoveStakeLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 89;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 53;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.amount_unstaked, child, sink)?;
        crate::codec::encode::encode_type_6(&self.limit_price, child, sink)?;
        crate::codec::encode::encode_type_10(&self.allow_partial, child, sink)?;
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

impl<'a> From<RemoveStakeLimit> for Call<'a> {
    fn from(value: RemoveStakeLimit) -> Self {
        Self::RemoveStakeLimit(value)
    }
}

impl<'a> From<RemoveStakeLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveStakeLimit) -> Self {
        Self::SubtensorModule(Call::RemoveStakeLimit(value))
    }
}

/// Call `SubtensorModule::SwapStakeLimit` (pallet 7, call 90).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwapStakeLimit {
    pub hotkey: crate::types::AccountId32,
    pub origin_netuid: crate::types::NetUid,
    pub destination_netuid: crate::types::NetUid,
    pub alpha_amount: crate::types::AlphaBalance,
    pub limit_price: crate::types::TaoBalance,
    pub allow_partial: bool,
}

impl SwapStakeLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 90;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 55;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.origin_netuid, child, sink)?;
        crate::codec::encode::encode_type_42(&self.destination_netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha_amount, child, sink)?;
        crate::codec::encode::encode_type_6(&self.limit_price, child, sink)?;
        crate::codec::encode::encode_type_10(&self.allow_partial, child, sink)?;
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

impl<'a> From<SwapStakeLimit> for Call<'a> {
    fn from(value: SwapStakeLimit) -> Self {
        Self::SwapStakeLimit(value)
    }
}

impl<'a> From<SwapStakeLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapStakeLimit) -> Self {
        Self::SubtensorModule(Call::SwapStakeLimit(value))
    }
}

/// Call `SubtensorModule::MoveStakeLimit` (pallet 7, call 149).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveStakeLimit {
    pub origin_hotkey: crate::types::AccountId32,
    pub destination_hotkey: crate::types::AccountId32,
    pub origin_netuid: crate::types::NetUid,
    pub destination_netuid: crate::types::NetUid,
    pub alpha_amount: crate::types::AlphaBalance,
    pub limit_price: crate::types::TaoBalance,
    pub allow_partial: bool,
}

impl MoveStakeLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 149;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 87;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.origin_hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.destination_hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.origin_netuid, child, sink)?;
        crate::codec::encode::encode_type_42(&self.destination_netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha_amount, child, sink)?;
        crate::codec::encode::encode_type_6(&self.limit_price, child, sink)?;
        crate::codec::encode::encode_type_10(&self.allow_partial, child, sink)?;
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

impl<'a> From<MoveStakeLimit> for Call<'a> {
    fn from(value: MoveStakeLimit) -> Self {
        Self::MoveStakeLimit(value)
    }
}

impl<'a> From<MoveStakeLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: MoveStakeLimit) -> Self {
        Self::SubtensorModule(Call::MoveStakeLimit(value))
    }
}

/// Call `SubtensorModule::TryAssociateHotkey` (pallet 7, call 91).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TryAssociateHotkey {
    pub hotkey: crate::types::AccountId32,
}

impl TryAssociateHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 91;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<TryAssociateHotkey> for Call<'a> {
    fn from(value: TryAssociateHotkey) -> Self {
        Self::TryAssociateHotkey(value)
    }
}

impl<'a> From<TryAssociateHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: TryAssociateHotkey) -> Self {
        Self::SubtensorModule(Call::TryAssociateHotkey(value))
    }
}

/// Call `SubtensorModule::StartCall` (pallet 7, call 92).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartCall {
    pub netuid: crate::types::NetUid,
}

impl StartCall {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 92;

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

impl<'a> From<StartCall> for Call<'a> {
    fn from(value: StartCall) -> Self {
        Self::StartCall(value)
    }
}

impl<'a> From<StartCall> for crate::calls::RuntimeCall<'a> {
    fn from(value: StartCall) -> Self {
        Self::SubtensorModule(Call::StartCall(value))
    }
}

/// Call `SubtensorModule::AssociateEvmKey` (pallet 7, call 93).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssociateEvmKey {
    pub netuid: crate::types::NetUid,
    pub evm_key: crate::types::H160,
    pub block_number: u64,
    pub signature: [u8; 65],
}

impl AssociateEvmKey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 93;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 97;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_55(&self.evm_key, child, sink)?;
        crate::codec::encode::encode_type_7(&self.block_number, child, sink)?;
        crate::codec::encode::encode_type_195(&self.signature, child, sink)?;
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

impl<'a> From<AssociateEvmKey> for Call<'a> {
    fn from(value: AssociateEvmKey) -> Self {
        Self::AssociateEvmKey(value)
    }
}

impl<'a> From<AssociateEvmKey> for crate::calls::RuntimeCall<'a> {
    fn from(value: AssociateEvmKey) -> Self {
        Self::SubtensorModule(Call::AssociateEvmKey(value))
    }
}

/// Call `SubtensorModule::AssociatePqEvmKey` (pallet 7, call 179).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssociatePqEvmKey {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
    pub evm_key: crate::types::H160,
}

impl AssociatePqEvmKey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 179;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 56;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_55(&self.evm_key, child, sink)?;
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

impl<'a> From<AssociatePqEvmKey> for Call<'a> {
    fn from(value: AssociatePqEvmKey) -> Self {
        Self::AssociatePqEvmKey(value)
    }
}

impl<'a> From<AssociatePqEvmKey> for crate::calls::RuntimeCall<'a> {
    fn from(value: AssociatePqEvmKey) -> Self {
        Self::SubtensorModule(Call::AssociatePqEvmKey(value))
    }
}

/// Call `SubtensorModule::RecycleAlpha` (pallet 7, call 101).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecycleAlpha {
    pub hotkey: crate::types::AccountId32,
    pub amount: crate::types::AlphaBalance,
    pub netuid: crate::types::NetUid,
}

impl RecycleAlpha {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 101;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_44(&self.amount, child, sink)?;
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

impl<'a> From<RecycleAlpha> for Call<'a> {
    fn from(value: RecycleAlpha) -> Self {
        Self::RecycleAlpha(value)
    }
}

impl<'a> From<RecycleAlpha> for crate::calls::RuntimeCall<'a> {
    fn from(value: RecycleAlpha) -> Self {
        Self::SubtensorModule(Call::RecycleAlpha(value))
    }
}

/// Call `SubtensorModule::BurnAlpha` (pallet 7, call 102).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BurnAlpha {
    pub hotkey: crate::types::AccountId32,
    pub amount: crate::types::AlphaBalance,
    pub netuid: crate::types::NetUid,
}

impl BurnAlpha {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 102;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_44(&self.amount, child, sink)?;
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

impl<'a> From<BurnAlpha> for Call<'a> {
    fn from(value: BurnAlpha) -> Self {
        Self::BurnAlpha(value)
    }
}

impl<'a> From<BurnAlpha> for crate::calls::RuntimeCall<'a> {
    fn from(value: BurnAlpha) -> Self {
        Self::SubtensorModule(Call::BurnAlpha(value))
    }
}

/// Call `SubtensorModule::SetPendingChildkeyCooldown` (pallet 7, call 109).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetPendingChildkeyCooldown {
    pub cooldown: u64,
}

impl SetPendingChildkeyCooldown {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 109;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.cooldown, child, sink)?;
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

impl<'a> From<SetPendingChildkeyCooldown> for Call<'a> {
    fn from(value: SetPendingChildkeyCooldown) -> Self {
        Self::SetPendingChildkeyCooldown(value)
    }
}

impl<'a> From<SetPendingChildkeyCooldown> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetPendingChildkeyCooldown) -> Self {
        Self::SubtensorModule(Call::SetPendingChildkeyCooldown(value))
    }
}

/// Call `SubtensorModule::RemoveStakeFullLimit` (pallet 7, call 103).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveStakeFullLimit {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub limit_price: Option<crate::types::TaoBalance>,
}

impl RemoveStakeFullLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 103;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_119(&self.limit_price, child, sink)?;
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

impl<'a> From<RemoveStakeFullLimit> for Call<'a> {
    fn from(value: RemoveStakeFullLimit) -> Self {
        Self::RemoveStakeFullLimit(value)
    }
}

impl<'a> From<RemoveStakeFullLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveStakeFullLimit) -> Self {
        Self::SubtensorModule(Call::RemoveStakeFullLimit(value))
    }
}

/// Call `SubtensorModule::RegisterLeasedNetwork` (pallet 7, call 110).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RegisterLeasedNetwork {
    pub emissions_share: crate::types::Percent,
    pub end_block: Option<u32>,
}

impl RegisterLeasedNetwork {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 110;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_196(&self.emissions_share, child, sink)?;
        crate::codec::encode::encode_type_57(&self.end_block, child, sink)?;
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

impl<'a> From<RegisterLeasedNetwork> for Call<'a> {
    fn from(value: RegisterLeasedNetwork) -> Self {
        Self::RegisterLeasedNetwork(value)
    }
}

impl<'a> From<RegisterLeasedNetwork> for crate::calls::RuntimeCall<'a> {
    fn from(value: RegisterLeasedNetwork) -> Self {
        Self::SubtensorModule(Call::RegisterLeasedNetwork(value))
    }
}

/// Call `SubtensorModule::TerminateLease` (pallet 7, call 111).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TerminateLease {
    pub lease_id: u32,
    pub hotkey: crate::types::AccountId32,
}

impl TerminateLease {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 111;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 38;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.lease_id, child, sink)?;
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

impl<'a> From<TerminateLease> for Call<'a> {
    fn from(value: TerminateLease) -> Self {
        Self::TerminateLease(value)
    }
}

impl<'a> From<TerminateLease> for crate::calls::RuntimeCall<'a> {
    fn from(value: TerminateLease) -> Self {
        Self::SubtensorModule(Call::TerminateLease(value))
    }
}

/// Call `SubtensorModule::UpdateSymbol` (pallet 7, call 112).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateSymbol<'a> {
    pub netuid: crate::types::NetUid,
    pub symbol: &'a [u8],
}

impl<'a> UpdateSymbol<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 112;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_15(&self.symbol, child, sink)?;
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

impl<'a> From<UpdateSymbol<'a>> for Call<'a> {
    fn from(value: UpdateSymbol<'a>) -> Self {
        Self::UpdateSymbol(value)
    }
}

impl<'a> From<UpdateSymbol<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: UpdateSymbol<'a>) -> Self {
        Self::SubtensorModule(Call::UpdateSymbol(value))
    }
}

/// Call `SubtensorModule::CommitTimelockedWeights` (pallet 7, call 113).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitTimelockedWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub commit: &'a [u8],
    pub reveal_round: u64,
    pub commit_reveal_version: u16,
}

impl<'a> CommitTimelockedWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 113;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_192(&self.commit, child, sink)?;
        crate::codec::encode::encode_type_7(&self.reveal_round, child, sink)?;
        crate::codec::encode::encode_type_43(&self.commit_reveal_version, child, sink)?;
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

impl<'a> From<CommitTimelockedWeights<'a>> for Call<'a> {
    fn from(value: CommitTimelockedWeights<'a>) -> Self {
        Self::CommitTimelockedWeights(value)
    }
}

impl<'a> From<CommitTimelockedWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CommitTimelockedWeights<'a>) -> Self {
        Self::SubtensorModule(Call::CommitTimelockedWeights(value))
    }
}

/// Call `SubtensorModule::SetColdkeyAutoStakeHotkey` (pallet 7, call 114).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetColdkeyAutoStakeHotkey {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
}

impl SetColdkeyAutoStakeHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 114;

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

impl<'a> From<SetColdkeyAutoStakeHotkey> for Call<'a> {
    fn from(value: SetColdkeyAutoStakeHotkey) -> Self {
        Self::SetColdkeyAutoStakeHotkey(value)
    }
}

impl<'a> From<SetColdkeyAutoStakeHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetColdkeyAutoStakeHotkey) -> Self {
        Self::SubtensorModule(Call::SetColdkeyAutoStakeHotkey(value))
    }
}

/// Call `SubtensorModule::CommitTimelockedMechanismWeights` (pallet 7, call 118).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitTimelockedMechanismWeights<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub commit: &'a [u8],
    pub reveal_round: u64,
    pub commit_reveal_version: u16,
}

impl<'a> CommitTimelockedMechanismWeights<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 118;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_192(&self.commit, child, sink)?;
        crate::codec::encode::encode_type_7(&self.reveal_round, child, sink)?;
        crate::codec::encode::encode_type_43(&self.commit_reveal_version, child, sink)?;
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

impl<'a> From<CommitTimelockedMechanismWeights<'a>> for Call<'a> {
    fn from(value: CommitTimelockedMechanismWeights<'a>) -> Self {
        Self::CommitTimelockedMechanismWeights(value)
    }
}

impl<'a> From<CommitTimelockedMechanismWeights<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CommitTimelockedMechanismWeights<'a>) -> Self {
        Self::SubtensorModule(Call::CommitTimelockedMechanismWeights(value))
    }
}

/// Call `SubtensorModule::RootDissolveNetwork` (pallet 7, call 120).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RootDissolveNetwork {
    pub netuid: crate::types::NetUid,
}

impl RootDissolveNetwork {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 120;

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

impl<'a> From<RootDissolveNetwork> for Call<'a> {
    fn from(value: RootDissolveNetwork) -> Self {
        Self::RootDissolveNetwork(value)
    }
}

impl<'a> From<RootDissolveNetwork> for crate::calls::RuntimeCall<'a> {
    fn from(value: RootDissolveNetwork) -> Self {
        Self::SubtensorModule(Call::RootDissolveNetwork(value))
    }
}

/// Call `SubtensorModule::ClaimRoot` (pallet 7, call 121).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClaimRoot<'a> {
    pub subnets: &'a [crate::types::NetUid],
}

impl<'a> ClaimRoot<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 121;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_197(&self.subnets, child, sink)?;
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

impl<'a> From<ClaimRoot<'a>> for Call<'a> {
    fn from(value: ClaimRoot<'a>) -> Self {
        Self::ClaimRoot(value)
    }
}

impl<'a> From<ClaimRoot<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ClaimRoot<'a>) -> Self {
        Self::SubtensorModule(Call::ClaimRoot(value))
    }
}

/// Call `SubtensorModule::ClaimRootWithHotkey` (pallet 7, call 148).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClaimRootWithHotkey {
    pub hotkey: crate::types::AccountId32,
}

impl ClaimRootWithHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 148;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<ClaimRootWithHotkey> for Call<'a> {
    fn from(value: ClaimRootWithHotkey) -> Self {
        Self::ClaimRootWithHotkey(value)
    }
}

impl<'a> From<ClaimRootWithHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: ClaimRootWithHotkey) -> Self {
        Self::SubtensorModule(Call::ClaimRootWithHotkey(value))
    }
}

/// Call `SubtensorModule::StakeIntoBasket` (pallet 7, call 147).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StakeIntoBasket {
    pub hotkey: crate::types::AccountId32,
    pub amount_staked: crate::types::TaoBalance,
}

impl StakeIntoBasket {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 147;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 42;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_6(&self.amount_staked, child, sink)?;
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

impl<'a> From<StakeIntoBasket> for Call<'a> {
    fn from(value: StakeIntoBasket) -> Self {
        Self::StakeIntoBasket(value)
    }
}

impl<'a> From<StakeIntoBasket> for crate::calls::RuntimeCall<'a> {
    fn from(value: StakeIntoBasket) -> Self {
        Self::SubtensorModule(Call::StakeIntoBasket(value))
    }
}

/// Call `SubtensorModule::SwapBasket` (pallet 7, call 150).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwapBasket {
    pub hotkey: crate::types::AccountId32,
    pub origin_netuid: crate::types::NetUid,
    pub destination_netuid: crate::types::NetUid,
    pub amount: crate::types::AlphaBalance,
    pub min_amount_out: u64,
}

impl SwapBasket {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 150;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 54;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.origin_netuid, child, sink)?;
        crate::codec::encode::encode_type_42(&self.destination_netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.amount, child, sink)?;
        crate::codec::encode::encode_type_7(&self.min_amount_out, child, sink)?;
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

impl<'a> From<SwapBasket> for Call<'a> {
    fn from(value: SwapBasket) -> Self {
        Self::SwapBasket(value)
    }
}

impl<'a> From<SwapBasket> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapBasket) -> Self {
        Self::SubtensorModule(Call::SwapBasket(value))
    }
}

/// Call `SubtensorModule::SwapBasketMany` (pallet 7, call 151).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwapBasketMany<'a> {
    pub hotkey: crate::types::AccountId32,
    pub legs: &'a [(crate::types::NetUid, crate::types::NetUid, crate::types::AlphaBalance, u64)],
}

impl<'a> SwapBasketMany<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 151;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_199(&self.legs, child, sink)?;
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

impl<'a> From<SwapBasketMany<'a>> for Call<'a> {
    fn from(value: SwapBasketMany<'a>) -> Self {
        Self::SwapBasketMany(value)
    }
}

impl<'a> From<SwapBasketMany<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapBasketMany<'a>) -> Self {
        Self::SubtensorModule(Call::SwapBasketMany(value))
    }
}

/// Call `SubtensorModule::SudoSetRootClaimThreshold` (pallet 7, call 124).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetRootClaimThreshold {
    pub netuid: crate::types::NetUid,
    pub new_value: u64,
}

impl SudoSetRootClaimThreshold {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 124;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.new_value, child, sink)?;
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

impl<'a> From<SudoSetRootClaimThreshold> for Call<'a> {
    fn from(value: SudoSetRootClaimThreshold) -> Self {
        Self::SudoSetRootClaimThreshold(value)
    }
}

impl<'a> From<SudoSetRootClaimThreshold> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetRootClaimThreshold) -> Self {
        Self::SubtensorModule(Call::SudoSetRootClaimThreshold(value))
    }
}

/// Call `SubtensorModule::AnnounceColdkeySwap` (pallet 7, call 125).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnnounceColdkeySwap {
    pub new_coldkey_hash: crate::types::H256,
}

impl AnnounceColdkeySwap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 125;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_14(&self.new_coldkey_hash, child, sink)?;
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

impl<'a> From<AnnounceColdkeySwap> for Call<'a> {
    fn from(value: AnnounceColdkeySwap) -> Self {
        Self::AnnounceColdkeySwap(value)
    }
}

impl<'a> From<AnnounceColdkeySwap> for crate::calls::RuntimeCall<'a> {
    fn from(value: AnnounceColdkeySwap) -> Self {
        Self::SubtensorModule(Call::AnnounceColdkeySwap(value))
    }
}

/// Call `SubtensorModule::AnnounceColdkeySwapV2` (pallet 7, call 155).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnnounceColdkeySwapV2 {
    pub new_coldkey: crate::types::AccountId32,
}

impl AnnounceColdkeySwapV2 {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 155;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.new_coldkey, child, sink)?;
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

impl<'a> From<AnnounceColdkeySwapV2> for Call<'a> {
    fn from(value: AnnounceColdkeySwapV2) -> Self {
        Self::AnnounceColdkeySwapV2(value)
    }
}

impl<'a> From<AnnounceColdkeySwapV2> for crate::calls::RuntimeCall<'a> {
    fn from(value: AnnounceColdkeySwapV2) -> Self {
        Self::SubtensorModule(Call::AnnounceColdkeySwapV2(value))
    }
}

/// Call `SubtensorModule::SwapColdkeyAnnounced` (pallet 7, call 126).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwapColdkeyAnnounced {
    pub new_coldkey: crate::types::AccountId32,
}

impl SwapColdkeyAnnounced {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 126;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.new_coldkey, child, sink)?;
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

impl<'a> From<SwapColdkeyAnnounced> for Call<'a> {
    fn from(value: SwapColdkeyAnnounced) -> Self {
        Self::SwapColdkeyAnnounced(value)
    }
}

impl<'a> From<SwapColdkeyAnnounced> for crate::calls::RuntimeCall<'a> {
    fn from(value: SwapColdkeyAnnounced) -> Self {
        Self::SubtensorModule(Call::SwapColdkeyAnnounced(value))
    }
}

/// Call `SubtensorModule::DisputeColdkeySwap` (pallet 7, call 127).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DisputeColdkeySwap;

impl DisputeColdkeySwap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 127;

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

impl<'a> From<DisputeColdkeySwap> for Call<'a> {
    fn from(value: DisputeColdkeySwap) -> Self {
        Self::DisputeColdkeySwap(value)
    }
}

impl<'a> From<DisputeColdkeySwap> for crate::calls::RuntimeCall<'a> {
    fn from(value: DisputeColdkeySwap) -> Self {
        Self::SubtensorModule(Call::DisputeColdkeySwap(value))
    }
}

/// Call `SubtensorModule::ResetColdkeySwap` (pallet 7, call 128).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResetColdkeySwap {
    pub coldkey: crate::types::AccountId32,
}

impl ResetColdkeySwap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 128;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.coldkey, child, sink)?;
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

impl<'a> From<ResetColdkeySwap> for Call<'a> {
    fn from(value: ResetColdkeySwap) -> Self {
        Self::ResetColdkeySwap(value)
    }
}

impl<'a> From<ResetColdkeySwap> for crate::calls::RuntimeCall<'a> {
    fn from(value: ResetColdkeySwap) -> Self {
        Self::SubtensorModule(Call::ResetColdkeySwap(value))
    }
}

/// Call `SubtensorModule::ResetColdkeySwapKeepLocked` (pallet 7, call 156).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResetColdkeySwapKeepLocked {
    pub coldkey: crate::types::AccountId32,
}

impl ResetColdkeySwapKeepLocked {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 156;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.coldkey, child, sink)?;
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

impl<'a> From<ResetColdkeySwapKeepLocked> for Call<'a> {
    fn from(value: ResetColdkeySwapKeepLocked) -> Self {
        Self::ResetColdkeySwapKeepLocked(value)
    }
}

impl<'a> From<ResetColdkeySwapKeepLocked> for crate::calls::RuntimeCall<'a> {
    fn from(value: ResetColdkeySwapKeepLocked) -> Self {
        Self::SubtensorModule(Call::ResetColdkeySwapKeepLocked(value))
    }
}

/// Call `SubtensorModule::EnableVotingPowerTracking` (pallet 7, call 129).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnableVotingPowerTracking {
    pub netuid: crate::types::NetUid,
}

impl EnableVotingPowerTracking {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 129;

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

impl<'a> From<EnableVotingPowerTracking> for Call<'a> {
    fn from(value: EnableVotingPowerTracking) -> Self {
        Self::EnableVotingPowerTracking(value)
    }
}

impl<'a> From<EnableVotingPowerTracking> for crate::calls::RuntimeCall<'a> {
    fn from(value: EnableVotingPowerTracking) -> Self {
        Self::SubtensorModule(Call::EnableVotingPowerTracking(value))
    }
}

/// Call `SubtensorModule::DisableVotingPowerTracking` (pallet 7, call 130).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisableVotingPowerTracking {
    pub netuid: crate::types::NetUid,
}

impl DisableVotingPowerTracking {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 130;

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

impl<'a> From<DisableVotingPowerTracking> for Call<'a> {
    fn from(value: DisableVotingPowerTracking) -> Self {
        Self::DisableVotingPowerTracking(value)
    }
}

impl<'a> From<DisableVotingPowerTracking> for crate::calls::RuntimeCall<'a> {
    fn from(value: DisableVotingPowerTracking) -> Self {
        Self::SubtensorModule(Call::DisableVotingPowerTracking(value))
    }
}

/// Call `SubtensorModule::SudoSetVotingPowerEmaAlpha` (pallet 7, call 131).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoSetVotingPowerEmaAlpha {
    pub netuid: crate::types::NetUid,
    pub alpha: u64,
}

impl SudoSetVotingPowerEmaAlpha {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 131;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_7(&self.alpha, child, sink)?;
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

impl<'a> From<SudoSetVotingPowerEmaAlpha> for Call<'a> {
    fn from(value: SudoSetVotingPowerEmaAlpha) -> Self {
        Self::SudoSetVotingPowerEmaAlpha(value)
    }
}

impl<'a> From<SudoSetVotingPowerEmaAlpha> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoSetVotingPowerEmaAlpha) -> Self {
        Self::SubtensorModule(Call::SudoSetVotingPowerEmaAlpha(value))
    }
}

/// Call `SubtensorModule::AddStakeBurn` (pallet 7, call 132).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddStakeBurn {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::TaoBalance,
    pub limit: Option<crate::types::TaoBalance>,
}

impl AddStakeBurn {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 132;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_6(&self.amount, child, sink)?;
        crate::codec::encode::encode_type_119(&self.limit, child, sink)?;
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

impl<'a> From<AddStakeBurn> for Call<'a> {
    fn from(value: AddStakeBurn) -> Self {
        Self::AddStakeBurn(value)
    }
}

impl<'a> From<AddStakeBurn> for crate::calls::RuntimeCall<'a> {
    fn from(value: AddStakeBurn) -> Self {
        Self::SubtensorModule(Call::AddStakeBurn(value))
    }
}

/// Call `SubtensorModule::AddStakeAndLock` (pallet 7, call 180).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddStakeAndLock {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount_staked: crate::types::TaoBalance,
    pub limit_price: Option<crate::types::TaoBalance>,
    pub allow_partial: bool,
}

impl AddStakeAndLock {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 180;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_6(&self.amount_staked, child, sink)?;
        crate::codec::encode::encode_type_119(&self.limit_price, child, sink)?;
        crate::codec::encode::encode_type_10(&self.allow_partial, child, sink)?;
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

impl<'a> From<AddStakeAndLock> for Call<'a> {
    fn from(value: AddStakeAndLock) -> Self {
        Self::AddStakeAndLock(value)
    }
}

impl<'a> From<AddStakeAndLock> for crate::calls::RuntimeCall<'a> {
    fn from(value: AddStakeAndLock) -> Self {
        Self::SubtensorModule(Call::AddStakeAndLock(value))
    }
}

/// Call `SubtensorModule::ClearColdkeySwapAnnouncement` (pallet 7, call 133).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClearColdkeySwapAnnouncement;

impl ClearColdkeySwapAnnouncement {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 133;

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

impl<'a> From<ClearColdkeySwapAnnouncement> for Call<'a> {
    fn from(value: ClearColdkeySwapAnnouncement) -> Self {
        Self::ClearColdkeySwapAnnouncement(value)
    }
}

impl<'a> From<ClearColdkeySwapAnnouncement> for crate::calls::RuntimeCall<'a> {
    fn from(value: ClearColdkeySwapAnnouncement) -> Self {
        Self::SubtensorModule(Call::ClearColdkeySwapAnnouncement(value))
    }
}

/// Call `SubtensorModule::ReleaseOwnColdkeySwapDestinationReservation` (pallet 7, call 154).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReleaseOwnColdkeySwapDestinationReservation;

impl ReleaseOwnColdkeySwapDestinationReservation {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 154;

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

impl<'a> From<ReleaseOwnColdkeySwapDestinationReservation> for Call<'a> {
    fn from(value: ReleaseOwnColdkeySwapDestinationReservation) -> Self {
        Self::ReleaseOwnColdkeySwapDestinationReservation(value)
    }
}

impl<'a> From<ReleaseOwnColdkeySwapDestinationReservation> for crate::calls::RuntimeCall<'a> {
    fn from(value: ReleaseOwnColdkeySwapDestinationReservation) -> Self {
        Self::SubtensorModule(Call::ReleaseOwnColdkeySwapDestinationReservation(value))
    }
}

/// Call `SubtensorModule::RegisterLimit` (pallet 7, call 134).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterLimit {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
    pub limit_price: u64,
}

impl RegisterLimit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 134;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_7(&self.limit_price, child, sink)?;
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

impl<'a> From<RegisterLimit> for Call<'a> {
    fn from(value: RegisterLimit) -> Self {
        Self::RegisterLimit(value)
    }
}

impl<'a> From<RegisterLimit> for crate::calls::RuntimeCall<'a> {
    fn from(value: RegisterLimit) -> Self {
        Self::SubtensorModule(Call::RegisterLimit(value))
    }
}

/// Call `SubtensorModule::SetAutoParentDelegationEnabled` (pallet 7, call 135).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetAutoParentDelegationEnabled {
    pub hotkey: crate::types::AccountId32,
    pub enabled: bool,
}

impl SetAutoParentDelegationEnabled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 135;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 35;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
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

impl<'a> From<SetAutoParentDelegationEnabled> for Call<'a> {
    fn from(value: SetAutoParentDelegationEnabled) -> Self {
        Self::SetAutoParentDelegationEnabled(value)
    }
}

impl<'a> From<SetAutoParentDelegationEnabled> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetAutoParentDelegationEnabled) -> Self {
        Self::SubtensorModule(Call::SetAutoParentDelegationEnabled(value))
    }
}

/// Call `SubtensorModule::LockStake` (pallet 7, call 136).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockStake {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::AlphaBalance,
}

impl LockStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 136;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.amount, child, sink)?;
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

impl<'a> From<LockStake> for Call<'a> {
    fn from(value: LockStake) -> Self {
        Self::LockStake(value)
    }
}

impl<'a> From<LockStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: LockStake) -> Self {
        Self::SubtensorModule(Call::LockStake(value))
    }
}

/// Call `SubtensorModule::MoveLock` (pallet 7, call 137).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveLock {
    pub destination_hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
}

impl MoveLock {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 137;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 36;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.destination_hotkey, child, sink)?;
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

impl<'a> From<MoveLock> for Call<'a> {
    fn from(value: MoveLock) -> Self {
        Self::MoveLock(value)
    }
}

impl<'a> From<MoveLock> for crate::calls::RuntimeCall<'a> {
    fn from(value: MoveLock) -> Self {
        Self::SubtensorModule(Call::MoveLock(value))
    }
}

/// Call `SubtensorModule::SetPerpetualLock` (pallet 7, call 138).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetPerpetualLock {
    pub netuid: crate::types::NetUid,
    pub enabled: bool,
}

impl SetPerpetualLock {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 138;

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

impl<'a> From<SetPerpetualLock> for Call<'a> {
    fn from(value: SetPerpetualLock) -> Self {
        Self::SetPerpetualLock(value)
    }
}

impl<'a> From<SetPerpetualLock> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetPerpetualLock) -> Self {
        Self::SubtensorModule(Call::SetPerpetualLock(value))
    }
}

/// Call `SubtensorModule::SetTempo` (pallet 7, call 139).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetTempo {
    pub netuid: crate::types::NetUid,
    pub tempo: u16,
}

impl SetTempo {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 139;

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

impl<'a> From<SetTempo> for Call<'a> {
    fn from(value: SetTempo) -> Self {
        Self::SetTempo(value)
    }
}

impl<'a> From<SetTempo> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetTempo) -> Self {
        Self::SubtensorModule(Call::SetTempo(value))
    }
}

/// Call `SubtensorModule::SetActivityCutoffFactor` (pallet 7, call 140).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetActivityCutoffFactor {
    pub netuid: crate::types::NetUid,
    pub factor_milli: u32,
}

impl SetActivityCutoffFactor {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 140;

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

impl<'a> From<SetActivityCutoffFactor> for Call<'a> {
    fn from(value: SetActivityCutoffFactor) -> Self {
        Self::SetActivityCutoffFactor(value)
    }
}

impl<'a> From<SetActivityCutoffFactor> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetActivityCutoffFactor) -> Self {
        Self::SubtensorModule(Call::SetActivityCutoffFactor(value))
    }
}

/// Call `SubtensorModule::TriggerEpoch` (pallet 7, call 141).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerEpoch {
    pub netuid: crate::types::NetUid,
}

impl TriggerEpoch {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 141;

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

impl<'a> From<TriggerEpoch> for Call<'a> {
    fn from(value: TriggerEpoch) -> Self {
        Self::TriggerEpoch(value)
    }
}

impl<'a> From<TriggerEpoch> for crate::calls::RuntimeCall<'a> {
    fn from(value: TriggerEpoch) -> Self {
        Self::SubtensorModule(Call::TriggerEpoch(value))
    }
}

/// Call `SubtensorModule::SetRejectLockedAlpha` (pallet 7, call 142).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetRejectLockedAlpha {
    pub enabled: bool,
}

impl SetRejectLockedAlpha {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 142;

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

impl<'a> From<SetRejectLockedAlpha> for Call<'a> {
    fn from(value: SetRejectLockedAlpha) -> Self {
        Self::SetRejectLockedAlpha(value)
    }
}

impl<'a> From<SetRejectLockedAlpha> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetRejectLockedAlpha) -> Self {
        Self::SubtensorModule(Call::SetRejectLockedAlpha(value))
    }
}

/// Call `SubtensorModule::SetRejectStakingHotkeyGrowth` (pallet 7, call 153).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetRejectStakingHotkeyGrowth {
    pub enabled: bool,
}

impl SetRejectStakingHotkeyGrowth {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 153;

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

impl<'a> From<SetRejectStakingHotkeyGrowth> for Call<'a> {
    fn from(value: SetRejectStakingHotkeyGrowth) -> Self {
        Self::SetRejectStakingHotkeyGrowth(value)
    }
}

impl<'a> From<SetRejectStakingHotkeyGrowth> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetRejectStakingHotkeyGrowth) -> Self {
        Self::SubtensorModule(Call::SetRejectStakingHotkeyGrowth(value))
    }
}

/// Call `SubtensorModule::TransferStakeAndHotkey` (pallet 7, call 143).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferStakeAndHotkey {
    pub destination_coldkey: crate::types::AccountId32,
    pub origin_hotkey: crate::types::AccountId32,
    pub destination_hotkey: crate::types::AccountId32,
    pub origin_netuid: crate::types::NetUid,
    pub destination_netuid: crate::types::NetUid,
    pub alpha_amount: crate::types::AlphaBalance,
}

impl TransferStakeAndHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 143;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 110;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.destination_coldkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.origin_hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.destination_hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.origin_netuid, child, sink)?;
        crate::codec::encode::encode_type_42(&self.destination_netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha_amount, child, sink)?;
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

impl<'a> From<TransferStakeAndHotkey> for Call<'a> {
    fn from(value: TransferStakeAndHotkey) -> Self {
        Self::TransferStakeAndHotkey(value)
    }
}

impl<'a> From<TransferStakeAndHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: TransferStakeAndHotkey) -> Self {
        Self::SubtensorModule(Call::TransferStakeAndHotkey(value))
    }
}

/// Call `SubtensorModule::AddCollateral` (pallet 7, call 144).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddCollateral {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
    pub alpha: crate::types::AlphaBalance,
    pub limit_price: crate::types::TaoBalance,
}

impl AddCollateral {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 144;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 52;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha, child, sink)?;
        crate::codec::encode::encode_type_6(&self.limit_price, child, sink)?;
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

impl<'a> From<AddCollateral> for Call<'a> {
    fn from(value: AddCollateral) -> Self {
        Self::AddCollateral(value)
    }
}

impl<'a> From<AddCollateral> for crate::calls::RuntimeCall<'a> {
    fn from(value: AddCollateral) -> Self {
        Self::SubtensorModule(Call::AddCollateral(value))
    }
}

/// Call `SubtensorModule::SetMinCollateral` (pallet 7, call 145).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetMinCollateral {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
    pub min_locked: crate::types::AlphaBalance,
}

impl SetMinCollateral {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 145;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_44(&self.min_locked, child, sink)?;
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

impl<'a> From<SetMinCollateral> for Call<'a> {
    fn from(value: SetMinCollateral) -> Self {
        Self::SetMinCollateral(value)
    }
}

impl<'a> From<SetMinCollateral> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMinCollateral) -> Self {
        Self::SubtensorModule(Call::SetMinCollateral(value))
    }
}

/// Call `SubtensorModule::FeedTaoUsdPrice` (pallet 7, call 157).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FeedTaoUsdPrice {
    pub price: u64,
}

impl FeedTaoUsdPrice {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 157;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.price, child, sink)?;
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

impl<'a> From<FeedTaoUsdPrice> for Call<'a> {
    fn from(value: FeedTaoUsdPrice) -> Self {
        Self::FeedTaoUsdPrice(value)
    }
}

impl<'a> From<FeedTaoUsdPrice> for crate::calls::RuntimeCall<'a> {
    fn from(value: FeedTaoUsdPrice) -> Self {
        Self::SubtensorModule(Call::FeedTaoUsdPrice(value))
    }
}

/// Call `SubtensorModule::MintGamma` (pallet 7, call 166).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MintGamma {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::TaoBalance,
    pub min_amount_out: crate::types::GammaBalance,
    pub daily_spend_cap: Option<crate::types::GammaBalance>,
}

impl MintGamma {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 166;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_6(&self.amount, child, sink)?;
        crate::codec::encode::encode_type_76(&self.min_amount_out, child, sink)?;
        crate::codec::encode::encode_type_75(&self.daily_spend_cap, child, sink)?;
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

impl<'a> From<MintGamma> for Call<'a> {
    fn from(value: MintGamma) -> Self {
        Self::MintGamma(value)
    }
}

impl<'a> From<MintGamma> for crate::calls::RuntimeCall<'a> {
    fn from(value: MintGamma) -> Self {
        Self::SubtensorModule(Call::MintGamma(value))
    }
}

/// Call `SubtensorModule::MintGammaWithStake` (pallet 7, call 167).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MintGammaWithStake {
    pub origin_hotkey: crate::types::AccountId32,
    pub destination_hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub alpha_amount: crate::types::AlphaBalance,
    pub min_amount_out: crate::types::GammaBalance,
    pub daily_spend_cap: Option<crate::types::GammaBalance>,
}

impl MintGammaWithStake {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 167;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.origin_hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.destination_hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_44(&self.alpha_amount, child, sink)?;
        crate::codec::encode::encode_type_76(&self.min_amount_out, child, sink)?;
        crate::codec::encode::encode_type_75(&self.daily_spend_cap, child, sink)?;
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

impl<'a> From<MintGammaWithStake> for Call<'a> {
    fn from(value: MintGammaWithStake) -> Self {
        Self::MintGammaWithStake(value)
    }
}

impl<'a> From<MintGammaWithStake> for crate::calls::RuntimeCall<'a> {
    fn from(value: MintGammaWithStake) -> Self {
        Self::SubtensorModule(Call::MintGammaWithStake(value))
    }
}

/// Call `SubtensorModule::MoveGamma` (pallet 7, call 160).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveGamma {
    pub origin_hotkey: crate::types::AccountId32,
    pub destination_hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::GammaBalance,
}

impl MoveGamma {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 160;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 76;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.origin_hotkey, child, sink)?;
        crate::codec::encode::encode_type_0(&self.destination_hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_76(&self.amount, child, sink)?;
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

impl<'a> From<MoveGamma> for Call<'a> {
    fn from(value: MoveGamma) -> Self {
        Self::MoveGamma(value)
    }
}

impl<'a> From<MoveGamma> for crate::calls::RuntimeCall<'a> {
    fn from(value: MoveGamma) -> Self {
        Self::SubtensorModule(Call::MoveGamma(value))
    }
}

/// Call `SubtensorModule::CloseGammaDeposit` (pallet 7, call 161).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloseGammaDeposit {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
}

impl CloseGammaDeposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 161;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 36;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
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

impl<'a> From<CloseGammaDeposit> for Call<'a> {
    fn from(value: CloseGammaDeposit) -> Self {
        Self::CloseGammaDeposit(value)
    }
}

impl<'a> From<CloseGammaDeposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: CloseGammaDeposit) -> Self {
        Self::SubtensorModule(Call::CloseGammaDeposit(value))
    }
}

/// Call `SubtensorModule::SetGammaDepositDailySpendCap` (pallet 7, call 163).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetGammaDepositDailySpendCap {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub daily_spend_cap: Option<crate::types::GammaBalance>,
}

impl SetGammaDepositDailySpendCap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 163;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_75(&self.daily_spend_cap, child, sink)?;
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

impl<'a> From<SetGammaDepositDailySpendCap> for Call<'a> {
    fn from(value: SetGammaDepositDailySpendCap) -> Self {
        Self::SetGammaDepositDailySpendCap(value)
    }
}

impl<'a> From<SetGammaDepositDailySpendCap> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetGammaDepositDailySpendCap) -> Self {
        Self::SubtensorModule(Call::SetGammaDepositDailySpendCap(value))
    }
}

/// Call `SubtensorModule::SpendGamma` (pallet 7, call 168).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpendGamma {
    pub service: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::GammaBalance,
}

impl SpendGamma {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 168;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.service, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_76(&self.amount, child, sink)?;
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

impl<'a> From<SpendGamma> for Call<'a> {
    fn from(value: SpendGamma) -> Self {
        Self::SpendGamma(value)
    }
}

impl<'a> From<SpendGamma> for crate::calls::RuntimeCall<'a> {
    fn from(value: SpendGamma) -> Self {
        Self::SubtensorModule(Call::SpendGamma(value))
    }
}

/// Call `SubtensorModule::DepositGamma` (pallet 7, call 175).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepositGamma {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::GammaBalance,
    pub daily_spend_cap: Option<crate::types::GammaBalance>,
}

impl DepositGamma {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 175;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_76(&self.amount, child, sink)?;
        crate::codec::encode::encode_type_75(&self.daily_spend_cap, child, sink)?;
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

impl<'a> From<DepositGamma> for Call<'a> {
    fn from(value: DepositGamma) -> Self {
        Self::DepositGamma(value)
    }
}

impl<'a> From<DepositGamma> for crate::calls::RuntimeCall<'a> {
    fn from(value: DepositGamma) -> Self {
        Self::SubtensorModule(Call::DepositGamma(value))
    }
}

/// Call `SubtensorModule::WithdrawGamma` (pallet 7, call 176).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WithdrawGamma {
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::GammaBalance,
}

impl WithdrawGamma {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 176;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 44;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_76(&self.amount, child, sink)?;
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

impl<'a> From<WithdrawGamma> for Call<'a> {
    fn from(value: WithdrawGamma) -> Self {
        Self::WithdrawGamma(value)
    }
}

impl<'a> From<WithdrawGamma> for crate::calls::RuntimeCall<'a> {
    fn from(value: WithdrawGamma) -> Self {
        Self::SubtensorModule(Call::WithdrawGamma(value))
    }
}

/// Call `SubtensorModule::TransferGamma` (pallet 7, call 177).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferGamma {
    pub destination_coldkey: crate::types::AccountId32,
    pub origin_hotkey: Option<crate::types::AccountId32>,
    pub destination_hotkey: Option<crate::types::AccountId32>,
    pub netuid: crate::types::NetUid,
    pub amount: crate::types::GammaBalance,
}

impl TransferGamma {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 177;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.destination_coldkey, child, sink)?;
        crate::codec::encode::encode_type_81(&self.origin_hotkey, child, sink)?;
        crate::codec::encode::encode_type_81(&self.destination_hotkey, child, sink)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_76(&self.amount, child, sink)?;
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

impl<'a> From<TransferGamma> for Call<'a> {
    fn from(value: TransferGamma) -> Self {
        Self::TransferGamma(value)
    }
}

impl<'a> From<TransferGamma> for crate::calls::RuntimeCall<'a> {
    fn from(value: TransferGamma) -> Self {
        Self::SubtensorModule(Call::TransferGamma(value))
    }
}

/// Call `SubtensorModule::SetService` (pallet 7, call 169).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetService<'a> {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
    pub url: &'a [u8],
}

impl<'a> SetService<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 169;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_77(&self.url, child, sink)?;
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

impl<'a> From<SetService<'a>> for Call<'a> {
    fn from(value: SetService<'a>) -> Self {
        Self::SetService(value)
    }
}

impl<'a> From<SetService<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetService<'a>) -> Self {
        Self::SubtensorModule(Call::SetService(value))
    }
}

/// Call `SubtensorModule::SetMechWeightDelegate` (pallet 7, call 170).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetMechWeightDelegate {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub delegate: Option<crate::types::AccountId32>,
}

impl SetMechWeightDelegate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 170;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_81(&self.delegate, child, sink)?;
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

impl<'a> From<SetMechWeightDelegate> for Call<'a> {
    fn from(value: SetMechWeightDelegate) -> Self {
        Self::SetMechWeightDelegate(value)
    }
}

impl<'a> From<SetMechWeightDelegate> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMechWeightDelegate) -> Self {
        Self::SubtensorModule(Call::SetMechWeightDelegate(value))
    }
}

/// Call `SubtensorModule::SetMechanismWeightsFor` (pallet 7, call 171).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetMechanismWeightsFor<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub hotkey: crate::types::AccountId32,
    pub dests: &'a [u16],
    pub weights: &'a [u16],
    pub version_key: u64,
}

impl<'a> SetMechanismWeightsFor<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 171;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_186(&self.dests, child, sink)?;
        crate::codec::encode::encode_type_186(&self.weights, child, sink)?;
        crate::codec::encode::encode_type_7(&self.version_key, child, sink)?;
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

impl<'a> From<SetMechanismWeightsFor<'a>> for Call<'a> {
    fn from(value: SetMechanismWeightsFor<'a>) -> Self {
        Self::SetMechanismWeightsFor(value)
    }
}

impl<'a> From<SetMechanismWeightsFor<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMechanismWeightsFor<'a>) -> Self {
        Self::SubtensorModule(Call::SetMechanismWeightsFor(value))
    }
}

/// Call `SubtensorModule::CommitMechanismWeightsFor` (pallet 7, call 172).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitMechanismWeightsFor {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub hotkey: crate::types::AccountId32,
    pub commit_hash: crate::types::H256,
}

impl CommitMechanismWeightsFor {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 172;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 69;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_14(&self.commit_hash, child, sink)?;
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

impl<'a> From<CommitMechanismWeightsFor> for Call<'a> {
    fn from(value: CommitMechanismWeightsFor) -> Self {
        Self::CommitMechanismWeightsFor(value)
    }
}

impl<'a> From<CommitMechanismWeightsFor> for crate::calls::RuntimeCall<'a> {
    fn from(value: CommitMechanismWeightsFor) -> Self {
        Self::SubtensorModule(Call::CommitMechanismWeightsFor(value))
    }
}

/// Call `SubtensorModule::RevealMechanismWeightsFor` (pallet 7, call 173).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RevealMechanismWeightsFor<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub hotkey: crate::types::AccountId32,
    pub uids: &'a [u16],
    pub values: &'a [u16],
    pub salt: &'a [u16],
    pub version_key: u64,
}

impl<'a> RevealMechanismWeightsFor<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 173;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_186(&self.uids, child, sink)?;
        crate::codec::encode::encode_type_186(&self.values, child, sink)?;
        crate::codec::encode::encode_type_186(&self.salt, child, sink)?;
        crate::codec::encode::encode_type_7(&self.version_key, child, sink)?;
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

impl<'a> From<RevealMechanismWeightsFor<'a>> for Call<'a> {
    fn from(value: RevealMechanismWeightsFor<'a>) -> Self {
        Self::RevealMechanismWeightsFor(value)
    }
}

impl<'a> From<RevealMechanismWeightsFor<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RevealMechanismWeightsFor<'a>) -> Self {
        Self::SubtensorModule(Call::RevealMechanismWeightsFor(value))
    }
}

/// Call `SubtensorModule::CommitTimelockedMechanismWeightsFor` (pallet 7, call 174).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitTimelockedMechanismWeightsFor<'a> {
    pub netuid: crate::types::NetUid,
    pub mecid: crate::types::MechId,
    pub hotkey: crate::types::AccountId32,
    pub commit: &'a [u8],
    pub reveal_round: u64,
    pub commit_reveal_version: u16,
}

impl<'a> CommitTimelockedMechanismWeightsFor<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 174;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_80(&self.mecid, child, sink)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_192(&self.commit, child, sink)?;
        crate::codec::encode::encode_type_7(&self.reveal_round, child, sink)?;
        crate::codec::encode::encode_type_43(&self.commit_reveal_version, child, sink)?;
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

impl<'a> From<CommitTimelockedMechanismWeightsFor<'a>> for Call<'a> {
    fn from(value: CommitTimelockedMechanismWeightsFor<'a>) -> Self {
        Self::CommitTimelockedMechanismWeightsFor(value)
    }
}

impl<'a> From<CommitTimelockedMechanismWeightsFor<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CommitTimelockedMechanismWeightsFor<'a>) -> Self {
        Self::SubtensorModule(Call::CommitTimelockedMechanismWeightsFor(value))
    }
}

/// Call `SubtensorModule::DisassociateHotkey` (pallet 7, call 178).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DisassociateHotkey {
    pub hotkey: crate::types::AccountId32,
}

impl DisassociateHotkey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 178;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<DisassociateHotkey> for Call<'a> {
    fn from(value: DisassociateHotkey) -> Self {
        Self::DisassociateHotkey(value)
    }
}

impl<'a> From<DisassociateHotkey> for crate::calls::RuntimeCall<'a> {
    fn from(value: DisassociateHotkey) -> Self {
        Self::SubtensorModule(Call::DisassociateHotkey(value))
    }
}

/// Call `SubtensorModule::SubnetOwnerRemark` (pallet 7, call 181).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetOwnerRemark<'a> {
    pub netuid: crate::types::NetUid,
    pub remark: &'a [u8],
}

impl<'a> SubnetOwnerRemark<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 181;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_42(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_15(&self.remark, child, sink)?;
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

impl<'a> From<SubnetOwnerRemark<'a>> for Call<'a> {
    fn from(value: SubnetOwnerRemark<'a>) -> Self {
        Self::SubnetOwnerRemark(value)
    }
}

impl<'a> From<SubnetOwnerRemark<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SubnetOwnerRemark<'a>) -> Self {
        Self::SubtensorModule(Call::SubnetOwnerRemark(value))
    }
}

/// Call `SubtensorModule::RedeemBasket` (pallet 7, call 182).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RedeemBasket {
    pub hotkey: crate::types::AccountId32,
    pub shares: Option<u64>,
    pub min_tao_out: crate::types::TaoBalance,
}

impl RedeemBasket {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 182;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.hotkey, child, sink)?;
        crate::codec::encode::encode_type_202(&self.shares, child, sink)?;
        crate::codec::encode::encode_type_6(&self.min_tao_out, child, sink)?;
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

impl<'a> From<RedeemBasket> for Call<'a> {
    fn from(value: RedeemBasket) -> Self {
        Self::RedeemBasket(value)
    }
}

impl<'a> From<RedeemBasket> for crate::calls::RuntimeCall<'a> {
    fn from(value: RedeemBasket) -> Self {
        Self::SubtensorModule(Call::RedeemBasket(value))
    }
}

/// Call `SubtensorModule::AllowColdkeySwapFrom` (pallet 7, call 201).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AllowColdkeySwapFrom {
    pub source_coldkey: Option<crate::types::AccountId32>,
}

impl AllowColdkeySwapFrom {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 7;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 201;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_81(&self.source_coldkey, child, sink)?;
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

impl<'a> From<AllowColdkeySwapFrom> for Call<'a> {
    fn from(value: AllowColdkeySwapFrom) -> Self {
        Self::AllowColdkeySwapFrom(value)
    }
}

impl<'a> From<AllowColdkeySwapFrom> for crate::calls::RuntimeCall<'a> {
    fn from(value: AllowColdkeySwapFrom) -> Self {
        Self::SubtensorModule(Call::AllowColdkeySwapFrom(value))
    }
}

/// All calls of pallet `SubtensorModule`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    SetWeights(SetWeights<'a>),
    SetMechanismWeights(SetMechanismWeights<'a>),
    BatchSetWeights(BatchSetWeights<'a>),
    CommitWeights(CommitWeights),
    CommitMechanismWeights(CommitMechanismWeights),
    BatchCommitWeights(BatchCommitWeights<'a>),
    RevealWeights(RevealWeights<'a>),
    RevealMechanismWeights(RevealMechanismWeights<'a>),
    CommitCrv3MechanismWeights(CommitCrv3MechanismWeights<'a>),
    BatchRevealWeights(BatchRevealWeights<'a>),
    DecreaseTake(DecreaseTake),
    IncreaseTake(IncreaseTake),
    AddStake(AddStake),
    RemoveStake(RemoveStake),
    ServeAxon(ServeAxon),
    ServeAxonTls(ServeAxonTls<'a>),
    ServePrometheus(ServePrometheus),
    Register(Register<'a>),
    RootRegister(RootRegister),
    BurnedRegister(BurnedRegister),
    PowRegister(PowRegister),
    SwapHotkey(SwapHotkey),
    SwapHotkeyV2(SwapHotkeyV2),
    SwapColdkey(SwapColdkey),
    SetChildkeyTake(SetChildkeyTake),
    SudoSetTxChildkeyTakeRateLimit(SudoSetTxChildkeyTakeRateLimit),
    SudoSetMinChildkeyTake(SudoSetMinChildkeyTake),
    SudoSetMaxChildkeyTake(SudoSetMaxChildkeyTake),
    RegisterNetwork(RegisterNetwork),
    DissolveNetwork(DissolveNetwork),
    SetChildren(SetChildren<'a>),
    ScheduleSwapColdkey(ScheduleSwapColdkey),
    SetIdentity(SetIdentity<'a>),
    SetSubnetIdentity(SetSubnetIdentity<'a>),
    RegisterNetworkWithIdentity(RegisterNetworkWithIdentity<'a>),
    UnstakeAll(UnstakeAll),
    UnstakeAllAlpha(UnstakeAllAlpha),
    MoveStake(MoveStake),
    TransferStake(TransferStake),
    SwapStake(SwapStake),
    AddStakeLimit(AddStakeLimit),
    RemoveStakeLimit(RemoveStakeLimit),
    SwapStakeLimit(SwapStakeLimit),
    MoveStakeLimit(MoveStakeLimit),
    TryAssociateHotkey(TryAssociateHotkey),
    StartCall(StartCall),
    AssociateEvmKey(AssociateEvmKey),
    AssociatePqEvmKey(AssociatePqEvmKey),
    RecycleAlpha(RecycleAlpha),
    BurnAlpha(BurnAlpha),
    SetPendingChildkeyCooldown(SetPendingChildkeyCooldown),
    RemoveStakeFullLimit(RemoveStakeFullLimit),
    RegisterLeasedNetwork(RegisterLeasedNetwork),
    TerminateLease(TerminateLease),
    UpdateSymbol(UpdateSymbol<'a>),
    CommitTimelockedWeights(CommitTimelockedWeights<'a>),
    SetColdkeyAutoStakeHotkey(SetColdkeyAutoStakeHotkey),
    CommitTimelockedMechanismWeights(CommitTimelockedMechanismWeights<'a>),
    RootDissolveNetwork(RootDissolveNetwork),
    ClaimRoot(ClaimRoot<'a>),
    ClaimRootWithHotkey(ClaimRootWithHotkey),
    StakeIntoBasket(StakeIntoBasket),
    SwapBasket(SwapBasket),
    SwapBasketMany(SwapBasketMany<'a>),
    SudoSetRootClaimThreshold(SudoSetRootClaimThreshold),
    AnnounceColdkeySwap(AnnounceColdkeySwap),
    AnnounceColdkeySwapV2(AnnounceColdkeySwapV2),
    SwapColdkeyAnnounced(SwapColdkeyAnnounced),
    DisputeColdkeySwap(DisputeColdkeySwap),
    ResetColdkeySwap(ResetColdkeySwap),
    ResetColdkeySwapKeepLocked(ResetColdkeySwapKeepLocked),
    EnableVotingPowerTracking(EnableVotingPowerTracking),
    DisableVotingPowerTracking(DisableVotingPowerTracking),
    SudoSetVotingPowerEmaAlpha(SudoSetVotingPowerEmaAlpha),
    AddStakeBurn(AddStakeBurn),
    AddStakeAndLock(AddStakeAndLock),
    ClearColdkeySwapAnnouncement(ClearColdkeySwapAnnouncement),
    ReleaseOwnColdkeySwapDestinationReservation(ReleaseOwnColdkeySwapDestinationReservation),
    RegisterLimit(RegisterLimit),
    SetAutoParentDelegationEnabled(SetAutoParentDelegationEnabled),
    LockStake(LockStake),
    MoveLock(MoveLock),
    SetPerpetualLock(SetPerpetualLock),
    SetTempo(SetTempo),
    SetActivityCutoffFactor(SetActivityCutoffFactor),
    TriggerEpoch(TriggerEpoch),
    SetRejectLockedAlpha(SetRejectLockedAlpha),
    SetRejectStakingHotkeyGrowth(SetRejectStakingHotkeyGrowth),
    TransferStakeAndHotkey(TransferStakeAndHotkey),
    AddCollateral(AddCollateral),
    SetMinCollateral(SetMinCollateral),
    FeedTaoUsdPrice(FeedTaoUsdPrice),
    MintGamma(MintGamma),
    MintGammaWithStake(MintGammaWithStake),
    MoveGamma(MoveGamma),
    CloseGammaDeposit(CloseGammaDeposit),
    SetGammaDepositDailySpendCap(SetGammaDepositDailySpendCap),
    SpendGamma(SpendGamma),
    DepositGamma(DepositGamma),
    WithdrawGamma(WithdrawGamma),
    TransferGamma(TransferGamma),
    SetService(SetService<'a>),
    SetMechWeightDelegate(SetMechWeightDelegate),
    SetMechanismWeightsFor(SetMechanismWeightsFor<'a>),
    CommitMechanismWeightsFor(CommitMechanismWeightsFor),
    RevealMechanismWeightsFor(RevealMechanismWeightsFor<'a>),
    CommitTimelockedMechanismWeightsFor(CommitTimelockedMechanismWeightsFor<'a>),
    DisassociateHotkey(DisassociateHotkey),
    SubnetOwnerRemark(SubnetOwnerRemark<'a>),
    RedeemBasket(RedeemBasket),
    AllowColdkeySwapFrom(AllowColdkeySwapFrom),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::SubtensorModule(value)
    }
}
