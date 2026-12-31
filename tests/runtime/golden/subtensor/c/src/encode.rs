//! Static-dispatch SCALE encoders for input-reachable scale-info types.

use crate::support::{self, EncodeError, Sink};
use bittensor_metadata::depth::Depth;

pub unsafe fn encode_type_0(
    ptr: *const bittensor_c::crypto::account_ids::AccountId32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    let bytes = unsafe { (&raw const (*ptr).bytes).read_unaligned() };
    sink.write_bytes(&bytes)
}

pub unsafe fn encode_type_1(
    ptr: *const [u8; 32],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 32) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_2(
    ptr: *const u8,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_byte(unsafe { ptr.read_unaligned() })
}

pub unsafe fn encode_type_4(
    ptr: *const u32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&unsafe { ptr.read_unaligned() }.to_le_bytes())
}

pub unsafe fn encode_type_6(
    ptr: *const crate::types::BtSubtensorTaoBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_7(
    ptr: *const u64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&unsafe { ptr.read_unaligned() }.to_le_bytes())
}

pub unsafe fn encode_type_9(
    ptr: *const bittensor_c::scale::U128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let bytes = unsafe { (&raw const (*ptr).bytes).read_unaligned() };
    sink.write_bytes(&bytes)
}

pub unsafe fn encode_type_10(
    ptr: *const u8,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bool(unsafe { ptr.read_unaligned() })
}

