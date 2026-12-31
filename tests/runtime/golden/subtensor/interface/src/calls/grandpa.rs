//! Call encoders for pallet `Grandpa` (index 4).

/// Call `Grandpa::ReportEquivocation` (pallet 4, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportEquivocation<'a> {
    pub equivocation_proof: crate::types::SpConsensusGrandpaEquivocationProof<'a>,
    pub key_owner_proof: crate::types::Void,
}

impl<'a> ReportEquivocation<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 4;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_165(&self.equivocation_proof, child, sink)?;
        crate::codec::encode::encode_type_178(&self.key_owner_proof, child, sink)?;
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

impl<'a> From<ReportEquivocation<'a>> for Call<'a> {
    fn from(value: ReportEquivocation<'a>) -> Self {
        Self::ReportEquivocation(value)
    }
}

impl<'a> From<ReportEquivocation<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ReportEquivocation<'a>) -> Self {
        Self::Grandpa(Call::ReportEquivocation(value))
    }
}

/// Call `Grandpa::ReportEquivocationUnsigned` (pallet 4, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReportEquivocationUnsigned<'a> {
    pub equivocation_proof: crate::types::SpConsensusGrandpaEquivocationProof<'a>,
    pub key_owner_proof: crate::types::Void,
}

impl<'a> ReportEquivocationUnsigned<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 4;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_165(&self.equivocation_proof, child, sink)?;
        crate::codec::encode::encode_type_178(&self.key_owner_proof, child, sink)?;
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

impl<'a> From<ReportEquivocationUnsigned<'a>> for Call<'a> {
    fn from(value: ReportEquivocationUnsigned<'a>) -> Self {
        Self::ReportEquivocationUnsigned(value)
    }
}

impl<'a> From<ReportEquivocationUnsigned<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ReportEquivocationUnsigned<'a>) -> Self {
        Self::Grandpa(Call::ReportEquivocationUnsigned(value))
    }
}

/// Call `Grandpa::NoteStalled` (pallet 4, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoteStalled {
    pub delay: u32,
    pub best_finalized_block_number: u32,
}

impl NoteStalled {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 4;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.delay, child, sink)?;
        crate::codec::encode::encode_type_4(&self.best_finalized_block_number, child, sink)?;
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

impl<'a> From<NoteStalled> for Call<'a> {
    fn from(value: NoteStalled) -> Self {
        Self::NoteStalled(value)
    }
}

impl<'a> From<NoteStalled> for crate::calls::RuntimeCall<'a> {
    fn from(value: NoteStalled) -> Self {
        Self::Grandpa(Call::NoteStalled(value))
    }
}

/// All calls of pallet `Grandpa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    ReportEquivocation(ReportEquivocation<'a>),
    ReportEquivocationUnsigned(ReportEquivocationUnsigned<'a>),
    NoteStalled(NoteStalled),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Grandpa(value)
    }
}
