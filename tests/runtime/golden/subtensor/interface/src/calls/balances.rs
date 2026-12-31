//! Call encoders for pallet `Balances` (index 5).

/// Call `Balances::TransferAllowDeath` (pallet 5, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferAllowDeath<'a> {
    pub dest: crate::types::MultiAddress<'a>,
    pub value: crate::types::TaoBalance,
}

impl<'a> TransferAllowDeath<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.dest, child, sink)?;
        crate::codec::encode::encode_type_182(&self.value, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<TransferAllowDeath<'a>> for Call<'a> {
    fn from(value: TransferAllowDeath<'a>) -> Self {
        Self::TransferAllowDeath(value)
    }
}

impl<'a> From<TransferAllowDeath<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: TransferAllowDeath<'a>) -> Self {
        Self::Balances(Call::TransferAllowDeath(value))
    }
}

/// Call `Balances::ForceTransfer` (pallet 5, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForceTransfer<'a> {
    pub source: crate::types::MultiAddress<'a>,
    pub dest: crate::types::MultiAddress<'a>,
    pub value: crate::types::TaoBalance,
}

impl<'a> ForceTransfer<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.source, child, sink)?;
        crate::codec::encode::encode_type_180(&self.dest, child, sink)?;
        crate::codec::encode::encode_type_182(&self.value, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ForceTransfer<'a>> for Call<'a> {
    fn from(value: ForceTransfer<'a>) -> Self {
        Self::ForceTransfer(value)
    }
}

impl<'a> From<ForceTransfer<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceTransfer<'a>) -> Self {
        Self::Balances(Call::ForceTransfer(value))
    }
}

/// Call `Balances::TransferKeepAlive` (pallet 5, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferKeepAlive<'a> {
    pub dest: crate::types::MultiAddress<'a>,
    pub value: crate::types::TaoBalance,
}

impl<'a> TransferKeepAlive<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.dest, child, sink)?;
        crate::codec::encode::encode_type_182(&self.value, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<TransferKeepAlive<'a>> for Call<'a> {
    fn from(value: TransferKeepAlive<'a>) -> Self {
        Self::TransferKeepAlive(value)
    }
}

impl<'a> From<TransferKeepAlive<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: TransferKeepAlive<'a>) -> Self {
        Self::Balances(Call::TransferKeepAlive(value))
    }
}

/// Call `Balances::TransferAll` (pallet 5, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferAll<'a> {
    pub dest: crate::types::MultiAddress<'a>,
    pub keep_alive: bool,
}

impl<'a> TransferAll<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.dest, child, sink)?;
        crate::codec::encode::encode_type_10(&self.keep_alive, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<TransferAll<'a>> for Call<'a> {
    fn from(value: TransferAll<'a>) -> Self {
        Self::TransferAll(value)
    }
}

impl<'a> From<TransferAll<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: TransferAll<'a>) -> Self {
        Self::Balances(Call::TransferAll(value))
    }
}

/// Call `Balances::ForceUnreserve` (pallet 5, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForceUnreserve<'a> {
    pub who: crate::types::MultiAddress<'a>,
    pub amount: crate::types::TaoBalance,
}

impl<'a> ForceUnreserve<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.who, child, sink)?;
        crate::codec::encode::encode_type_6(&self.amount, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ForceUnreserve<'a>> for Call<'a> {
    fn from(value: ForceUnreserve<'a>) -> Self {
        Self::ForceUnreserve(value)
    }
}

impl<'a> From<ForceUnreserve<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceUnreserve<'a>) -> Self {
        Self::Balances(Call::ForceUnreserve(value))
    }
}

/// Call `Balances::UpgradeAccounts` (pallet 5, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpgradeAccounts<'a> {
    pub who: &'a [crate::types::AccountId32],
}

impl<'a> UpgradeAccounts<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_183(&self.who, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<UpgradeAccounts<'a>> for Call<'a> {
    fn from(value: UpgradeAccounts<'a>) -> Self {
        Self::UpgradeAccounts(value)
    }
}

impl<'a> From<UpgradeAccounts<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: UpgradeAccounts<'a>) -> Self {
        Self::Balances(Call::UpgradeAccounts(value))
    }
}

/// Call `Balances::ForceSetBalance` (pallet 5, call 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForceSetBalance<'a> {
    pub who: crate::types::MultiAddress<'a>,
    pub new_free: crate::types::TaoBalance,
}

impl<'a> ForceSetBalance<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.who, child, sink)?;
        crate::codec::encode::encode_type_182(&self.new_free, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ForceSetBalance<'a>> for Call<'a> {
    fn from(value: ForceSetBalance<'a>) -> Self {
        Self::ForceSetBalance(value)
    }
}

impl<'a> From<ForceSetBalance<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceSetBalance<'a>) -> Self {
        Self::Balances(Call::ForceSetBalance(value))
    }
}

/// Call `Balances::ForceAdjustTotalIssuance` (pallet 5, call 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ForceAdjustTotalIssuance {
    pub direction: crate::types::AdjustmentDirection,
    pub delta: crate::types::TaoBalance,
}

impl ForceAdjustTotalIssuance {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_184(&self.direction, child, sink)?;
        crate::codec::encode::encode_type_182(&self.delta, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ForceAdjustTotalIssuance> for Call<'a> {
    fn from(value: ForceAdjustTotalIssuance) -> Self {
        Self::ForceAdjustTotalIssuance(value)
    }
}

impl<'a> From<ForceAdjustTotalIssuance> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceAdjustTotalIssuance) -> Self {
        Self::Balances(Call::ForceAdjustTotalIssuance(value))
    }
}

/// Call `Balances::Burn` (pallet 5, call 10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Burn {
    pub value: crate::types::TaoBalance,
    pub keep_alive: bool,
}

impl Burn {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 5;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_182(&self.value, child, sink)?;
        crate::codec::encode::encode_type_10(&self.keep_alive, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Burn> for Call<'a> {
    fn from(value: Burn) -> Self {
        Self::Burn(value)
    }
}

impl<'a> From<Burn> for crate::calls::RuntimeCall<'a> {
    fn from(value: Burn) -> Self {
        Self::Balances(Call::Burn(value))
    }
}

/// All calls of pallet `Balances`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    TransferAllowDeath(TransferAllowDeath<'a>),
    ForceTransfer(ForceTransfer<'a>),
    TransferKeepAlive(TransferKeepAlive<'a>),
    TransferAll(TransferAll<'a>),
    ForceUnreserve(ForceUnreserve<'a>),
    UpgradeAccounts(UpgradeAccounts<'a>),
    ForceSetBalance(ForceSetBalance<'a>),
    ForceAdjustTotalIssuance(ForceAdjustTotalIssuance),
    Burn(Burn),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Balances(value)
    }
}
