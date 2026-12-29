//! Call encoders for pallet `Proxy` (index 16).

/// Call `Proxy::Proxy` (pallet 16, call 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proxy<'a> {
    pub real: crate::types::MultiAddress<'a>,
    pub force_proxy_type: Option<crate::types::ProxyType>,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> Proxy<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 0;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.real, child, sink)?;
        crate::codec::encode::encode_type_198(&self.force_proxy_type, child, sink)?;
        crate::codec::encode::encode_type_149(self.call, child, sink)?;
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

impl<'a> From<Proxy<'a>> for Call<'a> {
    fn from(value: Proxy<'a>) -> Self {
        Self::Proxy(value)
    }
}

impl<'a> From<Proxy<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Proxy<'a>) -> Self {
        Self::Proxy(Call::Proxy(value))
    }
}

/// Call `Proxy::AddProxy` (pallet 16, call 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddProxy<'a> {
    pub delegate: crate::types::MultiAddress<'a>,
    pub proxy_type: crate::types::ProxyType,
    pub delay: u32,
}

impl<'a> AddProxy<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 1;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.delegate, child, sink)?;
        crate::codec::encode::encode_type_90(&self.proxy_type, child, sink)?;
        crate::codec::encode::encode_type_4(&self.delay, child, sink)?;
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

impl<'a> From<AddProxy<'a>> for Call<'a> {
    fn from(value: AddProxy<'a>) -> Self {
        Self::AddProxy(value)
    }
}

impl<'a> From<AddProxy<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: AddProxy<'a>) -> Self {
        Self::Proxy(Call::AddProxy(value))
    }
}

/// Call `Proxy::RemoveProxy` (pallet 16, call 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveProxy<'a> {
    pub delegate: crate::types::MultiAddress<'a>,
    pub proxy_type: crate::types::ProxyType,
    pub delay: u32,
}

impl<'a> RemoveProxy<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 2;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.delegate, child, sink)?;
        crate::codec::encode::encode_type_90(&self.proxy_type, child, sink)?;
        crate::codec::encode::encode_type_4(&self.delay, child, sink)?;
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

impl<'a> From<RemoveProxy<'a>> for Call<'a> {
    fn from(value: RemoveProxy<'a>) -> Self {
        Self::RemoveProxy(value)
    }
}

impl<'a> From<RemoveProxy<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveProxy<'a>) -> Self {
        Self::Proxy(Call::RemoveProxy(value))
    }
}

/// Call `Proxy::RemoveProxies` (pallet 16, call 3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RemoveProxies;

impl RemoveProxies {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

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

impl<'a> From<RemoveProxies> for Call<'a> {
    fn from(value: RemoveProxies) -> Self {
        Self::RemoveProxies(value)
    }
}

impl<'a> From<RemoveProxies> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveProxies) -> Self {
        Self::Proxy(Call::RemoveProxies(value))
    }
}

/// Call `Proxy::CreatePure` (pallet 16, call 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatePure {
    pub proxy_type: crate::types::ProxyType,
    pub delay: u32,
    pub index: u16,
}

impl CreatePure {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 4;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_90(&self.proxy_type, child, sink)?;
        crate::codec::encode::encode_type_4(&self.delay, child, sink)?;
        crate::codec::encode::encode_type_42(&self.index, child, sink)?;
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

impl<'a> From<CreatePure> for Call<'a> {
    fn from(value: CreatePure) -> Self {
        Self::CreatePure(value)
    }
}

impl<'a> From<CreatePure> for crate::calls::RuntimeCall<'a> {
    fn from(value: CreatePure) -> Self {
        Self::Proxy(Call::CreatePure(value))
    }
}

/// Call `Proxy::KillPure` (pallet 16, call 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KillPure<'a> {
    pub spawner: crate::types::MultiAddress<'a>,
    pub proxy_type: crate::types::ProxyType,
    pub index: u16,
    pub height: u32,
    pub ext_index: u32,
}

impl<'a> KillPure<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 5;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.spawner, child, sink)?;
        crate::codec::encode::encode_type_90(&self.proxy_type, child, sink)?;
        crate::codec::encode::encode_type_42(&self.index, child, sink)?;
        crate::codec::encode::encode_type_130(&self.height, child, sink)?;
        crate::codec::encode::encode_type_130(&self.ext_index, child, sink)?;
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

