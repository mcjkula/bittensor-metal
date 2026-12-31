//! Call encoders for pallet `Multisig` (index 13).

/// Call `Multisig::AsMultiThreshold1` (pallet 13, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsMultiThreshold1<'a> {
    pub other_signatories: &'a [crate::types::AccountId32],
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> AsMultiThreshold1<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_162(self.call, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<AsMultiThreshold1<'a>> for Call<'a> {
    fn from(value: AsMultiThreshold1<'a>) -> Self {
        Self::AsMultiThreshold1(value)
    }
}

impl<'a> From<AsMultiThreshold1<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AsMultiThreshold1<'a>) -> Self {
        Self::Multisig(Call::AsMultiThreshold1(value))
    }
}

/// Call `Multisig::AsMulti` (pallet 13, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsMulti<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub maybe_timepoint: Option<crate::types::Timepoint>,
    pub call: &'a crate::calls::RuntimeCall<'a>,
    pub max_weight: crate::types::Weight,
}

impl<'a> AsMulti<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_210(&self.maybe_timepoint, child, sink)?;
        crate::codec::encode::encode_type_162(self.call, child, sink)?;
        crate::codec::encode::encode_type_12(&self.max_weight, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<AsMulti<'a>> for Call<'a> {
    fn from(value: AsMulti<'a>) -> Self {
        Self::AsMulti(value)
    }
}

impl<'a> From<AsMulti<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AsMulti<'a>) -> Self {
        Self::Multisig(Call::AsMulti(value))
    }
}

/// Call `Multisig::ApproveAsMulti` (pallet 13, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ApproveAsMulti<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub maybe_timepoint: Option<crate::types::Timepoint>,
    pub call_hash: [u8; 32],
    pub max_weight: crate::types::Weight,
}

impl<'a> ApproveAsMulti<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_210(&self.maybe_timepoint, child, sink)?;
        crate::codec::encode::encode_type_1(&self.call_hash, child, sink)?;
        crate::codec::encode::encode_type_12(&self.max_weight, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ApproveAsMulti<'a>> for Call<'a> {
    fn from(value: ApproveAsMulti<'a>) -> Self {
        Self::ApproveAsMulti(value)
    }
}

impl<'a> From<ApproveAsMulti<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ApproveAsMulti<'a>) -> Self {
        Self::Multisig(Call::ApproveAsMulti(value))
    }
}

/// Call `Multisig::CancelAsMulti` (pallet 13, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CancelAsMulti<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub timepoint: crate::types::Timepoint,
    pub call_hash: [u8; 32],
}

impl<'a> CancelAsMulti<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_86(&self.timepoint, child, sink)?;
        crate::codec::encode::encode_type_1(&self.call_hash, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<CancelAsMulti<'a>> for Call<'a> {
    fn from(value: CancelAsMulti<'a>) -> Self {
        Self::CancelAsMulti(value)
    }
}

impl<'a> From<CancelAsMulti<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CancelAsMulti<'a>) -> Self {
        Self::Multisig(Call::CancelAsMulti(value))
    }
}

/// Call `Multisig::PokeDeposit` (pallet 13, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PokeDeposit<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub call_hash: [u8; 32],
}

impl<'a> PokeDeposit<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_1(&self.call_hash, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<PokeDeposit<'a>> for Call<'a> {
    fn from(value: PokeDeposit<'a>) -> Self {
        Self::PokeDeposit(value)
    }
}

impl<'a> From<PokeDeposit<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: PokeDeposit<'a>) -> Self {
        Self::Multisig(Call::PokeDeposit(value))
    }
}

/// Call `Multisig::AsMultiThreshold1Safe` (pallet 13, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsMultiThreshold1Safe<'a> {
    pub other_signatories: &'a [crate::types::AccountId32],
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> AsMultiThreshold1Safe<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_162(self.call, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<AsMultiThreshold1Safe<'a>> for Call<'a> {
    fn from(value: AsMultiThreshold1Safe<'a>) -> Self {
        Self::AsMultiThreshold1Safe(value)
    }
}

impl<'a> From<AsMultiThreshold1Safe<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AsMultiThreshold1Safe<'a>) -> Self {
        Self::Multisig(Call::AsMultiThreshold1Safe(value))
    }
}

