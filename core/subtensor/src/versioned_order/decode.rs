//! The fields of a `VersionedOrder`, each read from its encoding and checked against the type
//! Subtensor declares for it.

use bittensor_crypto::hash;
use bittensor_metadata::cursor::{Node, Shape, ValueCursor};
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::proof::verify::LeafView;
use bittensor_metadata::registry::field::Field;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::schema::{self, SchemaError};
use bittensor_scale::compact;

use crate::versioned_order::{self, Amount, Fields, OrderError, OrderType};

/// The largest `Perbill`, one whole.
const MAX_PERBILL: u32 = 1_000_000_000;

/// Most relayers an order names.
const MAX_RELAYERS: usize = 10;

/// Fields of a V1 order; a V2 order adds `has_linked_order`.
const V1_FIELDS: usize = 13;

/// Fields of a V2 order.
const V2_FIELDS: usize = 14;

/// Levels from a V1 or V2 root to the `Order` or `OrderV2` composite.
const ORDER_DEPTH: u8 = 1;

/// Levels from an `Authorized` root to the inner `Order` or `OrderV2` composite: the
/// `VersionedOrder::Authorized` variant, the `OrderTerms` variant, then the order composite.
const AUTHORIZED_ORDER_DEPTH: u8 = 2;

/// Variant index of `VersionedOrder::Authorized`.
const AUTHORIZED_VARIANT: u8 = 2;

/// Fields of `VersionedOrder::Authorized`: `nonce` and `terms`.
const AUTHORIZED_FIELDS: usize = 2;

/// Elements of the byte array an `AccountId32` holds.
const ACCOUNT_ARRAY_LEN: u32 = 32;

/// Bytes of a `Perbill`.
const PERBILL_BYTES: usize = size_of::<u32>();

/// Bytes of a fixed amount: the variant and the `u64`.
const FIXED_AMOUNT_BYTES: usize = 1 + size_of::<u64>();

/// Bytes of a linked amount: the variant, the provider and the `Perbill`.
const LINKED_AMOUNT_BYTES: usize = 1 + hash::BLAKE2_256_BYTES + PERBILL_BYTES;

/// Bytes of a present `Option<Perbill>`.
const SOME_PERBILL_BYTES: usize = 1 + PERBILL_BYTES;

/// The order fields in order; V1 has all but the last.
const EXPECTED_FIELDS: [&[u8]; V2_FIELDS] = [
    b"signer",
    b"hotkey",
    b"netuid",
    b"order_type",
    b"amount",
    b"limit_price",
    b"expiry",
    b"fee_rate",
    b"fee_recipient",
    b"relayer",
    b"max_slippage",
    b"chain_id",
    b"partial_fills_enabled",
    b"has_linked_order",
];

/// The version of an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Version {
    /// `VersionedOrder::V1`, an `Order`.
    V1,
    /// `VersionedOrder::V2`, an `OrderV2`.
    V2,
}

/// What an order field is in its encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FieldBytes<'bytes> {
    /// The field's type.
    type_id: TypeId,
    /// The field's encoding.
    encoded: &'bytes [u8],
}

/// The decoded nonce, inner `OrderTerms` byte offset, and inner fields of a
/// `VersionedOrder::Authorized`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AuthorizedFields<'bytes> {
    /// The authorization nonce.
    pub nonce: u64,
    /// Byte offset where the inner `OrderTerms` encoding starts.
    pub terms_start: usize,
    /// The inner order fields.
    pub fields: Fields<'bytes>,
}

/// Reads the fields of a `VersionedOrder::V1` or `VersionedOrder::V2` in `encoded` under `view`,
/// each checked against Subtensor's type. Rejects `VersionedOrder::Authorized`.
// reason: keeps `ValueCursor` and field offset arrays out of `versioned_order_init`'s stack frame,
// saving 700 B peak stack on Cortex-M33.
#[inline(never)]
pub(crate) fn fields<'bytes>(
    view: &LeafView<'_>,
    root_type_id: TypeId,
    encoded: &'bytes [u8],
) -> Result<Fields<'bytes>, OrderError> {
    let mut cursor = ValueCursor::new(view, root_type_id, encoded);
    let Some(root) = cursor.next_node().map_err(OrderError::Cursor)? else {
        return Err(OrderError::Malformed);
    };
    order_body(view, &mut cursor, encoded, &root, ORDER_DEPTH)
}