impl<'a> From<KillPure<'a>> for Call<'a> {
    fn from(value: KillPure<'a>) -> Self {
        Self::KillPure(value)
    }
}

impl<'a> From<KillPure<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: KillPure<'a>) -> Self {
        Self::Proxy(Call::KillPure(value))
    }
}

/// Call `Proxy::Announce` (pallet 16, call 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Announce<'a> {
    pub real: crate::types::MultiAddress<'a>,
    pub call_hash: crate::types::H256,
}

impl<'a> Announce<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 6;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.real, child, sink)?;
        crate::codec::encode::encode_type_14(&self.call_hash, child, sink)?;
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

impl<'a> From<Announce<'a>> for Call<'a> {
    fn from(value: Announce<'a>) -> Self {
        Self::Announce(value)
    }
}

impl<'a> From<Announce<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Announce<'a>) -> Self {
        Self::Proxy(Call::Announce(value))
    }
}

/// Call `Proxy::RemoveAnnouncement` (pallet 16, call 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveAnnouncement<'a> {
    pub real: crate::types::MultiAddress<'a>,
    pub call_hash: crate::types::H256,
}

impl<'a> RemoveAnnouncement<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 7;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.real, child, sink)?;
        crate::codec::encode::encode_type_14(&self.call_hash, child, sink)?;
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

impl<'a> From<RemoveAnnouncement<'a>> for Call<'a> {
    fn from(value: RemoveAnnouncement<'a>) -> Self {
        Self::RemoveAnnouncement(value)
    }
}

impl<'a> From<RemoveAnnouncement<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RemoveAnnouncement<'a>) -> Self {
        Self::Proxy(Call::RemoveAnnouncement(value))
    }
}

/// Call `Proxy::RejectAnnouncement` (pallet 16, call 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RejectAnnouncement<'a> {
    pub delegate: crate::types::MultiAddress<'a>,
    pub call_hash: crate::types::H256,
}

impl<'a> RejectAnnouncement<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 8;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.delegate, child, sink)?;
        crate::codec::encode::encode_type_14(&self.call_hash, child, sink)?;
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

impl<'a> From<RejectAnnouncement<'a>> for Call<'a> {
    fn from(value: RejectAnnouncement<'a>) -> Self {
        Self::RejectAnnouncement(value)
    }
}

impl<'a> From<RejectAnnouncement<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: RejectAnnouncement<'a>) -> Self {
        Self::Proxy(Call::RejectAnnouncement(value))
    }
}

/// Call `Proxy::ProxyAnnounced` (pallet 16, call 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProxyAnnounced<'a> {
    pub delegate: crate::types::MultiAddress<'a>,
    pub real: crate::types::MultiAddress<'a>,
    pub force_proxy_type: Option<crate::types::ProxyType>,
    pub call: &'a crate::calls::RuntimeCall<'a>,
}

impl<'a> ProxyAnnounced<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 9;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.delegate, child, sink)?;
        crate::codec::encode::encode_type_164(&self.real, child, sink)?;
        crate::codec::encode::encode_type_198(&self.force_proxy_type, child, sink)?;
        crate::codec::encode::encode_type_149(self.call, child, sink)?;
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

impl<'a> From<ProxyAnnounced<'a>> for Call<'a> {
    fn from(value: ProxyAnnounced<'a>) -> Self {
        Self::ProxyAnnounced(value)
    }
}

impl<'a> From<ProxyAnnounced<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: ProxyAnnounced<'a>) -> Self {
        Self::Proxy(Call::ProxyAnnounced(value))
    }
}

/// Call `Proxy::PokeDeposit` (pallet 16, call 10).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PokeDeposit;

impl PokeDeposit {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 10;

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

impl<'a> From<PokeDeposit> for Call<'a> {
    fn from(value: PokeDeposit) -> Self {
        Self::PokeDeposit(value)
    }
}

impl<'a> From<PokeDeposit> for crate::calls::RuntimeCall<'a> {
    fn from(value: PokeDeposit) -> Self {
        Self::Proxy(Call::PokeDeposit(value))
    }
}

/// Call `Proxy::SetRealPaysFee` (pallet 16, call 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetRealPaysFee<'a> {
    pub delegate: crate::types::MultiAddress<'a>,
    pub pays_fee: bool,
}

impl<'a> SetRealPaysFee<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 11;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.delegate, child, sink)?;
        crate::codec::encode::encode_type_10(&self.pays_fee, child, sink)?;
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

