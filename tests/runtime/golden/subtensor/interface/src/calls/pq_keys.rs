//! Call encoders for pallet `PqKeys` (index 34).

/// Call `PqKeys::MigrateWithProof` (pallet 34, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrateWithProof<'a> {
    pub address: crate::types::AccountId32,
    pub descriptor: crate::types::SubtensorHashedDescriptor,
    pub proof: &'a [u8],
}

impl<'a> MigrateWithProof<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.address, child, sink)?;
        crate::codec::encode::encode_type_436(&self.descriptor, child, sink)?;
        crate::codec::encode::encode_type_441(&self.proof, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<MigrateWithProof<'a>> for Call<'a> {
    fn from(value: MigrateWithProof<'a>) -> Self {
        Self::MigrateWithProof(value)
    }
}

impl<'a> From<MigrateWithProof<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: MigrateWithProof<'a>) -> Self {
        Self::PqKeys(Call::MigrateWithProof(value))
    }
}

/// Call `PqKeys::BindWithEcSignature` (pallet 34, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindWithEcSignature<'a> {
    pub scheme: crate::types::PqScheme,
    pub pq_public: &'a [u8],
    pub pq_signature: &'a [u8],
}

impl<'a> BindWithEcSignature<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_131(&self.scheme, child, sink)?;
        crate::codec::encode::encode_type_400(&self.pq_public, child, sink)?;
        crate::codec::encode::encode_type_363(&self.pq_signature, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<BindWithEcSignature<'a>> for Call<'a> {
    fn from(value: BindWithEcSignature<'a>) -> Self {
        Self::BindWithEcSignature(value)
    }
}

impl<'a> From<BindWithEcSignature<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: BindWithEcSignature<'a>) -> Self {
        Self::PqKeys(Call::BindWithEcSignature(value))
    }
}

/// Call `PqKeys::MigrateWithSeedProof` (pallet 34, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrateWithSeedProof<'a> {
    pub address: crate::types::AccountId32,
    pub statement: crate::types::SeedStatement,
    pub descriptor: crate::types::SubtensorHashedDescriptor,
    pub proof: &'a [u8],
}

impl<'a> MigrateWithSeedProof<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.address, child, sink)?;
        crate::codec::encode::encode_type_442(&self.statement, child, sink)?;
        crate::codec::encode::encode_type_436(&self.descriptor, child, sink)?;
        crate::codec::encode::encode_type_441(&self.proof, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<MigrateWithSeedProof<'a>> for Call<'a> {
    fn from(value: MigrateWithSeedProof<'a>) -> Self {
        Self::MigrateWithSeedProof(value)
    }
}

impl<'a> From<MigrateWithSeedProof<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: MigrateWithSeedProof<'a>) -> Self {
        Self::PqKeys(Call::MigrateWithSeedProof(value))
    }
}

/// Call `PqKeys::MigrateH160WithProof` (pallet 34, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrateH160WithProof<'a> {
    pub address: crate::types::H160,
    pub descriptor: crate::types::SubtensorHashedDescriptor,
    pub proof: &'a [u8],
}

impl<'a> MigrateH160WithProof<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.address, child, sink)?;
        crate::codec::encode::encode_type_436(&self.descriptor, child, sink)?;
        crate::codec::encode::encode_type_441(&self.proof, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<MigrateH160WithProof<'a>> for Call<'a> {
    fn from(value: MigrateH160WithProof<'a>) -> Self {
        Self::MigrateH160WithProof(value)
    }
}

impl<'a> From<MigrateH160WithProof<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: MigrateH160WithProof<'a>) -> Self {
        Self::PqKeys(Call::MigrateH160WithProof(value))
    }
}

/// Call `PqKeys::MigrateWithCommitment` (pallet 34, call 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrateWithCommitment<'a> {
    pub address: crate::types::AccountId32,
    pub commitment: crate::types::KeyCommitment,
    pub proof: &'a [u8],
}