/// Reads a `VersionedOrder::Authorized` in `encoded` under `view`, checking its nonce,
/// `OrderTerms` path, and inner V1 or V2 order fields against Subtensor's types.
pub(crate) fn authorized<'bytes>(
    view: &LeafView<'_>,
    root_type_id: TypeId,
    encoded: &'bytes [u8],
) -> Result<AuthorizedFields<'bytes>, OrderError> {
    let mut cursor = ValueCursor::new(view, root_type_id, encoded);
    let Some(root) = cursor.next_node().map_err(OrderError::Cursor)? else {
        return Err(OrderError::Malformed);
    };
    match root.value {
        Shape::Variant(AUTHORIZED_VARIANT) => {}
        Shape::Variant(_) => return Err(OrderError::UnsupportedVariant),
        Shape::Composite
        | Shape::Sequence
        | Shape::Array
        | Shape::Tuple
        | Shape::Primitive(_)
        | Shape::Compact(_)
        | Shape::BitSequence(_) => return Err(OrderError::MetadataMismatch),
    }
    if root.child_count != AUTHORIZED_FIELDS || root.variant_name != Some(b"Authorized") {
        return Err(OrderError::MetadataMismatch);
    }
    let Some(nonce_node) = cursor.next_node().map_err(OrderError::Cursor)? else {
        return Err(OrderError::Malformed);
    };
    if nonce_node.depth != ORDER_DEPTH || nonce_node.field_name != Some(b"nonce") {
        return Err(OrderError::MetadataMismatch);
    }
    schema::require_primitive(view, nonce_node.type_id, Primitive::U64)
        .map_err(OrderError::Schema)?;
    let nonce_bytes = nonce_node.encoded.as_array().ok_or(OrderError::MetadataMismatch)?;
    let nonce = u64::from_le_bytes(*nonce_bytes);
    let _: bool = cursor.skip().map_err(OrderError::Cursor)?;

    let Some(terms_node) = cursor.next_node().map_err(OrderError::Cursor)? else {
        return Err(OrderError::Malformed);
    };
    if terms_node.depth != ORDER_DEPTH || terms_node.field_name != Some(b"terms") {
        return Err(OrderError::MetadataMismatch);
    }
    schema::require_path(view, terms_node.type_id, &[b"pallet_limit_orders", b"OrderTerms"])
        .map_err(OrderError::Schema)?;
    let terms_start = offset_of(encoded, &terms_node);
    let fields = order_body(view, &mut cursor, encoded, &terms_node, AUTHORIZED_ORDER_DEPTH)?;
    Ok(AuthorizedFields { nonce, terms_start, fields })
}

/// Reads the V1 or V2 `Order`/`OrderV2` body beneath `version_node` at `order_depth`.
fn order_body<'cursor, 'bytes>(
    view: &LeafView<'cursor>,
    cursor: &mut ValueCursor<'cursor, LeafView<'cursor>>,
    encoded: &'bytes [u8],
    version_node: &Node<'_>,
    order_depth: u8,
) -> Result<Fields<'bytes>, OrderError> {
    let (version, version_name): (Version, &[u8]) = match version_node.value {
        Shape::Variant(0) => (Version::V1, b"V1"),
        Shape::Variant(1) => (Version::V2, b"V2"),
        Shape::Variant(_) => return Err(OrderError::UnsupportedVariant),
        Shape::Composite
        | Shape::Sequence
        | Shape::Array
        | Shape::Tuple
        | Shape::Primitive(_)
        | Shape::Compact(_)
        | Shape::BitSequence(_) => return Err(OrderError::MetadataMismatch),
    };
    if version_node.child_count != 1 || version_node.variant_name != Some(version_name) {
        return Err(OrderError::MetadataMismatch);
    }
    let Some(order) = cursor.next_node().map_err(OrderError::Cursor)? else {
        return Err(OrderError::Malformed);
    };
    if order.depth != order_depth || order.field_name.is_some() || order.value != Shape::Composite {
        return Err(OrderError::MetadataMismatch);
    }
    let (order_path, expected): (&[&[u8]], usize) = match version {
        Version::V1 => (&[b"pallet_limit_orders", b"Order"], V1_FIELDS),
        Version::V2 => (&[b"pallet_limit_orders", b"v2", b"OrderV2"], V2_FIELDS),
    };
    schema::require_path(view, order.type_id, order_path).map_err(OrderError::Schema)?;
    let field_depth = order_depth.checked_add(1).ok_or(OrderError::MetadataMismatch)?;
    let mut starts = [(TypeId::new(0), 0_usize); V2_FIELDS];
    let mut count: usize = 0;
    // Bound: each pass consumes one value node from `cursor` until the order ends.
    while let Some(node) = cursor.next_node().map_err(OrderError::Cursor)? {
        if node.depth != field_depth {
            continue;
        }
        if count == expected {
            return Err(OrderError::MetadataMismatch);
        }
        let (Some(&wanted), Some(slot)) = (EXPECTED_FIELDS.get(count), starts.get_mut(count))
        else {
            return Err(OrderError::MetadataMismatch);
        };
        if node.field_name != Some(wanted) {
            return Err(OrderError::MetadataMismatch);
        }
        *slot = (node.type_id, offset_of(encoded, &node));
        count = count.saturating_add(1);
        let _: bool = cursor.skip().map_err(OrderError::Cursor)?;
    }
    if count != expected {
        return Err(OrderError::MetadataMismatch);
    }
    read(view, encoded, &starts, version)
}