impl<'a> From<SetRealPaysFee<'a>> for Call<'a> {
    fn from(value: SetRealPaysFee<'a>) -> Self {
        Self::SetRealPaysFee(value)
    }
}

impl<'a> From<SetRealPaysFee<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: SetRealPaysFee<'a>) -> Self {
        Self::Proxy(Call::SetRealPaysFee(value))
    }
}

/// Call `Proxy::CreateProtectedPure` (pallet 16, call 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreateProtectedPure {
    pub proxy_type: crate::types::ProxyType,
    pub delay: u32,
    pub index: u16,
}

impl CreateProtectedPure {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 12;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_90(&self.proxy_type, child, sink)?;
        crate::codec::encode::encode_type_4(&self.delay, child, sink)?;
        crate::codec::encode::encode_type_42(&self.index, child, sink)?;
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

impl<'a> From<CreateProtectedPure> for Call<'a> {
    fn from(value: CreateProtectedPure) -> Self {
        Self::CreateProtectedPure(value)
    }
}

impl<'a> From<CreateProtectedPure> for crate::calls::RuntimeCall<'a> {
    fn from(value: CreateProtectedPure) -> Self {
        Self::Proxy(Call::CreateProtectedPure(value))
    }
}

/// Call `Proxy::CreateSafePure` (pallet 16, call 13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreateSafePure {
    pub proxy_type: crate::types::ProxyType,
    pub delay: u32,
    pub index: u16,
}

impl CreateSafePure {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 13;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_90(&self.proxy_type, child, sink)?;
        crate::codec::encode::encode_type_4(&self.delay, child, sink)?;
        crate::codec::encode::encode_type_42(&self.index, child, sink)?;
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

impl<'a> From<CreateSafePure> for Call<'a> {
    fn from(value: CreateSafePure) -> Self {
        Self::CreateSafePure(value)
    }
}

impl<'a> From<CreateSafePure> for crate::calls::RuntimeCall<'a> {
    fn from(value: CreateSafePure) -> Self {
        Self::Proxy(Call::CreateSafePure(value))
    }
}

/// Call `Proxy::KillSafePure` (pallet 16, call 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KillSafePure<'a> {
    pub spawner: crate::types::MultiAddress<'a>,
    pub proxy_type: crate::types::ProxyType,
    pub index: u16,
    pub height: u32,
    pub ext_index: u32,
}

impl<'a> KillSafePure<'a> {
    /// Pallet index on the wire.
    pub const PALLET_INDEX: u8 = 16;

    /// Call index within the pallet on the wire.
    pub const CALL_INDEX: u8 = 14;

    pub(crate) fn encode_fields(
        &self,
        depth: bittensor_metadata::depth::Depth,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let child = depth.descend().map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_164(&self.spawner, child, sink)?;
        crate::codec::encode::encode_type_90(&self.proxy_type, child, sink)?;
        crate::codec::encode::encode_type_42(&self.index, child, sink)?;
        crate::codec::encode::encode_type_130(&self.height, child, sink)?;
        crate::codec::encode::encode_type_130(&self.ext_index, child, sink)?;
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

impl<'a> From<KillSafePure<'a>> for Call<'a> {
    fn from(value: KillSafePure<'a>) -> Self {
        Self::KillSafePure(value)
    }
}

impl<'a> From<KillSafePure<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: KillSafePure<'a>) -> Self {
        Self::Proxy(Call::KillSafePure(value))
    }
}

/// All calls of pallet `Proxy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Call<'a> {
    Proxy(Proxy<'a>),
    AddProxy(AddProxy<'a>),
    RemoveProxy(RemoveProxy<'a>),
    RemoveProxies(RemoveProxies),
    CreatePure(CreatePure),
    KillPure(KillPure<'a>),
    Announce(Announce<'a>),
    RemoveAnnouncement(RemoveAnnouncement<'a>),
    RejectAnnouncement(RejectAnnouncement<'a>),
    ProxyAnnounced(ProxyAnnounced<'a>),
    PokeDeposit(PokeDeposit),
    SetRealPaysFee(SetRealPaysFee<'a>),
    CreateProtectedPure(CreateProtectedPure),
    CreateSafePure(CreateSafePure),
    KillSafePure(KillSafePure<'a>),
}

impl<'a> From<Call<'a>> for crate::calls::RuntimeCall<'a> {
    fn from(value: Call<'a>) -> Self {
        Self::Proxy(value)
    }
}