impl<'a> MigrateWithCommitment<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.address, child, sink)?;
        crate::codec::encode::encode_type_132(&self.commitment, child, sink)?;
        crate::codec::encode::encode_type_441(&self.proof, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<MigrateWithCommitment<'a>> for Call<'a> {
    fn from(value: MigrateWithCommitment<'a>) -> Self {
        Self::MigrateWithCommitment(value)
    }
}

impl<'a> From<MigrateWithCommitment<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: MigrateWithCommitment<'a>) -> Self {
        Self::PqKeys(Call::MigrateWithCommitment(value))
    }
}

/// Call `PqKeys::BindWithCommitment` (pallet 34, call 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindWithCommitment {
    pub commitment: crate::types::KeyCommitment,
}

impl BindWithCommitment {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_132(&self.commitment, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<BindWithCommitment> for Call<'a> {
    fn from(value: BindWithCommitment) -> Self {
        Self::BindWithCommitment(value)
    }
}

impl<'a> From<BindWithCommitment> for crate::calls::RuntimeCall<'a> {
    fn from(value: BindWithCommitment) -> Self {
        Self::PqKeys(Call::BindWithCommitment(value))
    }
}

/// Call `PqKeys::MigrateWithSeedCommitment` (pallet 34, call 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrateWithSeedCommitment<'a> {
    pub address: crate::types::AccountId32,
    pub statement: crate::types::SeedStatement,
    pub commitment: crate::types::KeyCommitment,
    pub proof: &'a [u8],
}

impl<'a> MigrateWithSeedCommitment<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.address, child, sink)?;
        crate::codec::encode::encode_type_442(&self.statement, child, sink)?;
        crate::codec::encode::encode_type_132(&self.commitment, child, sink)?;
        crate::codec::encode::encode_type_441(&self.proof, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<MigrateWithSeedCommitment<'a>> for Call<'a> {
    fn from(value: MigrateWithSeedCommitment<'a>) -> Self {
        Self::MigrateWithSeedCommitment(value)
    }
}

impl<'a> From<MigrateWithSeedCommitment<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: MigrateWithSeedCommitment<'a>) -> Self {
        Self::PqKeys(Call::MigrateWithSeedCommitment(value))
    }
}

/// Call `PqKeys::MigrateH160WithCommitment` (pallet 34, call 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MigrateH160WithCommitment<'a> {
    pub address: crate::types::H160,
    pub commitment: crate::types::KeyCommitment,
    pub proof: &'a [u8],
}

impl<'a> MigrateH160WithCommitment<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.address, child, sink)?;
        crate::codec::encode::encode_type_132(&self.commitment, child, sink)?;
        crate::codec::encode::encode_type_441(&self.proof, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<MigrateH160WithCommitment<'a>> for Call<'a> {
    fn from(value: MigrateH160WithCommitment<'a>) -> Self {
        Self::MigrateH160WithCommitment(value)
    }
}

impl<'a> From<MigrateH160WithCommitment<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: MigrateH160WithCommitment<'a>) -> Self {
        Self::PqKeys(Call::MigrateH160WithCommitment(value))
    }
}

/// Call `PqKeys::BindH160WithCommitment` (pallet 34, call 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindH160WithCommitment {
    pub address: crate::types::H160,
    pub commitment: crate::types::KeyCommitment,
    pub eth_signature: [u8; 65],
}

impl BindH160WithCommitment {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 11;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.address, child, sink)?;
        crate::codec::encode::encode_type_132(&self.commitment, child, sink)?;
        crate::codec::encode::encode_type_195(&self.eth_signature, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<BindH160WithCommitment> for Call<'a> {
    fn from(value: BindH160WithCommitment) -> Self {
        Self::BindH160WithCommitment(value)
    }
}

impl<'a> From<BindH160WithCommitment> for crate::calls::RuntimeCall<'a> {
    fn from(value: BindH160WithCommitment) -> Self {
        Self::PqKeys(Call::BindH160WithCommitment(value))
    }
}

/// Call `PqKeys::SetEcFrozen` (pallet 34, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetEcFrozen {
    pub frozen: bool,
}

impl SetEcFrozen {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<SetEcFrozen> for Call<'a> {
    fn from(value: SetEcFrozen) -> Self {
        Self::SetEcFrozen(value)
    }
}