/// Cuts field `index` of the first `count` fields from its start to the next field's start, or to
/// the end of `encoded` for the last field.
fn field_at<'bytes>(
    encoded: &'bytes [u8],
    starts: &[(TypeId, usize); V2_FIELDS],
    count: usize,
    index: usize,
) -> Result<FieldBytes<'bytes>, OrderError> {
    let &(type_id, start) = starts.get(index).ok_or(OrderError::Malformed)?;
    let next = index.saturating_add(1);
    let end =
        if next < count { starts.get(next).ok_or(OrderError::Malformed)?.1 } else { encoded.len() };
    let bytes = encoded.get(start..end).ok_or(OrderError::Malformed)?;
    Ok(FieldBytes { type_id, encoded: bytes })
}

/// Reads and checks each field, in Subtensor's order.
fn read<'bytes>(
    view: &LeafView<'_>,
    encoded: &'bytes [u8],
    starts: &[(TypeId, usize); V2_FIELDS],
    version: Version,
) -> Result<Fields<'bytes>, OrderError> {
    let count = match version {
        Version::V1 => V1_FIELDS,
        Version::V2 => V2_FIELDS,
    };
    let signer = field_at(encoded, starts, count, 0)?;
    let signer_bytes = account_id(view, &signer, None)?;
    let hotkey = field_at(encoded, starts, count, 1)?;
    let hotkey_bytes = account_id(view, &hotkey, Some(signer.type_id))?;
    let netuid_value = net_uid(view, &field_at(encoded, starts, count, 2)?)?;
    let order_type_value = order_type_of(view, &field_at(encoded, starts, count, 3)?)?;
    let amount = field_at(encoded, starts, count, 4)?;
    let amount_value = match version {
        Version::V1 => Amount::Fixed(u64_value(view, &amount, None)?),
        Version::V2 => order_amount(view, &amount)?,
    };
    let limit_price = field_at(encoded, starts, count, 5)?;
    let price_match = match version {
        Version::V1 => Some(amount.type_id),
        Version::V2 => None,
    };
    let limit_price_value = u64_value(view, &limit_price, price_match)?;
    let expiry_value =
        u64_value(view, &field_at(encoded, starts, count, 6)?, Some(limit_price.type_id))?;
    let fee_rate = field_at(encoded, starts, count, 7)?;
    let fee_rate_value = perbill(view, &fee_rate)?;
    let fee_recipient_bytes =
        account_id(view, &field_at(encoded, starts, count, 8)?, Some(signer.type_id))?;
    let relayers = relayers_of(view, &field_at(encoded, starts, count, 9)?, signer.type_id)?;
    let slippage =
        optional_perbill(view, &field_at(encoded, starts, count, 10)?, fee_rate.type_id)?;
    let chain = u64_value(view, &field_at(encoded, starts, count, 11)?, Some(limit_price.type_id))?;
    let partial_fills = field_at(encoded, starts, count, 12)?;
    let partial = boolean(view, &partial_fills, None)?;
    let linked = match version {
        Version::V1 => None,
        Version::V2 => {
            let linked_field = field_at(encoded, starts, count, 13)?;
            Some(boolean(view, &linked_field, Some(partial_fills.type_id))?)
        }
    };
    Ok(Fields {
        signer: signer_bytes,
        hotkey: hotkey_bytes,
        netuid: netuid_value,
        order_type: order_type_value,
        amount: amount_value,
        limit_price: limit_price_value,
        expiry: expiry_value,
        fee_rate: fee_rate_value,
        fee_recipient: fee_recipient_bytes,
        relayers,
        max_slippage: slippage,
        chain_id: chain,
        partial_fills: partial,
        has_linked_order: linked,
    })
}

