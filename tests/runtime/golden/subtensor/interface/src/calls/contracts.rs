//! Call encoders for pallet `Contracts` (index 29).

/// Call `Contracts::CallOldWeight` (pallet 29, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallOldWeight<'a> {
    pub dest: crate::types::MultiAddress<'a>,
    pub value: crate::types::TaoBalance,
    pub gas_limit: u64,
    pub storage_deposit_limit: Option<crate::types::TaoBalance>,
    pub data: &'a [u8],
}

impl<'a> CallOldWeight<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.dest, child, sink)?;
        crate::codec::encode::encode_type_166(&self.value, child, sink)?;
        crate::codec::encode::encode_type_13(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_385(&self.storage_deposit_limit, child, sink)?;
        crate::codec::encode::encode_type_15(&self.data, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<CallOldWeight<'a>> for PalletCall<'a> {
    fn from(value: CallOldWeight<'a>) -> Self {
        Self::CallOldWeight(value)
    }
}

impl<'a> From<CallOldWeight<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CallOldWeight<'a>) -> Self {
        Self::Contracts(PalletCall::CallOldWeight(value))
    }
}

/// Call `Contracts::InstantiateWithCodeOldWeight` (pallet 29, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstantiateWithCodeOldWeight<'a> {
    pub value: crate::types::TaoBalance,
    pub gas_limit: u64,
    pub storage_deposit_limit: Option<crate::types::TaoBalance>,
    pub code: &'a [u8],
    pub data: &'a [u8],
    pub salt: &'a [u8],
}

impl<'a> InstantiateWithCodeOldWeight<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_166(&self.value, child, sink)?;
        crate::codec::encode::encode_type_13(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_385(&self.storage_deposit_limit, child, sink)?;
        crate::codec::encode::encode_type_15(&self.code, child, sink)?;
        crate::codec::encode::encode_type_15(&self.data, child, sink)?;
        crate::codec::encode::encode_type_15(&self.salt, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<InstantiateWithCodeOldWeight<'a>> for PalletCall<'a> {
    fn from(value: InstantiateWithCodeOldWeight<'a>) -> Self {
        Self::InstantiateWithCodeOldWeight(value)
    }
}

impl<'a> From<InstantiateWithCodeOldWeight<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: InstantiateWithCodeOldWeight<'a>) -> Self {
        Self::Contracts(PalletCall::InstantiateWithCodeOldWeight(value))
    }
}

/// Call `Contracts::InstantiateOldWeight` (pallet 29, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstantiateOldWeight<'a> {
    pub value: crate::types::TaoBalance,
    pub gas_limit: u64,
    pub storage_deposit_limit: Option<crate::types::TaoBalance>,
    pub code_hash: crate::types::H256,
    pub data: &'a [u8],
    pub salt: &'a [u8],
}

impl<'a> InstantiateOldWeight<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_166(&self.value, child, sink)?;
        crate::codec::encode::encode_type_13(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_385(&self.storage_deposit_limit, child, sink)?;
        crate::codec::encode::encode_type_14(&self.code_hash, child, sink)?;
        crate::codec::encode::encode_type_15(&self.data, child, sink)?;
        crate::codec::encode::encode_type_15(&self.salt, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<InstantiateOldWeight<'a>> for PalletCall<'a> {
    fn from(value: InstantiateOldWeight<'a>) -> Self {
        Self::InstantiateOldWeight(value)
    }
}

impl<'a> From<InstantiateOldWeight<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: InstantiateOldWeight<'a>) -> Self {
        Self::Contracts(PalletCall::InstantiateOldWeight(value))
    }
}

/// Call `Contracts::UploadCode` (pallet 29, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UploadCode<'a> {
    pub code: &'a [u8],
    pub storage_deposit_limit: Option<crate::types::TaoBalance>,
    pub determinism: crate::types::Determinism,
}

impl<'a> UploadCode<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.code, child, sink)?;
        crate::codec::encode::encode_type_385(&self.storage_deposit_limit, child, sink)?;
        crate::codec::encode::encode_type_386(&self.determinism, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<UploadCode<'a>> for PalletCall<'a> {
    fn from(value: UploadCode<'a>) -> Self {
        Self::UploadCode(value)
    }
}

impl<'a> From<UploadCode<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: UploadCode<'a>) -> Self {
        Self::Contracts(PalletCall::UploadCode(value))
    }
}

/// Call `Contracts::RemoveCode` (pallet 29, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RemoveCode {
    pub code_hash: crate::types::H256,
}

impl RemoveCode {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_14(&self.code_hash, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<RemoveCode> for PalletCall<'a> {
    fn from(value: RemoveCode) -> Self {
        Self::RemoveCode(value)
    }
}

impl<'a> From<RemoveCode> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveCode) -> Self {
        Self::Contracts(PalletCall::RemoveCode(value))
    }
}

