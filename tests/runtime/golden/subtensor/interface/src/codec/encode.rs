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
    value: &&[(crate::types::PqAuthorityId<'_>, u64)],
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
    value: &(crate::types::PqAuthorityId<'_>, u64),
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
    value: &crate::types::PqAuthorityId<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::PqAuthorityId::Legacy(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_1(f0, child, sink)?;
            Ok(())
        }
        crate::types::PqAuthorityId::Pq { scheme: f0, public: f1 } => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_37(f0, child, sink)?;
            encode_type_15(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_37(
    value: &crate::types::ConsensusSchemeId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_42(
    value: &crate::types::NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(&value.get().to_le_bytes())
}

pub(crate) fn encode_type_43(
    value: &u16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_44(
    value: &crate::types::AlphaBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_45(
    value: &crate::types::NetUidStorageIndex,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(&value.get().to_le_bytes())
}

pub(crate) fn encode_type_46(
    value: &i16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_47(
    value: &crate::types::PerU16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_43(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_50(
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
            encode_type_51(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_51(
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

pub(crate) fn encode_type_52(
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

pub(crate) fn encode_type_53(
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
            encode_type_54(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_54(
    value: &crate::types::NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from((*value).get()))
}

pub(crate) fn encode_type_55(
    value: &crate::types::H160,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(value.as_bytes())
}

pub(crate) fn encode_type_56(
    value: &[u8; 20],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_57(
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

pub(crate) fn encode_type_59(
    value: &crate::types::SubstrateFixedU128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_9(&value.bits, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_70(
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
            encode_type_71(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_71(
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

pub(crate) fn encode_type_72(
    value: &crate::types::ConsensusMode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_73(
    value: &crate::types::EpochConsensus,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_74(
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

pub(crate) fn encode_type_75(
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
            encode_type_76(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_76(
    value: &crate::types::GammaBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_77(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_80(
    value: &crate::types::MechId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_81(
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

pub(crate) fn encode_type_82(
    value: &crate::types::TaoRemovalMode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_86(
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

pub(crate) fn encode_type_89(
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

pub(crate) fn encode_type_90(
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

pub(crate) fn encode_type_92(
    value: &crate::types::ProxyType,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_97(
    value: &crate::types::PrecompileEnum,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_98(
    value: &crate::types::BasketTradePriceReference,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_99(
    value: &crate::types::Slot,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_108(
    value: &&str,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_str(value)
}

pub(crate) fn encode_type_114(
    value: &crate::types::U256,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_bytes(value.as_bytes())
}

pub(crate) fn encode_type_116(
    value: &crate::types::Permill,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_119(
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

pub(crate) fn encode_type_126(
    value: &crate::types::OrderType,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_131(
    value: &crate::types::PqScheme,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_132(
    value: &crate::types::KeyCommitment,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_133(&value.alg, child, sink)?;
    encode_type_14(&value.hash, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_133(
    value: &crate::types::KeyAlg,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_134(
    value: &crate::types::Scheme,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_136(
    value: &crate::types::ShortParams,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.cover_bps, child, sink)?;
    encode_type_4(&value.max_short_share_bps, child, sink)?;
    encode_type_4(&value.max_short_duration_blocks, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_137(
    value: &crate::types::LendingParams,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.min_notional, child, sink)?;
    encode_type_4(&value.apr_bps, child, sink)?;
    encode_type_4(&value.yield_margin_bps, child, sink)?;
    encode_type_4(&value.rate_cap_bps, child, sink)?;
    encode_type_4(&value.charge_interval_blocks, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_138(
    value: &crate::types::LongParams,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.dump_cover_bps, child, sink)?;
    encode_type_4(&value.max_long_share_bps, child, sink)?;
    encode_type_4(&value.max_long_duration_blocks, child, sink)?;
    encode_type_4(&value.apr_bps, child, sink)?;
    encode_type_4(&value.rate_cap_bps, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_139(
    value: &crate::types::ShortKind,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_143(
    value: &u32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from(*value))
}

pub(crate) fn encode_type_145(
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

pub(crate) fn encode_type_146(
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
            encode_type_147(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_147(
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

pub(crate) fn encode_type_148(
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

pub(crate) fn encode_type_152(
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

pub(crate) fn encode_type_160(
    value: &[u8; 8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_162(
    value: &crate::calls::RuntimeCall<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::RuntimeCall::System(inner) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_145(inner, child, sink)
        }
        crate::calls::RuntimeCall::Timestamp(inner) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_163(inner, child, sink)
        }
        crate::calls::RuntimeCall::Grandpa(inner) => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_164(inner, child, sink)
        }
        crate::calls::RuntimeCall::Balances(inner) => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_179(inner, child, sink)
        }
        crate::calls::RuntimeCall::SubtensorModule(inner) => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_185(inner, child, sink)
        }
        crate::calls::RuntimeCall::Utility(inner) => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_203(inner, child, sink)
        }
        crate::calls::RuntimeCall::Sudo(inner) => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_208(inner, child, sink)
        }
        crate::calls::RuntimeCall::Multisig(inner) => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_209(inner, child, sink)
        }
        crate::calls::RuntimeCall::Preimage(inner) => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_211(inner, child, sink)
        }
        crate::calls::RuntimeCall::Scheduler(inner) => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_212(inner, child, sink)
        }
        crate::calls::RuntimeCall::Proxy(inner) => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_214(inner, child, sink)
        }
        crate::calls::RuntimeCall::Commitments(inner) => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_216(inner, child, sink)
        }
        crate::calls::RuntimeCall::AdminUtils(inner) => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_346(inner, child, sink)
        }
        crate::calls::RuntimeCall::SafeMode(inner) => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_368(inner, child, sink)
        }
        crate::calls::RuntimeCall::Ethereum(inner) => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_369(inner, child, sink)
        }
        crate::calls::RuntimeCall::Evm(inner) => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_384(inner, child, sink)
        }
        crate::calls::RuntimeCall::BaseFee(inner) => {
            sink.write_byte(25)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_389(inner, child, sink)
        }
        crate::calls::RuntimeCall::Drand(inner) => {
            sink.write_byte(26)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_390(inner, child, sink)
        }
        crate::calls::RuntimeCall::Crowdloan(inner) => {
            sink.write_byte(27)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_406(inner, child, sink)
        }
        crate::calls::RuntimeCall::Swap(inner) => {
            sink.write_byte(28)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_408(inner, child, sink)
        }
        crate::calls::RuntimeCall::Contracts(inner) => {
            sink.write_byte(29)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_413(inner, child, sink)
        }
        crate::calls::RuntimeCall::MevShield(inner) => {
            sink.write_byte(30)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_416(inner, child, sink)
        }
        crate::calls::RuntimeCall::LimitOrders(inner) => {
            sink.write_byte(32)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_420(inner, child, sink)
        }
        crate::calls::RuntimeCall::HashedAccounts(inner) => {
            sink.write_byte(33)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_434(inner, child, sink)
        }
        crate::calls::RuntimeCall::PqKeys(inner) => {
            sink.write_byte(34)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_440(inner, child, sink)
        }
        crate::calls::RuntimeCall::Lending(inner) => {
            sink.write_byte(35)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_444(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_163(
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

pub(crate) fn encode_type_164(
    value: &crate::calls::grandpa::Call<'_>,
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

pub(crate) fn encode_type_165(
    value: &crate::types::SpConsensusGrandpaEquivocationProof<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.set_id, child, sink)?;
    encode_type_166(&value.equivocation, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_166(
    value: &crate::types::SpConsensusGrandpaEquivocation<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::SpConsensusGrandpaEquivocation::Prevote(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_167(f0, child, sink)?;
            Ok(())
        }
        crate::types::SpConsensusGrandpaEquivocation::Precommit(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_175(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_167(
    value: &crate::types::FinalityGrandpaEquivocation<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.round_number, child, sink)?;
    encode_type_36(&value.identity, child, sink)?;
    encode_type_174(&value.first, child, sink)?;
    encode_type_174(&value.second, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_168(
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

pub(crate) fn encode_type_169(
    value: &crate::types::AuthoritySignature<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::AuthoritySignature::Legacy(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_170(f0, child, sink)?;
            Ok(())
        }
        crate::types::AuthoritySignature::Slh(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_172(f0, child, sink)?;
            Ok(())
        }
        crate::types::AuthoritySignature::Ml(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_173(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_170(
    value: &crate::types::SpConsensusGrandpaSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_171(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_171(
    value: &[u8; 64],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_172(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    if !value.is_empty() {
        let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    }
    sink.write_byte_slice(value)
}

pub(crate) fn encode_type_173(
    value: &crate::types::PqAuthoritySignature<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_37(&value.scheme, child, sink)?;
    encode_type_15(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_174(
    value: &(crate::types::Prevote, crate::types::AuthoritySignature<'_>),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_168(&value.0, child, sink)?;
    encode_type_169(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_175(
    value: &crate::types::FinalityGrandpaEquivocation<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    encode_type_167(value, depth, sink)
}

pub(crate) fn encode_type_178(
    value: &crate::types::Void,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = (depth, sink);
    match *value {}
}

pub(crate) fn encode_type_179(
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

pub(crate) fn encode_type_180(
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
            encode_type_56(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_182(
    value: &crate::types::TaoBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from((*value).0))
}

pub(crate) fn encode_type_183(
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

pub(crate) fn encode_type_184(
    value: &crate::types::AdjustmentDirection,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_185(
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
            sink.write_byte(200)?;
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
        crate::calls::subtensor_module::Call::AssociatePqEvmKey(inner) => {
            sink.write_byte(179)?;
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
        crate::calls::subtensor_module::Call::AddStakeAndLock(inner) => {
            sink.write_byte(180)?;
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
        crate::calls::subtensor_module::Call::SubnetOwnerRemark(inner) => {
            sink.write_byte(181)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::RedeemBasket(inner) => {
            sink.write_byte(182)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::subtensor_module::Call::AllowColdkeySwapFrom(inner) => {
            sink.write_byte(201)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_186(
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
            encode_type_43(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_187(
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
            encode_type_188(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_188(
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
            encode_type_189(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_189(
    value: &(u16, u16),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_190(&value.0, child, sink)?;
    encode_type_190(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_190(
    value: &u16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    sink.write_compact(u128::from(*value))
}

pub(crate) fn encode_type_191(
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

pub(crate) fn encode_type_192(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_193(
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
            encode_type_186(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_194(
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
            encode_type_42(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_195(
    value: &[u8; 65],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_196(
    value: &crate::types::Percent,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_197(
    value: &&[crate::types::NetUid],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_198(value, child, sink)
}

pub(crate) fn encode_type_198(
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
            encode_type_42(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_199(
    value: &&[(crate::types::NetUid, crate::types::NetUid, crate::types::AlphaBalance, u64)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_201(value, child, sink)
}

pub(crate) fn encode_type_200(
    value: &(crate::types::NetUid, crate::types::NetUid, crate::types::AlphaBalance, u64),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_42(&value.0, child, sink)?;
    encode_type_42(&value.1, child, sink)?;
    encode_type_44(&value.2, child, sink)?;
    encode_type_7(&value.3, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_201(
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
            encode_type_200(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_202(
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

pub(crate) fn encode_type_203(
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

pub(crate) fn encode_type_204(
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
            encode_type_162(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_205(
    value: &crate::types::OriginCaller,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::OriginCaller::System(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_206(f0, child, sink)?;
            Ok(())
        }
        crate::types::OriginCaller::Ethereum(f0) => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_207(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_206(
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

pub(crate) fn encode_type_207(
    value: &crate::types::EthereumRawOrigin,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::EthereumRawOrigin::EthereumTransaction(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_55(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_208(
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

pub(crate) fn encode_type_209(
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

pub(crate) fn encode_type_210(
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
            encode_type_86(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_211(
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

pub(crate) fn encode_type_212(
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

pub(crate) fn encode_type_213(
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
            encode_type_89(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_214(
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

pub(crate) fn encode_type_215(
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
            encode_type_92(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_216(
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

pub(crate) fn encode_type_217(
    value: &crate::types::CommitmentInfo<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_218(&value.fields, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_218(
    value: &&[crate::types::Data<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_345(value, child, sink)
}

pub(crate) fn encode_type_219(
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
            encode_type_221(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw2(f0) => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_222(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw3(f0) => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_223(f0, child, sink)?;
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
            encode_type_224(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw6(f0) => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_225(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw7(f0) => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_226(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw8(f0) => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_160(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw9(f0) => {
            sink.write_byte(10)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_227(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw10(f0) => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_228(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw11(f0) => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_229(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw12(f0) => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_230(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw13(f0) => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_231(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw14(f0) => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_232(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw15(f0) => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_233(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw16(f0) => {
            sink.write_byte(17)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_234(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw17(f0) => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_235(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw18(f0) => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_236(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw19(f0) => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_237(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw20(f0) => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_56(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw21(f0) => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_238(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw22(f0) => {
            sink.write_byte(23)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_239(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw23(f0) => {
            sink.write_byte(24)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_240(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw24(f0) => {
            sink.write_byte(25)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_241(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw25(f0) => {
            sink.write_byte(26)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_242(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw26(f0) => {
            sink.write_byte(27)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_243(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw27(f0) => {
            sink.write_byte(28)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_244(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw28(f0) => {
            sink.write_byte(29)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_245(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw29(f0) => {
            sink.write_byte(30)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_246(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw30(f0) => {
            sink.write_byte(31)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_247(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw31(f0) => {
            sink.write_byte(32)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_248(f0, child, sink)?;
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
            encode_type_249(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw34(f0) => {
            sink.write_byte(35)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_250(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw35(f0) => {
            sink.write_byte(36)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_251(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw36(f0) => {
            sink.write_byte(37)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_252(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw37(f0) => {
            sink.write_byte(38)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_253(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw38(f0) => {
            sink.write_byte(39)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_254(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw39(f0) => {
            sink.write_byte(40)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_255(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw40(f0) => {
            sink.write_byte(41)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_256(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw41(f0) => {
            sink.write_byte(42)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_257(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw42(f0) => {
            sink.write_byte(43)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_258(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw43(f0) => {
            sink.write_byte(44)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_259(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw44(f0) => {
            sink.write_byte(45)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_260(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw45(f0) => {
            sink.write_byte(46)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_261(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw46(f0) => {
            sink.write_byte(47)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_262(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw47(f0) => {
            sink.write_byte(48)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_263(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw48(f0) => {
            sink.write_byte(49)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_264(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw49(f0) => {
            sink.write_byte(50)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_265(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw50(f0) => {
            sink.write_byte(51)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_266(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw51(f0) => {
            sink.write_byte(52)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_267(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw52(f0) => {
            sink.write_byte(53)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_268(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw53(f0) => {
            sink.write_byte(54)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_269(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw54(f0) => {
            sink.write_byte(55)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_270(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw55(f0) => {
            sink.write_byte(56)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_271(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw56(f0) => {
            sink.write_byte(57)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_272(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw57(f0) => {
            sink.write_byte(58)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_273(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw58(f0) => {
            sink.write_byte(59)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_274(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw59(f0) => {
            sink.write_byte(60)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_275(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw60(f0) => {
            sink.write_byte(61)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_276(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw61(f0) => {
            sink.write_byte(62)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_277(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw62(f0) => {
            sink.write_byte(63)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_278(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw63(f0) => {
            sink.write_byte(64)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_279(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw64(f0) => {
            sink.write_byte(65)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_171(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw65(f0) => {
            sink.write_byte(66)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_195(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw66(f0) => {
            sink.write_byte(67)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_280(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw67(f0) => {
            sink.write_byte(68)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_281(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw68(f0) => {
            sink.write_byte(69)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_282(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw69(f0) => {
            sink.write_byte(70)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_283(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw70(f0) => {
            sink.write_byte(71)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_284(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw71(f0) => {
            sink.write_byte(72)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_285(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw72(f0) => {
            sink.write_byte(73)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_286(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw73(f0) => {
            sink.write_byte(74)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_287(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw74(f0) => {
            sink.write_byte(75)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_288(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw75(f0) => {
            sink.write_byte(76)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_289(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw76(f0) => {
            sink.write_byte(77)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_290(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw77(f0) => {
            sink.write_byte(78)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_291(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw78(f0) => {
            sink.write_byte(79)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_292(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw79(f0) => {
            sink.write_byte(80)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_293(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw80(f0) => {
            sink.write_byte(81)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_294(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw81(f0) => {
            sink.write_byte(82)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_295(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw82(f0) => {
            sink.write_byte(83)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_296(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw83(f0) => {
            sink.write_byte(84)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_297(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw84(f0) => {
            sink.write_byte(85)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_298(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw85(f0) => {
            sink.write_byte(86)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_299(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw86(f0) => {
            sink.write_byte(87)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_300(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw87(f0) => {
            sink.write_byte(88)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_301(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw88(f0) => {
            sink.write_byte(89)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_302(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw89(f0) => {
            sink.write_byte(90)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_303(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw90(f0) => {
            sink.write_byte(91)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_304(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw91(f0) => {
            sink.write_byte(92)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_305(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw92(f0) => {
            sink.write_byte(93)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_306(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw93(f0) => {
            sink.write_byte(94)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_307(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw94(f0) => {
            sink.write_byte(95)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_308(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw95(f0) => {
            sink.write_byte(96)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_309(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw96(f0) => {
            sink.write_byte(97)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_310(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw97(f0) => {
            sink.write_byte(98)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_311(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw98(f0) => {
            sink.write_byte(99)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_312(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw99(f0) => {
            sink.write_byte(100)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_313(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw100(f0) => {
            sink.write_byte(101)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_314(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw101(f0) => {
            sink.write_byte(102)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_315(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw102(f0) => {
            sink.write_byte(103)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_316(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw103(f0) => {
            sink.write_byte(104)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_317(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw104(f0) => {
            sink.write_byte(105)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_318(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw105(f0) => {
            sink.write_byte(106)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_319(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw106(f0) => {
            sink.write_byte(107)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_320(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw107(f0) => {
            sink.write_byte(108)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_321(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw108(f0) => {
            sink.write_byte(109)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_322(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw109(f0) => {
            sink.write_byte(110)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_323(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw110(f0) => {
            sink.write_byte(111)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_324(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw111(f0) => {
            sink.write_byte(112)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_325(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw112(f0) => {
            sink.write_byte(113)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_326(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw113(f0) => {
            sink.write_byte(114)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_327(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw114(f0) => {
            sink.write_byte(115)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_328(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw115(f0) => {
            sink.write_byte(116)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_329(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw116(f0) => {
            sink.write_byte(117)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_330(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw117(f0) => {
            sink.write_byte(118)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_331(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw118(f0) => {
            sink.write_byte(119)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_332(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw119(f0) => {
            sink.write_byte(120)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_333(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw120(f0) => {
            sink.write_byte(121)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_334(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw121(f0) => {
            sink.write_byte(122)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_335(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw122(f0) => {
            sink.write_byte(123)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_336(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw123(f0) => {
            sink.write_byte(124)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_337(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw124(f0) => {
            sink.write_byte(125)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_338(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw125(f0) => {
            sink.write_byte(126)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_339(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw126(f0) => {
            sink.write_byte(127)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_340(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw127(f0) => {
            sink.write_byte(128)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_341(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::Raw128(f0) => {
            sink.write_byte(129)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_342(f0, child, sink)?;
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
            encode_type_343(f0, child, sink)?;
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
            encode_type_344(f0, child, sink)?;
            Ok(())
        }
        crate::types::Data::TimelockRevealFailed { encrypted: f0, reveal_round: f1 } => {
            sink.write_byte(137)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_343(f0, child, sink)?;
            encode_type_7(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_221(
    value: &[u8; 1],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_222(
    value: &[u8; 2],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_223(
    value: &[u8; 3],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_224(
    value: &[u8; 5],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_225(
    value: &[u8; 6],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_226(
    value: &[u8; 7],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_227(
    value: &[u8; 9],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_228(
    value: &[u8; 10],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_229(
    value: &[u8; 11],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_230(
    value: &[u8; 12],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_231(
    value: &[u8; 13],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_232(
    value: &[u8; 14],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_233(
    value: &[u8; 15],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_234(
    value: &[u8; 16],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_235(
    value: &[u8; 17],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_236(
    value: &[u8; 18],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_237(
    value: &[u8; 19],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_238(
    value: &[u8; 21],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_239(
    value: &[u8; 22],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_240(
    value: &[u8; 23],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_241(
    value: &[u8; 24],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_242(
    value: &[u8; 25],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_243(
    value: &[u8; 26],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_244(
    value: &[u8; 27],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_245(
    value: &[u8; 28],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_246(
    value: &[u8; 29],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_247(
    value: &[u8; 30],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_248(
    value: &[u8; 31],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_249(
    value: &[u8; 33],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_250(
    value: &[u8; 34],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_251(
    value: &[u8; 35],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_252(
    value: &[u8; 36],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_253(
    value: &[u8; 37],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_254(
    value: &[u8; 38],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_255(
    value: &[u8; 39],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_256(
    value: &[u8; 40],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_257(
    value: &[u8; 41],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_258(
    value: &[u8; 42],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_259(
    value: &[u8; 43],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_260(
    value: &[u8; 44],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_261(
    value: &[u8; 45],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_262(
    value: &[u8; 46],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_263(
    value: &[u8; 47],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_264(
    value: &[u8; 48],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_265(
    value: &[u8; 49],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_266(
    value: &[u8; 50],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_267(
    value: &[u8; 51],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_268(
    value: &[u8; 52],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_269(
    value: &[u8; 53],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_270(
    value: &[u8; 54],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_271(
    value: &[u8; 55],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_272(
    value: &[u8; 56],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_273(
    value: &[u8; 57],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_274(
    value: &[u8; 58],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_275(
    value: &[u8; 59],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_276(
    value: &[u8; 60],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_277(
    value: &[u8; 61],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_278(
    value: &[u8; 62],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_279(
    value: &[u8; 63],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_280(
    value: &[u8; 66],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_281(
    value: &[u8; 67],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_282(
    value: &[u8; 68],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_283(
    value: &[u8; 69],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_284(
    value: &[u8; 70],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_285(
    value: &[u8; 71],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_286(
    value: &[u8; 72],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_287(
    value: &[u8; 73],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_288(
    value: &[u8; 74],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_289(
    value: &[u8; 75],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_290(
    value: &[u8; 76],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_291(
    value: &[u8; 77],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_292(
    value: &[u8; 78],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_293(
    value: &[u8; 79],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_294(
    value: &[u8; 80],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_295(
    value: &[u8; 81],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_296(
    value: &[u8; 82],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_297(
    value: &[u8; 83],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_298(
    value: &[u8; 84],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_299(
    value: &[u8; 85],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_300(
    value: &[u8; 86],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_301(
    value: &[u8; 87],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_302(
    value: &[u8; 88],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_303(
    value: &[u8; 89],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_304(
    value: &[u8; 90],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_305(
    value: &[u8; 91],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_306(
    value: &[u8; 92],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_307(
    value: &[u8; 93],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_308(
    value: &[u8; 94],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_309(
    value: &[u8; 95],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_310(
    value: &[u8; 96],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_311(
    value: &[u8; 97],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_312(
    value: &[u8; 98],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_313(
    value: &[u8; 99],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_314(
    value: &[u8; 100],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_315(
    value: &[u8; 101],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_316(
    value: &[u8; 102],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_317(
    value: &[u8; 103],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_318(
    value: &[u8; 104],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_319(
    value: &[u8; 105],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_320(
    value: &[u8; 106],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_321(
    value: &[u8; 107],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_322(
    value: &[u8; 108],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_323(
    value: &[u8; 109],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_324(
    value: &[u8; 110],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_325(
    value: &[u8; 111],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_326(
    value: &[u8; 112],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_327(
    value: &[u8; 113],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_328(
    value: &[u8; 114],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_329(
    value: &[u8; 115],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_330(
    value: &[u8; 116],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_331(
    value: &[u8; 117],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_332(
    value: &[u8; 118],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_333(
    value: &[u8; 119],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_334(
    value: &[u8; 120],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_335(
    value: &[u8; 121],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_336(
    value: &[u8; 122],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_337(
    value: &[u8; 123],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_338(
    value: &[u8; 124],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_339(
    value: &[u8; 125],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_340(
    value: &[u8; 126],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_341(
    value: &[u8; 127],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_342(
    value: &[u8; 128],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    sink.write_bytes(value)
}

pub(crate) fn encode_type_343(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_344(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_345(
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
            encode_type_219(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_346(
    value: &crate::calls::admin_utils::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::admin_utils::Call::SwapLegacyAuthorities(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::ScheduleLegacyGrandpaChange(inner) => {
            sink.write_byte(59)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SwapAuthorities(inner) => {
            sink.write_byte(138)?;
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
            sink.write_byte(139)?;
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
        crate::calls::admin_utils::Call::SudoEnableFlowGate(inner) => {
            sink.write_byte(143)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowDecayRate(inner) => {
            sink.write_byte(144)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowMaturityRate(inner) => {
            sink.write_byte(145)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowCoverCapBps(inner) => {
            sink.write_byte(148)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowShortMinHold(inner) => {
            sink.write_byte(149)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowPendingCoverBps(inner) => {
            sink.write_byte(150)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowBurnBonusBps(inner) => {
            sink.write_byte(151)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowGateTemperature(inner) => {
            sink.write_byte(153)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowPriceMaturityLambda(inner) => {
            sink.write_byte(154)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetPriceGateEnabled(inner) => {
            sink.write_byte(155)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowLockBonusBps(inner) => {
            sink.write_byte(156)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetFlowPriceLiquidityK(inner) => {
            sink.write_byte(164)?;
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
        crate::calls::admin_utils::Call::RegisterPqAuthority(inner) => {
            sink.write_byte(132)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::ActivatePqConsensus(inner) => {
            sink.write_byte(133)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::CancelPqConsensusActivation(inner) => {
            sink.write_byte(134)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::ForceActivatePqConsensus(inner) => {
            sink.write_byte(135)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::ClearPqAuthorityRegistrations(inner) => {
            sink.write_byte(136)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::RemovePqAuthority(inner) => {
            sink.write_byte(137)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetPoolLiquidityTaxBps(inner) => {
            sink.write_byte(140)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetStakerYieldHalfLifeBlocks(inner) => {
            sink.write_byte(141)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetTaoRemovalMode(inner) => {
            sink.write_byte(142)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetWeightFee(inner) => {
            sink.write_byte(157)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetLengthFee(inner) => {
            sink.write_byte(158)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetMinimumFeeMultiplier(inner) => {
            sink.write_byte(160)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetDefaultSwapFeeRate(inner) => {
            sink.write_byte(161)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetColdkeySwapCost(inner) => {
            sink.write_byte(162)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::admin_utils::Call::SudoSetHotkeySwapCost(inner) => {
            sink.write_byte(163)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_347(
    value: &&[[u8; 32]],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_348(value, child, sink)
}

pub(crate) fn encode_type_348(
    value: &&[[u8; 32]],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_1(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_349(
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
            encode_type_350(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_350(
    value: &(crate::types::SpConsensusGrandpaPublic, u64),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_351(&value.0, child, sink)?;
    encode_type_7(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_351(
    value: &crate::types::SpConsensusGrandpaPublic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_1(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_352(
    value: &&[crate::types::PqAuthorityId<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_353(value, child, sink)
}

pub(crate) fn encode_type_353(
    value: &&[crate::types::PqAuthorityId<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_36(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_354(
    value: &crate::types::RecycleOrBurnEnum,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_355(
    value: &crate::types::FixedI128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_356(&value.bits, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_356(
    value: &i128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_357(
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
            encode_type_186(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_358(
    value: &crate::types::FixedI128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    encode_type_355(value, depth, sink)
}

pub(crate) fn encode_type_359(
    value: &&[(crate::types::EmissionSlot, u64)],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_362(value, child, sink)
}

pub(crate) fn encode_type_360(
    value: &(crate::types::EmissionSlot, u64),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_361(&value.0, child, sink)?;
    encode_type_7(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_361(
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
            encode_type_42(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_362(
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
            encode_type_360(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_363(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_364(
    value: &&[(
        crate::types::AccountId32,
        crate::types::PqAuthorityId<'_>,
        crate::types::PqAuthorityId<'_>,
    )],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_366(value, child, sink)
}

pub(crate) fn encode_type_365(
    value: &(
        crate::types::AccountId32,
        crate::types::PqAuthorityId<'_>,
        crate::types::PqAuthorityId<'_>,
    ),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_0(&value.0, child, sink)?;
    encode_type_36(&value.1, child, sink)?;
    encode_type_36(&value.2, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_366(
    value: &&[(
        crate::types::AccountId32,
        crate::types::PqAuthorityId<'_>,
        crate::types::PqAuthorityId<'_>,
    )],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let items = *value;
    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;
    sink.write_compact(u128::from(count))?;
    if !items.is_empty() {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for item in items {
            encode_type_365(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_367(
    value: &crate::types::FixedPointFixedU128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_9(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_368(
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

pub(crate) fn encode_type_369(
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

pub(crate) fn encode_type_370(
    value: &crate::types::TransactionV3<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::TransactionV3::Legacy(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_371(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionV3::Eip2930(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_375(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionV3::Eip1559(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_379(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionV3::Eip7702(f0) => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_380(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_371(
    value: &crate::types::LegacyTransaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_114(&value.nonce, child, sink)?;
    encode_type_114(&value.gas_price, child, sink)?;
    encode_type_114(&value.gas_limit, child, sink)?;
    encode_type_372(&value.action, child, sink)?;
    encode_type_114(&value.value, child, sink)?;
    encode_type_15(&value.input, child, sink)?;
    encode_type_373(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_372(
    value: &crate::types::TransactionAction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::TransactionAction::Call(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_55(f0, child, sink)?;
            Ok(())
        }
        crate::types::TransactionAction::Create => {
            let _ = depth;
            sink.write_byte(1)
        }
    }
}

pub(crate) fn encode_type_373(
    value: &crate::types::LegacyTransactionSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_374(&value.v, child, sink)?;
    encode_type_14(&value.r, child, sink)?;
    encode_type_14(&value.s, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_374(
    value: &crate::types::TransactionRecoveryId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_375(
    value: &crate::types::Eip2930Transaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_114(&value.nonce, child, sink)?;
    encode_type_114(&value.gas_price, child, sink)?;
    encode_type_114(&value.gas_limit, child, sink)?;
    encode_type_372(&value.action, child, sink)?;
    encode_type_114(&value.value, child, sink)?;
    encode_type_15(&value.input, child, sink)?;
    encode_type_376(&value.access_list, child, sink)?;
    encode_type_378(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_376(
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
            encode_type_377(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_377(
    value: &crate::types::AccessListItem<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_55(&value.address, child, sink)?;
    encode_type_52(&value.storage_keys, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_378(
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

pub(crate) fn encode_type_379(
    value: &crate::types::Eip1559Transaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_114(&value.nonce, child, sink)?;
    encode_type_114(&value.max_priority_fee_per_gas, child, sink)?;
    encode_type_114(&value.max_fee_per_gas, child, sink)?;
    encode_type_114(&value.gas_limit, child, sink)?;
    encode_type_372(&value.action, child, sink)?;
    encode_type_114(&value.value, child, sink)?;
    encode_type_15(&value.input, child, sink)?;
    encode_type_376(&value.access_list, child, sink)?;
    encode_type_378(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_380(
    value: &crate::types::Eip7702Transaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_114(&value.nonce, child, sink)?;
    encode_type_114(&value.max_priority_fee_per_gas, child, sink)?;
    encode_type_114(&value.max_fee_per_gas, child, sink)?;
    encode_type_114(&value.gas_limit, child, sink)?;
    encode_type_372(&value.destination, child, sink)?;
    encode_type_114(&value.value, child, sink)?;
    encode_type_15(&value.data, child, sink)?;
    encode_type_376(&value.access_list, child, sink)?;
    encode_type_381(&value.authorization_list, child, sink)?;
    encode_type_378(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_381(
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
            encode_type_382(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_382(
    value: &crate::types::AuthorizationListItem,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_55(&value.address, child, sink)?;
    encode_type_114(&value.nonce, child, sink)?;
    encode_type_383(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_383(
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

pub(crate) fn encode_type_384(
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

pub(crate) fn encode_type_385(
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
            encode_type_114(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_386(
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
            encode_type_387(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_387(
    value: &(crate::types::H160, &[crate::types::H256]),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_55(&value.0, child, sink)?;
    encode_type_52(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_388(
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
            encode_type_55(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_389(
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

pub(crate) fn encode_type_390(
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

pub(crate) fn encode_type_391(
    value: &crate::types::PulsesPayload<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.block_number, child, sink)?;
    encode_type_393(&value.pulses, child, sink)?;
    encode_type_392(&value.public, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_392(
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
            encode_type_249(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_393(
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
            encode_type_394(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_394(
    value: &crate::types::Pulse<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_7(&value.round, child, sink)?;
    encode_type_395(&value.randomness, child, sink)?;
    encode_type_396(&value.signature, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_395(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_396(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_397(
    value: &Option<crate::types::SubtensorSignature<'_>>,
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
    value: &crate::types::SubtensorSignature<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::SubtensorSignature::Ed25519(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_171(f0, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::Sr25519(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_171(f0, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::Ecdsa(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_195(f0, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::PqMlDsa65 { signer: f0, sig: f1 } => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            encode_type_399(f1, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::P384Rolling { pubkey: f0, sig: f1, next: f2 } => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_265(f0, child, sink)?;
            encode_type_310(f1, child, sink)?;
            encode_type_14(f2, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::PqSlhDsaShake128S { signer: f0, sig: f1 } => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            encode_type_363(f1, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::PqMlDsa65Reveal { signer: f0, pubkey: f1, sig: f2 } => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            encode_type_400(f1, child, sink)?;
            encode_type_399(f2, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::P384RollingTransition {
            pubkey: f0,
            sig: f1,
            next_alg: f2,
            next_hash: f3,
        } => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_265(f0, child, sink)?;
            encode_type_310(f1, child, sink)?;
            encode_type_2(f2, child, sink)?;
            encode_type_14(f3, child, sink)?;
            Ok(())
        }
        crate::types::SubtensorSignature::PqMlDsa44 { signer: f0, sig: f1 } => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            encode_type_401(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_399(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_400(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_401(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_402(
    value: &crate::types::BeaconConfigurationPayload<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.block_number, child, sink)?;
    encode_type_403(&value.config, child, sink)?;
    encode_type_392(&value.public, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_403(
    value: &crate::types::BeaconConfiguration<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_404(&value.public_key, child, sink)?;
    encode_type_4(&value.period, child, sink)?;
    encode_type_4(&value.genesis_time, child, sink)?;
    encode_type_395(&value.hash, child, sink)?;
    encode_type_395(&value.group_hash, child, sink)?;
    encode_type_395(&value.scheme_id, child, sink)?;
    encode_type_405(&value.metadata, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_404(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_405(
    value: &crate::types::Metadata<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_395(&value.beacon_id, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_406(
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

pub(crate) fn encode_type_407(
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
            encode_type_162(*inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_408(
    value: &crate::calls::swap::Call,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::swap::Call::SetFeeRate(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::swap::Call::SetDefaultFeeRate(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::swap::Call::ClearFeeRate(inner) => {
            sink.write_byte(7)?;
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

pub(crate) fn encode_type_409(
    value: &crate::types::TickIndex,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_410(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_410(
    value: &i32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_411(
    value: &crate::types::PositionId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_9(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_412(
    value: &i64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&value.to_le_bytes())
}

pub(crate) fn encode_type_413(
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

pub(crate) fn encode_type_414(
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
            encode_type_182(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_415(
    value: &crate::types::Determinism,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_416(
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

pub(crate) fn encode_type_417(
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
            encode_type_418(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_418(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_419(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_420(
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

pub(crate) fn encode_type_421(
    value: &&[crate::types::SignedOrder<'_>],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_433(value, child, sink)
}

pub(crate) fn encode_type_422(
    value: &crate::types::SignedOrder<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_423(&value.order, child, sink)?;
    encode_type_432(&value.signature, child, sink)?;
    encode_type_202(&value.partial_fill, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_423(
    value: &crate::types::VersionedOrder<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::VersionedOrder::V1(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_424(f0, child, sink)?;
            Ok(())
        }
        crate::types::VersionedOrder::V2(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_429(f0, child, sink)?;
            Ok(())
        }
        crate::types::VersionedOrder::Authorized { nonce: f0, terms: f1 } => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_7(f0, child, sink)?;
            encode_type_431(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_424(
    value: &crate::types::Order<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_0(&value.signer, child, sink)?;
    encode_type_0(&value.hotkey, child, sink)?;
    encode_type_42(&value.netuid, child, sink)?;
    encode_type_126(&value.order_type, child, sink)?;
    encode_type_7(&value.amount, child, sink)?;
    encode_type_7(&value.limit_price, child, sink)?;
    encode_type_7(&value.expiry, child, sink)?;
    encode_type_425(&value.fee_rate, child, sink)?;
    encode_type_0(&value.fee_recipient, child, sink)?;
    encode_type_426(&value.relayer, child, sink)?;
    encode_type_428(&value.max_slippage, child, sink)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_10(&value.partial_fills_enabled, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_425(
    value: &crate::types::Perbill,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_4(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_426(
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
            encode_type_427(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_427(
    value: &&[crate::types::AccountId32],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_183(value, child, sink)
}

pub(crate) fn encode_type_428(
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
            encode_type_425(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_429(
    value: &crate::types::OrderV2<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_0(&value.signer, child, sink)?;
    encode_type_0(&value.hotkey, child, sink)?;
    encode_type_42(&value.netuid, child, sink)?;
    encode_type_126(&value.order_type, child, sink)?;
    encode_type_430(&value.amount, child, sink)?;
    encode_type_7(&value.limit_price, child, sink)?;
    encode_type_7(&value.expiry, child, sink)?;
    encode_type_425(&value.fee_rate, child, sink)?;
    encode_type_0(&value.fee_recipient, child, sink)?;
    encode_type_426(&value.relayer, child, sink)?;
    encode_type_428(&value.max_slippage, child, sink)?;
    encode_type_7(&value.chain_id, child, sink)?;
    encode_type_10(&value.partial_fills_enabled, child, sink)?;
    encode_type_10(&value.has_linked_order, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_430(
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
            encode_type_425(f1, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_431(
    value: &crate::types::OrderTerms<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::OrderTerms::V1(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_424(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderTerms::V2(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_429(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_432(
    value: &crate::types::OrderSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::OrderSignature::Ed25519(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_171(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderSignature::Sr25519(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_171(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderSignature::Ecdsa(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_195(f0, child, sink)?;
            Ok(())
        }
        crate::types::OrderSignature::AccountApproved => {
            let _ = depth;
            sink.write_byte(3)
        }
    }
}

pub(crate) fn encode_type_433(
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
            encode_type_422(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_434(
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

pub(crate) fn encode_type_435(
    value: &crate::types::RegistrationDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::RegistrationDescriptor::Classical(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_436(f0, child, sink)?;
            Ok(())
        }
        crate::types::RegistrationDescriptor::MlDsa65(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_437(f0, child, sink)?;
            Ok(())
        }
        crate::types::RegistrationDescriptor::Falcon(f0) => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_437(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_436(
    value: &crate::types::SubtensorHashedDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.version, child, sink)?;
    encode_type_134(&value.scheme, child, sink)?;
    encode_type_1(&value.initial_commitment, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_437(
    value: &crate::types::MldsaDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_2(&value.version, child, sink)?;
    encode_type_2(&value.algorithm, child, sink)?;
    encode_type_171(&value.initial_commitment, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_438(
    value: &crate::types::DerivedDescriptor<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::DerivedDescriptor::Multisig { threshold: f0, signatories: f1 } => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_43(f0, child, sink)?;
            encode_type_439(f1, child, sink)?;
            Ok(())
        }
        crate::types::DerivedDescriptor::Derivative { parent: f0, index: f1 } => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            encode_type_43(f1, child, sink)?;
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
            encode_type_395(f1, child, sink)?;
            encode_type_43(f2, child, sink)?;
            encode_type_4(f3, child, sink)?;
            encode_type_4(f4, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_439(
    value: &&[crate::types::AccountId32],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_183(value, child, sink)
}

pub(crate) fn encode_type_440(
    value: &crate::calls::pq_keys::Call<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::pq_keys::Call::MigrateWithProof(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::BindWithEcSignature(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::MigrateWithSeedProof(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::MigrateH160WithProof(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::MigrateWithCommitment(inner) => {
            sink.write_byte(7)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::BindWithCommitment(inner) => {
            sink.write_byte(8)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::MigrateWithSeedCommitment(inner) => {
            sink.write_byte(9)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::MigrateH160WithCommitment(inner) => {
            sink.write_byte(10)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::BindH160WithCommitment(inner) => {
            sink.write_byte(11)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::SetEcFrozen(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::BindH160WithEcSignature(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::EvmCall(inner) => {
            sink.write_byte(6)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::EvmCreate(inner) => {
            sink.write_byte(12)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::EvmCreate2(inner) => {
            sink.write_byte(13)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::GovernanceRecover(inner) => {
            sink.write_byte(14)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::pq_keys::Call::BindSudoPqKey(inner) => {
            sink.write_byte(15)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_441(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_442(
    value: &crate::types::SeedStatement,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_443(
    value: &crate::types::RecoveryTarget,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::RecoveryTarget::Native(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_0(f0, child, sink)?;
            Ok(())
        }
        crate::types::RecoveryTarget::H160(f0) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_55(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_444(
    value: &crate::calls::lending::Call,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::calls::lending::Call::OpenShort(inner) => {
            sink.write_byte(0)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::CloseShort(inner) => {
            sink.write_byte(1)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::OpenLong(inner) => {
            sink.write_byte(2)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::CloseLong(inner) => {
            sink.write_byte(3)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetIsShortingEnabled(inner) => {
            sink.write_byte(10)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetShortParams(inner) => {
            sink.write_byte(11)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetLendingParams(inner) => {
            sink.write_byte(12)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetIsLongingEnabled(inner) => {
            sink.write_byte(14)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetLongParams(inner) => {
            sink.write_byte(15)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::OpenBuyLong(inner) => {
            sink.write_byte(4)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::CloseBuyLong(inner) => {
            sink.write_byte(5)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::CloseBuyLongV2(inner) => {
            sink.write_byte(22)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetIsBuyLongingEnabled(inner) => {
            sink.write_byte(16)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetShortFunding(inner) => {
            sink.write_byte(17)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetMaxPositionsPerHolder(inner) => {
            sink.write_byte(21)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetShortYieldPerRootProportion(inner) => {
            sink.write_byte(18)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::SetLongYieldPerRootProportion(inner) => {
            sink.write_byte(19)?;
            inner.encode_fields(depth, sink)
        }
        crate::calls::lending::Call::OpenShortWithRootStake(inner) => {
            sink.write_byte(20)?;
            inner.encode_fields(depth, sink)
        }
    }
}

pub(crate) fn encode_type_446(
    value: &crate::types::SpRuntimeBlock<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_447(&value.header, child, sink)?;
    encode_type_470(&value.extrinsics, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_447(
    value: &crate::types::SpRuntimeHeader<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_14(&value.parent_hash, child, sink)?;
    encode_type_143(&value.number, child, sink)?;
    encode_type_14(&value.state_root, child, sink)?;
    encode_type_14(&value.extrinsics_root, child, sink)?;
    encode_type_16(&value.digest, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_448(
    value: &crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_469(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_456(
    value: &crate::types::Era,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    crate::codec::encode_era(value, depth, sink)
}

pub(crate) fn encode_type_468(
    value: &crate::types::Mode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_469(
    value: &crate::types::SpRuntimeUncheckedExtrinsic<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_470(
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
            encode_type_448(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_499(
    value: &(crate::types::AccountId32, crate::types::NetUid),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_0(&value.0, child, sink)?;
    encode_type_42(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_516(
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

pub(crate) fn encode_type_523(
    value: &crate::types::RateLimitKey,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match value {
        crate::types::RateLimitKey::SetSnOwnerHotkey(f0) => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_42(f0, child, sink)?;
            Ok(())
        }
        crate::types::RateLimitKey::OwnerHyperparamUpdate(f0, f1) => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_42(f0, child, sink)?;
            encode_type_524(f1, child, sink)?;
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
            encode_type_42(f0, child, sink)?;
            Ok(())
        }
        crate::types::RateLimitKey::SubnetOwnerRemark(f0) => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            encode_type_42(f0, child, sink)?;
            Ok(())
        }
    }
}

pub(crate) fn encode_type_524(
    value: &crate::types::Hyperparameter,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_582(
    value: &(crate::types::NetUid, crate::types::MechId),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_42(&value.0, child, sink)?;
    encode_type_80(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_605(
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

pub(crate) fn encode_type_612(
    value: &&[u8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(value, child, sink)
}

pub(crate) fn encode_type_635(
    value: &(crate::types::NetUidStorageIndex, u8),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_45(&value.0, child, sink)?;
    encode_type_2(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_728(
    value: &crate::types::Side,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_733(
    value: &crate::types::Lane,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_734(
    value: &(crate::types::Side, crate::types::NetUid, crate::types::AccountId32),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_728(&value.0, child, sink)?;
    encode_type_42(&value.1, child, sink)?;
    encode_type_0(&value.2, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_746(
    value: &crate::types::InherentData<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_747(&value.data, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_747(
    value: &&[([u8; 8], &[u8])],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_748(value, child, sink)
}

pub(crate) fn encode_type_748(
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
            encode_type_749(item, child, sink)?;
        }
    }
    Ok(())
}

pub(crate) fn encode_type_749(
    value: &([u8; 8], &[u8]),
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_160(&value.0, child, sink)?;
    encode_type_15(&value.1, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_752(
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
            encode_type_108(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_754(
    value: &crate::types::TransactionSource,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(*value as u8)
}

pub(crate) fn encode_type_766(
    value: &crate::types::OpaqueValue<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_774(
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
            encode_type_386(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_775(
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
            encode_type_381(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_796(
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

pub(crate) fn encode_type_902(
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
            encode_type_198(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_910(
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
            encode_type_499(inner, child, sink)
        }
    }
}

pub(crate) fn encode_type_956(
    value: &crate::types::SpConsensusBabePublic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_1(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_961(
    value: &crate::types::OpaqueKeyOwnershipProof<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_15(&value.0, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_962(
    value: &crate::types::SpConsensusSlotsEquivocationProof<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_956(&value.offender, child, sink)?;
    encode_type_99(&value.slot, child, sink)?;
    encode_type_447(&value.first_header, child, sink)?;
    encode_type_447(&value.second_header, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}

pub(crate) fn encode_type_991(
    value: &crate::types::ShieldedTransaction<'_>,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    encode_type_234(&value.key_hash, child, sink)?;
    encode_type_15(&value.kem_ct, child, sink)?;
    encode_type_15(&value.aead_ct, child, sink)?;
    encode_type_241(&value.nonce, child, sink)?;
    let _ = (value, child, sink);
    Ok(())
}