/// Reads an `AccountId32`, checking its type unless it is `checked`, a type already checked.
fn account_id<'bytes>(
    view: &LeafView<'_>,
    node: &FieldBytes<'bytes>,
    checked: Option<TypeId>,
) -> Result<&'bytes [u8; versioned_order::ACCOUNT_BYTES], OrderError> {
    if checked != Some(node.type_id) {
        require_account_id(view, node.type_id)?;
    }
    node.encoded.as_array().ok_or(OrderError::MetadataMismatch)
}

/// Reads a `NetUid`.
fn net_uid(view: &LeafView<'_>, node: &FieldBytes<'_>) -> Result<u16, OrderError> {
    schema::require_path(view, node.type_id, &[b"subtensor_runtime_common", b"NetUid"])
        .map_err(OrderError::Schema)?;
    let inner =
        schema::require_single_unnamed_field(view, node.type_id).map_err(OrderError::Schema)?;
    schema::require_primitive(view, inner, Primitive::U16).map_err(OrderError::Schema)?;
    let bytes = node.encoded.as_array().ok_or(OrderError::MetadataMismatch)?;
    Ok(u16::from_le_bytes(*bytes))
}

/// Reads an `OrderType`.
fn order_type_of(view: &LeafView<'_>, node: &FieldBytes<'_>) -> Result<OrderType, OrderError> {
    schema::require_path(view, node.type_id, &[b"pallet_limit_orders", b"OrderType"])
        .map_err(OrderError::Schema)?;
    let &[byte] = node.encoded else { return Err(OrderError::MetadataMismatch) };
    let order_type = OrderType::try_from_byte(byte).ok_or(OrderError::MetadataMismatch)?;
    let TypeDef::Variant(variants) = view.resolve(node.type_id).map_err(queried)?.type_def else {
        return Err(OrderError::MetadataMismatch);
    };
    let variant = variants.by_index(byte).map_err(viewed)?.ok_or(OrderError::MetadataMismatch)?;
    let expected: &[u8] = match order_type {
        OrderType::LimitBuy => b"LimitBuy",
        OrderType::TakeProfit => b"TakeProfit",
        OrderType::StopLoss => b"StopLoss",
    };
    if variant.name != expected || !variant.fields.is_empty() {
        return Err(OrderError::MetadataMismatch);
    }
    Ok(order_type)
}

/// Reads a `u64`, checking its type unless it is `checked`.
fn u64_value(
    view: &LeafView<'_>,
    node: &FieldBytes<'_>,
    checked: Option<TypeId>,
) -> Result<u64, OrderError> {
    if checked != Some(node.type_id) {
        schema::require_primitive(view, node.type_id, Primitive::U64)
            .map_err(OrderError::Schema)?;
    }
    let bytes = node.encoded.as_array().ok_or(OrderError::MetadataMismatch)?;
    Ok(u64::from_le_bytes(*bytes))
}

/// Reads a `Perbill`.
fn perbill(view: &LeafView<'_>, node: &FieldBytes<'_>) -> Result<u32, OrderError> {
    require_perbill(view, node.type_id)?;
    let bytes = node.encoded.as_array().ok_or(OrderError::MetadataMismatch)?;
    bounded_perbill(*bytes)
}

/// Reads a `bool`, checking its type unless it is `checked`.
fn boolean(
    view: &LeafView<'_>,
    node: &FieldBytes<'_>,
    checked: Option<TypeId>,
) -> Result<bool, OrderError> {
    if checked != Some(node.type_id) {
        schema::require_primitive(view, node.type_id, Primitive::Bool)
            .map_err(OrderError::Schema)?;
    }
    match node.encoded {
        [0] => Ok(false),
        [1] => Ok(true),
        [_] => Err(OrderError::Malformed),
        _ => Err(OrderError::MetadataMismatch),
    }
}

