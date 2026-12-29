//! Call encoders for pallet `Preimage` (index 14).

/// Call `Preimage::NotePreimage` (pallet 14, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NotePreimage<'a> {
    pub bytes: &'a [u8],
}

impl<'a> NotePreimage<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 14;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.bytes, child, sink)?;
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

impl<'a> From<NotePreimage<'a>> for Call<'a> {
    fn from(value: NotePreimage<'a>) -> Self {
        Self::NotePreimage(value)
    }
}

impl<'a> From<NotePreimage<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: NotePreimage<'a>) -> Self {
        Self::Preimage(Call::NotePreimage(value))
    }
}

/// Call `Preimage::UnnotePreimage` (pallet 14, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnnotePreimage {
    pub hash: crate::types::H256,
}

impl UnnotePreimage {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 14;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_14(&self.hash, child, sink)?;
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

impl<'a> From<UnnotePreimage> for Call<'a> {
    fn from(value: UnnotePreimage) -> Self {
        Self::UnnotePreimage(value)
    }
}

impl<'a> From<UnnotePreimage> for crate::calls::RuntimeCall<'a> {
    fn from(value: UnnotePreimage) -> Self {
        Self::Preimage(Call::UnnotePreimage(value))
    }
}

/// Call `Preimage::RequestPreimage` (pallet 14, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RequestPreimage {
    pub hash: crate::types::H256,
}

impl RequestPreimage {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 14;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_14(&self.hash, child, sink)?;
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

impl<'a> From<RequestPreimage> for Call<'a> {
    fn from(value: RequestPreimage) -> Self {
        Self::RequestPreimage(value)
    }
}

impl<'a> From<RequestPreimage> for crate::calls::RuntimeCall<'a> {
    fn from(value: RequestPreimage) -> Self {
        Self::Preimage(Call::RequestPreimage(value))
    }
}

/// Call `Preimage::UnrequestPreimage` (pallet 14, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnrequestPreimage {
    pub hash: crate::types::H256,
}

impl UnrequestPreimage {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 14;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_14(&self.hash, child, sink)?;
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

impl<'a> From<UnrequestPreimage> for Call<'a> {
    fn from(value: UnrequestPreimage) -> Self {
        Self::UnrequestPreimage(value)
    }
}

impl<'a> From<UnrequestPreimage> for crate::calls::RuntimeCall<'a> {
    fn from(value: UnrequestPreimage) -> Self {
        Self::Preimage(Call::UnrequestPreimage(value))
    }
}

/// Call `Preimage::EnsureUpdated` (pallet 14, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EnsureUpdated<'a> {
    pub hashes: &'a [crate::types::H256],
}

impl<'a> EnsureUpdated<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 14;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_51(&self.hashes, child, sink)?;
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

impl<'a> From<EnsureUpdated<'a>> for Call<'a> {
    fn from(value: EnsureUpdated<'a>) -> Self {
        Self::EnsureUpdated(value)
    }
}

impl<'a> From<EnsureUpdated<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: EnsureUpdated<'a>) -> Self {
        Self::Preimage(Call::EnsureUpdated(value))
    }
}

/// All calls of pallet `Preimage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    NotePreimage(NotePreimage<'a>),
    UnnotePreimage(UnnotePreimage),
    RequestPreimage(RequestPreimage),
    UnrequestPreimage(UnrequestPreimage),
    EnsureUpdated(EnsureUpdated<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Preimage(value)
    }
}
