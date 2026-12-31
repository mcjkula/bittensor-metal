//! Call encoders for pallet `Scheduler` (index 15).

/// Call `Scheduler::Schedule` (pallet 15, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule<'a> {
    pub when: u32,
    pub maybe_periodic: Option<(u32, u32)>,
    pub priority: u8,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> Schedule<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.when, child, sink)?;
        crate::codec::encode::encode_type_213(&self.maybe_periodic, child, sink)?;
        crate::codec::encode::encode_type_2(&self.priority, child, sink)?;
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

impl<'a> From<Schedule<'a>> for Call<'a> {
    fn from(value: Schedule<'a>) -> Self {
        Self::Schedule(value)
    }
}

impl<'a> From<Schedule<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Schedule<'a>) -> Self {
        Self::Scheduler(Call::Schedule(value))
    }
}

/// Call `Scheduler::Cancel` (pallet 15, call 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cancel {
    pub when: u32,
    pub index: u32,
}

impl Cancel {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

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
        crate::codec::encode::encode_type_4(&self.when, child, sink)?;
        crate::codec::encode::encode_type_4(&self.index, child, sink)?;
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

impl<'a> From<Cancel> for Call<'a> {
    fn from(value: Cancel) -> Self {
        Self::Cancel(value)
    }
}

impl<'a> From<Cancel> for crate::calls::RuntimeCall<'a> {
    fn from(value: Cancel) -> Self {
        Self::Scheduler(Call::Cancel(value))
    }
}

/// Call `Scheduler::ScheduleNamed` (pallet 15, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduleNamed<'a> {
    pub id: [u8; 32],
    pub when: u32,
    pub maybe_periodic: Option<(u32, u32)>,
    pub priority: u8,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> ScheduleNamed<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_1(&self.id, child, sink)?;
        crate::codec::encode::encode_type_4(&self.when, child, sink)?;
        crate::codec::encode::encode_type_213(&self.maybe_periodic, child, sink)?;
        crate::codec::encode::encode_type_2(&self.priority, child, sink)?;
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

impl<'a> From<ScheduleNamed<'a>> for Call<'a> {
    fn from(value: ScheduleNamed<'a>) -> Self {
        Self::ScheduleNamed(value)
    }
}

impl<'a> From<ScheduleNamed<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ScheduleNamed<'a>) -> Self {
        Self::Scheduler(Call::ScheduleNamed(value))
    }
}

/// Call `Scheduler::CancelNamed` (pallet 15, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CancelNamed {
    pub id: [u8; 32],
}

impl CancelNamed {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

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
        crate::codec::encode::encode_type_1(&self.id, child, sink)?;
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

impl<'a> From<CancelNamed> for Call<'a> {
    fn from(value: CancelNamed) -> Self {
        Self::CancelNamed(value)
    }
}

impl<'a> From<CancelNamed> for crate::calls::RuntimeCall<'a> {
    fn from(value: CancelNamed) -> Self {
        Self::Scheduler(Call::CancelNamed(value))
    }
}

/// Call `Scheduler::ScheduleAfter` (pallet 15, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduleAfter<'a> {
    pub after: u32,
    pub maybe_periodic: Option<(u32, u32)>,
    pub priority: u8,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> ScheduleAfter<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_4(&self.after, child, sink)?;
        crate::codec::encode::encode_type_213(&self.maybe_periodic, child, sink)?;
        crate::codec::encode::encode_type_2(&self.priority, child, sink)?;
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

impl<'a> From<ScheduleAfter<'a>> for Call<'a> {
    fn from(value: ScheduleAfter<'a>) -> Self {
        Self::ScheduleAfter(value)
    }
}

impl<'a> From<ScheduleAfter<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ScheduleAfter<'a>) -> Self {
        Self::Scheduler(Call::ScheduleAfter(value))
    }
}