/// Reads a V2 `OrderAmount`: a fixed `u64` or a `Perbill` share of a linked order.
fn order_amount<'bytes>(
    view: &LeafView<'_>,
    node: &FieldBytes<'bytes>,
) -> Result<Amount<'bytes>, OrderError> {
    schema::require_path(view, node.type_id, &[b"pallet_limit_orders", b"v2", b"OrderAmount"])
        .map_err(OrderError::Schema)?;
    let Some((&index, rest)) = node.encoded.split_first() else {
        return Err(OrderError::Malformed);
    };
    let TypeDef::Variant(variants) = view.resolve(node.type_id).map_err(queried)?.type_def else {
        return Err(OrderError::MetadataMismatch);
    };
    match index {
        0 => {
            let variant =
                variants.by_index(0).map_err(viewed)?.ok_or(OrderError::MetadataMismatch)?;
            if variant.name != b"Fixed" || variant.fields.len() != 1 {
                return Err(OrderError::MetadataMismatch);
            }
            let mut fields = variant.fields.iter();
            let field = next_field(&mut fields)?.ok_or(OrderError::MetadataMismatch)?;
            if field.name.is_some() || next_field(&mut fields)?.is_some() {
                return Err(OrderError::MetadataMismatch);
            }
            schema::require_primitive(view, field.ty, Primitive::U64)
                .map_err(OrderError::Schema)?;
            if node.encoded.len() != FIXED_AMOUNT_BYTES {
                return Err(OrderError::MetadataMismatch);
            }
            let bytes = rest.as_array().ok_or(OrderError::MetadataMismatch)?;
            Ok(Amount::Fixed(u64::from_le_bytes(*bytes)))
        }
        1 if node.encoded.len() == LINKED_AMOUNT_BYTES => {
            let variant =
                variants.by_index(1).map_err(viewed)?.ok_or(OrderError::MetadataMismatch)?;
            if variant.name != b"LinkedPercentage" || variant.fields.len() != 2 {
                return Err(OrderError::MetadataMismatch);
            }
            let mut fields = variant.fields.iter();
            let provider = next_field(&mut fields)?.ok_or(OrderError::MetadataMismatch)?;
            let share = next_field(&mut fields)?.ok_or(OrderError::MetadataMismatch)?;
            if next_field(&mut fields)?.is_some()
                || provider.name != Some(b"provider")
                || share.name != Some(b"pct")
            {
                return Err(OrderError::MetadataMismatch);
            }
            schema::require_h256(view, provider.ty).map_err(OrderError::Schema)?;
            require_perbill(view, share.ty)?;
            let Some((hash, share_bytes)) = rest.split_first_chunk::<{ hash::BLAKE2_256_BYTES }>()
            else {
                return Err(OrderError::MetadataMismatch);
            };
            let share_bytes = share_bytes.as_array().ok_or(OrderError::MetadataMismatch)?;
            Ok(Amount::Linked { provider: hash, share: bounded_perbill(*share_bytes)? })
        }
        _ => Err(OrderError::MetadataMismatch),
    }
}

/// Reads the optional relayers, a sequence of at most ten accounts.
fn relayers_of<'bytes>(
    view: &LeafView<'_>,
    node: &FieldBytes<'bytes>,
    account: TypeId,
) -> Result<Option<&'bytes [u8]>, OrderError> {
    let Some((&tag, rest)) = node.encoded.split_first() else {
        return Err(OrderError::Malformed);
    };
    let Some(some) = option_child(view, node.type_id, tag)? else {
        return if rest.is_empty() { Ok(None) } else { Err(OrderError::MetadataMismatch) };
    };
    schema::require_path(view, some, &[b"bounded_collections", b"bounded_vec", b"BoundedVec"])
        .map_err(OrderError::Schema)?;
    let sequence = schema::require_single_unnamed_field(view, some).map_err(OrderError::Schema)?;
    let TypeDef::Sequence(item) = view.resolve(sequence).map_err(queried)?.type_def else {
        return Err(OrderError::MetadataMismatch);
    };
    if item != account {
        require_account_id(view, item)?;
    }
    let Ok((count, accounts)) = compact::decode::<usize>(rest) else {
        return Err(OrderError::Malformed);
    };
    if count > MAX_RELAYERS {
        return Err(OrderError::Malformed);
    }
    if accounts.len() != count.saturating_mul(versioned_order::ACCOUNT_BYTES) {
        return Err(OrderError::MetadataMismatch);
    }
    Ok(Some(accounts))
}