pub unsafe fn encode_type_12(
    ptr: *const crate::types::BtSubtensorWeight,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_13(&raw const (*ptr).ref_time, child, sink) }?;
    unsafe { encode_type_13(&raw const (*ptr).proof_size, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_13(
    ptr: *const u64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    let raw = unsafe { (&raw const (*ptr)).read_unaligned() };
    sink.write_compact(u128::from(raw))
}

pub unsafe fn encode_type_14(
    ptr: *const bittensor_c::crypto::ecdsa::H256,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    let bytes = unsafe { (&raw const (*ptr).bytes).read_unaligned() };
    sink.write_bytes(&bytes)
}

pub unsafe fn encode_type_15(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let slice = unsafe { ptr.read_unaligned() };
    if slice.len > 0 {
        let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    }
    unsafe { sink.write_byte_slice(slice) }
}

pub unsafe fn encode_type_16(
    ptr: *const crate::types::BtSubtensorDigest,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_17(&raw const (*ptr).logs, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_17(
    ptr: *const crate::types::BtSubtensorDigestItemSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_18(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_18(
    ptr: *const crate::types::BtSubtensorDigestItem,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_19(&raw const (*ptr).value.pre_runtime.field_0, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.pre_runtime.field_1, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_19(&raw const (*ptr).value.consensus.field_0, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.consensus.field_1, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_19(&raw const (*ptr).value.seal.field_0, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.seal.field_1, child, sink) }?;
            Ok(())
        }
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.other, child, sink) }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let _ = depth;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_19(
    ptr: *const [u8; 4],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 4) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_34(
    ptr: *const crate::types::BtSubtensorTuplePqAuthorityIdU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_35(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_35(
    ptr: *const crate::types::BtSubtensorTuplePqAuthorityIdU64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_36(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_36(
    ptr: *const crate::types::BtSubtensorPqAuthorityId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.legacy, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_37(&raw const (*ptr).value.pq.scheme, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.pq.public_, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_37(
    ptr: *const crate::types::BtSubtensorConsensusSchemeId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        1 | 2 | 3 | 4 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_42(
    ptr: *const bittensor_c::subtensor::weights::NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    let value = unsafe { (&raw const (*ptr).value).read_unaligned() };
    sink.write_bytes(&value.to_le_bytes())
}

pub unsafe fn encode_type_43(
    ptr: *const u16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&unsafe { ptr.read_unaligned() }.to_le_bytes())
}

pub unsafe fn encode_type_44(
    ptr: *const crate::types::BtSubtensorAlphaBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_45(
    ptr: *const bittensor_c::subtensor::weights::NetUidStorageIndex,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    let value = unsafe { (&raw const (*ptr).value).read_unaligned() };
    sink.write_bytes(&value.to_le_bytes())
}

pub unsafe fn encode_type_46(
    ptr: *const i16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&unsafe { ptr.read_unaligned() }.to_le_bytes())
}

pub unsafe fn encode_type_47(
    ptr: *const crate::types::BtSubtensorPerU16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_43(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_50(
    ptr: *const crate::types::BtSubtensorTupleU64AccountId32Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_51(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_51(
    ptr: *const crate::types::BtSubtensorTupleU64AccountId32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_0(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_52(
    ptr: *const crate::types::BtSubtensorH256Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_14(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_53(
    ptr: *const crate::types::BtSubtensorNetUidSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_54(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_54(
    ptr: *const bittensor_c::subtensor::weights::NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    let raw = unsafe { (&raw const (*ptr).value).read_unaligned() };
    sink.write_compact(u128::from(raw))
}

pub unsafe fn encode_type_55(
    ptr: *const bittensor_c::evm::H160,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    let bytes = unsafe { (&raw const (*ptr).bytes).read_unaligned() };
    sink.write_bytes(&bytes)
}

pub unsafe fn encode_type_56(
    ptr: *const [u8; 20],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 20) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_57(
    ptr: *const crate::types::BtSubtensorOptU32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_59(
    ptr: *const crate::types::BtSubtensorSubstrateFixedU128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_9(&raw const (*ptr).bits, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_70(
    ptr: *const crate::types::BtSubtensorOptSubnetIdentityV3,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_71(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_71(
    ptr: *const crate::types::BtSubtensorSubnetIdentityV3,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(&raw const (*ptr).subnet_name, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).github_repo, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).subnet_contact, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).subnet_url, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).discord, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).description, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).logo_url, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).additional, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_72(
    ptr: *const crate::types::BtSubtensorConsensusMode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_73(
    ptr: *const crate::types::BtSubtensorEpochConsensus,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_74(
    ptr: *const crate::types::BtSubtensorU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_7(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_75(
    ptr: *const crate::types::BtSubtensorOptGammaBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_76(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_76(
    ptr: *const crate::types::BtSubtensorGammaBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_77(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_80(
    ptr: *const crate::types::BtSubtensorMechId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_2(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_81(
    ptr: *const crate::types::BtSubtensorOptAccountId32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_82(
    ptr: *const crate::types::BtSubtensorTaoRemovalMode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_86(
    ptr: *const crate::types::BtSubtensorTimepoint,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).height, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).index, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_89(
    ptr: *const crate::types::BtSubtensorTupleU32U32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_90(
    ptr: *const crate::types::BtSubtensorOptBytes32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_92(
    ptr: *const crate::types::BtSubtensorProxyType,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_97(
    ptr: *const crate::types::BtSubtensorPrecompileEnum,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 => {
            sink.write_byte(tag)
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_98(
    ptr: *const crate::types::BtSubtensorBasketTradePriceReference,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_99(
    ptr: *const crate::types::BtSubtensorSlot,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_108(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let slice = unsafe { ptr.read_unaligned() };
    unsafe { sink.write_str_slice(slice) }
}

pub unsafe fn encode_type_114(
    ptr: *const bittensor_c::scale::U256,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    let bytes = unsafe { (&raw const (*ptr).bytes).read_unaligned() };
    sink.write_bytes(&bytes)
}

pub unsafe fn encode_type_116(
    ptr: *const crate::types::BtSubtensorPermill,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_119(
    ptr: *const crate::types::BtSubtensorOptTaoBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_6(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_126(
    ptr: *const crate::types::BtSubtensorOrderType,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_131(
    ptr: *const crate::types::BtSubtensorPqScheme,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_132(
    ptr: *const crate::types::BtSubtensorKeyCommitment,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_133(&raw const (*ptr).alg, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).hash, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_133(
    ptr: *const crate::types::BtSubtensorKeyAlg,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_134(
    ptr: *const crate::types::BtSubtensorScheme,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        1 | 3 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_136(
    ptr: *const crate::types::BtSubtensorShortParams,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).cover_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).max_short_share_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).max_short_duration_blocks, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_137(
    ptr: *const crate::types::BtSubtensorLendingParams,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).min_notional, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).apr_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).yield_margin_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).rate_cap_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).charge_interval_blocks, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_138(
    ptr: *const crate::types::BtSubtensorLongParams,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).dump_cover_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).max_long_share_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).max_long_duration_blocks, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).apr_bps, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).rate_cap_bps, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_139(
    ptr: *const crate::types::BtSubtensorShortKind,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_143(
    ptr: *const u32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    let raw = unsafe { (&raw const (*ptr)).read_unaligned() };
    sink.write_compact(u128::from(raw))
}

pub unsafe fn encode_type_145(
    ptr: *const crate::types::BtSubtensorSystemCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.remark, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.set_heap_pages, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.set_code, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_code_without_checks, child, sink)
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_146(&raw const (*ptr).value.set_storage, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_148(&raw const (*ptr).value.kill_storage, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.kill_prefix.prefix, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.kill_prefix.subkeys, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.remark_with_event, child, sink) }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.authorize_upgrade, child, sink) }?;
            Ok(())
        }
        10 => {
            sink.write_byte(10)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_14(
                    &raw const (*ptr).value.authorize_upgrade_without_checks,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        11 => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.apply_authorized_upgrade, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_146(
    ptr: *const crate::types::BtSubtensorTupleBytesBytesSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_147(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_147(
    ptr: *const crate::types::BtSubtensorTupleBytesBytes,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_148(
    ptr: *const crate::types::BtSubtensorBytesSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_15(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_152(
    ptr: *const crate::types::BtSubtensorOptWeight,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_12(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_160(
    ptr: *const [u8; 8],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 8) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_162(
    ptr: *const crate::types::BtSubtensorRuntimeCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_145(&raw const (*ptr).value.system, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_163(&raw const (*ptr).value.timestamp, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_164(&raw const (*ptr).value.grandpa, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_179(&raw const (*ptr).value.balances, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_185(&raw const (*ptr).value.subtensor_module, child, sink) }?;
            Ok(())
        }
        11 => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_203(&raw const (*ptr).value.utility, child, sink) }?;
            Ok(())
        }
        12 => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_208(&raw const (*ptr).value.sudo, child, sink) }?;
            Ok(())
        }
        13 => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_209(&raw const (*ptr).value.multisig, child, sink) }?;
            Ok(())
        }
        14 => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_211(&raw const (*ptr).value.preimage, child, sink) }?;
            Ok(())
        }
        15 => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_212(&raw const (*ptr).value.scheduler, child, sink) }?;
            Ok(())
        }
        16 => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_214(&raw const (*ptr).value.proxy, child, sink) }?;
            Ok(())
        }
        18 => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_216(&raw const (*ptr).value.commitments, child, sink) }?;
            Ok(())
        }
        19 => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_346(&raw const (*ptr).value.admin_utils, child, sink) }?;
            Ok(())
        }
        20 => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_368(&raw const (*ptr).value.safe_mode, child, sink) }?;
            Ok(())
        }
        21 => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_369(&raw const (*ptr).value.ethereum, child, sink) }?;
            Ok(())
        }
        22 => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_384(&raw const (*ptr).value.evm, child, sink) }?;
            Ok(())
        }
        25 => {
            sink.write_byte(25)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_389(&raw const (*ptr).value.base_fee, child, sink) }?;
            Ok(())
        }
        26 => {
            sink.write_byte(26)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_390(&raw const (*ptr).value.drand, child, sink) }?;
            Ok(())
        }
        27 => {
            sink.write_byte(27)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_406(&raw const (*ptr).value.crowdloan, child, sink) }?;
            Ok(())
        }
        28 => {
            sink.write_byte(28)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_408(&raw const (*ptr).value.swap, child, sink) }?;
            Ok(())
        }
        29 => {
            sink.write_byte(29)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_413(&raw const (*ptr).value.contracts, child, sink) }?;
            Ok(())
        }
        30 => {
            sink.write_byte(30)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_416(&raw const (*ptr).value.mev_shield, child, sink) }?;
            Ok(())
        }
        32 => {
            sink.write_byte(32)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_420(&raw const (*ptr).value.limit_orders, child, sink) }?;
            Ok(())
        }
        33 => {
            sink.write_byte(33)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_434(&raw const (*ptr).value.hashed_accounts, child, sink) }?;
            Ok(())
        }
        34 => {
            sink.write_byte(34)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_440(&raw const (*ptr).value.pq_keys, child, sink) }?;
            Ok(())
        }
        35 => {
            sink.write_byte(35)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_444(&raw const (*ptr).value.lending, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_163(
    ptr: *const crate::types::BtSubtensorTimestampCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_13(&raw const (*ptr).value.set, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_164(
    ptr: *const crate::types::BtSubtensorGrandpaCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_165(
                    &raw const (*ptr).value.report_equivocation.equivocation_proof,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_178(
                    &raw const (*ptr).value.report_equivocation.key_owner_proof,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_165(
                    &raw const (*ptr).value.report_equivocation_unsigned.equivocation_proof,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_178(
                    &raw const (*ptr).value.report_equivocation_unsigned.key_owner_proof,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value.note_stalled.delay, child, sink) }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.note_stalled.best_finalized_block_number,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_165(
    ptr: *const crate::types::BtSubtensorSpConsensusGrandpaEquivocationProof,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).set_id, child, sink) }?;
    unsafe { encode_type_166(&raw const (*ptr).equivocation, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_166(
    ptr: *const crate::types::BtSubtensorSpConsensusGrandpaEquivocation,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_167(&raw const (*ptr).value.prevote, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_175(&raw const (*ptr).value.precommit, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_167(
    ptr: *const crate::types::BtSubtensorFinalityGrandpaEquivocation,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).round_number, child, sink) }?;
    unsafe { encode_type_36(&raw const (*ptr).identity, child, sink) }?;
    unsafe { encode_type_174(&raw const (*ptr).first, child, sink) }?;
    unsafe { encode_type_174(&raw const (*ptr).second, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_168(
    ptr: *const crate::types::BtSubtensorPrevote,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_14(&raw const (*ptr).target_hash, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).target_number, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_169(
    ptr: *const crate::types::BtSubtensorAuthoritySignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_170(&raw const (*ptr).value.legacy, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_172(&raw const (*ptr).value.slh, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_173(&raw const (*ptr).value.ml, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_170(
    ptr: *const crate::types::BtSubtensorSpConsensusGrandpaSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_171(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_171(
    ptr: *const [u8; 64],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 64) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_172(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let slice = unsafe { ptr.read_unaligned() };
    if slice.len > 0 {
        let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    }
    unsafe { sink.write_byte_slice(slice) }
}

pub unsafe fn encode_type_173(
    ptr: *const crate::types::BtSubtensorPqAuthoritySignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_37(&raw const (*ptr).scheme, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).signature, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_174(
    ptr: *const crate::types::BtSubtensorTuplePrevoteAuthoritySignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_168(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_169(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_175(
    ptr: *const crate::types::BtSubtensorFinalityGrandpaEquivocation,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    unsafe { encode_type_167(ptr, depth, sink) }
}

pub unsafe fn encode_type_178(
    ptr: *const crate::types::BtSubtensorVoid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = (ptr, depth, sink);
    Err(EncodeError::InvalidValue)
}

pub unsafe fn encode_type_179(
    ptr: *const crate::types::BtSubtensorBalancesCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_180(&raw const (*ptr).value.transfer_allow_death.dest, child, sink)
            }?;
            unsafe {
                encode_type_182(&raw const (*ptr).value.transfer_allow_death.value, child, sink)
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.force_transfer.source, child, sink) }?;
            unsafe { encode_type_180(&raw const (*ptr).value.force_transfer.dest, child, sink) }?;
            unsafe { encode_type_182(&raw const (*ptr).value.force_transfer.value, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_180(&raw const (*ptr).value.transfer_keep_alive.dest, child, sink)
            }?;
            unsafe {
                encode_type_182(&raw const (*ptr).value.transfer_keep_alive.value, child, sink)
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.transfer_all.dest, child, sink) }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.transfer_all.keep_alive, child, sink)
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.force_unreserve.who, child, sink) }?;
            unsafe { encode_type_6(&raw const (*ptr).value.force_unreserve.amount, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_183(&raw const (*ptr).value.upgrade_accounts, child, sink) }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.force_set_balance.who, child, sink) }?;
            unsafe {
                encode_type_182(&raw const (*ptr).value.force_set_balance.new_free, child, sink)
            }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_184(
                    &raw const (*ptr).value.force_adjust_total_issuance.direction,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_182(
                    &raw const (*ptr).value.force_adjust_total_issuance.delta,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        10 => {
            sink.write_byte(10)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_182(&raw const (*ptr).value.burn.value, child, sink) }?;
            unsafe { encode_type_10(&raw const (*ptr).value.burn.keep_alive, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_180(
    ptr: *const crate::types::BtSubtensorMultiAddress,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.id, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.raw, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.address32, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_56(&raw const (*ptr).value.address20, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_182(
    ptr: *const crate::types::BtSubtensorTaoBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;
    let raw = unsafe { (&raw const (*ptr).value).read_unaligned() };
    sink.write_compact(u128::from(raw))
}

pub unsafe fn encode_type_183(
    ptr: *const crate::types::BtSubtensorAccountId32Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_0(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_184(
    ptr: *const crate::types::BtSubtensorAdjustmentDirection,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_185(
    ptr: *const crate::types::BtSubtensorSubtensorCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.set_weights.netuid, child, sink) }?;
            unsafe { encode_type_186(&raw const (*ptr).value.set_weights.dests, child, sink) }?;
            unsafe { encode_type_186(&raw const (*ptr).value.set_weights.weights, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.set_weights.version_key, child, sink) }?;
            Ok(())
        }
        119 => {
            sink.write_byte(119)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.set_mechanism_weights.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.set_mechanism_weights.mecid, child, sink)
            }?;
            unsafe {
                encode_type_186(&raw const (*ptr).value.set_mechanism_weights.dests, child, sink)
            }?;
            unsafe {
                encode_type_186(&raw const (*ptr).value.set_mechanism_weights.weights, child, sink)
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.set_mechanism_weights.version_key,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        80 => {
            sink.write_byte(80)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_53(&raw const (*ptr).value.batch_set_weights.netuids, child, sink)
            }?;
            unsafe {
                encode_type_187(&raw const (*ptr).value.batch_set_weights.weights, child, sink)
            }?;
            unsafe {
                encode_type_191(&raw const (*ptr).value.batch_set_weights.version_keys, child, sink)
            }?;
            Ok(())
        }
        96 => {
            sink.write_byte(96)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.commit_weights.netuid, child, sink) }?;
            unsafe {
                encode_type_14(&raw const (*ptr).value.commit_weights.commit_hash, child, sink)
            }?;
            Ok(())
        }
        115 => {
            sink.write_byte(115)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.commit_mechanism_weights.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.commit_mechanism_weights.mecid, child, sink)
            }?;
            unsafe {
                encode_type_14(
                    &raw const (*ptr).value.commit_mechanism_weights.commit_hash,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        100 => {
            sink.write_byte(100)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_53(&raw const (*ptr).value.batch_commit_weights.netuids, child, sink)
            }?;
            unsafe {
                encode_type_52(
                    &raw const (*ptr).value.batch_commit_weights.commit_hashes,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        97 => {
            sink.write_byte(97)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.reveal_weights.netuid, child, sink) }?;
            unsafe { encode_type_186(&raw const (*ptr).value.reveal_weights.uids, child, sink) }?;
            unsafe { encode_type_186(&raw const (*ptr).value.reveal_weights.values, child, sink) }?;
            unsafe { encode_type_186(&raw const (*ptr).value.reveal_weights.salt, child, sink) }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.reveal_weights.version_key, child, sink)
            }?;
            Ok(())
        }
        116 => {
            sink.write_byte(116)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.reveal_mechanism_weights.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.reveal_mechanism_weights.mecid, child, sink)
            }?;
            unsafe {
                encode_type_186(&raw const (*ptr).value.reveal_mechanism_weights.uids, child, sink)
            }?;
            unsafe {
                encode_type_186(
                    &raw const (*ptr).value.reveal_mechanism_weights.values,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_186(&raw const (*ptr).value.reveal_mechanism_weights.salt, child, sink)
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.reveal_mechanism_weights.version_key,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        117 => {
            sink.write_byte(117)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.commit_crv3_mechanism_weights.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.commit_crv3_mechanism_weights.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_192(
                    &raw const (*ptr).value.commit_crv3_mechanism_weights.commit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.commit_crv3_mechanism_weights.reveal_round,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        98 => {
            sink.write_byte(98)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.batch_reveal_weights.netuid, child, sink)
            }?;
            unsafe {
                encode_type_193(&raw const (*ptr).value.batch_reveal_weights.uids_list, child, sink)
            }?;
            unsafe {
                encode_type_193(
                    &raw const (*ptr).value.batch_reveal_weights.values_list,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_193(
                    &raw const (*ptr).value.batch_reveal_weights.salts_list,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_74(
                    &raw const (*ptr).value.batch_reveal_weights.version_keys,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        65 => {
            sink.write_byte(65)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.decrease_take.hotkey, child, sink) }?;
            unsafe { encode_type_47(&raw const (*ptr).value.decrease_take.take, child, sink) }?;
            Ok(())
        }
        66 => {
            sink.write_byte(66)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.increase_take.hotkey, child, sink) }?;
            unsafe { encode_type_47(&raw const (*ptr).value.increase_take.take, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.add_stake.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.add_stake.netuid, child, sink) }?;
            unsafe { encode_type_6(&raw const (*ptr).value.add_stake.amount_staked, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.remove_stake.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.remove_stake.netuid, child, sink) }?;
            unsafe {
                encode_type_44(&raw const (*ptr).value.remove_stake.amount_unstaked, child, sink)
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.serve_axon.netuid, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.serve_axon.version, child, sink) }?;
            unsafe { encode_type_9(&raw const (*ptr).value.serve_axon.ip, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.serve_axon.port, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.serve_axon.ip_type, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.serve_axon.protocol, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.serve_axon.placeholder1, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.serve_axon.placeholder2, child, sink) }?;
            Ok(())
        }
        40 => {
            sink.write_byte(40)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.serve_axon_tls.netuid, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.serve_axon_tls.version, child, sink) }?;
            unsafe { encode_type_9(&raw const (*ptr).value.serve_axon_tls.ip, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.serve_axon_tls.port, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.serve_axon_tls.ip_type, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.serve_axon_tls.protocol, child, sink) }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.serve_axon_tls.placeholder1, child, sink)
            }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.serve_axon_tls.placeholder2, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.serve_axon_tls.certificate, child, sink)
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.serve_prometheus.netuid, child, sink)
            }?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.serve_prometheus.version, child, sink)
            }?;
            unsafe { encode_type_9(&raw const (*ptr).value.serve_prometheus.ip, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.serve_prometheus.port, child, sink) }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.serve_prometheus.ip_type, child, sink)
            }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.register_.netuid, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.register_.block_number, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.register_.nonce, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.register_.work, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.register_.hotkey, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.register_.coldkey, child, sink) }?;
            Ok(())
        }
        62 => {
            sink.write_byte(62)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.root_register, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.burned_register.netuid, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.burned_register.hotkey, child, sink) }?;
            Ok(())
        }
        152 => {
            sink.write_byte(152)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.pow_register.netuid, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.pow_register.work_block, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.pow_register.nonce, child, sink) }?;
            unsafe { encode_type_1(&raw const (*ptr).value.pow_register.work, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.pow_register.hotkey, child, sink) }?;
            Ok(())
        }
        70 => {
            sink.write_byte(70)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_hotkey.hotkey, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_hotkey.new_hotkey, child, sink) }?;
            unsafe { encode_type_194(&raw const (*ptr).value.swap_hotkey.netuid, child, sink) }?;
            Ok(())
        }
        72 => {
            sink.write_byte(72)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_hotkey_v2.hotkey, child, sink) }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.swap_hotkey_v2.new_hotkey, child, sink)
            }?;
            unsafe { encode_type_194(&raw const (*ptr).value.swap_hotkey_v2.netuid, child, sink) }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.swap_hotkey_v2.keep_stake, child, sink)
            }?;
            Ok(())
        }
        200 => {
            sink.write_byte(200)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_coldkey, child, sink) }?;
            Ok(())
        }
        75 => {
            sink.write_byte(75)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.set_childkey_take.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.set_childkey_take.netuid, child, sink)
            }?;
            unsafe { encode_type_47(&raw const (*ptr).value.set_childkey_take.take, child, sink) }?;
            Ok(())
        }
        69 => {
            sink.write_byte(69)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_tx_childkey_take_rate_limit,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        76 => {
            sink.write_byte(76)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_47(&raw const (*ptr).value.sudo_set_min_childkey_take, child, sink)
            }?;
            Ok(())
        }
        77 => {
            sink.write_byte(77)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_47(&raw const (*ptr).value.sudo_set_max_childkey_take, child, sink)
            }?;
            Ok(())
        }
        59 => {
            sink.write_byte(59)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.register_network, child, sink) }?;
            Ok(())
        }
        61 => {
            sink.write_byte(61)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.dissolve_network.coldkey, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.dissolve_network.netuid, child, sink)
            }?;
            Ok(())
        }
        67 => {
            sink.write_byte(67)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.set_children.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.set_children.netuid, child, sink) }?;
            unsafe { encode_type_50(&raw const (*ptr).value.set_children.children, child, sink) }?;
            Ok(())
        }
        73 => {
            sink.write_byte(73)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.schedule_swap_coldkey, child, sink) }?;
            Ok(())
        }
        68 => {
            sink.write_byte(68)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.set_identity.name, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.set_identity.url, child, sink) }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_identity.github_repo, child, sink)
            }?;
            unsafe { encode_type_15(&raw const (*ptr).value.set_identity.image, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.set_identity.discord, child, sink) }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_identity.description, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_identity.additional, child, sink)
            }?;
            Ok(())
        }
        78 => {
            sink.write_byte(78)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.set_subnet_identity.netuid, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_subnet_identity.subnet_name, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_subnet_identity.github_repo, child, sink)
            }?;
            unsafe {
                encode_type_15(
                    &raw const (*ptr).value.set_subnet_identity.subnet_contact,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_subnet_identity.subnet_url, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_subnet_identity.discord, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_subnet_identity.description, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_subnet_identity.logo_url, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.set_subnet_identity.additional, child, sink)
            }?;
            Ok(())
        }
        79 => {
            sink.write_byte(79)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.register_network_with_identity.hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_70(
                    &raw const (*ptr).value.register_network_with_identity.identity,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        83 => {
            sink.write_byte(83)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.unstake_all, child, sink) }?;
            Ok(())
        }
        84 => {
            sink.write_byte(84)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.unstake_all_alpha, child, sink) }?;
            Ok(())
        }
        85 => {
            sink.write_byte(85)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.move_stake.origin_hotkey, child, sink)
            }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.move_stake.destination_hotkey, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.move_stake.origin_netuid, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.move_stake.destination_netuid, child, sink)
            }?;
            unsafe {
                encode_type_44(&raw const (*ptr).value.move_stake.alpha_amount, child, sink)
            }?;
            Ok(())
        }
        86 => {
            sink.write_byte(86)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.transfer_stake.destination_coldkey,
                    child,
                    sink,
                )
            }?;
            unsafe { encode_type_0(&raw const (*ptr).value.transfer_stake.hotkey, child, sink) }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.transfer_stake.origin_netuid, child, sink)
            }?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.transfer_stake.destination_netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_44(&raw const (*ptr).value.transfer_stake.alpha_amount, child, sink)
            }?;
            Ok(())
        }
        87 => {
            sink.write_byte(87)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_stake.hotkey, child, sink) }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.swap_stake.origin_netuid, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.swap_stake.destination_netuid, child, sink)
            }?;
            unsafe {
                encode_type_44(&raw const (*ptr).value.swap_stake.alpha_amount, child, sink)
            }?;
            Ok(())
        }
        88 => {
            sink.write_byte(88)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.add_stake_limit.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.add_stake_limit.netuid, child, sink) }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.add_stake_limit.amount_staked, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.add_stake_limit.limit_price, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.add_stake_limit.allow_partial, child, sink)
            }?;
            Ok(())
        }
        89 => {
            sink.write_byte(89)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.remove_stake_limit.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.remove_stake_limit.netuid, child, sink)
            }?;
            unsafe {
                encode_type_44(
                    &raw const (*ptr).value.remove_stake_limit.amount_unstaked,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.remove_stake_limit.limit_price, child, sink)
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.remove_stake_limit.allow_partial,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        90 => {
            sink.write_byte(90)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_stake_limit.hotkey, child, sink) }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.swap_stake_limit.origin_netuid, child, sink)
            }?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.swap_stake_limit.destination_netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_44(&raw const (*ptr).value.swap_stake_limit.alpha_amount, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.swap_stake_limit.limit_price, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.swap_stake_limit.allow_partial, child, sink)
            }?;
            Ok(())
        }
        149 => {
            sink.write_byte(149)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.move_stake_limit.origin_hotkey, child, sink)
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.move_stake_limit.destination_hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.move_stake_limit.origin_netuid, child, sink)
            }?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.move_stake_limit.destination_netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_44(&raw const (*ptr).value.move_stake_limit.alpha_amount, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.move_stake_limit.limit_price, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.move_stake_limit.allow_partial, child, sink)
            }?;
            Ok(())
        }
        91 => {
            sink.write_byte(91)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.try_associate_hotkey, child, sink) }?;
            Ok(())
        }
        92 => {
            sink.write_byte(92)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.start_call, child, sink) }?;
            Ok(())
        }
        93 => {
            sink.write_byte(93)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.associate_evm_key.netuid, child, sink)
            }?;
            unsafe {
                encode_type_55(&raw const (*ptr).value.associate_evm_key.evm_key, child, sink)
            }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.associate_evm_key.block_number, child, sink)
            }?;
            unsafe {
                encode_type_195(&raw const (*ptr).value.associate_evm_key.signature, child, sink)
            }?;
            Ok(())
        }
        179 => {
            sink.write_byte(179)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.associate_pq_evm_key.netuid, child, sink)
            }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.associate_pq_evm_key.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_55(&raw const (*ptr).value.associate_pq_evm_key.evm_key, child, sink)
            }?;
            Ok(())
        }
        101 => {
            sink.write_byte(101)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.recycle_alpha.hotkey, child, sink) }?;
            unsafe { encode_type_44(&raw const (*ptr).value.recycle_alpha.amount, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.recycle_alpha.netuid, child, sink) }?;
            Ok(())
        }
        102 => {
            sink.write_byte(102)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.burn_alpha.hotkey, child, sink) }?;
            unsafe { encode_type_44(&raw const (*ptr).value.burn_alpha.amount, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.burn_alpha.netuid, child, sink) }?;
            Ok(())
        }
        109 => {
            sink.write_byte(109)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.set_pending_childkey_cooldown, child, sink)
            }?;
            Ok(())
        }
        103 => {
            sink.write_byte(103)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.remove_stake_full_limit.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.remove_stake_full_limit.netuid, child, sink)
            }?;
            unsafe {
                encode_type_119(
                    &raw const (*ptr).value.remove_stake_full_limit.limit_price,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        110 => {
            sink.write_byte(110)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_196(
                    &raw const (*ptr).value.register_leased_network.emissions_share,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_57(
                    &raw const (*ptr).value.register_leased_network.end_block,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        111 => {
            sink.write_byte(111)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.terminate_lease.lease_id, child, sink)
            }?;
            unsafe { encode_type_0(&raw const (*ptr).value.terminate_lease.hotkey, child, sink) }?;
            Ok(())
        }
        112 => {
            sink.write_byte(112)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.update_symbol.netuid, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.update_symbol.symbol, child, sink) }?;
            Ok(())
        }
        113 => {
            sink.write_byte(113)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.commit_timelocked_weights.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_192(
                    &raw const (*ptr).value.commit_timelocked_weights.commit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.commit_timelocked_weights.reveal_round,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.commit_timelocked_weights.commit_reveal_version,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        114 => {
            sink.write_byte(114)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.set_coldkey_auto_stake_hotkey.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.set_coldkey_auto_stake_hotkey.hotkey,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        118 => {
            sink.write_byte(118)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_192(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights.commit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights.reveal_round,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr)
                        .value
                        .commit_timelocked_mechanism_weights
                        .commit_reveal_version,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        120 => {
            sink.write_byte(120)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.root_dissolve_network, child, sink) }?;
            Ok(())
        }
        121 => {
            sink.write_byte(121)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_197(&raw const (*ptr).value.claim_root, child, sink) }?;
            Ok(())
        }
        148 => {
            sink.write_byte(148)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.claim_root_with_hotkey, child, sink) }?;
            Ok(())
        }
        147 => {
            sink.write_byte(147)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.stake_into_basket.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.stake_into_basket.amount_staked, child, sink)
            }?;
            Ok(())
        }
        150 => {
            sink.write_byte(150)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_basket.hotkey, child, sink) }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.swap_basket.origin_netuid, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.swap_basket.destination_netuid, child, sink)
            }?;
            unsafe { encode_type_44(&raw const (*ptr).value.swap_basket.amount, child, sink) }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.swap_basket.min_amount_out, child, sink)
            }?;
            Ok(())
        }
        151 => {
            sink.write_byte(151)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_basket_many.hotkey, child, sink) }?;
            unsafe { encode_type_199(&raw const (*ptr).value.swap_basket_many.legs, child, sink) }?;
            Ok(())
        }
        124 => {
            sink.write_byte(124)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_root_claim_threshold.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_root_claim_threshold.new_value,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        125 => {
            sink.write_byte(125)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.announce_coldkey_swap, child, sink) }?;
            Ok(())
        }
        155 => {
            sink.write_byte(155)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.announce_coldkey_swap_v2, child, sink)
            }?;
            Ok(())
        }
        126 => {
            sink.write_byte(126)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.swap_coldkey_announced, child, sink) }?;
            Ok(())
        }
        127 => {
            sink.write_byte(127)?;
            let _ = depth;
            Ok(())
        }
        128 => {
            sink.write_byte(128)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.reset_coldkey_swap, child, sink) }?;
            Ok(())
        }
        156 => {
            sink.write_byte(156)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.reset_coldkey_swap_keep_locked, child, sink)
            }?;
            Ok(())
        }
        129 => {
            sink.write_byte(129)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.enable_voting_power_tracking, child, sink)
            }?;
            Ok(())
        }
        130 => {
            sink.write_byte(130)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.disable_voting_power_tracking, child, sink)
            }?;
            Ok(())
        }
        131 => {
            sink.write_byte(131)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_voting_power_ema_alpha.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_voting_power_ema_alpha.alpha,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        132 => {
            sink.write_byte(132)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.add_stake_burn.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.add_stake_burn.netuid, child, sink) }?;
            unsafe { encode_type_6(&raw const (*ptr).value.add_stake_burn.amount, child, sink) }?;
            unsafe { encode_type_119(&raw const (*ptr).value.add_stake_burn.limit, child, sink) }?;
            Ok(())
        }
        180 => {
            sink.write_byte(180)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.add_stake_and_lock.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.add_stake_and_lock.netuid, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.add_stake_and_lock.amount_staked, child, sink)
            }?;
            unsafe {
                encode_type_119(&raw const (*ptr).value.add_stake_and_lock.limit_price, child, sink)
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.add_stake_and_lock.allow_partial,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        133 => {
            sink.write_byte(133)?;
            let _ = depth;
            Ok(())
        }
        154 => {
            sink.write_byte(154)?;
            let _ = depth;
            Ok(())
        }
        134 => {
            sink.write_byte(134)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.register_limit.netuid, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.register_limit.hotkey, child, sink) }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.register_limit.limit_price, child, sink)
            }?;
            Ok(())
        }
        135 => {
            sink.write_byte(135)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.set_auto_parent_delegation_enabled.hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.set_auto_parent_delegation_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        136 => {
            sink.write_byte(136)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.lock_stake.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.lock_stake.netuid, child, sink) }?;
            unsafe { encode_type_44(&raw const (*ptr).value.lock_stake.amount, child, sink) }?;
            Ok(())
        }
        137 => {
            sink.write_byte(137)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.move_lock.destination_hotkey, child, sink)
            }?;
            unsafe { encode_type_42(&raw const (*ptr).value.move_lock.netuid, child, sink) }?;
            Ok(())
        }
        138 => {
            sink.write_byte(138)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.set_perpetual_lock.netuid, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.set_perpetual_lock.enabled, child, sink)
            }?;
            Ok(())
        }
        139 => {
            sink.write_byte(139)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.set_tempo.netuid, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.set_tempo.tempo, child, sink) }?;
            Ok(())
        }
        140 => {
            sink.write_byte(140)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.set_activity_cutoff_factor.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.set_activity_cutoff_factor.factor_milli,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        141 => {
            sink.write_byte(141)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.trigger_epoch, child, sink) }?;
            Ok(())
        }
        142 => {
            sink.write_byte(142)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.set_reject_locked_alpha, child, sink)
            }?;
            Ok(())
        }
        153 => {
            sink.write_byte(153)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.set_reject_staking_hotkey_growth,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        143 => {
            sink.write_byte(143)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.transfer_stake_and_hotkey.destination_coldkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.transfer_stake_and_hotkey.origin_hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.transfer_stake_and_hotkey.destination_hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.transfer_stake_and_hotkey.origin_netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.transfer_stake_and_hotkey.destination_netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_44(
                    &raw const (*ptr).value.transfer_stake_and_hotkey.alpha_amount,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        144 => {
            sink.write_byte(144)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.add_collateral.netuid, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.add_collateral.hotkey, child, sink) }?;
            unsafe { encode_type_44(&raw const (*ptr).value.add_collateral.alpha, child, sink) }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.add_collateral.limit_price, child, sink)
            }?;
            Ok(())
        }
        145 => {
            sink.write_byte(145)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.set_min_collateral.netuid, child, sink)
            }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.set_min_collateral.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_44(&raw const (*ptr).value.set_min_collateral.min_locked, child, sink)
            }?;
            Ok(())
        }
        157 => {
            sink.write_byte(157)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.feed_tao_usd_price, child, sink) }?;
            Ok(())
        }
        166 => {
            sink.write_byte(166)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.mint_gamma.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.mint_gamma.netuid, child, sink) }?;
            unsafe { encode_type_6(&raw const (*ptr).value.mint_gamma.amount, child, sink) }?;
            unsafe {
                encode_type_76(&raw const (*ptr).value.mint_gamma.min_amount_out, child, sink)
            }?;
            unsafe {
                encode_type_75(&raw const (*ptr).value.mint_gamma.daily_spend_cap, child, sink)
            }?;
            Ok(())
        }
        167 => {
            sink.write_byte(167)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.mint_gamma_with_stake.origin_hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.mint_gamma_with_stake.destination_hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.mint_gamma_with_stake.netuid, child, sink)
            }?;
            unsafe {
                encode_type_44(
                    &raw const (*ptr).value.mint_gamma_with_stake.alpha_amount,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_76(
                    &raw const (*ptr).value.mint_gamma_with_stake.min_amount_out,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_75(
                    &raw const (*ptr).value.mint_gamma_with_stake.daily_spend_cap,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        160 => {
            sink.write_byte(160)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.move_gamma.origin_hotkey, child, sink)
            }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.move_gamma.destination_hotkey, child, sink)
            }?;
            unsafe { encode_type_42(&raw const (*ptr).value.move_gamma.netuid, child, sink) }?;
            unsafe { encode_type_76(&raw const (*ptr).value.move_gamma.amount, child, sink) }?;
            Ok(())
        }
        161 => {
            sink.write_byte(161)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.close_gamma_deposit.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.close_gamma_deposit.netuid, child, sink)
            }?;
            Ok(())
        }
        163 => {
            sink.write_byte(163)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.set_gamma_deposit_daily_spend_cap.hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.set_gamma_deposit_daily_spend_cap.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_75(
                    &raw const (*ptr).value.set_gamma_deposit_daily_spend_cap.daily_spend_cap,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        168 => {
            sink.write_byte(168)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.spend_gamma.service, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.spend_gamma.netuid, child, sink) }?;
            unsafe { encode_type_76(&raw const (*ptr).value.spend_gamma.amount, child, sink) }?;
            Ok(())
        }
        175 => {
            sink.write_byte(175)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.deposit_gamma.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.deposit_gamma.netuid, child, sink) }?;
            unsafe { encode_type_76(&raw const (*ptr).value.deposit_gamma.amount, child, sink) }?;
            unsafe {
                encode_type_75(&raw const (*ptr).value.deposit_gamma.daily_spend_cap, child, sink)
            }?;
            Ok(())
        }
        176 => {
            sink.write_byte(176)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.withdraw_gamma.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.withdraw_gamma.netuid, child, sink) }?;
            unsafe { encode_type_76(&raw const (*ptr).value.withdraw_gamma.amount, child, sink) }?;
            Ok(())
        }
        177 => {
            sink.write_byte(177)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.transfer_gamma.destination_coldkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_81(&raw const (*ptr).value.transfer_gamma.origin_hotkey, child, sink)
            }?;
            unsafe {
                encode_type_81(
                    &raw const (*ptr).value.transfer_gamma.destination_hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe { encode_type_42(&raw const (*ptr).value.transfer_gamma.netuid, child, sink) }?;
            unsafe { encode_type_76(&raw const (*ptr).value.transfer_gamma.amount, child, sink) }?;
            Ok(())
        }
        169 => {
            sink.write_byte(169)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.set_service.netuid, child, sink) }?;
            unsafe { encode_type_0(&raw const (*ptr).value.set_service.hotkey, child, sink) }?;
            unsafe { encode_type_77(&raw const (*ptr).value.set_service.url, child, sink) }?;
            Ok(())
        }
        170 => {
            sink.write_byte(170)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.set_mech_weight_delegate.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.set_mech_weight_delegate.mecid, child, sink)
            }?;
            unsafe {
                encode_type_81(
                    &raw const (*ptr).value.set_mech_weight_delegate.delegate,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        171 => {
            sink.write_byte(171)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.set_mechanism_weights_for.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.set_mechanism_weights_for.mecid, child, sink)
            }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.set_mechanism_weights_for.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_186(
                    &raw const (*ptr).value.set_mechanism_weights_for.dests,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_186(
                    &raw const (*ptr).value.set_mechanism_weights_for.weights,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.set_mechanism_weights_for.version_key,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        172 => {
            sink.write_byte(172)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.commit_mechanism_weights_for.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.commit_mechanism_weights_for.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.commit_mechanism_weights_for.hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_14(
                    &raw const (*ptr).value.commit_mechanism_weights_for.commit_hash,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        173 => {
            sink.write_byte(173)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.reveal_mechanism_weights_for.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.reveal_mechanism_weights_for.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.reveal_mechanism_weights_for.hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_186(
                    &raw const (*ptr).value.reveal_mechanism_weights_for.uids,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_186(
                    &raw const (*ptr).value.reveal_mechanism_weights_for.values,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_186(
                    &raw const (*ptr).value.reveal_mechanism_weights_for.salt,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.reveal_mechanism_weights_for.version_key,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        174 => {
            sink.write_byte(174)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights_for.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights_for.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights_for.hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_192(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights_for.commit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.commit_timelocked_mechanism_weights_for.reveal_round,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr)
                        .value
                        .commit_timelocked_mechanism_weights_for
                        .commit_reveal_version,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        178 => {
            sink.write_byte(178)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.disassociate_hotkey, child, sink) }?;
            Ok(())
        }
        181 => {
            sink.write_byte(181)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.subnet_owner_remark.netuid, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.subnet_owner_remark.remark, child, sink)
            }?;
            Ok(())
        }
        182 => {
            sink.write_byte(182)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.redeem_basket.hotkey, child, sink) }?;
            unsafe { encode_type_202(&raw const (*ptr).value.redeem_basket.shares, child, sink) }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.redeem_basket.min_tao_out, child, sink)
            }?;
            Ok(())
        }
        201 => {
            sink.write_byte(201)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_81(&raw const (*ptr).value.allow_coldkey_swap_from, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_186(
    ptr: *const crate::types::BtSubtensorU16Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_43(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_187(
    ptr: *const crate::types::BtSubtensorTupleU16U16SliceSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_188(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_188(
    ptr: *const crate::types::BtSubtensorTupleU16U16Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_189(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_189(
    ptr: *const crate::types::BtSubtensorTupleU16U16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_190(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_190(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_190(
    ptr: *const u16,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
    let raw = unsafe { (&raw const (*ptr)).read_unaligned() };
    sink.write_compact(u128::from(raw))
}

pub unsafe fn encode_type_191(
    ptr: *const crate::types::BtSubtensorU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_13(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_192(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_193(
    ptr: *const crate::types::BtSubtensorU16SliceSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_186(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_194(
    ptr: *const crate::types::BtSubtensorOptNetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_195(
    ptr: *const [u8; 65],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 65) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_196(
    ptr: *const crate::types::BtSubtensorPercent,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_2(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_197(
    ptr: *const crate::types::BtSubtensorNetUidSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_198(ptr, child, sink) }
}

pub unsafe fn encode_type_198(
    ptr: *const crate::types::BtSubtensorNetUidSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_42(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_199(
    ptr: *const crate::types::BtSubtensorTupleNetUidNetUidAlphaBalanceU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_201(ptr, child, sink) }
}

pub unsafe fn encode_type_200(
    ptr: *const crate::types::BtSubtensorTupleNetUidNetUidAlphaBalanceU64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_42(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_42(&raw const (*ptr).field_1, child, sink) }?;
    unsafe { encode_type_44(&raw const (*ptr).field_2, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).field_3, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_201(
    ptr: *const crate::types::BtSubtensorTupleNetUidNetUidAlphaBalanceU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_200(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_202(
    ptr: *const crate::types::BtSubtensorOptU64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_203(
    ptr: *const crate::types::BtSubtensorSubtensorUtilityCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_204(&raw const (*ptr).value.batch, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_43(&raw const (*ptr).value.as_derivative.index, child, sink) }?;
            let sub = unsafe { (&raw const (*ptr).value.as_derivative.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_204(&raw const (*ptr).value.batch_all, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_205(&raw const (*ptr).value.dispatch_as.as_origin, child, sink) }?;
            let sub = unsafe { (&raw const (*ptr).value.dispatch_as.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_204(&raw const (*ptr).value.force_batch, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let sub = unsafe { (&raw const (*ptr).value.with_weight.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            unsafe { encode_type_12(&raw const (*ptr).value.with_weight.weight, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let sub = unsafe { (&raw const (*ptr).value.if_else.main).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            let sub = unsafe { (&raw const (*ptr).value.if_else.fallback).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_205(&raw const (*ptr).value.dispatch_as_fallible.as_origin, child, sink)
            }?;
            let sub =
                unsafe { (&raw const (*ptr).value.dispatch_as_fallible.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.as_protected_derivative.index, child, sink)
            }?;
            let sub =
                unsafe { (&raw const (*ptr).value.as_protected_derivative.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.as_safe_derivative.index, child, sink)
            }?;
            let sub = unsafe { (&raw const (*ptr).value.as_safe_derivative.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_204(
    ptr: *const crate::types::BtSubtensorRuntimeCallSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_162(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_205(
    ptr: *const crate::types::BtSubtensorOriginCaller,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_206(&raw const (*ptr).value.system, child, sink) }?;
            Ok(())
        }
        21 => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_207(&raw const (*ptr).value.ethereum, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_206(
    ptr: *const crate::types::BtSubtensorDispatchRawOrigin,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let _ = depth;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.signed_, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let _ = depth;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let _ = depth;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_207(
    ptr: *const crate::types::BtSubtensorEthereumRawOrigin,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.ethereum_transaction, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_208(
    ptr: *const crate::types::BtSubtensorSudoCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let sub = unsafe { (&raw const (*ptr).value.sudo).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let sub =
                unsafe { (&raw const (*ptr).value.sudo_unchecked_weight.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            unsafe {
                encode_type_12(&raw const (*ptr).value.sudo_unchecked_weight.weight, child, sink)
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.set_key, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.sudo_as.who, child, sink) }?;
            let sub = unsafe { (&raw const (*ptr).value.sudo_as.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let _ = depth;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_209(
    ptr: *const crate::types::BtSubtensorMultisigCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.as_multi_threshold_1.other_signatories,
                    child,
                    sink,
                )
            }?;
            let sub =
                unsafe { (&raw const (*ptr).value.as_multi_threshold_1.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_43(&raw const (*ptr).value.as_multi.threshold, child, sink) }?;
            unsafe {
                encode_type_183(&raw const (*ptr).value.as_multi.other_signatories, child, sink)
            }?;
            unsafe {
                encode_type_210(&raw const (*ptr).value.as_multi.maybe_timepoint, child, sink)
            }?;
            let sub = unsafe { (&raw const (*ptr).value.as_multi.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            unsafe { encode_type_12(&raw const (*ptr).value.as_multi.max_weight, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.approve_as_multi.threshold, child, sink)
            }?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.approve_as_multi.other_signatories,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_210(
                    &raw const (*ptr).value.approve_as_multi.maybe_timepoint,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_1(&raw const (*ptr).value.approve_as_multi.call_hash, child, sink)
            }?;
            unsafe {
                encode_type_12(&raw const (*ptr).value.approve_as_multi.max_weight, child, sink)
            }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.cancel_as_multi.threshold, child, sink)
            }?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.cancel_as_multi.other_signatories,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_86(&raw const (*ptr).value.cancel_as_multi.timepoint, child, sink)
            }?;
            unsafe {
                encode_type_1(&raw const (*ptr).value.cancel_as_multi.call_hash, child, sink)
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_43(&raw const (*ptr).value.poke_deposit.threshold, child, sink) }?;
            unsafe {
                encode_type_183(&raw const (*ptr).value.poke_deposit.other_signatories, child, sink)
            }?;
            unsafe { encode_type_1(&raw const (*ptr).value.poke_deposit.call_hash, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.as_multi_threshold_1_safe.other_signatories,
                    child,
                    sink,
                )
            }?;
            let sub = unsafe {
                (&raw const (*ptr).value.as_multi_threshold_1_safe.call).read_unaligned()
            };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.as_multi_safe.threshold, child, sink)
            }?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.as_multi_safe.other_signatories,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_210(&raw const (*ptr).value.as_multi_safe.maybe_timepoint, child, sink)
            }?;
            let sub = unsafe { (&raw const (*ptr).value.as_multi_safe.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            unsafe {
                encode_type_12(&raw const (*ptr).value.as_multi_safe.max_weight, child, sink)
            }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.approve_as_multi_safe.threshold, child, sink)
            }?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.approve_as_multi_safe.other_signatories,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_210(
                    &raw const (*ptr).value.approve_as_multi_safe.maybe_timepoint,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_1(&raw const (*ptr).value.approve_as_multi_safe.call_hash, child, sink)
            }?;
            unsafe {
                encode_type_12(
                    &raw const (*ptr).value.approve_as_multi_safe.max_weight,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.cancel_as_multi_safe.threshold, child, sink)
            }?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.cancel_as_multi_safe.other_signatories,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_86(&raw const (*ptr).value.cancel_as_multi_safe.timepoint, child, sink)
            }?;
            unsafe {
                encode_type_1(&raw const (*ptr).value.cancel_as_multi_safe.call_hash, child, sink)
            }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.poke_deposit_safe.threshold, child, sink)
            }?;
            unsafe {
                encode_type_183(
                    &raw const (*ptr).value.poke_deposit_safe.other_signatories,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_1(&raw const (*ptr).value.poke_deposit_safe.call_hash, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_210(
    ptr: *const crate::types::BtSubtensorOptTimepoint,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_86(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_211(
    ptr: *const crate::types::BtSubtensorPreimageCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.note_preimage, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.unnote_preimage, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.request_preimage, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.unrequest_preimage, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_52(&raw const (*ptr).value.ensure_updated, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_212(
    ptr: *const crate::types::BtSubtensorSchedulerCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value.schedule.when, child, sink) }?;
            unsafe {
                encode_type_213(&raw const (*ptr).value.schedule.maybe_periodic, child, sink)
            }?;
            unsafe { encode_type_2(&raw const (*ptr).value.schedule.priority, child, sink) }?;
            let sub = unsafe { (&raw const (*ptr).value.schedule.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value.cancel.when, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.cancel.index, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.schedule_named.id, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.schedule_named.when, child, sink) }?;
            unsafe {
                encode_type_213(&raw const (*ptr).value.schedule_named.maybe_periodic, child, sink)
            }?;
            unsafe { encode_type_2(&raw const (*ptr).value.schedule_named.priority, child, sink) }?;
            let sub = unsafe { (&raw const (*ptr).value.schedule_named.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.cancel_named, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value.schedule_after.after, child, sink) }?;
            unsafe {
                encode_type_213(&raw const (*ptr).value.schedule_after.maybe_periodic, child, sink)
            }?;
            unsafe { encode_type_2(&raw const (*ptr).value.schedule_after.priority, child, sink) }?;
            let sub = unsafe { (&raw const (*ptr).value.schedule_after.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.schedule_named_after.id, child, sink) }?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.schedule_named_after.after, child, sink)
            }?;
            unsafe {
                encode_type_213(
                    &raw const (*ptr).value.schedule_named_after.maybe_periodic,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.schedule_named_after.priority, child, sink)
            }?;
            let sub =
                unsafe { (&raw const (*ptr).value.schedule_named_after.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_89(&raw const (*ptr).value.set_retry.task, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.set_retry.retries, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.set_retry.period, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.set_retry_named.id, child, sink) }?;
            unsafe { encode_type_2(&raw const (*ptr).value.set_retry_named.retries, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.set_retry_named.period, child, sink) }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_89(&raw const (*ptr).value.cancel_retry, child, sink) }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.cancel_retry_named, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_213(
    ptr: *const crate::types::BtSubtensorOptTupleU32U32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_89(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_214(
    ptr: *const crate::types::BtSubtensorSubtensorProxyCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.proxy.real, child, sink) }?;
            unsafe {
                encode_type_215(&raw const (*ptr).value.proxy.force_proxy_type, child, sink)
            }?;
            let sub = unsafe { (&raw const (*ptr).value.proxy.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.add_proxy.delegate, child, sink) }?;
            unsafe { encode_type_92(&raw const (*ptr).value.add_proxy.proxy_type, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.add_proxy.delay, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.remove_proxy.delegate, child, sink) }?;
            unsafe {
                encode_type_92(&raw const (*ptr).value.remove_proxy.proxy_type, child, sink)
            }?;
            unsafe { encode_type_4(&raw const (*ptr).value.remove_proxy.delay, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let _ = depth;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_92(&raw const (*ptr).value.create_pure.proxy_type, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.create_pure.delay, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.create_pure.index, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.kill_pure.spawner, child, sink) }?;
            unsafe { encode_type_92(&raw const (*ptr).value.kill_pure.proxy_type, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.kill_pure.index, child, sink) }?;
            unsafe { encode_type_143(&raw const (*ptr).value.kill_pure.height, child, sink) }?;
            unsafe { encode_type_143(&raw const (*ptr).value.kill_pure.ext_index, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.announce.real, child, sink) }?;
            unsafe { encode_type_14(&raw const (*ptr).value.announce.call_hash, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_180(&raw const (*ptr).value.remove_announcement.real, child, sink)
            }?;
            unsafe {
                encode_type_14(&raw const (*ptr).value.remove_announcement.call_hash, child, sink)
            }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_180(&raw const (*ptr).value.reject_announcement.delegate, child, sink)
            }?;
            unsafe {
                encode_type_14(&raw const (*ptr).value.reject_announcement.call_hash, child, sink)
            }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_180(&raw const (*ptr).value.proxy_announced.delegate, child, sink)
            }?;
            unsafe { encode_type_180(&raw const (*ptr).value.proxy_announced.real, child, sink) }?;
            unsafe {
                encode_type_215(
                    &raw const (*ptr).value.proxy_announced.force_proxy_type,
                    child,
                    sink,
                )
            }?;
            let sub = unsafe { (&raw const (*ptr).value.proxy_announced.call).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        10 => {
            sink.write_byte(10)?;
            let _ = depth;
            Ok(())
        }
        11 => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_180(&raw const (*ptr).value.set_real_pays_fee.delegate, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.set_real_pays_fee.pays_fee, child, sink)
            }?;
            Ok(())
        }
        12 => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_92(
                    &raw const (*ptr).value.create_protected_pure.proxy_type,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.create_protected_pure.delay, child, sink)
            }?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.create_protected_pure.index, child, sink)
            }?;
            Ok(())
        }
        13 => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_92(&raw const (*ptr).value.create_safe_pure.proxy_type, child, sink)
            }?;
            unsafe { encode_type_4(&raw const (*ptr).value.create_safe_pure.delay, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.create_safe_pure.index, child, sink) }?;
            Ok(())
        }
        14 => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_180(&raw const (*ptr).value.kill_safe_pure.spawner, child, sink)
            }?;
            unsafe {
                encode_type_92(&raw const (*ptr).value.kill_safe_pure.proxy_type, child, sink)
            }?;
            unsafe { encode_type_43(&raw const (*ptr).value.kill_safe_pure.index, child, sink) }?;
            unsafe { encode_type_143(&raw const (*ptr).value.kill_safe_pure.height, child, sink) }?;
            unsafe {
                encode_type_143(&raw const (*ptr).value.kill_safe_pure.ext_index, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_215(
    ptr: *const crate::types::BtSubtensorOptProxyType,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_92(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_216(
    ptr: *const crate::types::BtSubtensorCommitmentsCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.set_commitment.netuid, child, sink) }?;
            unsafe { encode_type_217(&raw const (*ptr).value.set_commitment.info, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value.set_max_space, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.set_commitment_to.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.set_commitment_to.mecid, child, sink)
            }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.set_commitment_to.channel, child, sink)
            }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.set_commitment_to.hotkey, child, sink)
            }?;
            unsafe {
                encode_type_217(&raw const (*ptr).value.set_commitment_to.info, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.set_commitment_to.max_burn, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_217(
    ptr: *const crate::types::BtSubtensorCommitmentInfo,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_218(&raw const (*ptr).fields, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_218(
    ptr: *const crate::types::BtSubtensorDataSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_345(ptr, child, sink) }
}

pub unsafe fn encode_type_219(
    ptr: *const crate::types::BtSubtensorData,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let _ = depth;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_221(&raw const (*ptr).value.raw1, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_222(&raw const (*ptr).value.raw2, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_223(&raw const (*ptr).value.raw3, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_19(&raw const (*ptr).value.raw4, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_224(&raw const (*ptr).value.raw5, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_225(&raw const (*ptr).value.raw6, child, sink) }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_226(&raw const (*ptr).value.raw7, child, sink) }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_160(&raw const (*ptr).value.raw8, child, sink) }?;
            Ok(())
        }
        10 => {
            sink.write_byte(10)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_227(&raw const (*ptr).value.raw9, child, sink) }?;
            Ok(())
        }
        11 => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_228(&raw const (*ptr).value.raw10, child, sink) }?;
            Ok(())
        }
        12 => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_229(&raw const (*ptr).value.raw11, child, sink) }?;
            Ok(())
        }
        13 => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_230(&raw const (*ptr).value.raw12, child, sink) }?;
            Ok(())
        }
        14 => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_231(&raw const (*ptr).value.raw13, child, sink) }?;
            Ok(())
        }
        15 => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_232(&raw const (*ptr).value.raw14, child, sink) }?;
            Ok(())
        }
        16 => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_233(&raw const (*ptr).value.raw15, child, sink) }?;
            Ok(())
        }
        17 => {
            sink.write_byte(17)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_234(&raw const (*ptr).value.raw16, child, sink) }?;
            Ok(())
        }
        18 => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_235(&raw const (*ptr).value.raw17, child, sink) }?;
            Ok(())
        }
        19 => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_236(&raw const (*ptr).value.raw18, child, sink) }?;
            Ok(())
        }
        20 => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_237(&raw const (*ptr).value.raw19, child, sink) }?;
            Ok(())
        }
        21 => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_56(&raw const (*ptr).value.raw20, child, sink) }?;
            Ok(())
        }
        22 => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_238(&raw const (*ptr).value.raw21, child, sink) }?;
            Ok(())
        }
        23 => {
            sink.write_byte(23)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_239(&raw const (*ptr).value.raw22, child, sink) }?;
            Ok(())
        }
        24 => {
            sink.write_byte(24)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_240(&raw const (*ptr).value.raw23, child, sink) }?;
            Ok(())
        }
        25 => {
            sink.write_byte(25)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_241(&raw const (*ptr).value.raw24, child, sink) }?;
            Ok(())
        }
        26 => {
            sink.write_byte(26)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_242(&raw const (*ptr).value.raw25, child, sink) }?;
            Ok(())
        }
        27 => {
            sink.write_byte(27)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_243(&raw const (*ptr).value.raw26, child, sink) }?;
            Ok(())
        }
        28 => {
            sink.write_byte(28)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_244(&raw const (*ptr).value.raw27, child, sink) }?;
            Ok(())
        }
        29 => {
            sink.write_byte(29)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_245(&raw const (*ptr).value.raw28, child, sink) }?;
            Ok(())
        }
        30 => {
            sink.write_byte(30)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_246(&raw const (*ptr).value.raw29, child, sink) }?;
            Ok(())
        }
        31 => {
            sink.write_byte(31)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_247(&raw const (*ptr).value.raw30, child, sink) }?;
            Ok(())
        }
        32 => {
            sink.write_byte(32)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_248(&raw const (*ptr).value.raw31, child, sink) }?;
            Ok(())
        }
        33 => {
            sink.write_byte(33)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.raw32, child, sink) }?;
            Ok(())
        }
        34 => {
            sink.write_byte(34)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_249(&raw const (*ptr).value.raw33, child, sink) }?;
            Ok(())
        }
        35 => {
            sink.write_byte(35)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_250(&raw const (*ptr).value.raw34, child, sink) }?;
            Ok(())
        }
        36 => {
            sink.write_byte(36)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_251(&raw const (*ptr).value.raw35, child, sink) }?;
            Ok(())
        }
        37 => {
            sink.write_byte(37)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_252(&raw const (*ptr).value.raw36, child, sink) }?;
            Ok(())
        }
        38 => {
            sink.write_byte(38)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_253(&raw const (*ptr).value.raw37, child, sink) }?;
            Ok(())
        }
        39 => {
            sink.write_byte(39)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_254(&raw const (*ptr).value.raw38, child, sink) }?;
            Ok(())
        }
        40 => {
            sink.write_byte(40)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_255(&raw const (*ptr).value.raw39, child, sink) }?;
            Ok(())
        }
        41 => {
            sink.write_byte(41)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_256(&raw const (*ptr).value.raw40, child, sink) }?;
            Ok(())
        }
        42 => {
            sink.write_byte(42)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_257(&raw const (*ptr).value.raw41, child, sink) }?;
            Ok(())
        }
        43 => {
            sink.write_byte(43)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_258(&raw const (*ptr).value.raw42, child, sink) }?;
            Ok(())
        }
        44 => {
            sink.write_byte(44)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_259(&raw const (*ptr).value.raw43, child, sink) }?;
            Ok(())
        }
        45 => {
            sink.write_byte(45)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_260(&raw const (*ptr).value.raw44, child, sink) }?;
            Ok(())
        }
        46 => {
            sink.write_byte(46)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_261(&raw const (*ptr).value.raw45, child, sink) }?;
            Ok(())
        }
        47 => {
            sink.write_byte(47)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_262(&raw const (*ptr).value.raw46, child, sink) }?;
            Ok(())
        }
        48 => {
            sink.write_byte(48)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_263(&raw const (*ptr).value.raw47, child, sink) }?;
            Ok(())
        }
        49 => {
            sink.write_byte(49)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_264(&raw const (*ptr).value.raw48, child, sink) }?;
            Ok(())
        }
        50 => {
            sink.write_byte(50)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_265(&raw const (*ptr).value.raw49, child, sink) }?;
            Ok(())
        }
        51 => {
            sink.write_byte(51)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_266(&raw const (*ptr).value.raw50, child, sink) }?;
            Ok(())
        }
        52 => {
            sink.write_byte(52)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_267(&raw const (*ptr).value.raw51, child, sink) }?;
            Ok(())
        }
        53 => {
            sink.write_byte(53)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_268(&raw const (*ptr).value.raw52, child, sink) }?;
            Ok(())
        }
        54 => {
            sink.write_byte(54)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_269(&raw const (*ptr).value.raw53, child, sink) }?;
            Ok(())
        }
        55 => {
            sink.write_byte(55)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_270(&raw const (*ptr).value.raw54, child, sink) }?;
            Ok(())
        }
        56 => {
            sink.write_byte(56)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_271(&raw const (*ptr).value.raw55, child, sink) }?;
            Ok(())
        }
        57 => {
            sink.write_byte(57)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_272(&raw const (*ptr).value.raw56, child, sink) }?;
            Ok(())
        }
        58 => {
            sink.write_byte(58)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_273(&raw const (*ptr).value.raw57, child, sink) }?;
            Ok(())
        }
        59 => {
            sink.write_byte(59)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_274(&raw const (*ptr).value.raw58, child, sink) }?;
            Ok(())
        }
        60 => {
            sink.write_byte(60)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_275(&raw const (*ptr).value.raw59, child, sink) }?;
            Ok(())
        }
        61 => {
            sink.write_byte(61)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_276(&raw const (*ptr).value.raw60, child, sink) }?;
            Ok(())
        }
        62 => {
            sink.write_byte(62)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_277(&raw const (*ptr).value.raw61, child, sink) }?;
            Ok(())
        }
        63 => {
            sink.write_byte(63)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_278(&raw const (*ptr).value.raw62, child, sink) }?;
            Ok(())
        }
        64 => {
            sink.write_byte(64)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_279(&raw const (*ptr).value.raw63, child, sink) }?;
            Ok(())
        }
        65 => {
            sink.write_byte(65)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_171(&raw const (*ptr).value.raw64, child, sink) }?;
            Ok(())
        }
        66 => {
            sink.write_byte(66)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_195(&raw const (*ptr).value.raw65, child, sink) }?;
            Ok(())
        }
        67 => {
            sink.write_byte(67)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_280(&raw const (*ptr).value.raw66, child, sink) }?;
            Ok(())
        }
        68 => {
            sink.write_byte(68)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_281(&raw const (*ptr).value.raw67, child, sink) }?;
            Ok(())
        }
        69 => {
            sink.write_byte(69)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_282(&raw const (*ptr).value.raw68, child, sink) }?;
            Ok(())
        }
        70 => {
            sink.write_byte(70)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_283(&raw const (*ptr).value.raw69, child, sink) }?;
            Ok(())
        }
        71 => {
            sink.write_byte(71)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_284(&raw const (*ptr).value.raw70, child, sink) }?;
            Ok(())
        }
        72 => {
            sink.write_byte(72)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_285(&raw const (*ptr).value.raw71, child, sink) }?;
            Ok(())
        }
        73 => {
            sink.write_byte(73)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_286(&raw const (*ptr).value.raw72, child, sink) }?;
            Ok(())
        }
        74 => {
            sink.write_byte(74)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_287(&raw const (*ptr).value.raw73, child, sink) }?;
            Ok(())
        }
        75 => {
            sink.write_byte(75)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_288(&raw const (*ptr).value.raw74, child, sink) }?;
            Ok(())
        }
        76 => {
            sink.write_byte(76)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_289(&raw const (*ptr).value.raw75, child, sink) }?;
            Ok(())
        }
        77 => {
            sink.write_byte(77)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_290(&raw const (*ptr).value.raw76, child, sink) }?;
            Ok(())
        }
        78 => {
            sink.write_byte(78)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_291(&raw const (*ptr).value.raw77, child, sink) }?;
            Ok(())
        }
        79 => {
            sink.write_byte(79)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_292(&raw const (*ptr).value.raw78, child, sink) }?;
            Ok(())
        }
        80 => {
            sink.write_byte(80)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_293(&raw const (*ptr).value.raw79, child, sink) }?;
            Ok(())
        }
        81 => {
            sink.write_byte(81)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_294(&raw const (*ptr).value.raw80, child, sink) }?;
            Ok(())
        }
        82 => {
            sink.write_byte(82)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_295(&raw const (*ptr).value.raw81, child, sink) }?;
            Ok(())
        }
        83 => {
            sink.write_byte(83)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_296(&raw const (*ptr).value.raw82, child, sink) }?;
            Ok(())
        }
        84 => {
            sink.write_byte(84)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_297(&raw const (*ptr).value.raw83, child, sink) }?;
            Ok(())
        }
        85 => {
            sink.write_byte(85)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_298(&raw const (*ptr).value.raw84, child, sink) }?;
            Ok(())
        }
        86 => {
            sink.write_byte(86)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_299(&raw const (*ptr).value.raw85, child, sink) }?;
            Ok(())
        }
        87 => {
            sink.write_byte(87)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_300(&raw const (*ptr).value.raw86, child, sink) }?;
            Ok(())
        }
        88 => {
            sink.write_byte(88)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_301(&raw const (*ptr).value.raw87, child, sink) }?;
            Ok(())
        }
        89 => {
            sink.write_byte(89)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_302(&raw const (*ptr).value.raw88, child, sink) }?;
            Ok(())
        }
        90 => {
            sink.write_byte(90)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_303(&raw const (*ptr).value.raw89, child, sink) }?;
            Ok(())
        }
        91 => {
            sink.write_byte(91)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_304(&raw const (*ptr).value.raw90, child, sink) }?;
            Ok(())
        }
        92 => {
            sink.write_byte(92)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_305(&raw const (*ptr).value.raw91, child, sink) }?;
            Ok(())
        }
        93 => {
            sink.write_byte(93)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_306(&raw const (*ptr).value.raw92, child, sink) }?;
            Ok(())
        }
        94 => {
            sink.write_byte(94)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_307(&raw const (*ptr).value.raw93, child, sink) }?;
            Ok(())
        }
        95 => {
            sink.write_byte(95)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_308(&raw const (*ptr).value.raw94, child, sink) }?;
            Ok(())
        }
        96 => {
            sink.write_byte(96)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_309(&raw const (*ptr).value.raw95, child, sink) }?;
            Ok(())
        }
        97 => {
            sink.write_byte(97)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_310(&raw const (*ptr).value.raw96, child, sink) }?;
            Ok(())
        }
        98 => {
            sink.write_byte(98)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_311(&raw const (*ptr).value.raw97, child, sink) }?;
            Ok(())
        }
        99 => {
            sink.write_byte(99)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_312(&raw const (*ptr).value.raw98, child, sink) }?;
            Ok(())
        }
        100 => {
            sink.write_byte(100)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_313(&raw const (*ptr).value.raw99, child, sink) }?;
            Ok(())
        }
        101 => {
            sink.write_byte(101)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_314(&raw const (*ptr).value.raw100, child, sink) }?;
            Ok(())
        }
        102 => {
            sink.write_byte(102)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_315(&raw const (*ptr).value.raw101, child, sink) }?;
            Ok(())
        }
        103 => {
            sink.write_byte(103)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_316(&raw const (*ptr).value.raw102, child, sink) }?;
            Ok(())
        }
        104 => {
            sink.write_byte(104)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_317(&raw const (*ptr).value.raw103, child, sink) }?;
            Ok(())
        }
        105 => {
            sink.write_byte(105)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_318(&raw const (*ptr).value.raw104, child, sink) }?;
            Ok(())
        }
        106 => {
            sink.write_byte(106)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_319(&raw const (*ptr).value.raw105, child, sink) }?;
            Ok(())
        }
        107 => {
            sink.write_byte(107)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_320(&raw const (*ptr).value.raw106, child, sink) }?;
            Ok(())
        }
        108 => {
            sink.write_byte(108)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_321(&raw const (*ptr).value.raw107, child, sink) }?;
            Ok(())
        }
        109 => {
            sink.write_byte(109)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_322(&raw const (*ptr).value.raw108, child, sink) }?;
            Ok(())
        }
        110 => {
            sink.write_byte(110)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_323(&raw const (*ptr).value.raw109, child, sink) }?;
            Ok(())
        }
        111 => {
            sink.write_byte(111)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_324(&raw const (*ptr).value.raw110, child, sink) }?;
            Ok(())
        }
        112 => {
            sink.write_byte(112)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_325(&raw const (*ptr).value.raw111, child, sink) }?;
            Ok(())
        }
        113 => {
            sink.write_byte(113)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_326(&raw const (*ptr).value.raw112, child, sink) }?;
            Ok(())
        }
        114 => {
            sink.write_byte(114)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_327(&raw const (*ptr).value.raw113, child, sink) }?;
            Ok(())
        }
        115 => {
            sink.write_byte(115)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_328(&raw const (*ptr).value.raw114, child, sink) }?;
            Ok(())
        }
        116 => {
            sink.write_byte(116)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_329(&raw const (*ptr).value.raw115, child, sink) }?;
            Ok(())
        }
        117 => {
            sink.write_byte(117)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_330(&raw const (*ptr).value.raw116, child, sink) }?;
            Ok(())
        }
        118 => {
            sink.write_byte(118)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_331(&raw const (*ptr).value.raw117, child, sink) }?;
            Ok(())
        }
        119 => {
            sink.write_byte(119)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_332(&raw const (*ptr).value.raw118, child, sink) }?;
            Ok(())
        }
        120 => {
            sink.write_byte(120)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_333(&raw const (*ptr).value.raw119, child, sink) }?;
            Ok(())
        }
        121 => {
            sink.write_byte(121)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_334(&raw const (*ptr).value.raw120, child, sink) }?;
            Ok(())
        }
        122 => {
            sink.write_byte(122)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_335(&raw const (*ptr).value.raw121, child, sink) }?;
            Ok(())
        }
        123 => {
            sink.write_byte(123)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_336(&raw const (*ptr).value.raw122, child, sink) }?;
            Ok(())
        }
        124 => {
            sink.write_byte(124)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_337(&raw const (*ptr).value.raw123, child, sink) }?;
            Ok(())
        }
        125 => {
            sink.write_byte(125)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_338(&raw const (*ptr).value.raw124, child, sink) }?;
            Ok(())
        }
        126 => {
            sink.write_byte(126)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_339(&raw const (*ptr).value.raw125, child, sink) }?;
            Ok(())
        }
        127 => {
            sink.write_byte(127)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_340(&raw const (*ptr).value.raw126, child, sink) }?;
            Ok(())
        }
        128 => {
            sink.write_byte(128)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_341(&raw const (*ptr).value.raw127, child, sink) }?;
            Ok(())
        }
        129 => {
            sink.write_byte(129)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_342(&raw const (*ptr).value.raw128, child, sink) }?;
            Ok(())
        }
        130 => {
            sink.write_byte(130)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.blake_two256, child, sink) }?;
            Ok(())
        }
        131 => {
            sink.write_byte(131)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.sha256, child, sink) }?;
            Ok(())
        }
        132 => {
            sink.write_byte(132)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.keccak256, child, sink) }?;
            Ok(())
        }
        133 => {
            sink.write_byte(133)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.sha_three256, child, sink) }?;
            Ok(())
        }
        134 => {
            sink.write_byte(134)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_343(&raw const (*ptr).value.timelock_encrypted.encrypted, child, sink)
            }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.timelock_encrypted.reveal_round, child, sink)
            }?;
            Ok(())
        }
        135 => {
            sink.write_byte(135)?;
            let _ = depth;
            Ok(())
        }
        136 => {
            sink.write_byte(136)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_344(&raw const (*ptr).value.big_raw, child, sink) }?;
            Ok(())
        }
        137 => {
            sink.write_byte(137)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_343(
                    &raw const (*ptr).value.timelock_reveal_failed.encrypted,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.timelock_reveal_failed.reveal_round,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_221(
    ptr: *const [u8; 1],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 1) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_222(
    ptr: *const [u8; 2],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 2) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_223(
    ptr: *const [u8; 3],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 3) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_224(
    ptr: *const [u8; 5],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 5) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_225(
    ptr: *const [u8; 6],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 6) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_226(
    ptr: *const [u8; 7],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 7) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_227(
    ptr: *const [u8; 9],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 9) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_228(
    ptr: *const [u8; 10],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 10) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_229(
    ptr: *const [u8; 11],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 11) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_230(
    ptr: *const [u8; 12],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 12) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_231(
    ptr: *const [u8; 13],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 13) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_232(
    ptr: *const [u8; 14],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 14) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_233(
    ptr: *const [u8; 15],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 15) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_234(
    ptr: *const [u8; 16],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 16) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_235(
    ptr: *const [u8; 17],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 17) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_236(
    ptr: *const [u8; 18],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 18) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_237(
    ptr: *const [u8; 19],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 19) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_238(
    ptr: *const [u8; 21],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 21) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_239(
    ptr: *const [u8; 22],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 22) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_240(
    ptr: *const [u8; 23],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 23) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_241(
    ptr: *const [u8; 24],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 24) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_242(
    ptr: *const [u8; 25],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 25) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_243(
    ptr: *const [u8; 26],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 26) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_244(
    ptr: *const [u8; 27],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 27) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_245(
    ptr: *const [u8; 28],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 28) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_246(
    ptr: *const [u8; 29],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 29) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_247(
    ptr: *const [u8; 30],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 30) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_248(
    ptr: *const [u8; 31],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 31) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_249(
    ptr: *const [u8; 33],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 33) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_250(
    ptr: *const [u8; 34],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 34) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_251(
    ptr: *const [u8; 35],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 35) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_252(
    ptr: *const [u8; 36],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 36) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_253(
    ptr: *const [u8; 37],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 37) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_254(
    ptr: *const [u8; 38],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 38) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_255(
    ptr: *const [u8; 39],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 39) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_256(
    ptr: *const [u8; 40],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 40) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_257(
    ptr: *const [u8; 41],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 41) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_258(
    ptr: *const [u8; 42],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 42) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_259(
    ptr: *const [u8; 43],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 43) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_260(
    ptr: *const [u8; 44],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 44) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_261(
    ptr: *const [u8; 45],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 45) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_262(
    ptr: *const [u8; 46],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 46) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_263(
    ptr: *const [u8; 47],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 47) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_264(
    ptr: *const [u8; 48],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 48) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_265(
    ptr: *const [u8; 49],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 49) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_266(
    ptr: *const [u8; 50],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 50) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_267(
    ptr: *const [u8; 51],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 51) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_268(
    ptr: *const [u8; 52],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 52) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_269(
    ptr: *const [u8; 53],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 53) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_270(
    ptr: *const [u8; 54],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 54) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_271(
    ptr: *const [u8; 55],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 55) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_272(
    ptr: *const [u8; 56],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 56) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_273(
    ptr: *const [u8; 57],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 57) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_274(
    ptr: *const [u8; 58],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 58) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_275(
    ptr: *const [u8; 59],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 59) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_276(
    ptr: *const [u8; 60],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 60) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_277(
    ptr: *const [u8; 61],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 61) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_278(
    ptr: *const [u8; 62],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 62) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_279(
    ptr: *const [u8; 63],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 63) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_280(
    ptr: *const [u8; 66],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 66) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_281(
    ptr: *const [u8; 67],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 67) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_282(
    ptr: *const [u8; 68],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 68) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_283(
    ptr: *const [u8; 69],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 69) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_284(
    ptr: *const [u8; 70],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 70) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_285(
    ptr: *const [u8; 71],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 71) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_286(
    ptr: *const [u8; 72],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 72) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_287(
    ptr: *const [u8; 73],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 73) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_288(
    ptr: *const [u8; 74],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 74) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_289(
    ptr: *const [u8; 75],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 75) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_290(
    ptr: *const [u8; 76],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 76) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_291(
    ptr: *const [u8; 77],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 77) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_292(
    ptr: *const [u8; 78],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 78) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_293(
    ptr: *const [u8; 79],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 79) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_294(
    ptr: *const [u8; 80],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 80) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_295(
    ptr: *const [u8; 81],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 81) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_296(
    ptr: *const [u8; 82],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 82) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_297(
    ptr: *const [u8; 83],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 83) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_298(
    ptr: *const [u8; 84],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 84) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_299(
    ptr: *const [u8; 85],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 85) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_300(
    ptr: *const [u8; 86],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 86) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_301(
    ptr: *const [u8; 87],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 87) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_302(
    ptr: *const [u8; 88],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 88) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_303(
    ptr: *const [u8; 89],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 89) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_304(
    ptr: *const [u8; 90],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 90) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_305(
    ptr: *const [u8; 91],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 91) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_306(
    ptr: *const [u8; 92],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 92) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_307(
    ptr: *const [u8; 93],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 93) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_308(
    ptr: *const [u8; 94],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 94) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_309(
    ptr: *const [u8; 95],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 95) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_310(
    ptr: *const [u8; 96],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 96) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_311(
    ptr: *const [u8; 97],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 97) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_312(
    ptr: *const [u8; 98],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 98) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_313(
    ptr: *const [u8; 99],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 99) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_314(
    ptr: *const [u8; 100],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 100) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_315(
    ptr: *const [u8; 101],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 101) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_316(
    ptr: *const [u8; 102],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 102) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_317(
    ptr: *const [u8; 103],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 103) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_318(
    ptr: *const [u8; 104],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 104) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_319(
    ptr: *const [u8; 105],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 105) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_320(
    ptr: *const [u8; 106],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 106) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_321(
    ptr: *const [u8; 107],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 107) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_322(
    ptr: *const [u8; 108],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 108) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_323(
    ptr: *const [u8; 109],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 109) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_324(
    ptr: *const [u8; 110],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 110) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_325(
    ptr: *const [u8; 111],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 111) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_326(
    ptr: *const [u8; 112],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 112) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_327(
    ptr: *const [u8; 113],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 113) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_328(
    ptr: *const [u8; 114],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 114) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_329(
    ptr: *const [u8; 115],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 115) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_330(
    ptr: *const [u8; 116],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 116) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_331(
    ptr: *const [u8; 117],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 117) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_332(
    ptr: *const [u8; 118],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 118) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_333(
    ptr: *const [u8; 119],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 119) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_334(
    ptr: *const [u8; 120],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 120) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_335(
    ptr: *const [u8; 121],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 121) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_336(
    ptr: *const [u8; 122],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 122) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_337(
    ptr: *const [u8; 123],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 123) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_338(
    ptr: *const [u8; 124],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 124) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_339(
    ptr: *const [u8; 125],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 125) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_340(
    ptr: *const [u8; 126],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 126) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_341(
    ptr: *const [u8; 127],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 127) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_342(
    ptr: *const [u8; 128],
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    let _ = child;
    let bytes = unsafe { core::slice::from_raw_parts(ptr.cast::<u8>(), 128) };
    sink.write_bytes(bytes)
}

pub unsafe fn encode_type_343(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_344(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_345(
    ptr: *const crate::types::BtSubtensorDataSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_219(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_346(
    ptr: *const crate::types::BtSubtensorAdminUtilsCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_347(&raw const (*ptr).value.swap_legacy_authorities, child, sink)
            }?;
            Ok(())
        }
        59 => {
            sink.write_byte(59)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_349(
                    &raw const (*ptr).value.schedule_legacy_grandpa_change.next_authorities,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.schedule_legacy_grandpa_change.in_blocks,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_57(
                    &raw const (*ptr).value.schedule_legacy_grandpa_change.forced,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        138 => {
            sink.write_byte(138)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_352(&raw const (*ptr).value.swap_authorities, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_47(&raw const (*ptr).value.sudo_set_default_take, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.sudo_set_tx_rate_limit, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_serving_rate_limit.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_serving_rate_limit.serving_rate_limit,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_min_difficulty.netuid, child, sink)
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_min_difficulty.min_difficulty,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_max_difficulty.netuid, child, sink)
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_max_difficulty.max_difficulty,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_weights_version_key.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_weights_version_key.weights_version_key,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_weights_set_rate_limit.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_weights_set_rate_limit.weights_set_rate_limit,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_adjustment_interval.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_adjustment_interval.adjustment_interval,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_adjustment_alpha.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_adjustment_alpha.adjustment_alpha,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        13 => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_immunity_period.netuid, child, sink)
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_immunity_period.immunity_period,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        14 => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_min_allowed_weights.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_min_allowed_weights.min_allowed_weights,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        15 => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_max_allowed_uids.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_max_allowed_uids.max_allowed_uids,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        16 => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.sudo_set_kappa.netuid, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.sudo_set_kappa.kappa, child, sink) }?;
            Ok(())
        }
        17 => {
            sink.write_byte(17)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.sudo_set_rho.netuid, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.sudo_set_rho.rho, child, sink) }?;
            Ok(())
        }
        18 => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_activity_cutoff.netuid, child, sink)
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_activity_cutoff.activity_cutoff,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        97 => {
            sink.write_byte(97)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_activity_cutoff_factor.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.sudo_set_activity_cutoff_factor.factor_milli,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        19 => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_network_registration_allowed.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr)
                        .value
                        .sudo_set_network_registration_allowed
                        .registration_allowed,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        20 => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_network_pow_registration_allowed.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr)
                        .value
                        .sudo_set_network_pow_registration_allowed
                        .registration_allowed,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        21 => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_target_registrations_per_interval.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr)
                        .value
                        .sudo_set_target_registrations_per_interval
                        .target_registrations_per_interval,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        22 => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_min_burn.netuid, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.sudo_set_min_burn.min_burn, child, sink)
            }?;
            Ok(())
        }
        23 => {
            sink.write_byte(23)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_max_burn.netuid, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.sudo_set_max_burn.max_burn, child, sink)
            }?;
            Ok(())
        }
        24 => {
            sink.write_byte(24)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_difficulty.netuid, child, sink)
            }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_difficulty.difficulty, child, sink)
            }?;
            Ok(())
        }
        25 => {
            sink.write_byte(25)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_max_allowed_validators.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_max_allowed_validators.max_allowed_validators,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        26 => {
            sink.write_byte(26)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_bonds_moving_average.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_bonds_moving_average.bonds_moving_average,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        60 => {
            sink.write_byte(60)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_bonds_penalty.netuid, child, sink)
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_bonds_penalty.bonds_penalty,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        27 => {
            sink.write_byte(27)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_max_registrations_per_block.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr)
                        .value
                        .sudo_set_max_registrations_per_block
                        .max_registrations_per_block,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        28 => {
            sink.write_byte(28)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_subnet_owner_cut, child, sink)
            }?;
            Ok(())
        }
        29 => {
            sink.write_byte(29)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_network_rate_limit, child, sink)
            }?;
            Ok(())
        }
        30 => {
            sink.write_byte(30)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.sudo_set_tempo.netuid, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.sudo_set_tempo.tempo, child, sink) }?;
            Ok(())
        }
        33 => {
            sink.write_byte(33)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_6(&raw const (*ptr).value.sudo_set_total_issuance, child, sink) }?;
            Ok(())
        }
        35 => {
            sink.write_byte(35)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_network_immunity_period, child, sink)
            }?;
            Ok(())
        }
        36 => {
            sink.write_byte(36)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.sudo_set_network_min_lock_cost, child, sink)
            }?;
            Ok(())
        }
        37 => {
            sink.write_byte(37)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_43(&raw const (*ptr).value.sudo_set_subnet_limit, child, sink) }?;
            Ok(())
        }
        38 => {
            sink.write_byte(38)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_lock_reduction_interval, child, sink)
            }?;
            Ok(())
        }
        39 => {
            sink.write_byte(39)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_rao_recycled.netuid, child, sink)
            }?;
            unsafe {
                encode_type_6(
                    &raw const (*ptr).value.sudo_set_rao_recycled.rao_recycled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        42 => {
            sink.write_byte(42)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_stake_threshold, child, sink)
            }?;
            Ok(())
        }
        43 => {
            sink.write_byte(43)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_nominator_min_required_stake,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        45 => {
            sink.write_byte(45)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_tx_delegate_take_rate_limit,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        46 => {
            sink.write_byte(46)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_47(&raw const (*ptr).value.sudo_set_min_delegate_take, child, sink)
            }?;
            Ok(())
        }
        93 => {
            sink.write_byte(93)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_min_childkey_take_per_subnet.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_47(
                    &raw const (*ptr).value.sudo_set_min_childkey_take_per_subnet.take,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        49 => {
            sink.write_byte(49)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_commit_reveal_weights_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_commit_reveal_weights_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        50 => {
            sink.write_byte(50)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_liquid_alpha_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_liquid_alpha_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        51 => {
            sink.write_byte(51)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_alpha_values.netuid, child, sink)
            }?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_alpha_values.alpha_low, child, sink)
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_alpha_values.alpha_high,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        104 => {
            sink.write_byte(104)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_liquid_alpha_consensus_mode.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_72(
                    &raw const (*ptr).value.sudo_set_liquid_alpha_consensus_mode.mode,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        111 => {
            sink.write_byte(111)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_epoch_consensus.netuid, child, sink)
            }?;
            unsafe {
                encode_type_73(&raw const (*ptr).value.sudo_set_epoch_consensus.mode, child, sink)
            }?;
            Ok(())
        }
        55 => {
            sink.write_byte(55)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.sudo_set_dissolve_network_schedule_duration,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        57 => {
            sink.write_byte(57)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_commit_reveal_weights_interval.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_commit_reveal_weights_interval.interval,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        58 => {
            sink.write_byte(58)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.sudo_set_evm_chain_id, child, sink) }?;
            Ok(())
        }
        139 => {
            sink.write_byte(139)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_34(
                    &raw const (*ptr).value.schedule_grandpa_change.next_authorities,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.schedule_grandpa_change.in_blocks,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_57(&raw const (*ptr).value.schedule_grandpa_change.forced, child, sink)
            }?;
            Ok(())
        }
        61 => {
            sink.write_byte(61)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_toggle_transfer.netuid, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.sudo_set_toggle_transfer.toggle, child, sink)
            }?;
            Ok(())
        }
        80 => {
            sink.write_byte(80)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_recycle_or_burn.netuid, child, sink)
            }?;
            unsafe {
                encode_type_354(
                    &raw const (*ptr).value.sudo_set_recycle_or_burn.recycle_or_burn,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        62 => {
            sink.write_byte(62)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_97(
                    &raw const (*ptr).value.sudo_toggle_evm_precompile.precompile_id,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_toggle_evm_precompile.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        63 => {
            sink.write_byte(63)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_355(&raw const (*ptr).value.sudo_set_subnet_moving_alpha, child, sink)
            }?;
            Ok(())
        }
        65 => {
            sink.write_byte(65)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_ema_price_halving_period.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_ema_price_halving_period.ema_halving,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        68 => {
            sink.write_byte(68)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_alpha_sigmoid_steepness.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_46(
                    &raw const (*ptr).value.sudo_set_alpha_sigmoid_steepness.steepness,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        69 => {
            sink.write_byte(69)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_yuma3_enabled.netuid, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.sudo_set_yuma3_enabled.enabled, child, sink)
            }?;
            Ok(())
        }
        70 => {
            sink.write_byte(70)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_bonds_reset_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_bonds_reset_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        67 => {
            sink.write_byte(67)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_sn_owner_hotkey.netuid, child, sink)
            }?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.sudo_set_sn_owner_hotkey.hotkey, child, sink)
            }?;
            Ok(())
        }
        66 => {
            sink.write_byte(66)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_subtoken_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_subtoken_enabled.subtoken_enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        71 => {
            sink.write_byte(71)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_commit_reveal_version, child, sink)
            }?;
            Ok(())
        }
        72 => {
            sink.write_byte(72)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_owner_immune_neuron_limit.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_owner_immune_neuron_limit.immune_neurons,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        73 => {
            sink.write_byte(73)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.sudo_set_ck_burn, child, sink) }?;
            Ok(())
        }
        74 => {
            sink.write_byte(74)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_admin_freeze_window, child, sink)
            }?;
            Ok(())
        }
        75 => {
            sink.write_byte(75)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_owner_hparam_rate_limit,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        76 => {
            sink.write_byte(76)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_mechanism_count.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.sudo_set_mechanism_count.mechanism_count,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        77 => {
            sink.write_byte(77)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_mechanism_emission_split.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_357(
                    &raw const (*ptr).value.sudo_set_mechanism_emission_split.maybe_split,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        78 => {
            sink.write_byte(78)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_trim_to_max_allowed_uids.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_trim_to_max_allowed_uids.max_n,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        112 => {
            sink.write_byte(112)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_trim_null_uids_batch.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_trim_null_uids_batch.target,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        79 => {
            sink.write_byte(79)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_min_allowed_uids.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_min_allowed_uids.min_allowed_uids,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        81 => {
            sink.write_byte(81)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_358(&raw const (*ptr).value.sudo_set_tao_flow_cutoff, child, sink)
            }?;
            Ok(())
        }
        82 => {
            sink.write_byte(82)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_59(
                    &raw const (*ptr).value.sudo_set_tao_flow_normalization_exponent,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        100 => {
            sink.write_byte(100)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_59(&raw const (*ptr).value.sudo_set_emission_bar_quantile, child, sink)
            }?;
            Ok(())
        }
        102 => {
            sink.write_byte(102)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_emission_bar_rank, child, sink)
            }?;
            Ok(())
        }
        143 => {
            sink.write_byte(143)?;
            let _ = depth;
            Ok(())
        }
        144 => {
            sink.write_byte(144)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_decay_rate, child, sink)
            }?;
            Ok(())
        }
        145 => {
            sink.write_byte(145)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_maturity_rate, child, sink)
            }?;
            Ok(())
        }
        148 => {
            sink.write_byte(148)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_cover_cap_bps, child, sink)
            }?;
            Ok(())
        }
        149 => {
            sink.write_byte(149)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_short_min_hold, child, sink)
            }?;
            Ok(())
        }
        150 => {
            sink.write_byte(150)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_pending_cover_bps, child, sink)
            }?;
            Ok(())
        }
        151 => {
            sink.write_byte(151)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_burn_bonus_bps, child, sink)
            }?;
            Ok(())
        }
        153 => {
            sink.write_byte(153)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_59(&raw const (*ptr).value.sudo_set_flow_gate_temperature, child, sink)
            }?;
            Ok(())
        }
        154 => {
            sink.write_byte(154)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_59(
                    &raw const (*ptr).value.sudo_set_flow_price_maturity_lambda,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        155 => {
            sink.write_byte(155)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.sudo_set_price_gate_enabled, child, sink)
            }?;
            Ok(())
        }
        156 => {
            sink.write_byte(156)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_lock_bonus_bps, child, sink)
            }?;
            Ok(())
        }
        164 => {
            sink.write_byte(164)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_flow_price_liquidity_k, child, sink)
            }?;
            Ok(())
        }
        101 => {
            sink.write_byte(101)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_59(&raw const (*ptr).value.sudo_set_emission_gate_exponent, child, sink)
            }?;
            Ok(())
        }
        83 => {
            sink.write_byte(83)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_tao_flow_smoothing_factor,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        91 => {
            sink.write_byte(91)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.sudo_set_net_tao_flow_enabled, child, sink)
            }?;
            Ok(())
        }
        88 => {
            sink.write_byte(88)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.sudo_set_max_mechanism_count, child, sink)
            }?;
            Ok(())
        }
        84 => {
            sink.write_byte(84)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_min_non_immune_uids.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_min_non_immune_uids.min,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        85 => {
            sink.write_byte(85)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_start_call_delay, child, sink)
            }?;
            Ok(())
        }
        86 => {
            sink.write_byte(86)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.sudo_set_coldkey_swap_announcement_delay,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        87 => {
            sink.write_byte(87)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.sudo_set_coldkey_swap_reannouncement_delay,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        89 => {
            sink.write_byte(89)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_burn_half_life.netuid, child, sink)
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_burn_half_life.burn_half_life,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        90 => {
            sink.write_byte(90)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_burn_increase_mult.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_59(
                    &raw const (*ptr).value.sudo_set_burn_increase_mult.burn_increase_mult,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        92 => {
            sink.write_byte(92)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_owner_cut_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_owner_cut_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        95 => {
            sink.write_byte(95)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_owner_cut_auto_lock_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_owner_cut_auto_lock_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        94 => {
            sink.write_byte(94)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_subnet_emission_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_subnet_emission_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        98 => {
            sink.write_byte(98)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_collateral_lock_share.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_collateral_lock_share.lock_share,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        99 => {
            sink.write_byte(99)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_collateral_drain_ratio.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_59(
                    &raw const (*ptr).value.sudo_set_collateral_drain_ratio.drain_ratio,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        113 => {
            sink.write_byte(113)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.sudo_set_basket_min_trade_tao, child, sink)
            }?;
            Ok(())
        }
        114 => {
            sink.write_byte(114)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_subnet_emission_weights.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_186(
                    &raw const (*ptr).value.sudo_set_subnet_emission_weights.uids,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_74(
                    &raw const (*ptr).value.sudo_set_subnet_emission_weights.values,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        105 => {
            sink.write_byte(105)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_basket_concentration_cap,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        106 => {
            sink.write_byte(106)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.sudo_set_basket_trading_enabled, child, sink)
            }?;
            Ok(())
        }
        107 => {
            sink.write_byte(107)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.sudo_set_basket_trading_frozen.hotkey,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_basket_trading_frozen.frozen,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        108 => {
            sink.write_byte(108)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_basket_daily_turnover_cap,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        109 => {
            sink.write_byte(109)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_basket_liquidity_cap, child, sink)
            }?;
            Ok(())
        }
        110 => {
            sink.write_byte(110)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_basket_claim_dust.row_cap_rao,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_basket_claim_dust.row_bps,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_basket_claim_dust.slice_rao,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_basket_claim_dust.forfeit_cap_rao,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        115 => {
            sink.write_byte(115)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_hashed_accounts_enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        96 => {
            sink.write_byte(96)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.sudo_set_max_epochs_per_block, child, sink)
            }?;
            Ok(())
        }
        116 => {
            sink.write_byte(116)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_81(&raw const (*ptr).value.sudo_set_tao_usd_price_oracle, child, sink)
            }?;
            Ok(())
        }
        117 => {
            sink.write_byte(117)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_subnet_gamma_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_subnet_gamma_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        118 => {
            sink.write_byte(118)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_10(&raw const (*ptr).value.sudo_set_gamma_enabled, child, sink) }?;
            Ok(())
        }
        119 => {
            sink.write_byte(119)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_6(
                    &raw const (*ptr).value.sudo_set_hashed_account_registration_deposit,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        120 => {
            sink.write_byte(120)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_subnet_emission_weights_v2.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_359(
                    &raw const (*ptr).value.sudo_set_subnet_emission_weights_v2.split,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        121 => {
            sink.write_byte(121)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_subnet_gamma_emission_whitelisted.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_subnet_gamma_emission_whitelisted.whitelisted,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        122 => {
            sink.write_byte(122)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_max_timelocked_commits_per_hotkey.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_2(
                    &raw const (*ptr).value.sudo_set_max_timelocked_commits_per_hotkey.max_commits,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        128 => {
            sink.write_byte(128)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_basket_trade_max_slippage_bps,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        129 => {
            sink.write_byte(129)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_basket_trade_refill_blocks,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        130 => {
            sink.write_byte(130)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_98(
                    &raw const (*ptr).value.sudo_set_basket_trade_price_reference,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        123 => {
            sink.write_byte(123)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_commit_burn_enabled.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.sudo_set_commit_burn_enabled.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_2(
                    &raw const (*ptr).value.sudo_set_commit_burn_enabled.channel,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_10(
                    &raw const (*ptr).value.sudo_set_commit_burn_enabled.enabled,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        124 => {
            sink.write_byte(124)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_commit_burn_min.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.sudo_set_commit_burn_min.mecid, child, sink)
            }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.sudo_set_commit_burn_min.channel, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.sudo_set_commit_burn_min.value, child, sink)
            }?;
            Ok(())
        }
        125 => {
            sink.write_byte(125)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.sudo_set_commit_burn_max.netuid, child, sink)
            }?;
            unsafe {
                encode_type_80(&raw const (*ptr).value.sudo_set_commit_burn_max.mecid, child, sink)
            }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.sudo_set_commit_burn_max.channel, child, sink)
            }?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.sudo_set_commit_burn_max.value, child, sink)
            }?;
            Ok(())
        }
        126 => {
            sink.write_byte(126)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_commit_burn_half_life.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.sudo_set_commit_burn_half_life.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_2(
                    &raw const (*ptr).value.sudo_set_commit_burn_half_life.channel,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_43(
                    &raw const (*ptr).value.sudo_set_commit_burn_half_life.value,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        127 => {
            sink.write_byte(127)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.sudo_set_commit_burn_increase_mult.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_80(
                    &raw const (*ptr).value.sudo_set_commit_burn_increase_mult.mecid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_2(
                    &raw const (*ptr).value.sudo_set_commit_burn_increase_mult.channel,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_59(
                    &raw const (*ptr).value.sudo_set_commit_burn_increase_mult.value,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        131 => {
            sink.write_byte(131)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_subnet_emission_weights_rate_limit,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        132 => {
            sink.write_byte(132)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.register_pq_authority.account, child, sink)
            }?;
            unsafe {
                encode_type_36(&raw const (*ptr).value.register_pq_authority.aura, child, sink)
            }?;
            unsafe {
                encode_type_363(&raw const (*ptr).value.register_pq_authority.aura_pop, child, sink)
            }?;
            unsafe {
                encode_type_36(&raw const (*ptr).value.register_pq_authority.grandpa, child, sink)
            }?;
            unsafe {
                encode_type_363(
                    &raw const (*ptr).value.register_pq_authority.grandpa_pop,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        133 => {
            sink.write_byte(133)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_99(
                    &raw const (*ptr).value.activate_pq_consensus.aura_from_slot,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.activate_pq_consensus.grandpa_change_delay,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_364(
                    &raw const (*ptr).value.activate_pq_consensus.expected_authorities,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        134 => {
            sink.write_byte(134)?;
            let _ = depth;
            Ok(())
        }
        135 => {
            sink.write_byte(135)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_99(
                    &raw const (*ptr).value.force_activate_pq_consensus.aura_from_slot,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.force_activate_pq_consensus.grandpa_change_delay,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.force_activate_pq_consensus.median_last_finalized,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_364(
                    &raw const (*ptr).value.force_activate_pq_consensus.expected_authorities,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        136 => {
            sink.write_byte(136)?;
            let _ = depth;
            Ok(())
        }
        137 => {
            sink.write_byte(137)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_36(&raw const (*ptr).value.remove_pq_authority, child, sink) }?;
            Ok(())
        }
        140 => {
            sink.write_byte(140)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_pool_liquidity_tax_bps, child, sink)
            }?;
            Ok(())
        }
        141 => {
            sink.write_byte(141)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.sudo_set_staker_yield_half_life_blocks,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        142 => {
            sink.write_byte(142)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_82(&raw const (*ptr).value.sudo_set_tao_removal_mode, child, sink)
            }?;
            Ok(())
        }
        157 => {
            sink.write_byte(157)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value.sudo_set_weight_fee, child, sink) }?;
            Ok(())
        }
        158 => {
            sink.write_byte(158)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_4(&raw const (*ptr).value.sudo_set_length_fee, child, sink) }?;
            Ok(())
        }
        160 => {
            sink.write_byte(160)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_367(
                    &raw const (*ptr).value.sudo_set_minimum_fee_multiplier,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        161 => {
            sink.write_byte(161)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_43(&raw const (*ptr).value.sudo_set_default_swap_fee_rate, child, sink)
            }?;
            Ok(())
        }
        162 => {
            sink.write_byte(162)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.sudo_set_coldkey_swap_cost, child, sink)
            }?;
            Ok(())
        }
        163 => {
            sink.write_byte(163)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.sudo_set_hotkey_swap_cost, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_347(
    ptr: *const crate::types::BtSubtensorBytes32Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_348(ptr, child, sink) }
}

pub unsafe fn encode_type_348(
    ptr: *const crate::types::BtSubtensorBytes32Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_1(&raw const (*item_ptr).bytes, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_349(
    ptr: *const crate::types::BtSubtensorTupleSpConsensusGrandpaPublicU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_350(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_350(
    ptr: *const crate::types::BtSubtensorTupleSpConsensusGrandpaPublicU64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_351(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_351(
    ptr: *const crate::types::BtSubtensorSpConsensusGrandpaPublic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_1(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_352(
    ptr: *const crate::types::BtSubtensorPqAuthorityIdSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_353(ptr, child, sink) }
}

pub unsafe fn encode_type_353(
    ptr: *const crate::types::BtSubtensorPqAuthorityIdSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_36(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_354(
    ptr: *const crate::types::BtSubtensorRecycleOrBurnEnum,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_355(
    ptr: *const crate::types::BtSubtensorFixedI128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_356(&raw const (*ptr).bits, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_356(
    ptr: *const bittensor_c::scale::I128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    let bytes = unsafe { (&raw const (*ptr).bytes).read_unaligned() };
    sink.write_bytes(&bytes)
}

pub unsafe fn encode_type_357(
    ptr: *const crate::types::BtSubtensorOptU16Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_186(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_358(
    ptr: *const crate::types::BtSubtensorFixedI128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    unsafe { encode_type_355(ptr, depth, sink) }
}

pub unsafe fn encode_type_359(
    ptr: *const crate::types::BtSubtensorTupleEmissionSlotU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_362(ptr, child, sink) }
}

pub unsafe fn encode_type_360(
    ptr: *const crate::types::BtSubtensorTupleEmissionSlotU64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_361(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_361(
    ptr: *const crate::types::BtSubtensorEmissionSlot,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let _ = depth;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let _ = depth;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let _ = depth;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let _ = depth;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let _ = depth;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.gamma, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_362(
    ptr: *const crate::types::BtSubtensorTupleEmissionSlotU64Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_360(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_363(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_364(
    ptr: *const crate::types::BtSubtensorTupleAccountId32PqAuthorityIdPqAuthorityIdSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_366(ptr, child, sink) }
}

pub unsafe fn encode_type_365(
    ptr: *const crate::types::BtSubtensorTupleAccountId32PqAuthorityIdPqAuthorityId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_0(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_36(&raw const (*ptr).field_1, child, sink) }?;
    unsafe { encode_type_36(&raw const (*ptr).field_2, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_366(
    ptr: *const crate::types::BtSubtensorTupleAccountId32PqAuthorityIdPqAuthorityIdSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_365(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_367(
    ptr: *const crate::types::BtSubtensorFixedPointFixedU128,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_9(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_368(
    ptr: *const crate::types::BtSubtensorSafeModeCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let _ = depth;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let _ = depth;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let _ = depth;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let _ = depth;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let _ = depth;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.force_slash_deposit.account, child, sink)
            }?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.force_slash_deposit.block, child, sink)
            }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.release_deposit.account, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.release_deposit.block, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.force_release_deposit.account, child, sink)
            }?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.force_release_deposit.block, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_369(
    ptr: *const crate::types::BtSubtensorEthereumCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_370(&raw const (*ptr).value.transact, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_370(
    ptr: *const crate::types::BtSubtensorTransactionV3,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_371(&raw const (*ptr).value.legacy, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_375(&raw const (*ptr).value.eip2930, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_379(&raw const (*ptr).value.eip1559, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_380(&raw const (*ptr).value.eip7702, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_371(
    ptr: *const crate::types::BtSubtensorLegacyTransaction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_114(&raw const (*ptr).nonce, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).gas_price, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).gas_limit, child, sink) }?;
    unsafe { encode_type_372(&raw const (*ptr).action, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).value, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).input, child, sink) }?;
    unsafe { encode_type_373(&raw const (*ptr).signature, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_372(
    ptr: *const crate::types::BtSubtensorTransactionAction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.call, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let _ = depth;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_373(
    ptr: *const crate::types::BtSubtensorLegacyTransactionSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_374(&raw const (*ptr).v, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).r, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).s, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_374(
    ptr: *const crate::types::BtSubtensorTransactionRecoveryId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_375(
    ptr: *const crate::types::BtSubtensorEip2930Transaction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).chain_id, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).nonce, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).gas_price, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).gas_limit, child, sink) }?;
    unsafe { encode_type_372(&raw const (*ptr).action, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).value, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).input, child, sink) }?;
    unsafe { encode_type_376(&raw const (*ptr).access_list, child, sink) }?;
    unsafe { encode_type_378(&raw const (*ptr).signature, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_376(
    ptr: *const crate::types::BtSubtensorAccessListItemSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_377(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_377(
    ptr: *const crate::types::BtSubtensorAccessListItem,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_55(&raw const (*ptr).address, child, sink) }?;
    unsafe { encode_type_52(&raw const (*ptr).storage_keys, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_378(
    ptr: *const crate::types::BtSubtensorEip2930TransactionSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_10(&raw const (*ptr).odd_y_parity, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).r, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).s, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_379(
    ptr: *const crate::types::BtSubtensorEip1559Transaction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).chain_id, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).nonce, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).max_priority_fee_per_gas, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).max_fee_per_gas, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).gas_limit, child, sink) }?;
    unsafe { encode_type_372(&raw const (*ptr).action, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).value, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).input, child, sink) }?;
    unsafe { encode_type_376(&raw const (*ptr).access_list, child, sink) }?;
    unsafe { encode_type_378(&raw const (*ptr).signature, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_380(
    ptr: *const crate::types::BtSubtensorEip7702Transaction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).chain_id, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).nonce, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).max_priority_fee_per_gas, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).max_fee_per_gas, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).gas_limit, child, sink) }?;
    unsafe { encode_type_372(&raw const (*ptr).destination, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).value, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).data, child, sink) }?;
    unsafe { encode_type_376(&raw const (*ptr).access_list, child, sink) }?;
    unsafe { encode_type_381(&raw const (*ptr).authorization_list, child, sink) }?;
    unsafe { encode_type_378(&raw const (*ptr).signature, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_381(
    ptr: *const crate::types::BtSubtensorAuthorizationListItemSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_382(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_382(
    ptr: *const crate::types::BtSubtensorAuthorizationListItem,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).chain_id, child, sink) }?;
    unsafe { encode_type_55(&raw const (*ptr).address, child, sink) }?;
    unsafe { encode_type_114(&raw const (*ptr).nonce, child, sink) }?;
    unsafe { encode_type_383(&raw const (*ptr).signature, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_383(
    ptr: *const crate::types::BtSubtensorMalleableTransactionSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_10(&raw const (*ptr).odd_y_parity, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).r, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).s, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_384(
    ptr: *const crate::types::BtSubtensorEvmCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.withdraw.address, child, sink) }?;
            unsafe { encode_type_6(&raw const (*ptr).value.withdraw.value, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.call.source, child, sink) }?;
            unsafe { encode_type_55(&raw const (*ptr).value.call.target, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.call.input, child, sink) }?;
            unsafe { encode_type_114(&raw const (*ptr).value.call.value, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.call.gas_limit, child, sink) }?;
            unsafe { encode_type_114(&raw const (*ptr).value.call.max_fee_per_gas, child, sink) }?;
            unsafe {
                encode_type_385(&raw const (*ptr).value.call.max_priority_fee_per_gas, child, sink)
            }?;
            unsafe { encode_type_385(&raw const (*ptr).value.call.nonce, child, sink) }?;
            unsafe { encode_type_386(&raw const (*ptr).value.call.access_list, child, sink) }?;
            unsafe {
                encode_type_381(&raw const (*ptr).value.call.authorization_list, child, sink)
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.create.source, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.create.init, child, sink) }?;
            unsafe { encode_type_114(&raw const (*ptr).value.create.value, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.create.gas_limit, child, sink) }?;
            unsafe {
                encode_type_114(&raw const (*ptr).value.create.max_fee_per_gas, child, sink)
            }?;
            unsafe {
                encode_type_385(
                    &raw const (*ptr).value.create.max_priority_fee_per_gas,
                    child,
                    sink,
                )
            }?;
            unsafe { encode_type_385(&raw const (*ptr).value.create.nonce, child, sink) }?;
            unsafe { encode_type_386(&raw const (*ptr).value.create.access_list, child, sink) }?;
            unsafe {
                encode_type_381(&raw const (*ptr).value.create.authorization_list, child, sink)
            }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.create2.source, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.create2.init, child, sink) }?;
            unsafe { encode_type_14(&raw const (*ptr).value.create2.salt, child, sink) }?;
            unsafe { encode_type_114(&raw const (*ptr).value.create2.value, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.create2.gas_limit, child, sink) }?;
            unsafe {
                encode_type_114(&raw const (*ptr).value.create2.max_fee_per_gas, child, sink)
            }?;
            unsafe {
                encode_type_385(
                    &raw const (*ptr).value.create2.max_priority_fee_per_gas,
                    child,
                    sink,
                )
            }?;
            unsafe { encode_type_385(&raw const (*ptr).value.create2.nonce, child, sink) }?;
            unsafe { encode_type_386(&raw const (*ptr).value.create2.access_list, child, sink) }?;
            unsafe {
                encode_type_381(&raw const (*ptr).value.create2.authorization_list, child, sink)
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_388(&raw const (*ptr).value.set_whitelist, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_10(&raw const (*ptr).value.disable_whitelist, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.deposit.address, child, sink) }?;
            unsafe { encode_type_119(&raw const (*ptr).value.deposit.value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_385(
    ptr: *const crate::types::BtSubtensorOptU256,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_114(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_386(
    ptr: *const crate::types::BtSubtensorTupleH160H256SliceSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_387(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_387(
    ptr: *const crate::types::BtSubtensorTupleH160H256Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_55(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_52(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_388(
    ptr: *const crate::types::BtSubtensorH160Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_55(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_389(
    ptr: *const crate::types::BtSubtensorBaseFeeCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_114(&raw const (*ptr).value.set_base_fee_per_gas, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_116(&raw const (*ptr).value.set_elasticity, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_390(
    ptr: *const crate::types::BtSubtensorDrandCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_391(&raw const (*ptr).value.write_pulse.pulses_payload, child, sink)
            }?;
            unsafe { encode_type_397(&raw const (*ptr).value.write_pulse.signature, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_402(
                    &raw const (*ptr).value.set_beacon_config.config_payload,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_397(&raw const (*ptr).value.set_beacon_config.signature, child, sink)
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.set_oldest_stored_round, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_391(
    ptr: *const crate::types::BtSubtensorPulsesPayload,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).block_number, child, sink) }?;
    unsafe { encode_type_393(&raw const (*ptr).pulses, child, sink) }?;
    unsafe { encode_type_392(&raw const (*ptr).public_, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_392(
    ptr: *const crate::types::BtSubtensorMultiSigner,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.ed25519, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_1(&raw const (*ptr).value.sr25519, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_249(&raw const (*ptr).value.ecdsa, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_393(
    ptr: *const crate::types::BtSubtensorPulseSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_394(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_394(
    ptr: *const crate::types::BtSubtensorPulse,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_7(&raw const (*ptr).round, child, sink) }?;
    unsafe { encode_type_395(&raw const (*ptr).randomness, child, sink) }?;
    unsafe { encode_type_396(&raw const (*ptr).signature, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_395(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_396(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_397(
    ptr: *const crate::types::BtSubtensorOptSubtensorSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_398(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_398(
    ptr: *const crate::types::BtSubtensorSubtensorSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_171(&raw const (*ptr).value.ed25519, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_171(&raw const (*ptr).value.sr25519, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_195(&raw const (*ptr).value.ecdsa, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.pq_ml_dsa65.signer, child, sink) }?;
            unsafe { encode_type_399(&raw const (*ptr).value.pq_ml_dsa65.sig, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_265(&raw const (*ptr).value.p384_rolling.pubkey, child, sink) }?;
            unsafe { encode_type_310(&raw const (*ptr).value.p384_rolling.sig, child, sink) }?;
            unsafe { encode_type_14(&raw const (*ptr).value.p384_rolling.next, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.pq_slh_dsa_shake128_s.signer, child, sink)
            }?;
            unsafe {
                encode_type_363(&raw const (*ptr).value.pq_slh_dsa_shake128_s.sig, child, sink)
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.pq_ml_dsa65_reveal.signer, child, sink)
            }?;
            unsafe {
                encode_type_400(&raw const (*ptr).value.pq_ml_dsa65_reveal.pubkey, child, sink)
            }?;
            unsafe {
                encode_type_399(&raw const (*ptr).value.pq_ml_dsa65_reveal.sig, child, sink)
            }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_265(&raw const (*ptr).value.p384_rolling_transition.pubkey, child, sink)
            }?;
            unsafe {
                encode_type_310(&raw const (*ptr).value.p384_rolling_transition.sig, child, sink)
            }?;
            unsafe {
                encode_type_2(&raw const (*ptr).value.p384_rolling_transition.next_alg, child, sink)
            }?;
            unsafe {
                encode_type_14(
                    &raw const (*ptr).value.p384_rolling_transition.next_hash,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.pq_ml_dsa44.signer, child, sink) }?;
            unsafe { encode_type_401(&raw const (*ptr).value.pq_ml_dsa44.sig, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_399(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_400(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_401(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_402(
    ptr: *const crate::types::BtSubtensorBeaconConfigurationPayload,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).block_number, child, sink) }?;
    unsafe { encode_type_403(&raw const (*ptr).config, child, sink) }?;
    unsafe { encode_type_392(&raw const (*ptr).public_, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_403(
    ptr: *const crate::types::BtSubtensorBeaconConfiguration,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_404(&raw const (*ptr).public_key, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).period, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).genesis_time, child, sink) }?;
    unsafe { encode_type_395(&raw const (*ptr).hash, child, sink) }?;
    unsafe { encode_type_395(&raw const (*ptr).group_hash, child, sink) }?;
    unsafe { encode_type_395(&raw const (*ptr).scheme_id, child, sink) }?;
    unsafe { encode_type_405(&raw const (*ptr).metadata, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_404(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_405(
    ptr: *const crate::types::BtSubtensorMetadata,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_395(&raw const (*ptr).beacon_id, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_406(
    ptr: *const crate::types::BtSubtensorCrowdloanCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_182(&raw const (*ptr).value.create.deposit, child, sink) }?;
            unsafe {
                encode_type_182(&raw const (*ptr).value.create.min_contribution, child, sink)
            }?;
            unsafe { encode_type_182(&raw const (*ptr).value.create.cap, child, sink) }?;
            unsafe { encode_type_143(&raw const (*ptr).value.create.end, child, sink) }?;
            unsafe { encode_type_407(&raw const (*ptr).value.create.call, child, sink) }?;
            unsafe { encode_type_81(&raw const (*ptr).value.create.target_address, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_143(&raw const (*ptr).value.contribute.crowdloan_id, child, sink)
            }?;
            unsafe { encode_type_182(&raw const (*ptr).value.contribute.amount, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_143(&raw const (*ptr).value.withdraw, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_143(&raw const (*ptr).value.finalize, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_143(&raw const (*ptr).value.refund, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_143(&raw const (*ptr).value.dissolve, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_143(
                    &raw const (*ptr).value.update_min_contribution.crowdloan_id,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_182(
                    &raw const (*ptr).value.update_min_contribution.new_min_contribution,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_143(&raw const (*ptr).value.update_end.crowdloan_id, child, sink)
            }?;
            unsafe { encode_type_143(&raw const (*ptr).value.update_end.new_end, child, sink) }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_143(&raw const (*ptr).value.update_cap.crowdloan_id, child, sink)
            }?;
            unsafe { encode_type_182(&raw const (*ptr).value.update_cap.new_cap, child, sink) }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_143(
                    &raw const (*ptr).value.set_max_contribution.crowdloan_id,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_119(
                    &raw const (*ptr).value.set_max_contribution.new_max_contribution,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_407(
    ptr: *const crate::types::BtSubtensorOptRuntimeCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let sub = unsafe { (&raw const (*ptr).value).read_unaligned() };
            let sub_nn = support::admit_child_ptr(sub, sink)?;
            unsafe { encode_type_162(sub_nn.as_ptr().cast_const(), child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_408(
    ptr: *const crate::types::BtSubtensorSubtensorSwapCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.set_fee_rate.netuid, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.set_fee_rate.rate, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_43(&raw const (*ptr).value.set_default_fee_rate, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.clear_fee_rate, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.toggle_user_liquidity.netuid, child, sink)
            }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.toggle_user_liquidity.enable, child, sink)
            }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.add_liquidity.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.add_liquidity.netuid, child, sink) }?;
            unsafe {
                encode_type_409(&raw const (*ptr).value.add_liquidity.tick_low, child, sink)
            }?;
            unsafe {
                encode_type_409(&raw const (*ptr).value.add_liquidity.tick_high, child, sink)
            }?;
            unsafe { encode_type_7(&raw const (*ptr).value.add_liquidity.liquidity, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.remove_liquidity.hotkey, child, sink) }?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.remove_liquidity.netuid, child, sink)
            }?;
            unsafe {
                encode_type_411(&raw const (*ptr).value.remove_liquidity.position_id, child, sink)
            }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.modify_position.hotkey, child, sink) }?;
            unsafe { encode_type_42(&raw const (*ptr).value.modify_position.netuid, child, sink) }?;
            unsafe {
                encode_type_411(&raw const (*ptr).value.modify_position.position_id, child, sink)
            }?;
            unsafe {
                encode_type_412(
                    &raw const (*ptr).value.modify_position.liquidity_delta,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let _ = depth;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_409(
    ptr: *const crate::types::BtSubtensorTickIndex,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_410(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_410(
    ptr: *const i32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&unsafe { ptr.read_unaligned() }.to_le_bytes())
}

pub unsafe fn encode_type_411(
    ptr: *const crate::types::BtSubtensorPositionId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_9(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_412(
    ptr: *const i64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let _ = depth;
    sink.write_bytes(&unsafe { ptr.read_unaligned() }.to_le_bytes())
}

pub unsafe fn encode_type_413(
    ptr: *const crate::types::BtSubtensorContractsCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.call_old_weight.dest, child, sink) }?;
            unsafe { encode_type_182(&raw const (*ptr).value.call_old_weight.value, child, sink) }?;
            unsafe {
                encode_type_13(&raw const (*ptr).value.call_old_weight.gas_limit, child, sink)
            }?;
            unsafe {
                encode_type_414(
                    &raw const (*ptr).value.call_old_weight.storage_deposit_limit,
                    child,
                    sink,
                )
            }?;
            unsafe { encode_type_15(&raw const (*ptr).value.call_old_weight.data, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_182(
                    &raw const (*ptr).value.instantiate_with_code_old_weight.value,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_13(
                    &raw const (*ptr).value.instantiate_with_code_old_weight.gas_limit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_414(
                    &raw const (*ptr).value.instantiate_with_code_old_weight.storage_deposit_limit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_15(
                    &raw const (*ptr).value.instantiate_with_code_old_weight.code,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_15(
                    &raw const (*ptr).value.instantiate_with_code_old_weight.data,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_15(
                    &raw const (*ptr).value.instantiate_with_code_old_weight.salt,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_182(&raw const (*ptr).value.instantiate_old_weight.value, child, sink)
            }?;
            unsafe {
                encode_type_13(
                    &raw const (*ptr).value.instantiate_old_weight.gas_limit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_414(
                    &raw const (*ptr).value.instantiate_old_weight.storage_deposit_limit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_14(
                    &raw const (*ptr).value.instantiate_old_weight.code_hash,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.instantiate_old_weight.data, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.instantiate_old_weight.salt, child, sink)
            }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.upload_code.code, child, sink) }?;
            unsafe {
                encode_type_414(
                    &raw const (*ptr).value.upload_code.storage_deposit_limit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_415(&raw const (*ptr).value.upload_code.determinism, child, sink)
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.remove_code, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.set_code.dest, child, sink) }?;
            unsafe { encode_type_14(&raw const (*ptr).value.set_code.code_hash, child, sink) }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_180(&raw const (*ptr).value.call.dest, child, sink) }?;
            unsafe { encode_type_182(&raw const (*ptr).value.call.value, child, sink) }?;
            unsafe { encode_type_12(&raw const (*ptr).value.call.gas_limit, child, sink) }?;
            unsafe {
                encode_type_414(&raw const (*ptr).value.call.storage_deposit_limit, child, sink)
            }?;
            unsafe { encode_type_15(&raw const (*ptr).value.call.data, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_182(&raw const (*ptr).value.instantiate_with_code.value, child, sink)
            }?;
            unsafe {
                encode_type_12(&raw const (*ptr).value.instantiate_with_code.gas_limit, child, sink)
            }?;
            unsafe {
                encode_type_414(
                    &raw const (*ptr).value.instantiate_with_code.storage_deposit_limit,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.instantiate_with_code.code, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.instantiate_with_code.data, child, sink)
            }?;
            unsafe {
                encode_type_15(&raw const (*ptr).value.instantiate_with_code.salt, child, sink)
            }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_182(&raw const (*ptr).value.instantiate.value, child, sink) }?;
            unsafe { encode_type_12(&raw const (*ptr).value.instantiate.gas_limit, child, sink) }?;
            unsafe {
                encode_type_414(
                    &raw const (*ptr).value.instantiate.storage_deposit_limit,
                    child,
                    sink,
                )
            }?;
            unsafe { encode_type_14(&raw const (*ptr).value.instantiate.code_hash, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.instantiate.data, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.instantiate.salt, child, sink) }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_12(&raw const (*ptr).value.migrate, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_414(
    ptr: *const crate::types::BtSubtensorOptTaoBalance,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_182(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_415(
    ptr: *const crate::types::BtSubtensorDeterminism,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_416(
    ptr: *const crate::types::BtSubtensorShieldCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_417(&raw const (*ptr).value.announce_next_key, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_192(&raw const (*ptr).value.submit_encrypted, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_419(&raw const (*ptr).value.store_encrypted, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.set_max_pending_extrinsics_number,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.set_on_initialize_weight, child, sink)
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.set_stored_extrinsic_lifetime, child, sink)
            }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.set_max_extrinsic_weight, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_417(
    ptr: *const crate::types::BtSubtensorOptBytes,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_418(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_418(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_419(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_420(
    ptr: *const crate::types::BtSubtensorLimitOrdersCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_421(&raw const (*ptr).value.execute_orders.orders, child, sink) }?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.execute_orders.should_fail, child, sink)
            }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.execute_batched_orders.netuid, child, sink)
            }?;
            unsafe {
                encode_type_421(&raw const (*ptr).value.execute_batched_orders.orders, child, sink)
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_423(&raw const (*ptr).value.cancel_order, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_10(&raw const (*ptr).value.set_pallet_status, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.prune_linked_output, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_423(&raw const (*ptr).value.authorize_order, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_421(
    ptr: *const crate::types::BtSubtensorSignedOrderSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_433(ptr, child, sink) }
}

pub unsafe fn encode_type_422(
    ptr: *const crate::types::BtSubtensorSignedOrder,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_423(&raw const (*ptr).order, child, sink) }?;
    unsafe { encode_type_432(&raw const (*ptr).signature, child, sink) }?;
    unsafe { encode_type_202(&raw const (*ptr).partial_fill, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_423(
    ptr: *const crate::types::BtSubtensorLimitOrdersVersionedOrder,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_424(&raw const (*ptr).value.v1, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_429(&raw const (*ptr).value.v2, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.authorized.nonce, child, sink) }?;
            unsafe { encode_type_431(&raw const (*ptr).value.authorized.terms, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_424(
    ptr: *const crate::types::BtSubtensorOrder,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_0(&raw const (*ptr).signer, child, sink) }?;
    unsafe { encode_type_0(&raw const (*ptr).hotkey, child, sink) }?;
    unsafe { encode_type_42(&raw const (*ptr).netuid, child, sink) }?;
    unsafe { encode_type_126(&raw const (*ptr).order_type, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).amount, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).limit_price, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).expiry, child, sink) }?;
    unsafe { encode_type_425(&raw const (*ptr).fee_rate, child, sink) }?;
    unsafe { encode_type_0(&raw const (*ptr).fee_recipient, child, sink) }?;
    unsafe { encode_type_426(&raw const (*ptr).relayer, child, sink) }?;
    unsafe { encode_type_428(&raw const (*ptr).max_slippage, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).chain_id, child, sink) }?;
    unsafe { encode_type_10(&raw const (*ptr).partial_fills_enabled, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_425(
    ptr: *const crate::types::BtSubtensorPerbill,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_4(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_426(
    ptr: *const crate::types::BtSubtensorOptAccountId32Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_427(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_427(
    ptr: *const crate::types::BtSubtensorAccountId32Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_183(ptr, child, sink) }
}

pub unsafe fn encode_type_428(
    ptr: *const crate::types::BtSubtensorOptPerbill,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_425(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_429(
    ptr: *const crate::types::BtSubtensorOrderV2,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_0(&raw const (*ptr).signer, child, sink) }?;
    unsafe { encode_type_0(&raw const (*ptr).hotkey, child, sink) }?;
    unsafe { encode_type_42(&raw const (*ptr).netuid, child, sink) }?;
    unsafe { encode_type_126(&raw const (*ptr).order_type, child, sink) }?;
    unsafe { encode_type_430(&raw const (*ptr).amount, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).limit_price, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).expiry, child, sink) }?;
    unsafe { encode_type_425(&raw const (*ptr).fee_rate, child, sink) }?;
    unsafe { encode_type_0(&raw const (*ptr).fee_recipient, child, sink) }?;
    unsafe { encode_type_426(&raw const (*ptr).relayer, child, sink) }?;
    unsafe { encode_type_428(&raw const (*ptr).max_slippage, child, sink) }?;
    unsafe { encode_type_7(&raw const (*ptr).chain_id, child, sink) }?;
    unsafe { encode_type_10(&raw const (*ptr).partial_fills_enabled, child, sink) }?;
    unsafe { encode_type_10(&raw const (*ptr).has_linked_order, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_430(
    ptr: *const crate::types::BtSubtensorOrderAmount,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_7(&raw const (*ptr).value.fixed, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_14(&raw const (*ptr).value.linked_percentage.provider, child, sink)
            }?;
            unsafe { encode_type_425(&raw const (*ptr).value.linked_percentage.pct, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_431(
    ptr: *const crate::types::BtSubtensorOrderTerms,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_424(&raw const (*ptr).value.v1, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_429(&raw const (*ptr).value.v2, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_432(
    ptr: *const crate::types::BtSubtensorOrderSignature,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_171(&raw const (*ptr).value.ed25519, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_171(&raw const (*ptr).value.sr25519, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_195(&raw const (*ptr).value.ecdsa, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let _ = depth;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_433(
    ptr: *const crate::types::BtSubtensorSignedOrderSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_422(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_434(
    ptr: *const crate::types::BtSubtensorHashedAccountsCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_435(&raw const (*ptr).value.register_, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_435(&raw const (*ptr).value.check_registered, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_438(&raw const (*ptr).value.register_derived, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_438(
                    &raw const (*ptr).value.register_derived_sponsored.descriptor,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.register_derived_sponsored.deposit_payer,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_438(&raw const (*ptr).value.check_derived, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_6(&raw const (*ptr).value.check_registration_deposit, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_435(
    ptr: *const crate::types::BtSubtensorRegistrationDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_436(&raw const (*ptr).value.classical, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_437(&raw const (*ptr).value.ml_dsa65, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_437(&raw const (*ptr).value.falcon, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_436(
    ptr: *const crate::types::BtSubtensorSubtensorHashedDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_2(&raw const (*ptr).version, child, sink) }?;
    unsafe { encode_type_134(&raw const (*ptr).scheme, child, sink) }?;
    unsafe { encode_type_1(&raw const (*ptr).initial_commitment, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_437(
    ptr: *const crate::types::BtSubtensorMldsaDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_2(&raw const (*ptr).version, child, sink) }?;
    unsafe { encode_type_2(&raw const (*ptr).algorithm, child, sink) }?;
    unsafe { encode_type_171(&raw const (*ptr).initial_commitment, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_438(
    ptr: *const crate::types::BtSubtensorDerivedDescriptor,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_43(&raw const (*ptr).value.multisig.threshold, child, sink) }?;
            unsafe { encode_type_439(&raw const (*ptr).value.multisig.signatories, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.derivative.parent, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.derivative.index, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.pure_proxy.spawner, child, sink) }?;
            unsafe { encode_type_395(&raw const (*ptr).value.pure_proxy.proxy_type, child, sink) }?;
            unsafe { encode_type_43(&raw const (*ptr).value.pure_proxy.index, child, sink) }?;
            unsafe { encode_type_4(&raw const (*ptr).value.pure_proxy.height, child, sink) }?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.pure_proxy.extrinsic_index, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_439(
    ptr: *const crate::types::BtSubtensorAccountId32Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_183(ptr, child, sink) }
}

pub unsafe fn encode_type_440(
    ptr: *const crate::types::BtSubtensorPqKeysCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.migrate_with_proof.address, child, sink)
            }?;
            unsafe {
                encode_type_436(&raw const (*ptr).value.migrate_with_proof.descriptor, child, sink)
            }?;
            unsafe {
                encode_type_441(&raw const (*ptr).value.migrate_with_proof.proof, child, sink)
            }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_131(&raw const (*ptr).value.bind_with_ec_signature.scheme, child, sink)
            }?;
            unsafe {
                encode_type_400(
                    &raw const (*ptr).value.bind_with_ec_signature.pq_public,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_363(
                    &raw const (*ptr).value.bind_with_ec_signature.pq_signature,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.migrate_with_seed_proof.address, child, sink)
            }?;
            unsafe {
                encode_type_442(
                    &raw const (*ptr).value.migrate_with_seed_proof.statement,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_436(
                    &raw const (*ptr).value.migrate_with_seed_proof.descriptor,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_441(&raw const (*ptr).value.migrate_with_seed_proof.proof, child, sink)
            }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_55(&raw const (*ptr).value.migrate_h160_with_proof.address, child, sink)
            }?;
            unsafe {
                encode_type_436(
                    &raw const (*ptr).value.migrate_h160_with_proof.descriptor,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_441(&raw const (*ptr).value.migrate_h160_with_proof.proof, child, sink)
            }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.migrate_with_commitment.address, child, sink)
            }?;
            unsafe {
                encode_type_132(
                    &raw const (*ptr).value.migrate_with_commitment.commitment,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_441(&raw const (*ptr).value.migrate_with_commitment.proof, child, sink)
            }?;
            Ok(())
        }
        8 => {
            sink.write_byte(8)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_132(&raw const (*ptr).value.bind_with_commitment, child, sink) }?;
            Ok(())
        }
        9 => {
            sink.write_byte(9)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.migrate_with_seed_commitment.address,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_442(
                    &raw const (*ptr).value.migrate_with_seed_commitment.statement,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_132(
                    &raw const (*ptr).value.migrate_with_seed_commitment.commitment,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_441(
                    &raw const (*ptr).value.migrate_with_seed_commitment.proof,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        10 => {
            sink.write_byte(10)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_55(
                    &raw const (*ptr).value.migrate_h160_with_commitment.address,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_132(
                    &raw const (*ptr).value.migrate_h160_with_commitment.commitment,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_441(
                    &raw const (*ptr).value.migrate_h160_with_commitment.proof,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        11 => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_55(
                    &raw const (*ptr).value.bind_h160_with_commitment.address,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_132(
                    &raw const (*ptr).value.bind_h160_with_commitment.commitment,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_195(
                    &raw const (*ptr).value.bind_h160_with_commitment.eth_signature,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_10(&raw const (*ptr).value.set_ec_frozen, child, sink) }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_55(
                    &raw const (*ptr).value.bind_h160_with_ec_signature.address,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_131(
                    &raw const (*ptr).value.bind_h160_with_ec_signature.scheme,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_400(
                    &raw const (*ptr).value.bind_h160_with_ec_signature.pq_public,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_195(
                    &raw const (*ptr).value.bind_h160_with_ec_signature.eth_signature,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_399(
                    &raw const (*ptr).value.bind_h160_with_ec_signature.pq_signature,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.evm_call.source, child, sink) }?;
            unsafe { encode_type_55(&raw const (*ptr).value.evm_call.target, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.evm_call.input, child, sink) }?;
            unsafe { encode_type_114(&raw const (*ptr).value.evm_call.value, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.evm_call.gas_limit, child, sink) }?;
            unsafe {
                encode_type_114(&raw const (*ptr).value.evm_call.max_fee_per_gas, child, sink)
            }?;
            unsafe {
                encode_type_385(
                    &raw const (*ptr).value.evm_call.max_priority_fee_per_gas,
                    child,
                    sink,
                )
            }?;
            unsafe { encode_type_386(&raw const (*ptr).value.evm_call.access_list, child, sink) }?;
            Ok(())
        }
        12 => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.evm_create.source, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.evm_create.init, child, sink) }?;
            unsafe { encode_type_114(&raw const (*ptr).value.evm_create.value, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.evm_create.gas_limit, child, sink) }?;
            unsafe {
                encode_type_114(&raw const (*ptr).value.evm_create.max_fee_per_gas, child, sink)
            }?;
            unsafe {
                encode_type_385(
                    &raw const (*ptr).value.evm_create.max_priority_fee_per_gas,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_386(&raw const (*ptr).value.evm_create.access_list, child, sink)
            }?;
            Ok(())
        }
        13 => {
            sink.write_byte(13)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.evm_create2.source, child, sink) }?;
            unsafe { encode_type_15(&raw const (*ptr).value.evm_create2.init, child, sink) }?;
            unsafe { encode_type_14(&raw const (*ptr).value.evm_create2.salt, child, sink) }?;
            unsafe { encode_type_114(&raw const (*ptr).value.evm_create2.value, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.evm_create2.gas_limit, child, sink) }?;
            unsafe {
                encode_type_114(&raw const (*ptr).value.evm_create2.max_fee_per_gas, child, sink)
            }?;
            unsafe {
                encode_type_385(
                    &raw const (*ptr).value.evm_create2.max_priority_fee_per_gas,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_386(&raw const (*ptr).value.evm_create2.access_list, child, sink)
            }?;
            Ok(())
        }
        14 => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_443(&raw const (*ptr).value.governance_recover.target, child, sink)
            }?;
            unsafe {
                encode_type_131(&raw const (*ptr).value.governance_recover.scheme, child, sink)
            }?;
            unsafe {
                encode_type_400(&raw const (*ptr).value.governance_recover.pq_public, child, sink)
            }?;
            Ok(())
        }
        15 => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_131(&raw const (*ptr).value.bind_sudo_pq_key.scheme, child, sink)
            }?;
            unsafe {
                encode_type_400(&raw const (*ptr).value.bind_sudo_pq_key.pq_public, child, sink)
            }?;
            unsafe {
                encode_type_363(&raw const (*ptr).value.bind_sudo_pq_key.pq_signature, child, sink)
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_441(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_442(
    ptr: *const crate::types::BtSubtensorSeedStatement,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_443(
    ptr: *const crate::types::BtSubtensorRecoveryTarget,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.native, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_55(&raw const (*ptr).value.h160, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_444(
    ptr: *const crate::types::BtSubtensorLendingCall,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.open_short.netuid, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.open_short.q, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.open_short.collateral, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.open_short.min_tao_out, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.close_short.netuid, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.close_short.max_tao_in, child, sink) }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.open_long.netuid, child, sink) }?;
            unsafe { encode_type_7(&raw const (*ptr).value.open_long.lifted_tao, child, sink) }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.open_long.collateral_alpha, child, sink)
            }?;
            unsafe { encode_type_0(&raw const (*ptr).value.open_long.hotkey, child, sink) }?;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.close_long, child, sink) }?;
            Ok(())
        }
        10 => {
            sink.write_byte(10)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.set_is_shorting_enabled, child, sink)
            }?;
            Ok(())
        }
        11 => {
            sink.write_byte(11)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_136(&raw const (*ptr).value.set_short_params, child, sink) }?;
            Ok(())
        }
        12 => {
            sink.write_byte(12)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_137(&raw const (*ptr).value.set_lending_params, child, sink) }?;
            Ok(())
        }
        14 => {
            sink.write_byte(14)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_10(&raw const (*ptr).value.set_is_longing_enabled, child, sink) }?;
            Ok(())
        }
        15 => {
            sink.write_byte(15)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_138(&raw const (*ptr).value.set_long_params, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.open_buy_long.netuid, child, sink) }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.open_buy_long.lifted_tao, child, sink)
            }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.open_buy_long.collateral_alpha, child, sink)
            }?;
            unsafe { encode_type_0(&raw const (*ptr).value.open_buy_long.hotkey, child, sink) }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.open_buy_long.min_alpha_out, child, sink)
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.close_buy_long, child, sink) }?;
            Ok(())
        }
        22 => {
            sink.write_byte(22)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.close_buy_long_v2.netuid, child, sink)
            }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.close_buy_long_v2.max_tao_in, child, sink)
            }?;
            Ok(())
        }
        16 => {
            sink.write_byte(16)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_10(&raw const (*ptr).value.set_is_buy_longing_enabled, child, sink)
            }?;
            Ok(())
        }
        17 => {
            sink.write_byte(17)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_139(&raw const (*ptr).value.set_short_funding, child, sink) }?;
            Ok(())
        }
        21 => {
            sink.write_byte(21)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(&raw const (*ptr).value.set_max_positions_per_holder, child, sink)
            }?;
            Ok(())
        }
        18 => {
            sink.write_byte(18)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.set_short_yield_per_root_proportion,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        19 => {
            sink.write_byte(19)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_4(
                    &raw const (*ptr).value.set_long_yield_per_root_proportion,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        20 => {
            sink.write_byte(20)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(
                    &raw const (*ptr).value.open_short_with_root_stake.netuid,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(&raw const (*ptr).value.open_short_with_root_stake.q, child, sink)
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.open_short_with_root_stake.collateral,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_7(
                    &raw const (*ptr).value.open_short_with_root_stake.min_tao_out,
                    child,
                    sink,
                )
            }?;
            unsafe {
                encode_type_0(
                    &raw const (*ptr).value.open_short_with_root_stake.hotkey,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_446(
    ptr: *const crate::types::BtSubtensorSpRuntimeBlock,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_447(&raw const (*ptr).header, child, sink) }?;
    unsafe { encode_type_470(&raw const (*ptr).extrinsics, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_447(
    ptr: *const crate::types::BtSubtensorSpRuntimeHeader,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_14(&raw const (*ptr).parent_hash, child, sink) }?;
    unsafe { encode_type_143(&raw const (*ptr).number, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).state_root, child, sink) }?;
    unsafe { encode_type_14(&raw const (*ptr).extrinsics_root, child, sink) }?;
    unsafe { encode_type_16(&raw const (*ptr).digest, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_448(
    ptr: *const crate::types::BtSubtensorFpSelfContainedUncheckedExtrinsic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_469(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_456(
    ptr: *const bittensor_c::runtime::mortality::RuntimeOptionalEra,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    let (period, phase) = if present == 1 {
        unsafe {
            (
                (&raw const (*ptr).value.period).read_unaligned(),
                (&raw const (*ptr).value.phase).read_unaligned(),
            )
        }
    } else {
        (0, 0)
    };
    support::encode_era(present, period, phase, depth, sink)
}

pub unsafe fn encode_type_468(
    ptr: *const crate::types::BtSubtensorMode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_469(
    ptr: *const crate::types::BtSubtensorSpRuntimeUncheckedExtrinsic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_470(
    ptr: *const crate::types::BtSubtensorFpSelfContainedUncheckedExtrinsicSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_448(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_499(
    ptr: *const crate::types::BtSubtensorTupleAccountId32NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_0(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_42(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_516(
    ptr: *const crate::types::BtSubtensorOptBytes,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_523(
    ptr: *const crate::types::BtSubtensorRateLimitKey,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.set_sn_owner_hotkey, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_42(&raw const (*ptr).value.owner_hyperparam_update.field_0, child, sink)
            }?;
            unsafe {
                encode_type_524(
                    &raw const (*ptr).value.owner_hyperparam_update.field_1,
                    child,
                    sink,
                )
            }?;
            Ok(())
        }
        2 => {
            sink.write_byte(2)?;
            let _ = depth;
            Ok(())
        }
        3 => {
            sink.write_byte(3)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_0(&raw const (*ptr).value.last_tx_block, child, sink) }?;
            Ok(())
        }
        4 => {
            sink.write_byte(4)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.last_tx_block_child_key_take, child, sink)
            }?;
            Ok(())
        }
        5 => {
            sink.write_byte(5)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe {
                encode_type_0(&raw const (*ptr).value.last_tx_block_delegate_take, child, sink)
            }?;
            Ok(())
        }
        6 => {
            sink.write_byte(6)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.add_stake_burn, child, sink) }?;
            Ok(())
        }
        7 => {
            sink.write_byte(7)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_42(&raw const (*ptr).value.subnet_owner_remark, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_524(
    ptr: *const crate::types::BtSubtensorHyperparameter,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19
        | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 36
        | 37 | 38 | 39 | 40 | 41 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_582(
    ptr: *const crate::types::BtSubtensorTupleNetUidMechId,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_42(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_80(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_605(
    ptr: *const crate::types::BtSubtensorTupleH256U32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_14(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_4(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_612(
    ptr: *const bittensor_c::slice::Slice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(ptr, child, sink) }
}

pub unsafe fn encode_type_635(
    ptr: *const crate::types::BtSubtensorTupleNetUidStorageIndexU8,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_45(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_2(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_728(
    ptr: *const crate::types::BtSubtensorSide,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_733(
    ptr: *const crate::types::BtSubtensorLane,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_734(
    ptr: *const crate::types::BtSubtensorTupleSideNetUidAccountId32,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_728(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_42(&raw const (*ptr).field_1, child, sink) }?;
    unsafe { encode_type_0(&raw const (*ptr).field_2, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_746(
    ptr: *const crate::types::BtSubtensorInherentData,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_747(&raw const (*ptr).data, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_747(
    ptr: *const crate::types::BtSubtensorTupleBytes8BytesSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_748(ptr, child, sink) }
}

pub unsafe fn encode_type_748(
    ptr: *const crate::types::BtSubtensorTupleBytes8BytesSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let len = unsafe { (&raw const (*ptr).len).read_unaligned() };
    let data = unsafe { (&raw const (*ptr).ptr).read_unaligned() };
    let (count, base) = support::admit_slice_ptr(data, len, sink)?;
    sink.write_compact(u128::from(count))?;
    if count > 0 {
        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        for index in 0..len {
            let item_ptr = unsafe { base.add(index) };
            unsafe { encode_type_749(item_ptr, child, sink) }?;
        }
    }
    Ok(())
}

pub unsafe fn encode_type_749(
    ptr: *const crate::types::BtSubtensorTupleBytes8Bytes,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_160(&raw const (*ptr).field_0, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).field_1, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_752(
    ptr: *const crate::types::BtSubtensorOptStr,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_108(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_754(
    ptr: *const crate::types::BtSubtensorTransactionSource,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let tag = unsafe { ptr.read_unaligned() };
    let _ = depth;
    match tag {
        0 | 1 | 2 => sink.write_byte(tag),
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_766(
    ptr: *const crate::types::BtSubtensorOpaqueValue,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_774(
    ptr: *const crate::types::BtSubtensorOptTupleH160H256SliceSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_386(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_775(
    ptr: *const crate::types::BtSubtensorOptAuthorizationListItemSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_381(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_796(
    ptr: *const crate::types::BtSubtensorCode,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let kind = unsafe { (&raw const (*ptr).kind).read_unaligned() };
    match kind {
        0 => {
            sink.write_byte(0)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_15(&raw const (*ptr).value.upload, child, sink) }?;
            Ok(())
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_14(&raw const (*ptr).value.existing, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_902(
    ptr: *const crate::types::BtSubtensorOptNetUidSlice,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_198(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_910(
    ptr: *const crate::types::BtSubtensorOptTupleAccountId32NetUid,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let present = unsafe { (&raw const (*ptr).present).read_unaligned() };
    match present {
        0 => {
            let _ = depth;
            sink.write_byte(0)
        }
        1 => {
            sink.write_byte(1)?;
            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            unsafe { encode_type_499(&raw const (*ptr).value, child, sink) }?;
            Ok(())
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

pub unsafe fn encode_type_956(
    ptr: *const crate::types::BtSubtensorSpConsensusBabePublic,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_1(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_961(
    ptr: *const crate::types::BtSubtensorOpaqueKeyOwnershipProof,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_15(&raw const (*ptr).value, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_962(
    ptr: *const crate::types::BtSubtensorSpConsensusSlotsEquivocationProof,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_956(&raw const (*ptr).offender, child, sink) }?;
    unsafe { encode_type_99(&raw const (*ptr).slot, child, sink) }?;
    unsafe { encode_type_447(&raw const (*ptr).first_header, child, sink) }?;
    unsafe { encode_type_447(&raw const (*ptr).second_header, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}

pub unsafe fn encode_type_991(
    ptr: *const crate::types::BtSubtensorShieldedTransaction,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
    unsafe { encode_type_234(&raw const (*ptr).key_hash, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).kem_ct, child, sink) }?;
    unsafe { encode_type_15(&raw const (*ptr).aead_ct, child, sink) }?;
    unsafe { encode_type_241(&raw const (*ptr).nonce, child, sink) }?;
    let _ = (ptr, child, sink);
    Ok(())
}
