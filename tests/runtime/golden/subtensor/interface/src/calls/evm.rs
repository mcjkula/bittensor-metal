//! Call encoders for pallet `Evm` (index 22).

/// Call `Evm::Withdraw` (pallet 22, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Withdraw {
    pub address: crate::types::H160,
    pub value: crate::types::TaoBalance,
}

impl Withdraw {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 22;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 30;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.address, child, sink)?;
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

impl<'a> From<Withdraw> for PalletCall<'a> {
    fn from(value: Withdraw) -> Self {
        Self::Withdraw(value)
    }
}

impl<'a> From<Withdraw> for crate::calls::RuntimeCall<'a> {
    fn from(value: Withdraw) -> Self {
        Self::Evm(PalletCall::Withdraw(value))
    }
}

/// Call `Evm::Call` (pallet 22, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Call<'a> {
    pub source: crate::types::H160,
    pub target: crate::types::H160,
    pub input: &'a [u8],
    pub value: crate::types::U256,
    pub gas_limit: u64,
    pub max_fee_per_gas: crate::types::U256,
    pub max_priority_fee_per_gas: Option<crate::types::U256>,
    pub nonce: Option<crate::types::U256>,
    pub access_list: &'a [(crate::types::H160, &'a [crate::types::H256])],
    pub authorization_list: &'a [crate::types::AuthorizationListItem],
}

impl<'a> Call<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 22;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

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
        crate::codec::encode::encode_type_385(&self.nonce, child, sink)?;
        crate::codec::encode::encode_type_386(&self.access_list, child, sink)?;
        crate::codec::encode::encode_type_381(&self.authorization_list, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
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
        Self::Evm(PalletCall::Call(value))
    }
}

/// Call `Evm::Create` (pallet 22, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Create<'a> {
    pub source: crate::types::H160,
    pub init: &'a [u8],
    pub value: crate::types::U256,
    pub gas_limit: u64,
    pub max_fee_per_gas: crate::types::U256,
    pub max_priority_fee_per_gas: Option<crate::types::U256>,
    pub nonce: Option<crate::types::U256>,
    pub access_list: &'a [(crate::types::H160, &'a [crate::types::H256])],
    pub authorization_list: &'a [crate::types::AuthorizationListItem],
}

impl<'a> Create<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 22;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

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
        crate::codec::encode::encode_type_385(&self.nonce, child, sink)?;
        crate::codec::encode::encode_type_386(&self.access_list, child, sink)?;
        crate::codec::encode::encode_type_381(&self.authorization_list, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Create<'a>> for PalletCall<'a> {
    fn from(value: Create<'a>) -> Self {
        Self::Create(value)
    }
}

impl<'a> From<Create<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Create<'a>) -> Self {
        Self::Evm(PalletCall::Create(value))
    }
}

/// Call `Evm::Create2` (pallet 22, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Create2<'a> {
    pub source: crate::types::H160,
    pub init: &'a [u8],
    pub salt: crate::types::H256,
    pub value: crate::types::U256,
    pub gas_limit: u64,
    pub max_fee_per_gas: crate::types::U256,
    pub max_priority_fee_per_gas: Option<crate::types::U256>,
    pub nonce: Option<crate::types::U256>,
    pub access_list: &'a [(crate::types::H160, &'a [crate::types::H256])],
    pub authorization_list: &'a [crate::types::AuthorizationListItem],
}

impl<'a> Create2<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 22;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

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
        crate::codec::encode::encode_type_385(&self.nonce, child, sink)?;
        crate::codec::encode::encode_type_386(&self.access_list, child, sink)?;
        crate::codec::encode::encode_type_381(&self.authorization_list, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Create2<'a>> for PalletCall<'a> {
    fn from(value: Create2<'a>) -> Self {
        Self::Create2(value)
    }
}

impl<'a> From<Create2<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Create2<'a>) -> Self {
        Self::Evm(PalletCall::Create2(value))
    }
}

/// Call `Evm::SetWhitelist` (pallet 22, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetWhitelist<'a> {
    pub new: &'a [crate::types::H160],
}

impl<'a> SetWhitelist<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 22;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_388(&self.new, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<SetWhitelist<'a>> for PalletCall<'a> {
    fn from(value: SetWhitelist<'a>) -> Self {
        Self::SetWhitelist(value)
    }
}

impl<'a> From<SetWhitelist<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetWhitelist<'a>) -> Self {
        Self::Evm(PalletCall::SetWhitelist(value))
    }
}

/// Call `Evm::DisableWhitelist` (pallet 22, call 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DisableWhitelist {
    pub disabled: bool,
}

impl DisableWhitelist {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 22;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_10(&self.disabled, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<DisableWhitelist> for PalletCall<'a> {
    fn from(value: DisableWhitelist) -> Self {
        Self::DisableWhitelist(value)
    }
}

impl<'a> From<DisableWhitelist> for crate::calls::RuntimeCall<'a> {
    fn from(value: DisableWhitelist) -> Self {
        Self::Evm(PalletCall::DisableWhitelist(value))
    }
}

/// Call `Evm::Deposit` (pallet 22, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Deposit {
    pub address: crate::types::H160,
    pub value: Option<crate::types::TaoBalance>,
}

impl Deposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 22;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_55(&self.address, child, sink)?;
        crate::codec::encode::encode_type_119(&self.value, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Deposit> for PalletCall<'a> {
    fn from(value: Deposit) -> Self {
        Self::Deposit(value)
    }
}

impl<'a> From<Deposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: Deposit) -> Self {
        Self::Evm(PalletCall::Deposit(value))
    }
}

/// All calls of pallet `Evm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalletCall<'a> {
    Withdraw(Withdraw),
    Call(Call<'a>),
    Create(Create<'a>),
    Create2(Create2<'a>),
    SetWhitelist(SetWhitelist<'a>),
    DisableWhitelist(DisableWhitelist),
    Deposit(Deposit),
}

impl<'a> From<PalletCall<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: PalletCall<'a>) -> Self {
        Self::Evm(value)
    }
}