/// Reads an optional `Perbill`, checking its type unless it is `perbill_type`.
fn optional_perbill(
    view: &LeafView<'_>,
    node: &FieldBytes<'_>,
    perbill_type: TypeId,
) -> Result<Option<u32>, OrderError> {
    let Some((&tag, rest)) = node.encoded.split_first() else {
        return Err(OrderError::Malformed);
    };
    let Some(some) = option_child(view, node.type_id, tag)? else {
        return if rest.is_empty() { Ok(None) } else { Err(OrderError::MetadataMismatch) };
    };
    if some != perbill_type {
        require_perbill(view, some)?;
    }
    if node.encoded.len() != SOME_PERBILL_BYTES {
        return Err(OrderError::MetadataMismatch);
    }
    let bytes = rest.as_array().ok_or(OrderError::MetadataMismatch)?;
    bounded_perbill(*bytes).map(Some)
}

/// Returns the type an `Option` holds for the variant `index`: `None` for `None`, the field's
/// type for `Some`.
fn option_child(
    view: &LeafView<'_>,
    type_id: TypeId,
    index: u8,
) -> Result<Option<TypeId>, OrderError> {
    let TypeDef::Variant(variants) = view.resolve(type_id).map_err(queried)?.type_def else {
        return Err(OrderError::MetadataMismatch);
    };
    let variant = variants.by_index(index).map_err(viewed)?.ok_or(OrderError::MetadataMismatch)?;
    match index {
        0 if variant.name == b"None" && variant.fields.is_empty() => Ok(None),
        1 if variant.name == b"Some" && variant.fields.len() == 1 => {
            let mut fields = variant.fields.iter();
            let field = next_field(&mut fields)?.ok_or(OrderError::MetadataMismatch)?;
            if next_field(&mut fields)?.is_some() || field.name.is_some() {
                return Err(OrderError::MetadataMismatch);
            }
            Ok(Some(field.ty))
        }
        _ => Err(OrderError::MetadataMismatch),
    }
}

/// Requires `type_id` to be `sp_core::crypto::AccountId32`, a newtype of 32 bytes.
fn require_account_id(view: &LeafView<'_>, type_id: TypeId) -> Result<(), OrderError> {
    schema::require_path(view, type_id, &[b"sp_core", b"crypto", b"AccountId32"])
        .map_err(OrderError::Schema)?;
    let inner = schema::require_single_unnamed_field(view, type_id).map_err(OrderError::Schema)?;
    schema::require_byte_array(view, inner, ACCOUNT_ARRAY_LEN).map_err(OrderError::Schema)
}

/// Requires `type_id` to be `sp_arithmetic::per_things::Perbill`, a newtype of `u32`.
fn require_perbill(view: &LeafView<'_>, type_id: TypeId) -> Result<(), OrderError> {
    schema::require_path(view, type_id, &[b"sp_arithmetic", b"per_things", b"Perbill"])
        .map_err(OrderError::Schema)?;
    let inner = schema::require_single_unnamed_field(view, type_id).map_err(OrderError::Schema)?;
    schema::require_primitive(view, inner, Primitive::U32).map_err(OrderError::Schema)
}

/// Reads a `Perbill` and rejects one above one whole.
const fn bounded_perbill(bytes: [u8; PERBILL_BYTES]) -> Result<u32, OrderError> {
    let parts = u32::from_le_bytes(bytes);
    if parts > MAX_PERBILL {
        return Err(OrderError::Malformed);
    }
    Ok(parts)
}

/// Returns the next field of a variant.
fn next_field<'bytes, I: Iterator<Item = Result<Field<'bytes>, ViewError>>>(
    fields: &mut I,
) -> Result<Option<Field<'bytes>>, OrderError> {
    fields.next().transpose().map_err(viewed)
}

/// Maps a failed type lookup to the order's error.
const fn queried(failure: QueryError) -> OrderError {
    match failure {
        QueryError::Malformed => OrderError::Schema(SchemaError::Malformed),
        QueryError::UnknownType => OrderError::Schema(SchemaError::UnknownType),
    }
}

/// Maps an unreadable variant or field to malformed metadata.
const fn viewed(_: ViewError) -> OrderError {
    OrderError::Schema(SchemaError::Malformed)
}

/// Returns where `node` starts in `encoded`, the order it was read from.
fn offset_of(encoded: &[u8], node: &Node<'_>) -> usize {
    node.encoded.as_ptr().addr().wrapping_sub(encoded.as_ptr().addr())
}
