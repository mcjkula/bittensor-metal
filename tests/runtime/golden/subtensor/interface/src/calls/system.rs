//! Call encoders for pallet `System` (index 0).

/// Call `System::Remark` (pallet 0, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Remark<'a> {
    pub remark: &'a [u8],
}

impl<'a> Remark<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.remark, child, sink)?;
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

impl<'a> From<Remark<'a>> for Call<'a> {
    fn from(value: Remark<'a>) -> Self {
        Self::Remark(value)
    }
}

impl<'a> From<Remark<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Remark<'a>) -> Self {
        Self::System(Call::Remark(value))
    }
}

/// Call `System::SetHeapPages` (pallet 0, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetHeapPages {
    pub pages: u64,
}

impl SetHeapPages {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_7(&self.pages, child, sink)?;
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

impl<'a> From<SetHeapPages> for Call<'a> {
    fn from(value: SetHeapPages) -> Self {
        Self::SetHeapPages(value)
    }
}

impl<'a> From<SetHeapPages> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetHeapPages) -> Self {
        Self::System(Call::SetHeapPages(value))
    }
}

/// Call `System::SetCode` (pallet 0, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetCode<'a> {
    pub code: &'a [u8],
}

impl<'a> SetCode<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.code, child, sink)?;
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

impl<'a> From<SetCode<'a>> for Call<'a> {
    fn from(value: SetCode<'a>) -> Self {
        Self::SetCode(value)
    }
}

impl<'a> From<SetCode<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetCode<'a>) -> Self {
        Self::System(Call::SetCode(value))
    }
}

/// Call `System::SetCodeWithoutChecks` (pallet 0, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetCodeWithoutChecks<'a> {
    pub code: &'a [u8],
}

impl<'a> SetCodeWithoutChecks<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.code, child, sink)?;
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

impl<'a> From<SetCodeWithoutChecks<'a>> for Call<'a> {
    fn from(value: SetCodeWithoutChecks<'a>) -> Self {
        Self::SetCodeWithoutChecks(value)
    }
}

impl<'a> From<SetCodeWithoutChecks<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetCodeWithoutChecks<'a>) -> Self {
        Self::System(Call::SetCodeWithoutChecks(value))
    }
}

/// Call `System::SetStorage` (pallet 0, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetStorage<'a> {
    pub items: &'a [(&'a [u8], &'a [u8])],
}

impl<'a> SetStorage<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_146(&self.items, child, sink)?;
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

impl<'a> From<SetStorage<'a>> for Call<'a> {
    fn from(value: SetStorage<'a>) -> Self {
        Self::SetStorage(value)
    }
}

impl<'a> From<SetStorage<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetStorage<'a>) -> Self {
        Self::System(Call::SetStorage(value))
    }
}

/// Call `System::KillStorage` (pallet 0, call 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KillStorage<'a> {
    pub keys: &'a [&'a [u8]],
}

impl<'a> KillStorage<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_148(&self.keys, child, sink)?;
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

impl<'a> From<KillStorage<'a>> for Call<'a> {
    fn from(value: KillStorage<'a>) -> Self {
        Self::KillStorage(value)
    }
}

impl<'a> From<KillStorage<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: KillStorage<'a>) -> Self {
        Self::System(Call::KillStorage(value))
    }
}

/// Call `System::KillPrefix` (pallet 0, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KillPrefix<'a> {
    pub prefix: &'a [u8],
    pub subkeys: u32,
}

impl<'a> KillPrefix<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.prefix, child, sink)?;
        crate::codec::encode::encode_type_4(&self.subkeys, child, sink)?;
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

impl<'a> From<KillPrefix<'a>> for Call<'a> {
    fn from(value: KillPrefix<'a>) -> Self {
        Self::KillPrefix(value)
    }
}

impl<'a> From<KillPrefix<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: KillPrefix<'a>) -> Self {
        Self::System(Call::KillPrefix(value))
    }
}

/// Call `System::RemarkWithEvent` (pallet 0, call 7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RemarkWithEvent<'a> {
    pub remark: &'a [u8],
}

impl<'a> RemarkWithEvent<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.remark, child, sink)?;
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

impl<'a> From<RemarkWithEvent<'a>> for Call<'a> {
    fn from(value: RemarkWithEvent<'a>) -> Self {
        Self::RemarkWithEvent(value)
    }
}

impl<'a> From<RemarkWithEvent<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemarkWithEvent<'a>) -> Self {
        Self::System(Call::RemarkWithEvent(value))
    }
}

/// Call `System::AuthorizeUpgrade` (pallet 0, call 9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AuthorizeUpgrade {
    pub code_hash: crate::types::H256,
}

impl AuthorizeUpgrade {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_14(&self.code_hash, child, sink)?;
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

impl<'a> From<AuthorizeUpgrade> for Call<'a> {
    fn from(value: AuthorizeUpgrade) -> Self {
        Self::AuthorizeUpgrade(value)
    }
}

impl<'a> From<AuthorizeUpgrade> for crate::calls::RuntimeCall<'a> {
    fn from(value: AuthorizeUpgrade) -> Self {
        Self::System(Call::AuthorizeUpgrade(value))
    }
}

/// Call `System::AuthorizeUpgradeWithoutChecks` (pallet 0, call 10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AuthorizeUpgradeWithoutChecks {
    pub code_hash: crate::types::H256,
}

impl AuthorizeUpgradeWithoutChecks {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 10;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 34;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_14(&self.code_hash, child, sink)?;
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

impl<'a> From<AuthorizeUpgradeWithoutChecks> for Call<'a> {
    fn from(value: AuthorizeUpgradeWithoutChecks) -> Self {
        Self::AuthorizeUpgradeWithoutChecks(value)
    }
}

impl<'a> From<AuthorizeUpgradeWithoutChecks> for crate::calls::RuntimeCall<'a> {
    fn from(value: AuthorizeUpgradeWithoutChecks) -> Self {
        Self::System(Call::AuthorizeUpgradeWithoutChecks(value))
    }
}

/// Call `System::ApplyAuthorizedUpgrade` (pallet 0, call 11).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ApplyAuthorizedUpgrade<'a> {
    pub code: &'a [u8],
}

impl<'a> ApplyAuthorizedUpgrade<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 0;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 11;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_15(&self.code, child, sink)?;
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

impl<'a> From<ApplyAuthorizedUpgrade<'a>> for Call<'a> {
    fn from(value: ApplyAuthorizedUpgrade<'a>) -> Self {
        Self::ApplyAuthorizedUpgrade(value)
    }
}

impl<'a> From<ApplyAuthorizedUpgrade<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ApplyAuthorizedUpgrade<'a>) -> Self {
        Self::System(Call::ApplyAuthorizedUpgrade(value))
    }
}

/// All calls of pallet `System`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Remark(Remark<'a>),
    SetHeapPages(SetHeapPages),
    SetCode(SetCode<'a>),
    SetCodeWithoutChecks(SetCodeWithoutChecks<'a>),
    SetStorage(SetStorage<'a>),
    KillStorage(KillStorage<'a>),
    KillPrefix(KillPrefix<'a>),
    RemarkWithEvent(RemarkWithEvent<'a>),
    AuthorizeUpgrade(AuthorizeUpgrade),
    AuthorizeUpgradeWithoutChecks(AuthorizeUpgradeWithoutChecks),
    ApplyAuthorizedUpgrade(ApplyAuthorizedUpgrade<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::System(value)
    }
}