/// Call `Contracts::SetCode` (pallet 29, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetCode<'a> {
    pub dest: crate::types::MultiAddress<'a>,
    pub code_hash: crate::types::H256,
}

impl<'a> SetCode<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.dest, child, sink)?;
        crate::codec::encode::encode_type_14(&self.code_hash, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<SetCode<'a>> for PalletCall<'a> {
    fn from(value: SetCode<'a>) -> Self {
        Self::SetCode(value)
    }
}

impl<'a> From<SetCode<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetCode<'a>) -> Self {
        Self::Contracts(PalletCall::SetCode(value))
    }
}

/// Call `Contracts::Call` (pallet 29, call 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Call<'a> {
    pub dest: crate::types::MultiAddress<'a>,
    pub value: crate::types::TaoBalance,
    pub gas_limit: crate::types::Weight,
    pub storage_deposit_limit: Option<crate::types::TaoBalance>,
    pub data: &'a [u8],
}

impl<'a> Call<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.dest, child, sink)?;
        crate::codec::encode::encode_type_166(&self.value, child, sink)?;
        crate::codec::encode::encode_type_12(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_385(&self.storage_deposit_limit, child, sink)?;
        crate::codec::encode::encode_type_15(&self.data, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Call<'a>> for PalletCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Call(value)
    }
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Contracts(PalletCall::Call(value))
    }
}

/// Call `Contracts::InstantiateWithCode` (pallet 29, call 7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstantiateWithCode<'a> {
    pub value: crate::types::TaoBalance,
    pub gas_limit: crate::types::Weight,
    pub storage_deposit_limit: Option<crate::types::TaoBalance>,
    pub code: &'a [u8],
    pub data: &'a [u8],
    pub salt: &'a [u8],
}

impl<'a> InstantiateWithCode<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_166(&self.value, child, sink)?;
        crate::codec::encode::encode_type_12(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_385(&self.storage_deposit_limit, child, sink)?;
        crate::codec::encode::encode_type_15(&self.code, child, sink)?;
        crate::codec::encode::encode_type_15(&self.data, child, sink)?;
        crate::codec::encode::encode_type_15(&self.salt, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<InstantiateWithCode<'a>> for PalletCall<'a> {
    fn from(value: InstantiateWithCode<'a>) -> Self {
        Self::InstantiateWithCode(value)
    }
}

impl<'a> From<InstantiateWithCode<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: InstantiateWithCode<'a>) -> Self {
        Self::Contracts(PalletCall::InstantiateWithCode(value))
    }
}

/// Call `Contracts::Instantiate` (pallet 29, call 8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Instantiate<'a> {
    pub value: crate::types::TaoBalance,
    pub gas_limit: crate::types::Weight,
    pub storage_deposit_limit: Option<crate::types::TaoBalance>,
    pub code_hash: crate::types::H256,
    pub data: &'a [u8],
    pub salt: &'a [u8],
}

impl<'a> Instantiate<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_166(&self.value, child, sink)?;
        crate::codec::encode::encode_type_12(&self.gas_limit, child, sink)?;
        crate::codec::encode::encode_type_385(&self.storage_deposit_limit, child, sink)?;
        crate::codec::encode::encode_type_14(&self.code_hash, child, sink)?;
        crate::codec::encode::encode_type_15(&self.data, child, sink)?;
        crate::codec::encode::encode_type_15(&self.salt, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Instantiate<'a>> for PalletCall<'a> {
    fn from(value: Instantiate<'a>) -> Self {
        Self::Instantiate(value)
    }
}

impl<'a> From<Instantiate<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Instantiate<'a>) -> Self {
        Self::Contracts(PalletCall::Instantiate(value))
    }
}

/// Call `Contracts::Migrate` (pallet 29, call 9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Migrate {
    pub weight_limit: crate::types::Weight,
}

impl Migrate {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 29;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_12(&self.weight_limit, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Migrate> for PalletCall<'a> {
    fn from(value: Migrate) -> Self {
        Self::Migrate(value)
    }
}

impl<'a> From<Migrate> for crate::calls::RuntimeCall<'a> {
    fn from(value: Migrate) -> Self {
        Self::Contracts(PalletCall::Migrate(value))
    }
}

/// All calls of pallet `Contracts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalletCall<'a> {
    CallOldWeight(CallOldWeight<'a>),
    InstantiateWithCodeOldWeight(InstantiateWithCodeOldWeight<'a>),
    InstantiateOldWeight(InstantiateOldWeight<'a>),
    UploadCode(UploadCode<'a>),
    RemoveCode(RemoveCode),
    SetCode(SetCode<'a>),
    Call(Call<'a>),
    InstantiateWithCode(InstantiateWithCode<'a>),
    Instantiate(Instantiate<'a>),
    Migrate(Migrate),
}

impl<'a> From<PalletCall<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: PalletCall<'a>) -> Self {
        Self::Contracts(value)
    }
}
