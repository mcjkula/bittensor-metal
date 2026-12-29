//! Static-dispatch SCALE encoders for input-reachable scale-info types.

use crate::codec::Sink;
use crate::error::EncodeError;
use bittensor_metadata::depth::Depth;

pub(crate) fn encode_type_0(
    value: &crate::types::AccountId32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(value.as_bytes())
}

pub(crate) fn encode_type_1(
    value: &[u8; 32],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_2(
    value: &u8,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value)
}

pub(crate) fn encode_type_4(
    value: &u32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_6(
    value: &crate::types::TaoBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_7(
    value: &u64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_9(
    value: &u128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_10(
    value: &bool,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(u8::from(*value))
}

pub(crate) fn encode_type_12(
    value: &crate::types::Weight,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_13(&value.ref_time, child, sink)?;
    encode_type_13(&value.proof_size, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_13(
    value: &u64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from(*value))
}

pub(crate) fn encode_type_14(
    value: &crate::types::H256,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(value.as_bytes())
}

pub(crate) fn encode_type_15(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    if !value.is_empty() {
        let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    }
    sink.write_byte_slice(value)
}

pub(crate) fn encode_type_16(
    value: &crate::types::Digest<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_17(&value.logs, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_17(
    value: &&[crate::types::DigestItem<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_18(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_18(
    value: &crate::types::DigestItem<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::DigestItem::PreRuntime(f0, f1) => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_19(f0, child, sink)?;
            encode_type_15(f1, child, sink)?;
            Ok(())
        }
        crate::types::DigestItem::Consensus(f0, f1) => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_19(f0, child, sink)?;
            encode_type_15(f1, child, sink)?;
            Ok(())
        }
        crate::types::DigestItem::Seal(f0, f1) => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_19(f0, child, sink)?;
            encode_type_15(f1, child, sink)?;
            Ok(())
        }
        crate::types::DigestItem::Other(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_15(f0, child, sink)?;
            Ok(())
        }
        crate::types::DigestItem::RuntimeEnvironmentUpdated => {
            let _ = depth;
            sink.write_byte(8)
        }
    }
}

pub(crate) fn encode_type_19(
    value: &[u8; 4],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_34(
    value: &&[(crate::types::SpConsensusGrandpaPublic, u64)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_35(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_35(
    value: &(crate::types::SpConsensusGrandpaPublic, u64),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_36(&value.0, child, sink)?;
    encode_type_7(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_36(
    value: &crate::types::SpConsensusGrandpaPublic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_1(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_41(
    value: &crate::types::NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(&value.get().to_le_bytes())
}

pub(crate) fn encode_type_42(
    value: &u16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_43(
    value: &crate::types::AlphaBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_44(
    value: &crate::types::NetUidStorageIndex,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(&value.get().to_le_bytes())
}

pub(crate) fn encode_type_45(
    value: &i16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_46(
    value: &crate::types::PerU16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_42(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_49(
    value: &&[(u64, crate::types::AccountId32)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_50(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_50(
    value: &(u64, crate::types::AccountId32),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    encode_type_0(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_51(
    value: &&[crate::types::H256],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_14(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_52(
    value: &&[crate::types::NetUid],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_53(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_53(
    value: &crate::types::NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from((*value).get()))
}

pub(crate) fn encode_type_54(
    value: &crate::types::H160,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(value.as_bytes())
}

pub(crate) fn encode_type_55(
    value: &[u8; 20],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_56(
    value: &Option<u32>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_4(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_58(
    value: &crate::types::SubstrateFixedU128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_9(&value.bits, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_69(
    value: &Option<crate::types::SubnetIdentityV3<'_>>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_70(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_70(
    value: &crate::types::SubnetIdentityV3<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.subnet_name, child, sink)?;
    encode_type_15(&value.github_repo, child, sink)?;
    encode_type_15(&value.subnet_contact, child, sink)?;
    encode_type_15(&value.subnet_url, child, sink)?;
    encode_type_15(&value.discord, child, sink)?;
    encode_type_15(&value.description, child, sink)?;
    encode_type_15(&value.logo_url, child, sink)?;
    encode_type_15(&value.additional, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_71(
    value: &crate::types::ConsensusMode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_72(
    value: &crate::types::EpochConsensus,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_73(
    value: &&[u64],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_7(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_74(
    value: &Option<crate::types::GammaBalance>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_75(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_75(
    value: &crate::types::GammaBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_76(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_79(
    value: &crate::types::MechId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_80(
    value: &Option<crate::types::AccountId32>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_84(
    value: &crate::types::Timepoint,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.height, child, sink)?;
    encode_type_4(&value.index, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_87(
    value: &(u32, u32),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.0, child, sink)?;
    encode_type_4(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_88(
    value: &Option<[u8; 32]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_90(
    value: &crate::types::ProxyType,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_95(
    value: &crate::types::PrecompileEnum,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_96(
    value: &crate::types::BasketTradePriceReference,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_105(
    value: &&str,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_str(value)
}

pub(crate) fn encode_type_111(
    value: &crate::types::U256,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(value.as_bytes())
}

pub(crate) fn encode_type_113(
    value: &crate::types::Permill,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_116(
    value: &Option<crate::types::TaoBalance>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_6(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_123(
    value: &crate::types::OrderType,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_130(
    value: &u32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from(*value))
}

pub(crate) fn encode_type_132(
    value: &crate::calls::system::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::system::Call::Remark(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::SetHeapPages(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::SetCode(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::SetCodeWithoutChecks(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::SetStorage(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::KillStorage(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::KillPrefix(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::RemarkWithEvent(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::AuthorizeUpgrade(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::AuthorizeUpgradeWithoutChecks(inner) => {
            sink.write_byte(10)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::system::Call::ApplyAuthorizedUpgrade(inner) => {
            sink.write_byte(11)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_133(
    value: &&[(&[u8], &[u8])],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_134(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_134(
    value: &(&[u8], &[u8]),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.0, child, sink)?;
    encode_type_15(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_135(
    value: &&[&[u8]],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_15(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_139(
    value: &Option<crate::types::Weight>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_12(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_147(
    value: &[u8; 8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_149(
    value: &crate::calls::RuntimeCall<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::RuntimeCall::System(inner) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_132(inner, child, sink)
        }
        crate::calls::RuntimeCall::Timestamp(inner) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_150(inner, child, sink)
        }
        crate::calls::RuntimeCall::Grandpa(inner) => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_151(inner, child, sink)
        }
        crate::calls::RuntimeCall::Balances(inner) => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_163(inner, child, sink)
        }
        crate::calls::RuntimeCall::SubtensorModule(inner) => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_169(inner, child, sink)
        }
        crate::calls::RuntimeCall::Utility(inner) => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_186(inner, child, sink)
        }
        crate::calls::RuntimeCall::Sudo(inner) => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_191(inner, child, sink)
        }
        crate::calls::RuntimeCall::Multisig(inner) => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_192(inner, child, sink)
        }
        crate::calls::RuntimeCall::Preimage(inner) => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_194(inner, child, sink)
        }
        crate::calls::RuntimeCall::Scheduler(inner) => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_195(inner, child, sink)
        }
        crate::calls::RuntimeCall::Proxy(inner) => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_197(inner, child, sink)
        }
        crate::calls::RuntimeCall::Commitments(inner) => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_199(inner, child, sink)
        }
        crate::calls::RuntimeCall::AdminUtils(inner) => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_329(inner, child, sink)
        }
        crate::calls::RuntimeCall::SafeMode(inner) => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_342(inner, child, sink)
        }
        crate::calls::RuntimeCall::Ethereum(inner) => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_343(inner, child, sink)
        }
        crate::calls::RuntimeCall::Evm(inner) => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_358(inner, child, sink)
        }
        crate::calls::RuntimeCall::BaseFee(inner) => {
            sink.write_byte(25)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_363(inner, child, sink)
        }
        crate::calls::RuntimeCall::Drand(inner) => {
            sink.write_byte(26)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_364(inner, child, sink)
        }
        crate::calls::RuntimeCall::Crowdloan(inner) => {
            sink.write_byte(27)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_377(inner, child, sink)
        }
        crate::calls::RuntimeCall::Swap(inner) => {
            sink.write_byte(28)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_379(inner, child, sink)
        }
        crate::calls::RuntimeCall::Contracts(inner) => {
            sink.write_byte(29)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_384(inner, child, sink)
        }
        crate::calls::RuntimeCall::MevShield(inner) => {
            sink.write_byte(30)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_387(inner, child, sink)
        }
        crate::calls::RuntimeCall::LimitOrders(inner) => {
            sink.write_byte(32)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_391(inner, child, sink)
        }
        crate::calls::RuntimeCall::HashedAccounts(inner) => {
            sink.write_byte(33)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_406(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_150(
    value: &crate::calls::timestamp::Call,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::timestamp::Call::Set(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_151(
    value: &crate::calls::grandpa::Call,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::grandpa::Call::ReportEquivocation(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::grandpa::Call::ReportEquivocationUnsigned(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::grandpa::Call::NoteStalled(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_152(
    value: &crate::types::SpConsensusGrandpaEquivocationProof,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.set_id, child, sink)?;
    encode_type_153(&value.equivocation, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_153(
    value: &crate::types::SpConsensusGrandpaEquivocation,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::SpConsensusGrandpaEquivocation::Prevote(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_154(f0, child, sink)?;
            Ok(())
        }
        crate::types::SpConsensusGrandpaEquivocation::Precommit(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_159(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_154(
    value: &crate::types::FinalityGrandpaEquivocation,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.round_number, child, sink)?;
    encode_type_36(&value.identity, child, sink)?;
    encode_type_158(&value.first, child, sink)?;
    encode_type_158(&value.second, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_155(
    value: &crate::types::Prevote,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_14(&value.target_hash, child, sink)?;
    encode_type_4(&value.target_number, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_156(
    value: &crate::types::Signature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_157(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_157(
    value: &[u8; 64],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_158(
    value: &(crate::types::Prevote, crate::types::Signature),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_155(&value.0, child, sink)?;
    encode_type_156(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_159(
    value: &crate::types::FinalityGrandpaEquivocation,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    encode_type_154(value, depth, sink)
}

pub(crate) fn encode_type_162(
    value: &crate::types::Void,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = (depth, sink);
    match *value {}
}

pub(crate) fn encode_type_163(
    value: &crate::calls::balances::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::balances::Call::TransferAllowDeath(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::ForceTransfer(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::TransferKeepAlive(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::TransferAll(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::ForceUnreserve(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::UpgradeAccounts(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::ForceSetBalance(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::ForceAdjustTotalIssuance(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::balances::Call::Burn(inner) => {
            sink.write_byte(10)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_164(
    value: &crate::types::MultiAddress<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::MultiAddress::Id(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            Ok(())
        }
        crate::types::MultiAddress::Index => {
            let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
            sink.write_byte(1)
        }
        crate::types::MultiAddress::Raw(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_15(f0, child, sink)?;
            Ok(())
        }
        crate::types::MultiAddress::Address32(f0) => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::MultiAddress::Address20(f0) => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_55(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_166(
    value: &crate::types::TaoBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from((*value).0))
}

pub(crate) fn encode_type_167(
    value: &&[crate::types::AccountId32],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_0(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_168(
    value: &crate::types::AdjustmentDirection,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_169(
    value: &crate::calls::subtensor_module::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::subtensor_module::Call::SetWeights(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetMechanismWeights(inner) => {
            sink.write_byte(119)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::BatchSetWeights(inner) => {
            sink.write_byte(80)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CommitWeights(inner) => {
            sink.write_byte(96)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CommitMechanismWeights(inner) => {
            sink.write_byte(115)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::BatchCommitWeights(inner) => {
            sink.write_byte(100)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RevealWeights(inner) => {
            sink.write_byte(97)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RevealMechanismWeights(inner) => {
            sink.write_byte(116)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CommitCrv3MechanismWeights(inner) => {
            sink.write_byte(117)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::BatchRevealWeights(inner) => {
            sink.write_byte(98)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::DecreaseTake(inner) => {
            sink.write_byte(65)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::IncreaseTake(inner) => {
            sink.write_byte(66)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AddStake(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RemoveStake(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ServeAxon(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ServeAxonTls(inner) => {
            sink.write_byte(40)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ServePrometheus(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::Register(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RootRegister(inner) => {
            sink.write_byte(62)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::BurnedRegister(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::PowRegister(inner) => {
            sink.write_byte(152)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapHotkey(inner) => {
            sink.write_byte(70)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapHotkeyV2(inner) => {
            sink.write_byte(72)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapColdkey(inner) => {
            sink.write_byte(71)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetChildkeyTake(inner) => {
            sink.write_byte(75)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SudoSetTxChildkeyTakeRateLimit(inner) => {
            sink.write_byte(69)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SudoSetMinChildkeyTake(inner) => {
            sink.write_byte(76)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SudoSetMaxChildkeyTake(inner) => {
            sink.write_byte(77)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RegisterNetwork(inner) => {
            sink.write_byte(59)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::DissolveNetwork(inner) => {
            sink.write_byte(61)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetChildren(inner) => {
            sink.write_byte(67)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ScheduleSwapColdkey(inner) => {
            sink.write_byte(73)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetIdentity(inner) => {
            sink.write_byte(68)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetSubnetIdentity(inner) => {
            sink.write_byte(78)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RegisterNetworkWithIdentity(inner) => {
            sink.write_byte(79)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::UnstakeAll(inner) => {
            sink.write_byte(83)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::UnstakeAllAlpha(inner) => {
            sink.write_byte(84)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::MoveStake(inner) => {
            sink.write_byte(85)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::TransferStake(inner) => {
            sink.write_byte(86)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapStake(inner) => {
            sink.write_byte(87)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AddStakeLimit(inner) => {
            sink.write_byte(88)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RemoveStakeLimit(inner) => {
            sink.write_byte(89)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapStakeLimit(inner) => {
            sink.write_byte(90)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::MoveStakeLimit(inner) => {
            sink.write_byte(149)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::TryAssociateHotkey(inner) => {
            sink.write_byte(91)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::StartCall(inner) => {
            sink.write_byte(92)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AssociateEvmKey(inner) => {
            sink.write_byte(93)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RecycleAlpha(inner) => {
            sink.write_byte(101)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::BurnAlpha(inner) => {
            sink.write_byte(102)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetPendingChildkeyCooldown(inner) => {
            sink.write_byte(109)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RemoveStakeFullLimit(inner) => {
            sink.write_byte(103)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RegisterLeasedNetwork(inner) => {
            sink.write_byte(110)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::TerminateLease(inner) => {
            sink.write_byte(111)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::UpdateSymbol(inner) => {
            sink.write_byte(112)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CommitTimelockedWeights(inner) => {
            sink.write_byte(113)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetColdkeyAutoStakeHotkey(inner) => {
            sink.write_byte(114)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CommitTimelockedMechanismWeights(inner) => {
            sink.write_byte(118)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RootDissolveNetwork(inner) => {
            sink.write_byte(120)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ClaimRoot(inner) => {
            sink.write_byte(121)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ClaimRootWithHotkey(inner) => {
            sink.write_byte(148)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::StakeIntoBasket(inner) => {
            sink.write_byte(147)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapBasket(inner) => {
            sink.write_byte(150)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapBasketMany(inner) => {
            sink.write_byte(151)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SudoSetRootClaimThreshold(inner) => {
            sink.write_byte(124)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AnnounceColdkeySwap(inner) => {
            sink.write_byte(125)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AnnounceColdkeySwapV2(inner) => {
            sink.write_byte(155)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SwapColdkeyAnnounced(inner) => {
            sink.write_byte(126)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::DisputeColdkeySwap(inner) => {
            sink.write_byte(127)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ResetColdkeySwap(inner) => {
            sink.write_byte(128)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ResetColdkeySwapKeepLocked(inner) => {
            sink.write_byte(156)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::EnableVotingPowerTracking(inner) => {
            sink.write_byte(129)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::DisableVotingPowerTracking(inner) => {
            sink.write_byte(130)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SudoSetVotingPowerEmaAlpha(inner) => {
            sink.write_byte(131)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AddStakeBurn(inner) => {
            sink.write_byte(132)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ClearColdkeySwapAnnouncement(inner) => {
            sink.write_byte(133)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::ReleaseOwnColdkeySwapDestinationReservation(
            inner,
        ) => {
            sink.write_byte(154)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RegisterLimit(inner) => {
            sink.write_byte(134)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetAutoParentDelegationEnabled(inner) => {
            sink.write_byte(135)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::LockStake(inner) => {
            sink.write_byte(136)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::MoveLock(inner) => {
            sink.write_byte(137)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetPerpetualLock(inner) => {
            sink.write_byte(138)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetTempo(inner) => {
            sink.write_byte(139)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetActivityCutoffFactor(inner) => {
            sink.write_byte(140)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::TriggerEpoch(inner) => {
            sink.write_byte(141)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetRejectLockedAlpha(inner) => {
            sink.write_byte(142)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetRejectStakingHotkeyGrowth(inner) => {
            sink.write_byte(153)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::TransferStakeAndHotkey(inner) => {
            sink.write_byte(143)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AddCollateral(inner) => {
            sink.write_byte(144)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetMinCollateral(inner) => {
            sink.write_byte(145)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::FeedTaoUsdPrice(inner) => {
            sink.write_byte(157)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::MintGamma(inner) => {
            sink.write_byte(166)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::MintGammaWithStake(inner) => {
            sink.write_byte(167)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::MoveGamma(inner) => {
            sink.write_byte(160)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CloseGammaDeposit(inner) => {
            sink.write_byte(161)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetGammaDepositDailySpendCap(inner) => {
            sink.write_byte(163)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SpendGamma(inner) => {
            sink.write_byte(168)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::DepositGamma(inner) => {
            sink.write_byte(175)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::WithdrawGamma(inner) => {
            sink.write_byte(176)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::TransferGamma(inner) => {
            sink.write_byte(177)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetService(inner) => {
            sink.write_byte(169)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetMechWeightDelegate(inner) => {
            sink.write_byte(170)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::SetMechanismWeightsFor(inner) => {
            sink.write_byte(171)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CommitMechanismWeightsFor(inner) => {
            sink.write_byte(172)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RevealMechanismWeightsFor(inner) => {
            sink.write_byte(173)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::CommitTimelockedMechanismWeightsFor(inner) => {
            sink.write_byte(174)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::DisassociateHotkey(inner) => {
            sink.write_byte(178)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_170(
    value: &&[u16],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_42(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_171(
    value: &&[&[(u16, u16)]],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_172(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_172(
    value: &&[(u16, u16)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_173(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_173(
    value: &(u16, u16),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_174(&value.0, child, sink)?;
    encode_type_174(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_174(
    value: &u16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from(*value))
}

pub(crate) fn encode_type_175(
    value: &&[u64],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_13(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_176(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_177(
    value: &&[&[u16]],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_170(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_178(
    value: &Option<crate::types::NetUid>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_41(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_179(
    value: &[u8; 65],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_180(
    value: &crate::types::Percent,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_181(
    value: &&[crate::types::NetUid],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_182(value, child, sink)
}

pub(crate) fn encode_type_182(
    value: &&[crate::types::NetUid],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_41(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_183(
    value: &&[(crate::types::NetUid, crate::types::NetUid, crate::types::AlphaBalance, u64)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_185(value, child, sink)
}

pub(crate) fn encode_type_184(
    value: &(crate::types::NetUid, crate::types::NetUid, crate::types::AlphaBalance, u64),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_41(&value.0, child, sink)?;
    encode_type_41(&value.1, child, sink)?;
    encode_type_43(&value.2, child, sink)?;
    encode_type_7(&value.3, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_185(
    value: &&[(crate::types::NetUid, crate::types::NetUid, crate::types::AlphaBalance, u64)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_184(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_186(
    value: &crate::calls::utility::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::utility::Call::Batch(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::AsDerivative(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::BatchAll(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::DispatchAs(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::ForceBatch(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::WithWeight(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::IfElse(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::DispatchAsFallible(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::AsProtectedDerivative(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::utility::Call::AsSafeDerivative(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_187(
    value: &&[crate::calls::RuntimeCall<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_149(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_188(
    value: &crate::types::OriginCaller,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::OriginCaller::System(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_189(f0, child, sink)?;
            Ok(())
        }
        crate::types::OriginCaller::Ethereum(f0) => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_190(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_189(
    value: &crate::types::DispatchRawOrigin,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::DispatchRawOrigin::Root => {
            let _ = depth;
            sink.write_byte(0)
        }
        crate::types::DispatchRawOrigin::Signed(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            Ok(())
        }
        crate::types::DispatchRawOrigin::None => {
            let _ = depth;
            sink.write_byte(2)
        }
        crate::types::DispatchRawOrigin::Authorized => {
            let _ = depth;
            sink.write_byte(3)
        }
    }
}

pub(crate) fn encode_type_190(
    value: &crate::types::EthereumRawOrigin,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::EthereumRawOrigin::EthereumTransaction(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_54(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_191(
    value: &crate::calls::sudo::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::sudo::Call::Sudo(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::sudo::Call::SudoUncheckedWeight(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::sudo::Call::SetKey(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::sudo::Call::SudoAs(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::sudo::Call::RemoveKey(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_192(
    value: &crate::calls::multisig::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::multisig::Call::AsMultiThreshold1(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::AsMulti(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::ApproveAsMulti(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::CancelAsMulti(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::PokeDeposit(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::AsMultiThreshold1Safe(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::AsMultiSafe(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::ApproveAsMultiSafe(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::CancelAsMultiSafe(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::multisig::Call::PokeDepositSafe(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_193(
    value: &Option<crate::types::Timepoint>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_84(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_194(
    value: &crate::calls::preimage::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::preimage::Call::NotePreimage(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::preimage::Call::UnnotePreimage(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::preimage::Call::RequestPreimage(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::preimage::Call::UnrequestPreimage(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::preimage::Call::EnsureUpdated(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_195(
    value: &crate::calls::scheduler::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::scheduler::Call::Schedule(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::Cancel(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::ScheduleNamed(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::CancelNamed(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::ScheduleAfter(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::ScheduleNamedAfter(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::SetRetry(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::SetRetryNamed(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::CancelRetry(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::scheduler::Call::CancelRetryNamed(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_196(
    value: &Option<(u32, u32)>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_87(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_197(
    value: &crate::calls::proxy::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::proxy::Call::Proxy(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::AddProxy(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::RemoveProxy(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::RemoveProxies(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::CreatePure(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::KillPure(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::Announce(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::RemoveAnnouncement(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::RejectAnnouncement(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::ProxyAnnounced(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::PokeDeposit(inner) => {
            sink.write_byte(10)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::SetRealPaysFee(inner) => {
            sink.write_byte(11)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::CreateProtectedPure(inner) => {
            sink.write_byte(12)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::CreateSafePure(inner) => {
            sink.write_byte(13)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::proxy::Call::KillSafePure(inner) => {
            sink.write_byte(14)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_198(
    value: &Option<crate::types::ProxyType>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_90(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_199(
    value: &crate::calls::commitments::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::commitments::Call::SetCommitment(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::commitments::Call::SetMaxSpace(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::commitments::Call::SetCommitmentTo(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_200(
    value: &crate::types::CommitmentInfo<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_201(&value.fields, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_201(
    value: &&[crate::types::Data<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_328(value, child, sink)
}

pub(crate) fn encode_type_202(
    value: &crate::types::Data<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::Data::None => {
            let _ = depth;
            sink.write_byte(0)
        }
        crate::types::Data::Raw0 => {
            let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
            sink.write_byte(1)
        }
        crate::types::Data::Raw1(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_204(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw2(f0) => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_205(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw3(f0) => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_206(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw4(f0) => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_19(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw5(f0) => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_207(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw6(f0) => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_208(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw7(f0) => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_209(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw8(f0) => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_147(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw9(f0) => {
            sink.write_byte(10)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_210(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw10(f0) => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_211(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw11(f0) => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_212(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw12(f0) => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_213(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw13(f0) => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_214(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw14(f0) => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_215(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw15(f0) => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_216(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw16(f0) => {
            sink.write_byte(17)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_217(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw17(f0) => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_218(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw18(f0) => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_219(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw19(f0) => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_220(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw20(f0) => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_55(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw21(f0) => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_221(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw22(f0) => {
            sink.write_byte(23)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_222(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw23(f0) => {
            sink.write_byte(24)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_223(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw24(f0) => {
            sink.write_byte(25)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_224(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw25(f0) => {
            sink.write_byte(26)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_225(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw26(f0) => {
            sink.write_byte(27)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_226(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw27(f0) => {
            sink.write_byte(28)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_227(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw28(f0) => {
            sink.write_byte(29)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_228(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw29(f0) => {
            sink.write_byte(30)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_229(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw30(f0) => {
            sink.write_byte(31)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_230(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw31(f0) => {
            sink.write_byte(32)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_231(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw32(f0) => {
            sink.write_byte(33)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw33(f0) => {
            sink.write_byte(34)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_232(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw34(f0) => {
            sink.write_byte(35)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_233(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw35(f0) => {
            sink.write_byte(36)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_234(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw36(f0) => {
            sink.write_byte(37)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_235(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw37(f0) => {
            sink.write_byte(38)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_236(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw38(f0) => {
            sink.write_byte(39)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_237(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw39(f0) => {
            sink.write_byte(40)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_238(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw40(f0) => {
            sink.write_byte(41)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_239(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw41(f0) => {
            sink.write_byte(42)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_240(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw42(f0) => {
            sink.write_byte(43)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_241(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw43(f0) => {
            sink.write_byte(44)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_242(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw44(f0) => {
            sink.write_byte(45)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_243(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw45(f0) => {
            sink.write_byte(46)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_244(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw46(f0) => {
            sink.write_byte(47)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_245(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw47(f0) => {
            sink.write_byte(48)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_246(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw48(f0) => {
            sink.write_byte(49)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_247(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw49(f0) => {
            sink.write_byte(50)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_248(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw50(f0) => {
            sink.write_byte(51)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_249(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw51(f0) => {
            sink.write_byte(52)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_250(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw52(f0) => {
            sink.write_byte(53)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_251(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw53(f0) => {
            sink.write_byte(54)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_252(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw54(f0) => {
            sink.write_byte(55)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_253(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw55(f0) => {
            sink.write_byte(56)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_254(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw56(f0) => {
            sink.write_byte(57)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_255(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw57(f0) => {
            sink.write_byte(58)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_256(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw58(f0) => {
            sink.write_byte(59)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_257(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw59(f0) => {
            sink.write_byte(60)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_258(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw60(f0) => {
            sink.write_byte(61)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_259(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw61(f0) => {
            sink.write_byte(62)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_260(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw62(f0) => {
            sink.write_byte(63)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_261(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw63(f0) => {
            sink.write_byte(64)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_262(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw64(f0) => {
            sink.write_byte(65)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_157(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw65(f0) => {
            sink.write_byte(66)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_179(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw66(f0) => {
            sink.write_byte(67)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_263(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw67(f0) => {
            sink.write_byte(68)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_264(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw68(f0) => {
            sink.write_byte(69)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_265(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw69(f0) => {
            sink.write_byte(70)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_266(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw70(f0) => {
            sink.write_byte(71)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_267(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw71(f0) => {
            sink.write_byte(72)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_268(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw72(f0) => {
            sink.write_byte(73)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_269(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw73(f0) => {
            sink.write_byte(74)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_270(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw74(f0) => {
            sink.write_byte(75)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_271(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw75(f0) => {
            sink.write_byte(76)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_272(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw76(f0) => {
            sink.write_byte(77)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_273(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw77(f0) => {
            sink.write_byte(78)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_274(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw78(f0) => {
            sink.write_byte(79)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_275(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw79(f0) => {
            sink.write_byte(80)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_276(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw80(f0) => {
            sink.write_byte(81)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_277(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw81(f0) => {
            sink.write_byte(82)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_278(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw82(f0) => {
            sink.write_byte(83)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_279(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw83(f0) => {
            sink.write_byte(84)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_280(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw84(f0) => {
            sink.write_byte(85)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_281(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw85(f0) => {
            sink.write_byte(86)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_282(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw86(f0) => {
            sink.write_byte(87)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_283(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw87(f0) => {
            sink.write_byte(88)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_284(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw88(f0) => {
            sink.write_byte(89)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_285(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw89(f0) => {
            sink.write_byte(90)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_286(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw90(f0) => {
            sink.write_byte(91)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_287(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw91(f0) => {
            sink.write_byte(92)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_288(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw92(f0) => {
            sink.write_byte(93)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_289(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw93(f0) => {
            sink.write_byte(94)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_290(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw94(f0) => {
            sink.write_byte(95)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_291(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw95(f0) => {
            sink.write_byte(96)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_292(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw96(f0) => {
            sink.write_byte(97)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_293(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw97(f0) => {
            sink.write_byte(98)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_294(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw98(f0) => {
            sink.write_byte(99)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_295(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw99(f0) => {
            sink.write_byte(100)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_296(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw100(f0) => {
            sink.write_byte(101)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_297(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw101(f0) => {
            sink.write_byte(102)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_298(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw102(f0) => {
            sink.write_byte(103)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_299(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw103(f0) => {
            sink.write_byte(104)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_300(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw104(f0) => {
            sink.write_byte(105)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_301(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw105(f0) => {
            sink.write_byte(106)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_302(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw106(f0) => {
            sink.write_byte(107)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_303(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw107(f0) => {
            sink.write_byte(108)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_304(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw108(f0) => {
            sink.write_byte(109)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_305(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw109(f0) => {
            sink.write_byte(110)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_306(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw110(f0) => {
            sink.write_byte(111)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_307(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw111(f0) => {
            sink.write_byte(112)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_308(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw112(f0) => {
            sink.write_byte(113)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_309(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw113(f0) => {
            sink.write_byte(114)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_310(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw114(f0) => {
            sink.write_byte(115)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_311(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw115(f0) => {
            sink.write_byte(116)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_312(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw116(f0) => {
            sink.write_byte(117)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_313(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw117(f0) => {
            sink.write_byte(118)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_314(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw118(f0) => {
            sink.write_byte(119)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_315(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw119(f0) => {
            sink.write_byte(120)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_316(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw120(f0) => {
            sink.write_byte(121)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_317(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw121(f0) => {
            sink.write_byte(122)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_318(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw122(f0) => {
            sink.write_byte(123)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_319(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw123(f0) => {
            sink.write_byte(124)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_320(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw124(f0) => {
            sink.write_byte(125)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_321(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw125(f0) => {
            sink.write_byte(126)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_322(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw126(f0) => {
            sink.write_byte(127)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_323(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw127(f0) => {
            sink.write_byte(128)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_324(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw128(f0) => {
            sink.write_byte(129)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_325(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::BlakeTwo256(f0) => {
            sink.write_byte(130)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Sha256(f0) => {
            sink.write_byte(131)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Keccak256(f0) => {
            sink.write_byte(132)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::ShaThree256(f0) => {
            sink.write_byte(133)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::TimelockEncrypted { encrypted: f0, reveal_round: f1 } => {
            sink.write_byte(134)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_326(f0, child, sink)?;
            encode_type_7(f1, child, sink)?;
            Ok(())
        }
        crate::types::Data::ResetBondsFlag => {
            let _ = depth;
            sink.write_byte(135)
        }
        crate::types::Data::BigRaw(f0) => {
            sink.write_byte(136)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_327(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::TimelockRevealFailed { encrypted: f0, reveal_round: f1 } => {
            sink.write_byte(137)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_326(f0, child, sink)?;
            encode_type_7(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_204(
    value: &[u8; 1],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_205(
    value: &[u8; 2],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_206(
    value: &[u8; 3],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_207(
    value: &[u8; 5],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_208(
    value: &[u8; 6],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_209(
    value: &[u8; 7],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_210(
    value: &[u8; 9],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_211(
    value: &[u8; 10],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_212(
    value: &[u8; 11],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_213(
    value: &[u8; 12],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_214(
    value: &[u8; 13],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_215(
    value: &[u8; 14],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_216(
    value: &[u8; 15],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_217(
    value: &[u8; 16],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_218(
    value: &[u8; 17],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_219(
    value: &[u8; 18],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_220(
    value: &[u8; 19],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_221(
    value: &[u8; 21],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_222(
    value: &[u8; 22],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_223(
    value: &[u8; 23],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_224(
    value: &[u8; 24],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_225(
    value: &[u8; 25],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_226(
    value: &[u8; 26],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_227(
    value: &[u8; 27],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_228(
    value: &[u8; 28],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_229(
    value: &[u8; 29],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_230(
    value: &[u8; 30],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_231(
    value: &[u8; 31],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_232(
    value: &[u8; 33],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_233(
    value: &[u8; 34],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_234(
    value: &[u8; 35],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_235(
    value: &[u8; 36],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_236(
    value: &[u8; 37],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_237(
    value: &[u8; 38],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_238(
    value: &[u8; 39],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_239(
    value: &[u8; 40],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_240(
    value: &[u8; 41],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_241(
    value: &[u8; 42],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_242(
    value: &[u8; 43],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_243(
    value: &[u8; 44],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_244(
    value: &[u8; 45],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_245(
    value: &[u8; 46],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_246(
    value: &[u8; 47],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_247(
    value: &[u8; 48],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_248(
    value: &[u8; 49],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_249(
    value: &[u8; 50],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_250(
    value: &[u8; 51],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_251(
    value: &[u8; 52],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_252(
    value: &[u8; 53],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_253(
    value: &[u8; 54],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_254(
    value: &[u8; 55],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_255(
    value: &[u8; 56],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_256(
    value: &[u8; 57],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_257(
    value: &[u8; 58],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_258(
    value: &[u8; 59],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_259(
    value: &[u8; 60],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_260(
    value: &[u8; 61],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_261(
    value: &[u8; 62],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_262(
    value: &[u8; 63],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_263(
    value: &[u8; 66],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_264(
    value: &[u8; 67],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_265(
    value: &[u8; 68],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_266(
    value: &[u8; 69],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_267(
    value: &[u8; 70],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_268(
    value: &[u8; 71],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_269(
    value: &[u8; 72],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_270(
    value: &[u8; 73],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_271(
    value: &[u8; 74],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_272(
    value: &[u8; 75],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_273(
    value: &[u8; 76],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_274(
    value: &[u8; 77],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_275(
    value: &[u8; 78],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_276(
    value: &[u8; 79],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_277(
    value: &[u8; 80],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_278(
    value: &[u8; 81],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_279(
    value: &[u8; 82],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_280(
    value: &[u8; 83],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_281(
    value: &[u8; 84],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_282(
    value: &[u8; 85],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_283(
    value: &[u8; 86],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_284(
    value: &[u8; 87],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_285(
    value: &[u8; 88],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_286(
    value: &[u8; 89],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_287(
    value: &[u8; 90],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_288(
    value: &[u8; 91],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_289(
    value: &[u8; 92],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_290(
    value: &[u8; 93],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_291(
    value: &[u8; 94],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_292(
    value: &[u8; 95],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_293(
    value: &[u8; 96],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_294(
    value: &[u8; 97],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_295(
    value: &[u8; 98],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_296(
    value: &[u8; 99],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_297(
    value: &[u8; 100],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_298(
    value: &[u8; 101],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_299(
    value: &[u8; 102],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_300(
    value: &[u8; 103],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_301(
    value: &[u8; 104],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_302(
    value: &[u8; 105],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_303(
    value: &[u8; 106],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_304(
    value: &[u8; 107],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_305(
    value: &[u8; 108],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_306(
    value: &[u8; 109],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_307(
    value: &[u8; 110],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_308(
    value: &[u8; 111],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_309(
    value: &[u8; 112],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_310(
    value: &[u8; 113],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_311(
    value: &[u8; 114],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_312(
    value: &[u8; 115],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_313(
    value: &[u8; 116],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_314(
    value: &[u8; 117],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_315(
    value: &[u8; 118],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_316(
    value: &[u8; 119],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_317(
    value: &[u8; 120],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_318(
    value: &[u8; 121],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_319(
    value: &[u8; 122],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_320(
    value: &[u8; 123],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_321(
    value: &[u8; 124],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_322(
    value: &[u8; 125],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_323(
    value: &[u8; 126],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_324(
    value: &[u8; 127],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_325(
    value: &[u8; 128],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_326(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_327(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_328(
    value: &&[crate::types::Data<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_202(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_329(
    value: &crate::calls::admin_utils::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::admin_utils::Call::SwapAuthorities(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetDefaultTake(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTxRateLimit(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetServingRateLimit(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinDifficulty(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxDifficulty(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetWeightsVersionKey(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetWeightsSetRateLimit(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetAdjustmentInterval(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetAdjustmentAlpha(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetImmunityPeriod(inner) => {
            sink.write_byte(13)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinAllowedWeights(inner) => {
            sink.write_byte(14)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxAllowedUids(inner) => {
            sink.write_byte(15)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetKappa(inner) => {
            sink.write_byte(16)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetRho(inner) => {
            sink.write_byte(17)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetActivityCutoff(inner) => {
            sink.write_byte(18)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetActivityCutoffFactor(inner) => {
            sink.write_byte(97)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetNetworkRegistrationAllowed(inner) => {
            sink.write_byte(19)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetNetworkPowRegistrationAllowed(inner) => {
            sink.write_byte(20)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTargetRegistrationsPerInterval(inner) => {
            sink.write_byte(21)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinBurn(inner) => {
            sink.write_byte(22)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxBurn(inner) => {
            sink.write_byte(23)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetDifficulty(inner) => {
            sink.write_byte(24)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxAllowedValidators(inner) => {
            sink.write_byte(25)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBondsMovingAverage(inner) => {
            sink.write_byte(26)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBondsPenalty(inner) => {
            sink.write_byte(60)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxRegistrationsPerBlock(inner) => {
            sink.write_byte(27)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetOwnerCut(inner) => {
            sink.write_byte(28)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetNetworkRateLimit(inner) => {
            sink.write_byte(29)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTempo(inner) => {
            sink.write_byte(30)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTotalIssuance(inner) => {
            sink.write_byte(33)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetNetworkImmunityPeriod(inner) => {
            sink.write_byte(35)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetNetworkMinLockCost(inner) => {
            sink.write_byte(36)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetLimit(inner) => {
            sink.write_byte(37)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetLockReductionInterval(inner) => {
            sink.write_byte(38)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetRaoRecycled(inner) => {
            sink.write_byte(39)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetStakeThreshold(inner) => {
            sink.write_byte(42)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetNominatorMinRequiredStake(inner) => {
            sink.write_byte(43)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTxDelegateTakeRateLimit(inner) => {
            sink.write_byte(45)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinDelegateTake(inner) => {
            sink.write_byte(46)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinChildkeyTakePerSubnet(inner) => {
            sink.write_byte(93)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitRevealWeightsEnabled(inner) => {
            sink.write_byte(49)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetLiquidAlphaEnabled(inner) => {
            sink.write_byte(50)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetAlphaValues(inner) => {
            sink.write_byte(51)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetLiquidAlphaConsensusMode(inner) => {
            sink.write_byte(104)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetEpochConsensus(inner) => {
            sink.write_byte(111)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetDissolveNetworkScheduleDuration(inner) => {
            sink.write_byte(55)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitRevealWeightsInterval(inner) => {
            sink.write_byte(57)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetEvmChainId(inner) => {
            sink.write_byte(58)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::ScheduleGrandpaChange(inner) => {
            sink.write_byte(59)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetToggleTransfer(inner) => {
            sink.write_byte(61)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetRecycleOrBurn(inner) => {
            sink.write_byte(80)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoToggleEvmPrecompile(inner) => {
            sink.write_byte(62)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetMovingAlpha(inner) => {
            sink.write_byte(63)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetEmaPriceHalvingPeriod(inner) => {
            sink.write_byte(65)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetAlphaSigmoidSteepness(inner) => {
            sink.write_byte(68)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetYuma3Enabled(inner) => {
            sink.write_byte(69)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBondsResetEnabled(inner) => {
            sink.write_byte(70)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSnOwnerHotkey(inner) => {
            sink.write_byte(67)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubtokenEnabled(inner) => {
            sink.write_byte(66)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitRevealVersion(inner) => {
            sink.write_byte(71)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetOwnerImmuneNeuronLimit(inner) => {
            sink.write_byte(72)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCkBurn(inner) => {
            sink.write_byte(73)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetAdminFreezeWindow(inner) => {
            sink.write_byte(74)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetOwnerHparamRateLimit(inner) => {
            sink.write_byte(75)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMechanismCount(inner) => {
            sink.write_byte(76)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMechanismEmissionSplit(inner) => {
            sink.write_byte(77)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoTrimToMaxAllowedUids(inner) => {
            sink.write_byte(78)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoTrimNullUidsBatch(inner) => {
            sink.write_byte(112)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinAllowedUids(inner) => {
            sink.write_byte(79)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTaoFlowCutoff(inner) => {
            sink.write_byte(81)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTaoFlowNormalizationExponent(inner) => {
            sink.write_byte(82)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetEmissionBarQuantile(inner) => {
            sink.write_byte(100)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetEmissionBarRank(inner) => {
            sink.write_byte(102)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetEmissionGateExponent(inner) => {
            sink.write_byte(101)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTaoFlowSmoothingFactor(inner) => {
            sink.write_byte(83)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetNetTaoFlowEnabled(inner) => {
            sink.write_byte(91)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxMechanismCount(inner) => {
            sink.write_byte(88)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinNonImmuneUids(inner) => {
            sink.write_byte(84)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetStartCallDelay(inner) => {
            sink.write_byte(85)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetColdkeySwapAnnouncementDelay(inner) => {
            sink.write_byte(86)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetColdkeySwapReannouncementDelay(inner) => {
            sink.write_byte(87)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBurnHalfLife(inner) => {
            sink.write_byte(89)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBurnIncreaseMult(inner) => {
            sink.write_byte(90)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetOwnerCutEnabled(inner) => {
            sink.write_byte(92)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetOwnerCutAutoLockEnabled(inner) => {
            sink.write_byte(95)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetEmissionEnabled(inner) => {
            sink.write_byte(94)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCollateralLockShare(inner) => {
            sink.write_byte(98)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCollateralDrainRatio(inner) => {
            sink.write_byte(99)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketMinTradeTao(inner) => {
            sink.write_byte(113)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetEmissionWeights(inner) => {
            sink.write_byte(114)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketConcentrationCap(inner) => {
            sink.write_byte(105)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketTradingEnabled(inner) => {
            sink.write_byte(106)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketTradingFrozen(inner) => {
            sink.write_byte(107)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketDailyTurnoverCap(inner) => {
            sink.write_byte(108)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketLiquidityCap(inner) => {
            sink.write_byte(109)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketClaimDust(inner) => {
            sink.write_byte(110)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetHashedAccountsEnabled(inner) => {
            sink.write_byte(115)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxEpochsPerBlock(inner) => {
            sink.write_byte(96)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTaoUsdPriceOracle(inner) => {
            sink.write_byte(116)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetGammaEnabled(inner) => {
            sink.write_byte(117)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetGammaEnabled(inner) => {
            sink.write_byte(118)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetHashedAccountRegistrationDeposit(inner) => {
            sink.write_byte(119)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetEmissionWeightsV2(inner) => {
            sink.write_byte(120)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetGammaEmissionWhitelisted(inner) => {
            sink.write_byte(121)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMaxTimelockedCommitsPerHotkey(inner) => {
            sink.write_byte(122)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketTradeMaxSlippageBps(inner) => {
            sink.write_byte(128)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketTradeRefillBlocks(inner) => {
            sink.write_byte(129)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetBasketTradePriceReference(inner) => {
            sink.write_byte(130)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitBurnEnabled(inner) => {
            sink.write_byte(123)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitBurnMin(inner) => {
            sink.write_byte(124)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitBurnMax(inner) => {
            sink.write_byte(125)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitBurnHalfLife(inner) => {
            sink.write_byte(126)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetCommitBurnIncreaseMult(inner) => {
            sink.write_byte(127)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetSubnetEmissionWeightsRateLimit(inner) => {
            sink.write_byte(131)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_330(
    value: &&[crate::types::AppSr25519Public],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_332(value, child, sink)
}

pub(crate) fn encode_type_331(
    value: &crate::types::AppSr25519Public,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_1(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_332(
    value: &&[crate::types::AppSr25519Public],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_331(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_333(
    value: &crate::types::RecycleOrBurnEnum,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_334(
    value: &crate::types::FixedI128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_335(&value.bits, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_335(
    value: &i128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_336(
    value: &Option<&[u16]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_170(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_337(
    value: &crate::types::FixedI128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    encode_type_334(value, depth, sink)
}

pub(crate) fn encode_type_338(
    value: &&[(crate::types::EmissionSlot, u64)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_341(value, child, sink)
}

pub(crate) fn encode_type_339(
    value: &(crate::types::EmissionSlot, u64),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_340(&value.0, child, sink)?;
    encode_type_7(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_340(
    value: &crate::types::EmissionSlot,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::EmissionSlot::Burn => {
            let _ = depth;
            sink.write_byte(0)
        }
        crate::types::EmissionSlot::Recycle => {
            let _ = depth;
            sink.write_byte(1)
        }
        crate::types::EmissionSlot::Owner => {
            let _ = depth;
            sink.write_byte(2)
        }
        crate::types::EmissionSlot::Validator => {
            let _ = depth;
            sink.write_byte(3)
        }
        crate::types::EmissionSlot::Miner => {
            let _ = depth;
            sink.write_byte(4)
        }
        crate::types::EmissionSlot::Gamma { netuid: f0 } => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_41(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_341(
    value: &&[(crate::types::EmissionSlot, u64)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_339(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_342(
    value: &crate::calls::safe_mode::Call,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::safe_mode::Call::Enter(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::safe_mode::Call::ForceEnter(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::safe_mode::Call::Extend(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::safe_mode::Call::ForceExtend(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::safe_mode::Call::ForceExit(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::safe_mode::Call::ForceSlashDeposit(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::safe_mode::Call::ReleaseDeposit(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::safe_mode::Call::ForceReleaseDeposit(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_343(
    value: &crate::calls::ethereum::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::ethereum::Call::Transact(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_344(
    value: &crate::types::TransactionV3<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::TransactionV3::Legacy(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_345(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionV3::Eip2930(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_349(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionV3::Eip1559(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_353(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionV3::Eip7702(f0) => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_354(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_345(
    value: &crate::types::LegacyTransaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_111(&value.nonce, child, sink)?;
    encode_type_111(&value.gas_price, child, sink)?;
    encode_type_111(&value.gas_limit, child, sink)?;
    encode_type_346(&value.action, child, sink)?;
    encode_type_111(&value.value, child, sink)?;
    encode_type_15(&value.input, child, sink)?;
    encode_type_347(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_346(
    value: &crate::types::TransactionAction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::TransactionAction::Call(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_54(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionAction::Create => {
            let _ = depth;
            sink.write_byte(1)
        }
    }
}

pub(crate) fn encode_type_347(
    value: &crate::types::LegacyTransactionSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_348(&value.v, child, sink)?;
    encode_type_14(&value.r, child, sink)?;
    encode_type_14(&value.s, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_348(
    value: &crate::types::TransactionRecoveryId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_349(
    value: &crate::types::Eip2930Transaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_111(&value.nonce, child, sink)?;
    encode_type_111(&value.gas_price, child, sink)?;
    encode_type_111(&value.gas_limit, child, sink)?;
    encode_type_346(&value.action, child, sink)?;
    encode_type_111(&value.value, child, sink)?;
    encode_type_15(&value.input, child, sink)?;
    encode_type_350(&value.access_list, child, sink)?;
    encode_type_352(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_350(
    value: &&[crate::types::AccessListItem<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_351(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_351(
    value: &crate::types::AccessListItem<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_54(&value.address, child, sink)?;
    encode_type_51(&value.storage_keys, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_352(
    value: &crate::types::Eip2930TransactionSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_10(&value.odd_y_parity, child, sink)?;
    encode_type_14(&value.r, child, sink)?;
    encode_type_14(&value.s, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_353(
    value: &crate::types::Eip1559Transaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_111(&value.nonce, child, sink)?;
    encode_type_111(&value.max_priority_fee_per_gas, child, sink)?;
    encode_type_111(&value.max_fee_per_gas, child, sink)?;
    encode_type_111(&value.gas_limit, child, sink)?;
    encode_type_346(&value.action, child, sink)?;
    encode_type_111(&value.value, child, sink)?;
    encode_type_15(&value.input, child, sink)?;
    encode_type_350(&value.access_list, child, sink)?;
    encode_type_352(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_354(
    value: &crate::types::Eip7702Transaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_111(&value.nonce, child, sink)?;
    encode_type_111(&value.max_priority_fee_per_gas, child, sink)?;
    encode_type_111(&value.max_fee_per_gas, child, sink)?;
    encode_type_111(&value.gas_limit, child, sink)?;
    encode_type_346(&value.destination, child, sink)?;
    encode_type_111(&value.value, child, sink)?;
    encode_type_15(&value.data, child, sink)?;
    encode_type_350(&value.access_list, child, sink)?;
    encode_type_355(&value.authorization_list, child, sink)?;
    encode_type_352(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_355(
    value: &&[crate::types::AuthorizationListItem],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_356(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_356(
    value: &crate::types::AuthorizationListItem,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_54(&value.address, child, sink)?;
    encode_type_111(&value.nonce, child, sink)?;
    encode_type_357(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_357(
    value: &crate::types::MalleableTransactionSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_10(&value.odd_y_parity, child, sink)?;
    encode_type_14(&value.r, child, sink)?;
    encode_type_14(&value.s, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_358(
    value: &crate::calls::evm::PalletCall<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::evm::PalletCall::Withdraw(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::evm::PalletCall::Call(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::evm::PalletCall::Create(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::evm::PalletCall::Create2(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::evm::PalletCall::SetWhitelist(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::evm::PalletCall::DisableWhitelist(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::evm::PalletCall::Deposit(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_359(
    value: &Option<crate::types::U256>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_111(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_360(
    value: &&[(crate::types::H160, &[crate::types::H256])],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_361(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_361(
    value: &(crate::types::H160, &[crate::types::H256]),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_54(&value.0, child, sink)?;
    encode_type_51(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_362(
    value: &&[crate::types::H160],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_54(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_363(
    value: &crate::calls::base_fee::Call,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::base_fee::Call::SetBaseFeePerGas(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::base_fee::Call::SetElasticity(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_364(
    value: &crate::calls::drand::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::drand::Call::WritePulse(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::drand::Call::SetBeaconConfig(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::drand::Call::SetOldestStoredRound(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_365(
    value: &crate::types::PulsesPayload<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.block_number, child, sink)?;
    encode_type_367(&value.pulses, child, sink)?;
    encode_type_366(&value.public, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_366(
    value: &crate::types::MultiSigner,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::MultiSigner::Ed25519(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::MultiSigner::Sr25519(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::MultiSigner::Ecdsa(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_232(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_367(
    value: &&[crate::types::Pulse<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_368(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_368(
    value: &crate::types::Pulse<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.round, child, sink)?;
    encode_type_369(&value.randomness, child, sink)?;
    encode_type_370(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_369(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_370(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_371(
    value: &Option<crate::types::MultiSignature>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_372(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_372(
    value: &crate::types::MultiSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::MultiSignature::Ed25519(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_157(f0, child, sink)?;
            Ok(())
        }
        crate::types::MultiSignature::Sr25519(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_157(f0, child, sink)?;
            Ok(())
        }
        crate::types::MultiSignature::Ecdsa(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_179(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_373(
    value: &crate::types::BeaconConfigurationPayload<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.block_number, child, sink)?;
    encode_type_374(&value.config, child, sink)?;
    encode_type_366(&value.public, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_374(
    value: &crate::types::BeaconConfiguration<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_375(&value.public_key, child, sink)?;
    encode_type_4(&value.period, child, sink)?;
    encode_type_4(&value.genesis_time, child, sink)?;
    encode_type_369(&value.hash, child, sink)?;
    encode_type_369(&value.group_hash, child, sink)?;
    encode_type_369(&value.scheme_id, child, sink)?;
    encode_type_376(&value.metadata, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_375(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_376(
    value: &crate::types::Metadata<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_369(&value.beacon_id, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_377(
    value: &crate::calls::crowdloan::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::crowdloan::Call::Create(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::Contribute(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::Withdraw(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::Finalize(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::Refund(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::Dissolve(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::UpdateMinContribution(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::UpdateEnd(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::UpdateCap(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::crowdloan::Call::SetMaxContribution(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_378(
    value: &Option<&crate::calls::RuntimeCall<'_>>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_149(*inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_379(
    value: &crate::calls::swap::Call,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::swap::Call::SetFeeRate(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::swap::Call::ToggleUserLiquidity(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::swap::Call::AddLiquidity(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::swap::Call::RemoveLiquidity(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::swap::Call::ModifyPosition(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::swap::Call::DisableLp(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_380(
    value: &crate::types::TickIndex,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_381(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_381(
    value: &i32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_382(
    value: &crate::types::PositionId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_9(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_383(
    value: &i64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_384(
    value: &crate::calls::contracts::PalletCall<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::contracts::PalletCall::CallOldWeight(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::InstantiateWithCodeOldWeight(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::InstantiateOldWeight(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::UploadCode(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::RemoveCode(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::SetCode(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::Call(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::InstantiateWithCode(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::Instantiate(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::contracts::PalletCall::Migrate(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_385(
    value: &Option<crate::types::TaoBalance>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_166(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_386(
    value: &crate::types::Determinism,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_387(
    value: &crate::calls::mev_shield::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::mev_shield::Call::AnnounceNextKey(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::mev_shield::Call::SubmitEncrypted(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::mev_shield::Call::StoreEncrypted(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::mev_shield::Call::SetMaxPendingExtrinsicsNumber(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::mev_shield::Call::SetOnInitializeWeight(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::mev_shield::Call::SetStoredExtrinsicLifetime(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::mev_shield::Call::SetMaxExtrinsicWeight(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_388(
    value: &Option<&[u8]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_389(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_389(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_390(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_391(
    value: &crate::calls::limit_orders::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::limit_orders::Call::ExecuteOrders(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::limit_orders::Call::ExecuteBatchedOrders(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::limit_orders::Call::CancelOrder(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::limit_orders::Call::SetPalletStatus(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::limit_orders::Call::PruneLinkedOutput(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::limit_orders::Call::AuthorizeOrder(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_392(
    value: &&[crate::types::SignedOrder<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_405(value, child, sink)
}

pub(crate) fn encode_type_393(
    value: &crate::types::SignedOrder<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_394(&value.order, child, sink)?;
    encode_type_403(&value.signature, child, sink)?;
    encode_type_404(&value.partial_fill, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_394(
    value: &crate::types::VersionedOrder<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::VersionedOrder::V1(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_395(f0, child, sink)?;
            Ok(())
        }
        crate::types::VersionedOrder::V2(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_400(f0, child, sink)?;
            Ok(())
        }
        crate::types::VersionedOrder::Authorized { nonce: f0, terms: f1 } => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_7(f0, child, sink)?;
            encode_type_402(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_395(
    value: &crate::types::Order<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_0(&value.signer, child, sink)?;
    encode_type_0(&value.hotkey, child, sink)?;
    encode_type_41(&value.netuid, child, sink)?;
    encode_type_123(&value.order_type, child, sink)?;
    encode_type_7(&value.amount, child, sink)?;
    encode_type_7(&value.limit_price, child, sink)?;
    encode_type_7(&value.expiry, child, sink)?;
    encode_type_396(&value.fee_rate, child, sink)?;
    encode_type_0(&value.fee_recipient, child, sink)?;
    encode_type_397(&value.relayer, child, sink)?;
    encode_type_399(&value.max_slippage, child, sink)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_10(&value.partial_fills_enabled, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_396(
    value: &crate::types::Perbill,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_397(
    value: &Option<&[crate::types::AccountId32]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_398(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_398(
    value: &&[crate::types::AccountId32],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_167(value, child, sink)
}

pub(crate) fn encode_type_399(
    value: &Option<crate::types::Perbill>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_396(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_400(
    value: &crate::types::OrderV2<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_0(&value.signer, child, sink)?;
    encode_type_0(&value.hotkey, child, sink)?;
    encode_type_41(&value.netuid, child, sink)?;
    encode_type_123(&value.order_type, child, sink)?;
    encode_type_401(&value.amount, child, sink)?;
    encode_type_7(&value.limit_price, child, sink)?;
    encode_type_7(&value.expiry, child, sink)?;
    encode_type_396(&value.fee_rate, child, sink)?;
    encode_type_0(&value.fee_recipient, child, sink)?;
    encode_type_397(&value.relayer, child, sink)?;
    encode_type_399(&value.max_slippage, child, sink)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_10(&value.partial_fills_enabled, child, sink)?;
    encode_type_10(&value.has_linked_order, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_401(
    value: &crate::types::OrderAmount,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::OrderAmount::Fixed(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_7(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderAmount::LinkedPercentage { provider: f0, pct: f1 } => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_14(f0, child, sink)?;
            encode_type_396(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_402(
    value: &crate::types::OrderTerms<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::OrderTerms::V1(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_395(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderTerms::V2(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_400(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_403(
    value: &crate::types::OrderSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::OrderSignature::Ed25519(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_157(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderSignature::Sr25519(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_157(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderSignature::Ecdsa(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_179(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderSignature::AccountApproved => {
            let _ = depth;
            sink.write_byte(3)
        }
    }
}

pub(crate) fn encode_type_404(
    value: &Option<u64>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_7(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_405(
    value: &&[crate::types::SignedOrder<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_393(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_406(
    value: &crate::calls::hashed_accounts::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::hashed_accounts::Call::Register(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::hashed_accounts::Call::CheckRegistered(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::hashed_accounts::Call::RegisterDerived(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::hashed_accounts::Call::RegisterDerivedSponsored(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::hashed_accounts::Call::CheckDerived(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::hashed_accounts::Call::CheckRegistrationDeposit(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_407(
    value: &crate::types::RegistrationDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::RegistrationDescriptor::Classical(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_408(f0, child, sink)?;
            Ok(())
        }
        crate::types::RegistrationDescriptor::MlDsa65(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_410(f0, child, sink)?;
            Ok(())
        }
        crate::types::RegistrationDescriptor::Falcon(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_410(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_408(
    value: &crate::types::SubtensorHashedDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.version, child, sink)?;
    encode_type_409(&value.scheme, child, sink)?;
    encode_type_1(&value.initial_commitment, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_409(
    value: &crate::types::Scheme,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_410(
    value: &crate::types::MldsaDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.version, child, sink)?;
    encode_type_2(&value.algorithm, child, sink)?;
    encode_type_157(&value.initial_commitment, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_411(
    value: &crate::types::DerivedDescriptor<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::DerivedDescriptor::Multisig { threshold: f0, signatories: f1 } => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_42(f0, child, sink)?;
            encode_type_412(f1, child, sink)?;
            Ok(())
        }
        crate::types::DerivedDescriptor::Derivative { parent: f0, index: f1 } => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            encode_type_42(f1, child, sink)?;
            Ok(())
        }
        crate::types::DerivedDescriptor::PureProxy {
            spawner: f0,
            proxy_type: f1,
            index: f2,
            height: f3,
            extrinsic_index: f4,
        } => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            encode_type_369(f1, child, sink)?;
            encode_type_42(f2, child, sink)?;
            encode_type_4(f3, child, sink)?;
            encode_type_4(f4, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_412(
    value: &&[crate::types::AccountId32],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_167(value, child, sink)
}

pub(crate) fn encode_type_414(
    value: &crate::types::SpRuntimeBlock<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_415(&value.header, child, sink)?;
    encode_type_437(&value.extrinsics, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_415(
    value: &crate::types::SpRuntimeHeader<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_14(&value.parent_hash, child, sink)?;
    encode_type_130(&value.number, child, sink)?;
    encode_type_14(&value.state_root, child, sink)?;
    encode_type_14(&value.extrinsics_root, child, sink)?;
    encode_type_16(&value.digest, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_416(
    value: &crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_436(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_424(
    value: &crate::types::Era,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    crate::codec::encode_era(value, depth, sink)
}

pub(crate) fn encode_type_435(
    value: &crate::types::Mode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_436(
    value: &crate::types::SpRuntimeUncheckedExtrinsic<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_437(
    value: &&[crate::types::FpSelfContainedUncheckedExtrinsic<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_416(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_439(
    value: &crate::types::Slot,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_467(
    value: &(crate::types::AccountId32, crate::types::NetUid),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_0(&value.0, child, sink)?;
    encode_type_41(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_484(
    value: &Option<&[u8]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_15(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_487(
    value: &crate::types::RateLimitKey,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::RateLimitKey::SetSnOwnerHotkey(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_41(f0, child, sink)?;
            Ok(())
        }
        crate::types::RateLimitKey::OwnerHyperparamUpdate(f0, f1) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_41(f0, child, sink)?;
            encode_type_488(f1, child, sink)?;
            Ok(())
        }
        crate::types::RateLimitKey::NetworkLastRegistered => {
            let _ = depth;
            sink.write_byte(2)
        }
        crate::types::RateLimitKey::LastTxBlock(f0) => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            Ok(())
        }
        crate::types::RateLimitKey::LastTxBlockChildKeyTake(f0) => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            Ok(())
        }
        crate::types::RateLimitKey::LastTxBlockDelegateTake(f0) => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            Ok(())
        }
        crate::types::RateLimitKey::AddStakeBurn(f0) => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_41(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_488(
    value: &crate::types::Hyperparameter,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_545(
    value: &(crate::types::NetUid, crate::types::MechId),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_41(&value.0, child, sink)?;
    encode_type_79(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_568(
    value: &(crate::types::H256, u32),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_14(&value.0, child, sink)?;
    encode_type_4(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_575(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_598(
    value: &(crate::types::NetUidStorageIndex, u8),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_44(&value.0, child, sink)?;
    encode_type_2(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_675(
    value: &crate::types::InherentData<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_676(&value.data, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_676(
    value: &&[([u8; 8], &[u8])],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_677(value, child, sink)
}

pub(crate) fn encode_type_677(
    value: &&[([u8; 8], &[u8])],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_678(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_678(
    value: &([u8; 8], &[u8]),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_147(&value.0, child, sink)?;
    encode_type_15(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_681(
    value: &Option<&str>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_105(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_683(
    value: &crate::types::TransactionSource,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_691(
    value: &crate::types::OpaqueValue<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_699(
    value: &Option<&[(crate::types::H160, &[crate::types::H256])]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_360(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_700(
    value: &Option<&[crate::types::AuthorizationListItem]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_355(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_721(
    value: &crate::types::Code<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::Code::Upload(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_15(f0, child, sink)?;
            Ok(())
        }
        crate::types::Code::Existing(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_14(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_820(
    value: &Option<&[crate::types::NetUid]>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_182(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_828(
    value: &Option<(crate::types::AccountId32, crate::types::NetUid)>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        None => {
            let _ = depth;
            sink.write_byte(0)
        }
        Some(inner) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_467(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_873(
    value: &crate::types::SpConsensusBabePublic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_1(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_878(
    value: &crate::types::OpaqueKeyOwnershipProof<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_879(
    value: &crate::types::SpConsensusSlotsEquivocationProof<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_873(&value.offender, child, sink)?;
    encode_type_439(&value.slot, child, sink)?;
    encode_type_415(&value.first_header, child, sink)?;
    encode_type_415(&value.second_header, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_884(
    value: &crate::types::ShieldedTransaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_217(&value.key_hash, child, sink)?;
    encode_type_15(&value.kem_ct, child, sink)?;
    encode_type_15(&value.aead_ct, child, sink)?;
    encode_type_224(&value.nonce, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}
