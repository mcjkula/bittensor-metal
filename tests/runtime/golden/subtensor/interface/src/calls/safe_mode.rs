//! Call encoders for pallet `SafeMode` (index 20).

/// Call `SafeMode::Enter` (pallet 20, call 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Enter;

impl Enter {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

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

impl From<Enter> for Call {
    fn from(value: Enter) -> Self {
        Self::Enter(value)
    }
}

impl<'a> From<Enter> for crate::calls::RuntimeCall<'a> {
    fn from(value: Enter) -> Self {
        Self::SafeMode(Call::Enter(value))
    }
}

/// Call `SafeMode::ForceEnter` (pallet 20, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForceEnter;

impl ForceEnter {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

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

impl From<ForceEnter> for Call {
    fn from(value: ForceEnter) -> Self {
        Self::ForceEnter(value)
    }
}

impl<'a> From<ForceEnter> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceEnter) -> Self {
        Self::SafeMode(Call::ForceEnter(value))
    }
}

/// Call `SafeMode::Extend` (pallet 20, call 2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Extend;

impl Extend {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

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

impl From<Extend> for Call {
    fn from(value: Extend) -> Self {
        Self::Extend(value)
    }
}

impl<'a> From<Extend> for crate::calls::RuntimeCall<'a> {
    fn from(value: Extend) -> Self {
        Self::SafeMode(Call::Extend(value))
    }
}

/// Call `SafeMode::ForceExtend` (pallet 20, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForceExtend;

impl ForceExtend {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 3;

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

impl From<ForceExtend> for Call {
    fn from(value: ForceExtend) -> Self {
        Self::ForceExtend(value)
    }
}

impl<'a> From<ForceExtend> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceExtend) -> Self {
        Self::SafeMode(Call::ForceExtend(value))
    }
}

/// Call `SafeMode::ForceExit` (pallet 20, call 4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForceExit;

impl ForceExit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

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

impl From<ForceExit> for Call {
    fn from(value: ForceExit) -> Self {
        Self::ForceExit(value)
    }
}

impl<'a> From<ForceExit> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceExit) -> Self {
        Self::SafeMode(Call::ForceExit(value))
    }
}

/// Call `SafeMode::ForceSlashDeposit` (pallet 20, call 5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForceSlashDeposit {
    pub account: crate::types::AccountId32,
    pub block: u32,
}

impl ForceSlashDeposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 38;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.account, child, sink)?;
        crate::codec::encode::encode_type_4(&self.block, child, sink)?;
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

impl From<ForceSlashDeposit> for Call {
    fn from(value: ForceSlashDeposit) -> Self {
        Self::ForceSlashDeposit(value)
    }
}

impl<'a> From<ForceSlashDeposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceSlashDeposit) -> Self {
        Self::SafeMode(Call::ForceSlashDeposit(value))
    }
}

/// Call `SafeMode::ReleaseDeposit` (pallet 20, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReleaseDeposit {
    pub account: crate::types::AccountId32,
    pub block: u32,
}

impl ReleaseDeposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 38;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.account, child, sink)?;
        crate::codec::encode::encode_type_4(&self.block, child, sink)?;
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

impl From<ReleaseDeposit> for Call {
    fn from(value: ReleaseDeposit) -> Self {
        Self::ReleaseDeposit(value)
    }
}

impl<'a> From<ReleaseDeposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: ReleaseDeposit) -> Self {
        Self::SafeMode(Call::ReleaseDeposit(value))
    }
}

/// Call `SafeMode::ForceReleaseDeposit` (pallet 20, call 7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ForceReleaseDeposit {
    pub account: crate::types::AccountId32,
    pub block: u32,
}

impl ForceReleaseDeposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 20;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 38;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_0(&self.account, child, sink)?;
        crate::codec::encode::encode_type_4(&self.block, child, sink)?;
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

impl From<ForceReleaseDeposit> for Call {
    fn from(value: ForceReleaseDeposit) -> Self {
        Self::ForceReleaseDeposit(value)
    }
}

impl<'a> From<ForceReleaseDeposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: ForceReleaseDeposit) -> Self {
        Self::SafeMode(Call::ForceReleaseDeposit(value))
    }
}

/// All calls of pallet `SafeMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call {
    Enter(Enter),
    ForceEnter(ForceEnter),
    Extend(Extend),
    ForceExtend(ForceExtend),
    ForceExit(ForceExit),
    ForceSlashDeposit(ForceSlashDeposit),
    ReleaseDeposit(ReleaseDeposit),
    ForceReleaseDeposit(ForceReleaseDeposit),
}

impl<'a> From<Call> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call) -> Self {
        Self::SafeMode(value)
    }
}
