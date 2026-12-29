//! Call encoders for pallet `LimitOrders` (index 32).

/// Call `LimitOrders::ExecuteOrders` (pallet 32, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExecuteOrders<'a> {
    pub orders: &'a [crate::types::SignedOrder<'a>],
    pub should_fail: bool,
}

impl<'a> ExecuteOrders<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 32;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_392(&self.orders, child, sink)?;
        crate::codec::encode::encode_type_10(&self.should_fail, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ExecuteOrders<'a>> for Call<'a> {
    fn from(value: ExecuteOrders<'a>) -> Self {
        Self::ExecuteOrders(value)
    }
}

impl<'a> From<ExecuteOrders<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ExecuteOrders<'a>) -> Self {
        Self::LimitOrders(Call::ExecuteOrders(value))
    }
}

/// Call `LimitOrders::ExecuteBatchedOrders` (pallet 32, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecuteBatchedOrders<'a> {
    pub netuid: crate::types::NetUid,
    pub orders: &'a [crate::types::SignedOrder<'a>],
}

impl<'a> ExecuteBatchedOrders<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 32;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_41(&self.netuid, child, sink)?;
        crate::codec::encode::encode_type_392(&self.orders, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ExecuteBatchedOrders<'a>> for Call<'a> {
    fn from(value: ExecuteBatchedOrders<'a>) -> Self {
        Self::ExecuteBatchedOrders(value)
    }
}

impl<'a> From<ExecuteBatchedOrders<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ExecuteBatchedOrders<'a>) -> Self {
        Self::LimitOrders(Call::ExecuteBatchedOrders(value))
    }
}

/// Call `LimitOrders::CancelOrder` (pallet 32, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelOrder<'a> {
    pub order: crate::types::VersionedOrder<'a>,
}

impl<'a> CancelOrder<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 32;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_394(&self.order, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<CancelOrder<'a>> for Call<'a> {
    fn from(value: CancelOrder<'a>) -> Self {
        Self::CancelOrder(value)
    }
}

impl<'a> From<CancelOrder<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: CancelOrder<'a>) -> Self {
        Self::LimitOrders(Call::CancelOrder(value))
    }
}

/// Call `LimitOrders::SetPalletStatus` (pallet 32, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetPalletStatus {
    pub enabled: bool,
}

impl SetPalletStatus {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 32;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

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

impl<'a> From<SetPalletStatus> for Call<'a> {
    fn from(value: SetPalletStatus) -> Self {
        Self::SetPalletStatus(value)
    }
}

impl<'a> From<SetPalletStatus> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetPalletStatus) -> Self {
        Self::LimitOrders(Call::SetPalletStatus(value))
    }
}

/// Call `LimitOrders::PruneLinkedOutput` (pallet 32, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PruneLinkedOutput {
    pub order_id: crate::types::H256,
}

impl PruneLinkedOutput {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 32;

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
        crate::codec::encode::encode_type_14(&self.order_id, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<PruneLinkedOutput> for Call<'a> {
    fn from(value: PruneLinkedOutput) -> Self {
        Self::PruneLinkedOutput(value)
    }
}

impl<'a> From<PruneLinkedOutput> for crate::calls::RuntimeCall<'a> {
    fn from(value: PruneLinkedOutput) -> Self {
        Self::LimitOrders(Call::PruneLinkedOutput(value))
    }
}

/// Call `LimitOrders::AuthorizeOrder` (pallet 32, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthorizeOrder<'a> {
    pub order: crate::types::VersionedOrder<'a>,
}

impl<'a> AuthorizeOrder<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 32;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_394(&self.order, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<AuthorizeOrder<'a>> for Call<'a> {
    fn from(value: AuthorizeOrder<'a>) -> Self {
        Self::AuthorizeOrder(value)
    }
}

impl<'a> From<AuthorizeOrder<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AuthorizeOrder<'a>) -> Self {
        Self::LimitOrders(Call::AuthorizeOrder(value))
    }
}

/// All calls of pallet `LimitOrders`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    ExecuteOrders(ExecuteOrders<'a>),
    ExecuteBatchedOrders(ExecuteBatchedOrders<'a>),
    CancelOrder(CancelOrder<'a>),
    SetPalletStatus(SetPalletStatus),
    PruneLinkedOutput(PruneLinkedOutput),
    AuthorizeOrder(AuthorizeOrder<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::LimitOrders(value)
    }
}
