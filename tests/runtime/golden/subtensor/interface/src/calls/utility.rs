//! Call encoders for pallet `Utility` (index 11).

/// Call `Utility::Batch` (pallet 11, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Batch<'a> {
    pub calls: &'a [crate::calls::RuntimeCall<'a>],
}

impl<'a> Batch<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_204(&self.calls, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<Batch<'a>> for Call<'a> {
    fn from(value: Batch<'a>) -> Self {
        Self::Batch(value)
    }
}

impl<'a> From<Batch<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Batch<'a>) -> Self {
        Self::Utility(Call::Batch(value))
    }
}

/// Call `Utility::AsDerivative` (pallet 11, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsDerivative<'a> {
    pub index: u16,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> AsDerivative<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.index, child, sink)?;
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

impl<'a> From<AsDerivative<'a>> for Call<'a> {
    fn from(value: AsDerivative<'a>) -> Self {
        Self::AsDerivative(value)
    }
}

impl<'a> From<AsDerivative<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AsDerivative<'a>) -> Self {
        Self::Utility(Call::AsDerivative(value))
    }
}

/// Call `Utility::BatchAll` (pallet 11, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatchAll<'a> {
    pub calls: &'a [crate::calls::RuntimeCall<'a>],
}

impl<'a> BatchAll<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_204(&self.calls, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<BatchAll<'a>> for Call<'a> {
    fn from(value: BatchAll<'a>) -> Self {
        Self::BatchAll(value)
    }
}

impl<'a> From<BatchAll<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: BatchAll<'a>) -> Self {
        Self::Utility(Call::BatchAll(value))
    }
}

/// Call `Utility::DispatchAs` (pallet 11, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchAs<'a> {
    pub as_origin: crate::types::OriginCaller,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> DispatchAs<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_205(&self.as_origin, child, sink)?;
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

impl<'a> From<DispatchAs<'a>> for Call<'a> {
    fn from(value: DispatchAs<'a>) -> Self {
        Self::DispatchAs(value)
    }
}

impl<'a> From<DispatchAs<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: DispatchAs<'a>) -> Self {
        Self::Utility(Call::DispatchAs(value))
    }
}

/// Call `Utility::ForceBatch` (pallet 11, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForceBatch<'a> {
    pub calls: &'a [crate::calls::RuntimeCall<'a>],
}

impl<'a> ForceBatch<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_204(&self.calls, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<ForceBatch<'a>> for Call<'a> {
    fn from(value: ForceBatch<'a>) -> Self {
        Self::ForceBatch(value)
    }
}

impl<'a> From<ForceBatch<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceBatch<'a>) -> Self {
        Self::Utility(Call::ForceBatch(value))
    }
}

/// Call `Utility::WithWeight` (pallet 11, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WithWeight<'a> {
    pub call: &'a crate::calls::RuntimeCall<'a>,
    pub weight: crate::types::Weight,
}

impl<'a> WithWeight<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_162(self.call, child, sink)?;
        crate::codec::encode::encode_type_12(&self.weight, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<WithWeight<'a>> for Call<'a> {
    fn from(value: WithWeight<'a>) -> Self {
        Self::WithWeight(value)
    }
}

impl<'a> From<WithWeight<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: WithWeight<'a>) -> Self {
        Self::Utility(Call::WithWeight(value))
    }
}

/// Call `Utility::IfElse` (pallet 11, call 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IfElse<'a> {
    pub main: &'a crate::calls::RuntimeCall<'a>,
    pub fallback: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> IfElse<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_162(self.main, child, sink)?;
        crate::codec::encode::encode_type_162(self.fallback, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<IfElse<'a>> for Call<'a> {
    fn from(value: IfElse<'a>) -> Self {
        Self::IfElse(value)
    }
}

impl<'a> From<IfElse<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: IfElse<'a>) -> Self {
        Self::Utility(Call::IfElse(value))
    }
}

/// Call `Utility::DispatchAsFallible` (pallet 11, call 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchAsFallible<'a> {
    pub as_origin: crate::types::OriginCaller,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> DispatchAsFallible<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_205(&self.as_origin, child, sink)?;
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

impl<'a> From<DispatchAsFallible<'a>> for Call<'a> {
    fn from(value: DispatchAsFallible<'a>) -> Self {
        Self::DispatchAsFallible(value)
    }
}

impl<'a> From<DispatchAsFallible<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: DispatchAsFallible<'a>) -> Self {
        Self::Utility(Call::DispatchAsFallible(value))
    }
}

/// Call `Utility::AsProtectedDerivative` (pallet 11, call 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsProtectedDerivative<'a> {
    pub index: u16,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> AsProtectedDerivative<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.index, child, sink)?;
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

impl<'a> From<AsProtectedDerivative<'a>> for Call<'a> {
    fn from(value: AsProtectedDerivative<'a>) -> Self {
        Self::AsProtectedDerivative(value)
    }
}

impl<'a> From<AsProtectedDerivative<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AsProtectedDerivative<'a>) -> Self {
        Self::Utility(Call::AsProtectedDerivative(value))
    }
}

/// Call `Utility::AsSafeDerivative` (pallet 11, call 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsSafeDerivative<'a> {
    pub index: u16,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> AsSafeDerivative<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 11;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_43(&self.index, child, sink)?;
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

impl<'a> From<AsSafeDerivative<'a>> for Call<'a> {
    fn from(value: AsSafeDerivative<'a>) -> Self {
        Self::AsSafeDerivative(value)
    }
}

impl<'a> From<AsSafeDerivative<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AsSafeDerivative<'a>) -> Self {
        Self::Utility(Call::AsSafeDerivative(value))
    }
}

/// All calls of pallet `Utility`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Batch(Batch<'a>),
    AsDerivative(AsDerivative<'a>),
    BatchAll(BatchAll<'a>),
    DispatchAs(DispatchAs<'a>),
    ForceBatch(ForceBatch<'a>),
    WithWeight(WithWeight<'a>),
    IfElse(IfElse<'a>),
    DispatchAsFallible(DispatchAsFallible<'a>),
    AsProtectedDerivative(AsProtectedDerivative<'a>),
    AsSafeDerivative(AsSafeDerivative<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Utility(value)
    }
}