impl<'a> From<SetEcFrozen> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetEcFrozen) -> Self {
        Self::PqKeys(Call::SetEcFrozen(value))
    }
}

/// Call `PqKeys::BindH160WithEcSignature` (pallet 34, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindH160WithEcSignature<'a> {
    pub address: crate::types::H160,
    pub scheme: crate::types::PqScheme,
    pub pq_public: &'a [u8],
    pub eth_signature: [u8; 65],
    pub pq_signature: &'a [u8],
}

impl<'a> BindH160WithEcSignature<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.address, child, sink)?;
        crate::codec::encode::encode_type_131(&self.scheme, child, sink)?;
        crate::codec::encode::encode_type_400(&self.pq_public, child, sink)?;
        crate::codec::encode::encode_type_195(&self.eth_signature, child, sink)?;
        crate::codec::encode::encode_type_399(&self.pq_signature, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<BindH160WithEcSignature<'a>> for Call<'a> {
    fn from(value: BindH160WithEcSignature<'a>) -> Self {
        Self::BindH160WithEcSignature(value)
    }
}

impl<'a> From<BindH160WithEcSignature<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: BindH160WithEcSignature<'a>) -> Self {
        Self::PqKeys(Call::BindH160WithEcSignature(value))
    }
}

/// Call `PqKeys::EvmCall` (pallet 34, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EvmCall<'a> {
    pub source: crate::types::H160,
    pub target: crate::types::H160,
    pub input: &'a [u8],
    pub value: crate::types::U256,
    pub gas_limit: u64,
    pub max_fee_per_gas: crate::types::U256,
    pub max_priority_fee_per_gas: Option<crate::types::U256>,
    pub access_list: &'a [(crate::types::H160, &'a [crate::types::H256])],
}

impl<'a> EvmCall<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.source, child, sink)?;
        crate::codec::encode::encode_type_55(&self.target, child, sink)?;
        crate::codec::encode::encode_type_15(&self.input, child, sink)?;
        crate::codec::encode::encode_type_114(&self.value, child, sink)?;
        crate::codec::encode::encode_type_7(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_114(&self.max_fee_per_gas, child, sink)?;
        crate::codec::encode::encode_type_385(&self.max_priority_fee_per_gas, child, sink)?;
        crate::codec::encode::encode_type_386(&self.access_list, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<EvmCall<'a>> for Call<'a> {
    fn from(value: EvmCall<'a>) -> Self {
        Self::EvmCall(value)
    }
}

impl<'a> From<EvmCall<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: EvmCall<'a>) -> Self {
        Self::PqKeys(Call::EvmCall(value))
    }
}

/// Call `PqKeys::EvmCreate` (pallet 34, call 12).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EvmCreate<'a> {
    pub source: crate::types::H160,
    pub init: &'a [u8],
    pub value: crate::types::U256,
    pub gas_limit: u64,
    pub max_fee_per_gas: crate::types::U256,
    pub max_priority_fee_per_gas: Option<crate::types::U256>,
    pub access_list: &'a [(crate::types::H160, &'a [crate::types::H256])],
}

impl<'a> EvmCreate<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.source, child, sink)?;
        crate::codec::encode::encode_type_15(&self.init, child, sink)?;
        crate::codec::encode::encode_type_114(&self.value, child, sink)?;
        crate::codec::encode::encode_type_7(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_114(&self.max_fee_per_gas, child, sink)?;
        crate::codec::encode::encode_type_385(&self.max_priority_fee_per_gas, child, sink)?;
        crate::codec::encode::encode_type_386(&self.access_list, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<EvmCreate<'a>> for Call<'a> {
    fn from(value: EvmCreate<'a>) -> Self {
        Self::EvmCreate(value)
    }
}

impl<'a> From<EvmCreate<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: EvmCreate<'a>) -> Self {
        Self::PqKeys(Call::EvmCreate(value))
    }
}

