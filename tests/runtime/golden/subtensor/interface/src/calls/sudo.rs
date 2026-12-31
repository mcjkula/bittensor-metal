//! Call encoders for pallet `Sudo` (index 12).

/// Call `Sudo::Sudo` (pallet 12, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sudo<'a> {
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> Sudo<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 12;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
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

impl<'a> From<Sudo<'a>> for Call<'a> {
    fn from(value: Sudo<'a>) -> Self {
        Self::Sudo(value)
    }
}

impl<'a> From<Sudo<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Sudo<'a>) -> Self {
        Self::Sudo(Call::Sudo(value))
    }
}

/// Call `Sudo::SudoUncheckedWeight` (pallet 12, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoUncheckedWeight<'a> {
    pub call: &'a crate::calls::RuntimeCall<'a>,
    pub weight: crate::types::Weight,
}

impl<'a> SudoUncheckedWeight<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 12;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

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

impl<'a> From<SudoUncheckedWeight<'a>> for Call<'a> {
    fn from(value: SudoUncheckedWeight<'a>) -> Self {
        Self::SudoUncheckedWeight(value)
    }
}

impl<'a> From<SudoUncheckedWeight<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoUncheckedWeight<'a>) -> Self {
        Self::Sudo(Call::SudoUncheckedWeight(value))
    }
}

/// Call `Sudo::SetKey` (pallet 12, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetKey<'a> {
    pub new: crate::types::MultiAddress<'a>,
}

impl<'a> SetKey<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 12;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.new, child, sink)?;
        Ok(())
    }

    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::call_encoded_len(Self::PALLET_INDEX, Self::CALL_INDEX, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::encode_call_into(Self::PALLET_INDEX, Self::CALL_INDEX, out, |depth, sink| {
            self.encode_fields(depth, sink)
        })
    }
}

impl<'a> From<SetKey<'a>> for Call<'a> {
    fn from(value: SetKey<'a>) -> Self {
        Self::SetKey(value)
    }
}

impl<'a> From<SetKey<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetKey<'a>) -> Self {
        Self::Sudo(Call::SetKey(value))
    }
}

/// Call `Sudo::SudoAs` (pallet 12, call 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SudoAs<'a> {
    pub who: crate::types::MultiAddress<'a>,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> SudoAs<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 12;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_180(&self.who, child, sink)?;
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

impl<'a> From<SudoAs<'a>> for Call<'a> {
    fn from(value: SudoAs<'a>) -> Self {
        Self::SudoAs(value)
    }
}

impl<'a> From<SudoAs<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SudoAs<'a>) -> Self {
        Self::Sudo(Call::SudoAs(value))
    }
}

/// Call `Sudo::RemoveKey` (pallet 12, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RemoveKey;

impl RemoveKey {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 12;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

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

impl<'a> From<RemoveKey> for Call<'a> {
    fn from(value: RemoveKey) -> Self {
        Self::RemoveKey(value)
    }
}

impl<'a> From<RemoveKey> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveKey) -> Self {
        Self::Sudo(Call::RemoveKey(value))
    }
}

/// All calls of pallet `Sudo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Sudo(Sudo<'a>),
    SudoUncheckedWeight(SudoUncheckedWeight<'a>),
    SetKey(SetKey<'a>),
    SudoAs(SudoAs<'a>),
    RemoveKey(RemoveKey),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Sudo(value)
    }
}