/// Call `Scheduler::ScheduleNamedAfter` (pallet 15, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduleNamedAfter<'a> {
    pub id: [u8; 32],
    pub after: u32,
    pub maybe_periodic: Option<(u32, u32)>,
    pub priority: u8,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> ScheduleNamedAfter<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_1(&self.id, child, sink)?;
        crate::codec::encode::encode_type_4(&self.after, child, sink)?;
        crate::codec::encode::encode_type_213(&self.maybe_periodic, child, sink)?;
        crate::codec::encode::encode_type_2(&self.priority, child, sink)?;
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

impl<'a> From<ScheduleNamedAfter<'a>> for Call<'a> {
    fn from(value: ScheduleNamedAfter<'a>) -> Self {
        Self::ScheduleNamedAfter(value)
    }
}

impl<'a> From<ScheduleNamedAfter<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ScheduleNamedAfter<'a>) -> Self {
        Self::Scheduler(Call::ScheduleNamedAfter(value))
    }
}

/// Call `Scheduler::SetRetry` (pallet 15, call 6).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetRetry {
    pub task: (u32, u32),
    pub retries: u8,
    pub period: u32,
}

impl SetRetry {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 15;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_89(&self.task, child, sink)?;
        crate::codec::encode::encode_type_2(&self.retries, child, sink)?;
        crate::codec::encode::encode_type_4(&self.period, child, sink)?;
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

impl<'a> From<SetRetry> for Call<'a> {
    fn from(value: SetRetry) -> Self {
        Self::SetRetry(value)
    }
}

impl<'a> From<SetRetry> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetRetry) -> Self {
        Self::Scheduler(Call::SetRetry(value))
    }
}

/// Call `Scheduler::SetRetryNamed` (pallet 15, call 7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetRetryNamed {
    pub id: [u8; 32],
    pub retries: u8,
    pub period: u32,
}

impl SetRetryNamed {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 39;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_1(&self.id, child, sink)?;
        crate::codec::encode::encode_type_2(&self.retries, child, sink)?;
        crate::codec::encode::encode_type_4(&self.period, child, sink)?;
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

impl<'a> From<SetRetryNamed> for Call<'a> {
    fn from(value: SetRetryNamed) -> Self {
        Self::SetRetryNamed(value)
    }
}

impl<'a> From<SetRetryNamed> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetRetryNamed) -> Self {
        Self::Scheduler(Call::SetRetryNamed(value))
    }
}

/// Call `Scheduler::CancelRetry` (pallet 15, call 8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CancelRetry {
    pub task: (u32, u32),
}

impl CancelRetry {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    /// Exact SCALE-encoded byte length of this call.
    pub const ENCODED_BYTES: usize = 10;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_89(&self.task, child, sink)?;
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

impl<'a> From<CancelRetry> for Call<'a> {
    fn from(value: CancelRetry) -> Self {
        Self::CancelRetry(value)
    }
}

impl<'a> From<CancelRetry> for crate::calls::RuntimeCall<'a> {
    fn from(value: CancelRetry) -> Self {
        Self::Scheduler(Call::CancelRetry(value))
    }
}

/// Call `Scheduler::CancelRetryNamed` (pallet 15, call 9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CancelRetryNamed {
    pub id: [u8; 32],
}

impl CancelRetryNamed {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 15;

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
        crate::codec::encode::encode_type_1(&self.id, child, sink)?;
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

impl<'a> From<CancelRetryNamed> for Call<'a> {
    fn from(value: CancelRetryNamed) -> Self {
        Self::CancelRetryNamed(value)
    }
}

impl<'a> From<CancelRetryNamed> for crate::calls::RuntimeCall<'a> {
    fn from(value: CancelRetryNamed) -> Self {
        Self::Scheduler(Call::CancelRetryNamed(value))
    }
}

/// All calls of pallet `Scheduler`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Schedule(Schedule<'a>),
    Cancel(Cancel),
    ScheduleNamed(ScheduleNamed<'a>),
    CancelNamed(CancelNamed),
    ScheduleAfter(ScheduleAfter<'a>),
    ScheduleNamedAfter(ScheduleNamedAfter<'a>),
    SetRetry(SetRetry),
    SetRetryNamed(SetRetryNamed),
    CancelRetry(CancelRetry),
    CancelRetryNamed(CancelRetryNamed),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Scheduler(value)
    }
}