/// Call `PqKeys::EvmCreate2` (pallet 34, call 13).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EvmCreate2<'a> {
    pub source: crate::types::H160,
    pub init: &'a [u8],
    pub salt: crate::types::H256,
    pub value: crate::types::U256,
    pub gas_limit: u64,
    pub max_fee_per_gas: crate::types::U256,
    pub max_priority_fee_per_gas: Option<crate::types::U256>,
    pub access_list: &'a [(crate::types::H160, &'a [crate::types::H256])],
}

impl<'a> EvmCreate2<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 13;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.source, child, sink)?;
        crate::codec::encode::encode_type_15(&self.init, child, sink)?;
        crate::codec::encode::encode_type_14(&self.salt, child, sink)?;
        crate::codec::encode::encode_type_114(&self.value, child, sink)?;
        crate::codec::encode::encode_type_7(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_114(&self.max_fee_per_gas, child, sink)?;
        crate::codec::encode::encode_type_385(&self.max_priority_fee_per_gas, child, sink)?;
        crate::codec::encode::encode_type_386(&self.access_list, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<EvmCreate2<'a>> for Call<'a> {
    fn from(value: EvmCreate2<'a>) -> Self {
        Self::EvmCreate2(value)
    }
}

impl<'a> From<EvmCreate2<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: EvmCreate2<'a>) -> Self {
        Self::PqKeys(Call::EvmCreate2(value))
    }
}

/// Call `PqKeys::GovernanceRecover` (pallet 34, call 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GovernanceRecover<'a> {
    pub target: crate::types::RecoveryTarget,
    pub scheme: crate::types::PqScheme,
    pub pq_public: &'a [u8],
}

impl<'a> GovernanceRecover<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 14;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_443(&self.target, child, sink)?;
        crate::codec::encode::encode_type_131(&self.scheme, child, sink)?;
        crate::codec::encode::encode_type_400(&self.pq_public, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<GovernanceRecover<'a>> for Call<'a> {
    fn from(value: GovernanceRecover<'a>) -> Self {
        Self::GovernanceRecover(value)
    }
}

impl<'a> From<GovernanceRecover<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: GovernanceRecover<'a>) -> Self {
        Self::PqKeys(Call::GovernanceRecover(value))
    }
}

/// Call `PqKeys::BindSudoPqKey` (pallet 34, call 15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindSudoPqKey<'a> {
    pub scheme: crate::types::PqScheme,
    pub pq_public: &'a [u8],
    pub pq_signature: &'a [u8],
}

impl<'a> BindSudoPqKey<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 34;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 15;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_131(&self.scheme, child, sink)?;
        crate::codec::encode::encode_type_400(&self.pq_public, child, sink)?;
        crate::codec::encode::encode_type_363(&self.pq_signature, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<BindSudoPqKey<'a>> for Call<'a> {
    fn from(value: BindSudoPqKey<'a>) -> Self {
        Self::BindSudoPqKey(value)
    }
}

impl<'a> From<BindSudoPqKey<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: BindSudoPqKey<'a>) -> Self {
        Self::PqKeys(Call::BindSudoPqKey(value))
    }
}

/// All calls of pallet `PqKeys`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    MigrateWithProof(MigrateWithProof<'a>),
    BindWithEcSignature(BindWithEcSignature<'a>),
    MigrateWithSeedProof(MigrateWithSeedProof<'a>),
    MigrateH160WithProof(MigrateH160WithProof<'a>),
    MigrateWithCommitment(MigrateWithCommitment<'a>),
    BindWithCommitment(BindWithCommitment),
    MigrateWithSeedCommitment(MigrateWithSeedCommitment<'a>),
    MigrateH160WithCommitment(MigrateH160WithCommitment<'a>),
    BindH160WithCommitment(BindH160WithCommitment),
    SetEcFrozen(SetEcFrozen),
    BindH160WithEcSignature(BindH160WithEcSignature<'a>),
    EvmCall(EvmCall<'a>),
    EvmCreate(EvmCreate<'a>),
    EvmCreate2(EvmCreate2<'a>),
    GovernanceRecover(GovernanceRecover<'a>),
    BindSudoPqKey(BindSudoPqKey<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::PqKeys(value)
    }
}
