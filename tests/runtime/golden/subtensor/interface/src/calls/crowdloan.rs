//! Call encoders for pallet `Crowdloan` (index 27).

/// Call `Crowdloan::Create` (pallet 27, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Create<'a> {
    pub deposit: crate::types::TaoBalance,
    pub min_contribution: crate::types::TaoBalance,
    pub cap: crate::types::TaoBalance,
    pub end: u32,
    pub call: Option<&'a crate::calls::RuntimeCall<'a>>,
    pub target_address: Option<crate::types::AccountId32>,
}

impl<'a> Create<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_166(&self.deposit, child, sink)?;
        crate::codec::encode::encode_type_166(&self.min_contribution, child, sink)?;
        crate::codec::encode::encode_type_166(&self.cap, child, sink)?;
        crate::codec::encode::encode_type_130(&self.end, child, sink)?;
        crate::codec::encode::encode_type_378(&self.call, child, sink)?;
        crate::codec::encode::encode_type_80(&self.target_address, child, sink)?;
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

impl<'a> From<Create<'a>> for Call<'a> {
    fn from(value: Create<'a>) -> Self {
        Self::Create(value)
    }
}

impl<'a> From<Create<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Create<'a>) -> Self {
        Self::Crowdloan(Call::Create(value))
    }
}

/// Call `Crowdloan::Contribute` (pallet 27, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Contribute {
    pub crowdloan_id: u32,
    pub amount: crate::types::TaoBalance,
}

impl Contribute {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
        crate::codec::encode::encode_type_166(&self.amount, child, sink)?;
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

impl<'a> From<Contribute> for Call<'a> {
    fn from(value: Contribute) -> Self {
        Self::Contribute(value)
    }
}

impl<'a> From<Contribute> for crate::calls::RuntimeCall<'a> {
    fn from(value: Contribute) -> Self {
        Self::Crowdloan(Call::Contribute(value))
    }
}

/// Call `Crowdloan::Withdraw` (pallet 27, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Withdraw {
    pub crowdloan_id: u32,
}

impl Withdraw {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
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

impl<'a> From<Withdraw> for Call<'a> {
    fn from(value: Withdraw) -> Self {
        Self::Withdraw(value)
    }
}

impl<'a> From<Withdraw> for crate::calls::RuntimeCall<'a> {
    fn from(value: Withdraw) -> Self {
        Self::Crowdloan(Call::Withdraw(value))
    }
}

/// Call `Crowdloan::Finalize` (pallet 27, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Finalize {
    pub crowdloan_id: u32,
}

impl Finalize {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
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

impl<'a> From<Finalize> for Call<'a> {
    fn from(value: Finalize) -> Self {
        Self::Finalize(value)
    }
}

impl<'a> From<Finalize> for crate::calls::RuntimeCall<'a> {
    fn from(value: Finalize) -> Self {
        Self::Crowdloan(Call::Finalize(value))
    }
}

/// Call `Crowdloan::Refund` (pallet 27, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Refund {
    pub crowdloan_id: u32,
}

impl Refund {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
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

impl<'a> From<Refund> for Call<'a> {
    fn from(value: Refund) -> Self {
        Self::Refund(value)
    }
}

impl<'a> From<Refund> for crate::calls::RuntimeCall<'a> {
    fn from(value: Refund) -> Self {
        Self::Crowdloan(Call::Refund(value))
    }
}

/// Call `Crowdloan::Dissolve` (pallet 27, call 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dissolve {
    pub crowdloan_id: u32,
}

impl Dissolve {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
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

impl<'a> From<Dissolve> for Call<'a> {
    fn from(value: Dissolve) -> Self {
        Self::Dissolve(value)
    }
}

impl<'a> From<Dissolve> for crate::calls::RuntimeCall<'a> {
    fn from(value: Dissolve) -> Self {
        Self::Crowdloan(Call::Dissolve(value))
    }
}

/// Call `Crowdloan::UpdateMinContribution` (pallet 27, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateMinContribution {
    pub crowdloan_id: u32,
    pub new_min_contribution: crate::types::TaoBalance,
}

impl UpdateMinContribution {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
        crate::codec::encode::encode_type_166(&self.new_min_contribution, child, sink)?;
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

impl<'a> From<UpdateMinContribution> for Call<'a> {
    fn from(value: UpdateMinContribution) -> Self {
        Self::UpdateMinContribution(value)
    }
}

impl<'a> From<UpdateMinContribution> for crate::calls::RuntimeCall<'a> {
    fn from(value: UpdateMinContribution) -> Self {
        Self::Crowdloan(Call::UpdateMinContribution(value))
    }
}

/// Call `Crowdloan::UpdateEnd` (pallet 27, call 7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateEnd {
    pub crowdloan_id: u32,
    pub new_end: u32,
}

impl UpdateEnd {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
        crate::codec::encode::encode_type_130(&self.new_end, child, sink)?;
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

impl<'a> From<UpdateEnd> for Call<'a> {
    fn from(value: UpdateEnd) -> Self {
        Self::UpdateEnd(value)
    }
}

impl<'a> From<UpdateEnd> for crate::calls::RuntimeCall<'a> {
    fn from(value: UpdateEnd) -> Self {
        Self::Crowdloan(Call::UpdateEnd(value))
    }
}

/// Call `Crowdloan::UpdateCap` (pallet 27, call 8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateCap {
    pub crowdloan_id: u32,
    pub new_cap: crate::types::TaoBalance,
}

impl UpdateCap {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
        crate::codec::encode::encode_type_166(&self.new_cap, child, sink)?;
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

impl<'a> From<UpdateCap> for Call<'a> {
    fn from(value: UpdateCap) -> Self {
        Self::UpdateCap(value)
    }
}

impl<'a> From<UpdateCap> for crate::calls::RuntimeCall<'a> {
    fn from(value: UpdateCap) -> Self {
        Self::Crowdloan(Call::UpdateCap(value))
    }
}

/// Call `Crowdloan::SetMaxContribution` (pallet 27, call 9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetMaxContribution {
    pub crowdloan_id: u32,
    pub new_max_contribution: Option<crate::types::TaoBalance>,
}

impl SetMaxContribution {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 27;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_130(&self.crowdloan_id, child, sink)?;
        crate::codec::encode::encode_type_116(&self.new_max_contribution, child, sink)?;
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

impl<'a> From<SetMaxContribution> for Call<'a> {
    fn from(value: SetMaxContribution) -> Self {
        Self::SetMaxContribution(value)
    }
}

impl<'a> From<SetMaxContribution> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetMaxContribution) -> Self {
        Self::Crowdloan(Call::SetMaxContribution(value))
    }
}

/// All calls of pallet `Crowdloan`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Create(Create<'a>),
    Contribute(Contribute),
    Withdraw(Withdraw),
    Finalize(Finalize),
    Refund(Refund),
    Dissolve(Dissolve),
    UpdateMinContribution(UpdateMinContribution),
    UpdateEnd(UpdateEnd),
    UpdateCap(UpdateCap),
    SetMaxContribution(SetMaxContribution),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Crowdloan(value)
    }
}
