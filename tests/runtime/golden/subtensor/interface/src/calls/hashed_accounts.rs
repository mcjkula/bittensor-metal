//! Call encoders for pallet `HashedAccounts` (index 33).

/// Call `HashedAccounts::Register` (pallet 33, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Register {
    pub descriptor: crate::types::RegistrationDescriptor,
}

impl Register {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 33;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_407(&self.descriptor, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Register> for Call<'a> {
    fn from(value: Register) -> Self {
        Self::Register(value)
    }
}

impl<'a> From<Register> for crate::calls::RuntimeCall<'a> {
    fn from(value: Register) -> Self {
        Self::HashedAccounts(Call::Register(value))
    }
}

/// Call `HashedAccounts::CheckRegistered` (pallet 33, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckRegistered {
    pub descriptor: crate::types::RegistrationDescriptor,
}

impl CheckRegistered {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 33;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_407(&self.descriptor, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<CheckRegistered> for Call<'a> {
    fn from(value: CheckRegistered) -> Self {
        Self::CheckRegistered(value)
    }
}

impl<'a> From<CheckRegistered> for crate::calls::RuntimeCall<'a> {
    fn from(value: CheckRegistered) -> Self {
        Self::HashedAccounts(Call::CheckRegistered(value))
    }
}

/// Call `HashedAccounts::RegisterDerived` (pallet 33, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterDerived<'a> {
    pub descriptor: crate::types::DerivedDescriptor<'a>,
}

impl<'a> RegisterDerived<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 33;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_411(&self.descriptor, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<RegisterDerived<'a>> for Call<'a> {
    fn from(value: RegisterDerived<'a>) -> Self {
        Self::RegisterDerived(value)
    }
}

impl<'a> From<RegisterDerived<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RegisterDerived<'a>) -> Self {
        Self::HashedAccounts(Call::RegisterDerived(value))
    }
}

/// Call `HashedAccounts::RegisterDerivedSponsored` (pallet 33, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterDerivedSponsored<'a> {
    pub descriptor: crate::types::DerivedDescriptor<'a>,
    pub deposit_payer: crate::types::AccountId32,
}

impl<'a> RegisterDerivedSponsored<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 33;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_411(&self.descriptor, child, sink)?;
        crate::codec::encode::encode_type_0(&self.deposit_payer, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<RegisterDerivedSponsored<'a>> for Call<'a> {
    fn from(value: RegisterDerivedSponsored<'a>) -> Self {
        Self::RegisterDerivedSponsored(value)
    }
}

impl<'a> From<RegisterDerivedSponsored<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RegisterDerivedSponsored<'a>) -> Self {
        Self::HashedAccounts(Call::RegisterDerivedSponsored(value))
    }
}

/// Call `HashedAccounts::CheckDerived` (pallet 33, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckDerived<'a> {
    pub descriptor: crate::types::DerivedDescriptor<'a>,
}

impl<'a> CheckDerived<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 33;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_411(&self.descriptor, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<CheckDerived<'a>> for Call<'a> {
    fn from(value: CheckDerived<'a>) -> Self {
        Self::CheckDerived(value)
    }
}

impl<'a> From<CheckDerived<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CheckDerived<'a>) -> Self {
        Self::HashedAccounts(Call::CheckDerived(value))
    }
}

/// Call `HashedAccounts::CheckRegistrationDeposit` (pallet 33, call 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CheckRegistrationDeposit {
    pub max_deposit: crate::types::TaoBalance,
}

impl CheckRegistrationDeposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 33;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_6(&self.max_deposit, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<CheckRegistrationDeposit> for Call<'a> {
    fn from(value: CheckRegistrationDeposit) -> Self {
        Self::CheckRegistrationDeposit(value)
    }
}

impl<'a> From<CheckRegistrationDeposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: CheckRegistrationDeposit) -> Self {
        Self::HashedAccounts(Call::CheckRegistrationDeposit(value))
    }
}

/// All calls of pallet `HashedAccounts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Register(Register),
    CheckRegistered(CheckRegistered),
    RegisterDerived(RegisterDerived<'a>),
    RegisterDerivedSponsored(RegisterDerivedSponsored<'a>),
    CheckDerived(CheckDerived<'a>),
    CheckRegistrationDeposit(CheckRegistrationDeposit),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::HashedAccounts(value)
    }
}