/// Call `Multisig::AsMultiSafe` (pallet 13, call 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsMultiSafe<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub maybe_timepoint: Option<crate::types::Timepoint>,
    pub call: &'a crate::calls::RuntimeCall<'a>,
    pub max_weight: crate::types::Weight,
}

impl<'a> AsMultiSafe<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_210(&self.maybe_timepoint, child, sink)?;
        crate::codec::encode::encode_type_162(self.call, child, sink)?;
        crate::codec::encode::encode_type_12(&self.max_weight, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<AsMultiSafe<'a>> for Call<'a> {
    fn from(value: AsMultiSafe<'a>) -> Self {
        Self::AsMultiSafe(value)
    }
}

impl<'a> From<AsMultiSafe<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AsMultiSafe<'a>) -> Self {
        Self::Multisig(Call::AsMultiSafe(value))
    }
}

/// Call `Multisig::ApproveAsMultiSafe` (pallet 13, call 7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ApproveAsMultiSafe<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub maybe_timepoint: Option<crate::types::Timepoint>,
    pub call_hash: [u8; 32],
    pub max_weight: crate::types::Weight,
}

impl<'a> ApproveAsMultiSafe<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_210(&self.maybe_timepoint, child, sink)?;
        crate::codec::encode::encode_type_1(&self.call_hash, child, sink)?;
        crate::codec::encode::encode_type_12(&self.max_weight, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ApproveAsMultiSafe<'a>> for Call<'a> {
    fn from(value: ApproveAsMultiSafe<'a>) -> Self {
        Self::ApproveAsMultiSafe(value)
    }
}

impl<'a> From<ApproveAsMultiSafe<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ApproveAsMultiSafe<'a>) -> Self {
        Self::Multisig(Call::ApproveAsMultiSafe(value))
    }
}

/// Call `Multisig::CancelAsMultiSafe` (pallet 13, call 8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CancelAsMultiSafe<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub timepoint: crate::types::Timepoint,
    pub call_hash: [u8; 32],
}

impl<'a> CancelAsMultiSafe<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_86(&self.timepoint, child, sink)?;
        crate::codec::encode::encode_type_1(&self.call_hash, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<CancelAsMultiSafe<'a>> for Call<'a> {
    fn from(value: CancelAsMultiSafe<'a>) -> Self {
        Self::CancelAsMultiSafe(value)
    }
}

impl<'a> From<CancelAsMultiSafe<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CancelAsMultiSafe<'a>) -> Self {
        Self::Multisig(Call::CancelAsMultiSafe(value))
    }
}

/// Call `Multisig::PokeDepositSafe` (pallet 13, call 9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PokeDepositSafe<'a> {
    pub threshold: u16,
    pub other_signatories: &'a [crate::types::AccountId32],
    pub call_hash: [u8; 32],
}

impl<'a> PokeDepositSafe<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 13;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.threshold, child, sink)?;
        crate::codec::encode::encode_type_183(&self.other_signatories, child, sink)?;
        crate::codec::encode::encode_type_1(&self.call_hash, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<PokeDepositSafe<'a>> for Call<'a> {
    fn from(value: PokeDepositSafe<'a>) -> Self {
        Self::PokeDepositSafe(value)
    }
}

impl<'a> From<PokeDepositSafe<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: PokeDepositSafe<'a>) -> Self {
        Self::Multisig(Call::PokeDepositSafe(value))
    }
}

/// All calls of pallet `Multisig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    AsMultiThreshold1(AsMultiThreshold1<'a>),
    AsMulti(AsMulti<'a>),
    ApproveAsMulti(ApproveAsMulti<'a>),
    CancelAsMulti(CancelAsMulti<'a>),
    PokeDeposit(PokeDeposit<'a>),
    AsMultiThreshold1Safe(AsMultiThreshold1Safe<'a>),
    AsMultiSafe(AsMultiSafe<'a>),
    ApproveAsMultiSafe(ApproveAsMultiSafe<'a>),
    CancelAsMultiSafe(CancelAsMultiSafe<'a>),
    PokeDepositSafe(PokeDepositSafe<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Multisig(value)
    }
}
