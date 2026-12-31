//! Call encoders for pallet `MevShield` (index 30).

/// Call `MevShield::AnnounceNextKey` (pallet 30, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnnounceNextKey<'a> {
    pub enc_key: Option<&'a [u8]>,
}

impl<'a> AnnounceNextKey<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 30;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_417(&self.enc_key, child, sink)?;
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

impl<'a> From<AnnounceNextKey<'a>> for Call<'a> {
    fn from(value: AnnounceNextKey<'a>) -> Self {
        Self::AnnounceNextKey(value)
    }
}

impl<'a> From<AnnounceNextKey<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AnnounceNextKey<'a>) -> Self {
        Self::MevShield(Call::AnnounceNextKey(value))
    }
}

/// Call `MevShield::SubmitEncrypted` (pallet 30, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubmitEncrypted<'a> {
    pub ciphertext: &'a [u8],
}

impl<'a> SubmitEncrypted<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 30;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_192(&self.ciphertext, child, sink)?;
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

impl<'a> From<SubmitEncrypted<'a>> for Call<'a> {
    fn from(value: SubmitEncrypted<'a>) -> Self {
        Self::SubmitEncrypted(value)
    }
}

impl<'a> From<SubmitEncrypted<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SubmitEncrypted<'a>) -> Self {
        Self::MevShield(Call::SubmitEncrypted(value))
    }
}

/// Call `MevShield::StoreEncrypted` (pallet 30, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StoreEncrypted<'a> {
    pub encrypted_call: &'a [u8],
}

impl<'a> StoreEncrypted<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 30;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_419(&self.encrypted_call, child, sink)?;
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

impl<'a> From<StoreEncrypted<'a>> for Call<'a> {
    fn from(value: StoreEncrypted<'a>) -> Self {
        Self::StoreEncrypted(value)
    }
}

impl<'a> From<StoreEncrypted<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: StoreEncrypted<'a>) -> Self {
        Self::MevShield(Call::StoreEncrypted(value))
    }
}

/// Call `MevShield::SetMaxPendingExtrinsicsNumber` (pallet 30, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetMaxPendingExtrinsicsNumber {
    pub value: u32,
}

impl SetMaxPendingExtrinsicsNumber {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 30;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.value, child, sink)?;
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

impl<'a> From<SetMaxPendingExtrinsicsNumber> for Call<'a> {
    fn from(value: SetMaxPendingExtrinsicsNumber) -> Self {
        Self::SetMaxPendingExtrinsicsNumber(value)
    }
}

impl<'a> From<SetMaxPendingExtrinsicsNumber> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMaxPendingExtrinsicsNumber) -> Self {
        Self::MevShield(Call::SetMaxPendingExtrinsicsNumber(value))
    }
}

/// Call `MevShield::SetOnInitializeWeight` (pallet 30, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetOnInitializeWeight {
    pub value: u64,
}

impl SetOnInitializeWeight {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 30;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SetOnInitializeWeight> for Call<'a> {
    fn from(value: SetOnInitializeWeight) -> Self {
        Self::SetOnInitializeWeight(value)
    }
}

impl<'a> From<SetOnInitializeWeight> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetOnInitializeWeight) -> Self {
        Self::MevShield(Call::SetOnInitializeWeight(value))
    }
}

/// Call `MevShield::SetStoredExtrinsicLifetime` (pallet 30, call 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetStoredExtrinsicLifetime {
    pub value: u32,
}

impl SetStoredExtrinsicLifetime {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 30;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.value, child, sink)?;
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

impl<'a> From<SetStoredExtrinsicLifetime> for Call<'a> {
    fn from(value: SetStoredExtrinsicLifetime) -> Self {
        Self::SetStoredExtrinsicLifetime(value)
    }
}

impl<'a> From<SetStoredExtrinsicLifetime> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetStoredExtrinsicLifetime) -> Self {
        Self::MevShield(Call::SetStoredExtrinsicLifetime(value))
    }
}

/// Call `MevShield::SetMaxExtrinsicWeight` (pallet 30, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetMaxExtrinsicWeight {
    pub value: u64,
}

impl SetMaxExtrinsicWeight {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 30;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.value, child, sink)?;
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

impl<'a> From<SetMaxExtrinsicWeight> for Call<'a> {
    fn from(value: SetMaxExtrinsicWeight) -> Self {
        Self::SetMaxExtrinsicWeight(value)
    }
}

impl<'a> From<SetMaxExtrinsicWeight> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMaxExtrinsicWeight) -> Self {
        Self::MevShield(Call::SetMaxExtrinsicWeight(value))
    }
}

/// All calls of pallet `MevShield`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    AnnounceNextKey(AnnounceNextKey<'a>),
    SubmitEncrypted(SubmitEncrypted<'a>),
    StoreEncrypted(StoreEncrypted<'a>),
    SetMaxPendingExtrinsicsNumber(SetMaxPendingExtrinsicsNumber),
    SetOnInitializeWeight(SetOnInitializeWeight),
    SetStoredExtrinsicLifetime(SetStoredExtrinsicLifetime),
    SetMaxExtrinsicWeight(SetMaxExtrinsicWeight),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::MevShield(value)
    }
}
