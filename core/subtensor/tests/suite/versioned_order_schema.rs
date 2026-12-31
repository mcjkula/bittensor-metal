//! Versioned orders against authenticated metadata that departs from Subtensor's: another SS58
//! prefix, another root type, renamed or retyped fields, reshaped versions and a new variant;
//! and orders whose netuid or relayers Subtensor bounds.

use core::iter;
use core::ops::Range;

use bittensor_metadata::cursor::Node;
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::Generator;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::wire::DigestFields;
use bittensor_metadata::registry::field::Field;
use bittensor_metadata::registry::variant::Variant;
use bittensor_metadata::registry::{TypeDef, TypeId};
use bittensor_metadata::schema::SchemaError;
use bittensor_scale::compact;
use bittensor_subtensor::versioned_order::{Order, OrderError, SigningForm};
use vectors::call_preimage;
use vectors::table::Row;

/// The type id of `pallet_limit_orders::VersionedOrder` in the pinned metadata.
const VERSIONED_ORDER: TypeId = TypeId::new(423);

/// Fields of a V1 order; a V2 order has one more.
const V1_FIELDS: usize = 13;

fn field(row: &Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).expect("the row has the field");
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The encoding and the signer of the order of row `index`.
fn order_row(index: usize) -> (Vec<u8>, [u8; 32]) {
    let row = vectors::versioned_order::ORDERS.rows().nth(index).expect("the table has the row");
    let signer = <[u8; 32]>::try_from(field(&row, "signer")).expect("32 bytes");
    (field(&row, "encoded"), signer)
}

fn workspace(bytes: &[u8]) -> Vec<u8> {
    vec![0_u8; census::workspace_len(bytes).expect("the metadata counts")]
}

/// Runs `check` on the proven value of `encoded` as a `root` of `metadata_bytes`, under the
/// metadata's SS58 prefix or `prefix`.
fn proven_in<F: FnOnce(&ProofValueCursor<'_>)>(
    metadata_bytes: &[u8],
    root: TypeId,
    encoded: &[u8],
    prefix: Option<u16>,
    check: F,
) {
    let mut work = workspace(metadata_bytes);
    let metadata = Metadata::init(metadata_bytes, &mut work).expect("the metadata opens");
    let info = DigestFields {
        spec_version: metadata.spec_version(),
        spec_name: metadata.spec_name(),
        base58_prefix: match prefix {
            Some(prefix) => prefix,
            None => metadata.ss58_prefix(),
        },
        decimals: 9,
        token_symbol: b"TAO",
    };
    let generator =
        Generator::value(&metadata, root, encoded, &info).expect("the value is of its type");
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut envelope = vec![0_u8; generator.output_len().expect("the envelope has a size")];
    let written = generator.write(&mut scratch, &mut envelope).expect("the envelope is written");
    envelope.truncate(written.len);
    let mut proof_scratch =
        vec![0_u8; ProofValueCursor::scratch_len(&envelope).expect("the envelope measures")];
    let value =
        ProofValueCursor::open(&envelope, encoded, &mut proof_scratch).expect("the proof verifies");
    check(&value);
}

/// Checks that the order of row `index` in `metadata_bytes` is refused with `expected`.
fn refused_in(metadata_bytes: &[u8], index: usize, expected: OrderError) {
    let (encoded, signer) = order_row(index);
    proven_in(metadata_bytes, VERSIONED_ORDER, &encoded, None, |value| {
        assert_eq!(Order::try_new(value, &signer, SigningForm::Raw), Err(expected));
    });
}

/// The offset of `part` in the pinned metadata, of which it is a slice.
fn offset_of(part: &[u8]) -> usize {
    let offset = part
        .as_ptr()
        .addr()
        .checked_sub(subtensor_metadata::METADATA.as_ptr().addr())
        .expect("inside");
    assert!(
        offset.checked_add(part.len()).is_some_and(|end| end <= subtensor_metadata::METADATA.len())
    );
    offset
}

/// The variant of the pinned `VersionedOrder` at `index`.
fn version<'bytes>(metadata: &Metadata<'bytes>, index: u8) -> Variant<'bytes> {
    let TypeDef::Variant(variants) = metadata.resolve_definition(VERSIONED_ORDER).unwrap() else {
        panic!("VersionedOrder is an enum");
    };
    variants.by_index(index).unwrap().expect("the version exists")
}

/// The type of the one field of the version at `index`, the order.
fn order_type(metadata: &Metadata<'_>, index: u8) -> TypeId {
    let fields = version(metadata, index).fields;
    let first = fields.iter().next().expect("the version holds the order").unwrap();
    first.ty
}

/// The fields of the order type of the version at `index`.
fn order_fields<'bytes>(metadata: &Metadata<'bytes>, index: u8) -> Vec<Field<'bytes>> {
    let TypeDef::Composite(fields) =
        metadata.resolve_definition(order_type(metadata, index)).unwrap()
    else {
        panic!("an order is a struct");
    };
    fields.iter().map(Result::unwrap).collect()
}

/// The pinned metadata with `edit` applied.
fn edited<F: FnOnce(&mut Vec<u8>)>(edit: F) -> Vec<u8> {
    let mut bytes = Vec::from(subtensor_metadata::METADATA);
    edit(&mut bytes);
    bytes
}

/// The compact encoding of the type id `id`.
fn compact_id(id: TypeId) -> Vec<u8> {
    let mut output = [0_u8; 5];
    let len = compact::encode_into(u128::from(id.get()), &mut output).unwrap();
    Vec::from(&output[..len])
}

#[test]
fn an_ss58_prefix_without_an_address_refuses_the_readable_form_only() {
    let (encoded, signer) = order_row(0);
    for prefix in [46_u16, 47, 16_384] {
        proven_in(subtensor_metadata::METADATA, VERSIONED_ORDER, &encoded, Some(prefix), |value| {
            assert_eq!(
                Order::try_new(value, &signer, SigningForm::Readable),
                Err(OrderError::MetadataMismatch)
            );
            let raw = Order::try_new(value, &signer, SigningForm::Raw);
            assert_eq!(raw.map(|order| order.form_byte()), Ok(SigningForm::Raw.byte()));
        });
    }
}

#[test]
fn an_authenticated_runtime_call_is_no_order() {
    let row = call_preimage::PREIMAGE.rows().next().expect("the table has a row");
    let call = field(&row, "preimage");
    let mut work = workspace(subtensor_metadata::METADATA);
    let call_ty = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap().call_ty();
    proven_in(subtensor_metadata::METADATA, call_ty, &call, None, |value| {
        let refused = Order::try_new(value, &[0; 32], SigningForm::Raw);
        assert!(matches!(refused, Err(OrderError::Schema(_))), "{refused:?}");
    });
}

#[test]
fn every_authenticated_field_name_version_name_and_order_path_is_checked() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    for index in 0_u8..2 {
        let row = usize::from(index);
        let fields = order_fields(&metadata, index);
        assert_eq!(fields.len(), V1_FIELDS + row);
        for order_field in &fields {
            let name = order_field.name.expect("an order field has a name");
            let last = offset_of(name) + name.len() - 1;
            refused_in(&edited(|bytes| bytes[last] ^= 1), row, OrderError::MetadataMismatch);
        }
        let name = offset_of(version(&metadata, index).name);
        refused_in(&edited(|bytes| bytes[name] = b'W'), row, OrderError::MetadataMismatch);
        let portable = metadata.resolve(order_type(&metadata, index)).unwrap();
        let terminal = portable.path.iter().last().expect("the order has a path").unwrap();
        let segment = offset_of(terminal);
        let renamed = edited(|bytes| bytes[segment] ^= 1);
        let (encoded, signer) = order_row(row);
        proven_in(&renamed, VERSIONED_ORDER, &encoded, None, |value| {
            let refused = Order::try_new(value, &signer, SigningForm::Raw);
            assert!(matches!(refused, Err(OrderError::Schema(_))), "{refused:?}");
        });
    }
}

#[test]
fn every_account_id_field_type_is_checked() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    for index in 0_u8..2 {
        let fields = order_fields(&metadata, index);
        for target in [&b"hotkey"[..], b"fee_recipient"] {
            let account = fields.iter().find(|candidate| candidate.name == Some(target)).unwrap();
            let TypeDef::Composite(inner) = metadata.resolve_definition(account.ty).unwrap() else {
                panic!("an AccountId32 is a struct");
            };
            let byte_array = inner.iter().next().unwrap().unwrap().ty;
            let name = account.name.unwrap();
            let start = offset_of(name) + name.len();
            let (account_id, replacement) = (compact_id(account.ty), compact_id(byte_array));
            assert_eq!(account_id.len(), replacement.len());
            assert_eq!(
                &subtensor_metadata::METADATA[start..start + account_id.len()],
                &account_id[..]
            );
            let rest = start + replacement.len();
            let retyped = [
                &subtensor_metadata::METADATA[..start],
                &replacement,
                &subtensor_metadata::METADATA[rest..],
            ]
            .concat();
            let expected = OrderError::Schema(SchemaError::MetadataMismatch);
            refused_in(&retyped, usize::from(index), expected);
        }
    }
}

#[test]
fn an_extra_or_named_version_payload_is_refused() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let unit = (0..metadata.type_count())
        .map(TypeId::new)
        .find(|id| {
            matches!(metadata.resolve_definition(*id), Ok(TypeDef::Tuple(items)) if items.is_empty())
        })
        .expect("the metadata has the unit type");
    let extra: Vec<u8> = [&[0_u8][..], &compact_id(unit), &[0, 0]].concat();
    for index in 0_u8..2 {
        let wire = version(&metadata, index).fields.bytes();
        let start = offset_of(wire);
        assert_eq!(
            (subtensor_metadata::METADATA[start - 1], subtensor_metadata::METADATA[start]),
            (4, 0)
        );
        let end = start + wire.len();
        let mut added =
            [&subtensor_metadata::METADATA[..end], &extra, &subtensor_metadata::METADATA[end..]]
                .concat();
        added[start - 1] = 8;
        refused_in(&added, usize::from(index), OrderError::MetadataMismatch);
        let named = [
            &subtensor_metadata::METADATA[..start],
            &[1, 4, b'x'],
            &subtensor_metadata::METADATA[start + 1..],
        ]
        .concat();
        refused_in(&named, usize::from(index), OrderError::MetadataMismatch);
    }
}

#[test]
fn a_newly_authenticated_version_is_an_unsupported_variant() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let second = version(&metadata, 1);
    let name = offset_of(second.name);
    let fields = second.fields.bytes();
    let variant_index = offset_of(fields) + fields.len();
    let evolved = edited(|bytes| {
        bytes[name + 1] = b'3';
        bytes[variant_index] = 3;
    });
    let (mut encoded, signer) = order_row(1);
    encoded[0] = 3;
    proven_in(&evolved, VERSIONED_ORDER, &encoded, None, |value| {
        assert_eq!(
            Order::try_new(value, &signer, SigningForm::Raw),
            Err(OrderError::UnsupportedVariant)
        );
    });
}

/// The offset of `node` in `encoded`, which holds it.
fn start_in(encoded: &[u8], node: &Node<'_>) -> usize {
    node.encoded.as_ptr().addr().checked_sub(encoded.as_ptr().addr()).unwrap()
}

/// The span of the order field `name` in the encoding `value` proves.
fn field_span(value: &ProofValueCursor<'_>, name: &[u8]) -> Range<usize> {
    let mut cursor = value.value_cursor();
    let mut start = None;
    while let Some(node) = cursor.next_node().unwrap() {
        if node.depth != 2 {
            continue;
        }
        if let Some(begun) = start {
            return begun..start_in(value.encoded(), &node);
        }
        if node.field_name == Some(name) {
            start = Some(start_in(value.encoded(), &node));
        }
        let _: bool = cursor.skip().unwrap();
    }
    start.map(|begun| begun..value.encoded().len()).expect("the order has the field")
}

/// Checks the order `encoded`, of `signer`, in every form: refused with `refusal`, or bound
/// with its raw payload the encoding.
fn judged_in_every_form(encoded: &[u8], signer: &[u8; 32], refusal: Option<OrderError>) {
    proven_in(subtensor_metadata::METADATA, VERSIONED_ORDER, encoded, None, |value| {
        for form in [SigningForm::Raw, SigningForm::Wrapped, SigningForm::Readable] {
            let order = Order::try_new(value, signer, form);
            if let Some(refused) = refusal {
                assert_eq!(order, Err(refused));
                continue;
            }
            let order = order.unwrap();
            let mut payload = vec![0_u8; order.payload_len()];
            order.signing_payload(value, &mut payload).unwrap();
            if form == SigningForm::Raw {
                assert_eq!(payload, encoded);
            }
        }
    });
}

#[test]
fn the_root_netuid_is_refused_in_every_form_and_any_other_is_bound() {
    for row in 0..2 {
        let (encoded, signer) = order_row(row);
        let mut netuid = 0..0;
        proven_in(subtensor_metadata::METADATA, VERSIONED_ORDER, &encoded, None, |value| {
            netuid = field_span(value, b"netuid");
        });
        assert_eq!(netuid.len(), 2);
        for (uid, refusal) in
            [(0_u16, Some(OrderError::RootNetUidNotAllowed)), (1, None), (u16::MAX, None)]
        {
            let changed =
                [&encoded[..netuid.start], &uid.to_le_bytes(), &encoded[netuid.end..]].concat();
            judged_in_every_form(&changed, &signer, refusal);
        }
    }
}

#[test]
fn ten_relayers_are_bound_and_eleven_are_malformed() {
    for row in 0..2 {
        let (encoded, signer) = order_row(row);
        let mut relayer = 0..0;
        proven_in(subtensor_metadata::METADATA, VERSIONED_ORDER, &encoded, None, |value| {
            relayer = field_span(value, b"relayer");
        });
        for (count, refusal) in [(10_u8, None), (11, Some(OrderError::Malformed))] {
            let relayers: Vec<u8> = [1_u8, count << 2_u8]
                .into_iter()
                .chain(iter::repeat_n(signer, usize::from(count)).flatten())
                .collect();
            let changed = [&encoded[..relayer.start], &relayers, &encoded[relayer.end..]].concat();
            judged_in_every_form(&changed, &signer, refusal);
        }
    }
}

#[test]
fn order_type_variant_names_and_empty_fields_are_checked() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let fields = order_fields(&metadata, 0);
    let order_type_field =
        fields.iter().find(|candidate| candidate.name == Some(b"order_type")).unwrap();
    let TypeDef::Variant(variants) = metadata.resolve_definition(order_type_field.ty).unwrap()
    else {
        panic!("OrderType is an enum");
    };
    let limit_buy = variants.by_index(0).unwrap().unwrap();
    let stop_loss = variants.by_index(2).unwrap().unwrap();
    assert_eq!(limit_buy.name, b"LimitBuy");
    assert_eq!(stop_loss.name, b"StopLoss");
    let buy_at = offset_of(limit_buy.name);
    let loss_at = offset_of(stop_loss.name);
    let swapped = edited(|bytes| {
        for (slot, &byte) in bytes[buy_at..buy_at + 8].iter_mut().zip(b"StopLoss") {
            *slot = byte;
        }
        for (slot, &byte) in bytes[loss_at..loss_at + 8].iter_mut().zip(b"LimitBuy") {
            *slot = byte;
        }
    });
    let (encoded, signer) = order_row(0);
    let mut span = 0..0;
    proven_in(subtensor_metadata::METADATA, VERSIONED_ORDER, &encoded, None, |value| {
        span = field_span(value, b"order_type");
    });
    assert_eq!(span.len(), 1);
    let mut buy_order = encoded.clone();
    buy_order[span.start] = 0;
    proven_in(&swapped, VERSIONED_ORDER, &buy_order, None, |value| {
        assert_eq!(
            Order::try_new(value, &signer, SigningForm::Raw),
            Err(OrderError::MetadataMismatch)
        );
    });
    let mut loss_order = encoded.clone();
    loss_order[span.start] = 2;
    proven_in(&swapped, VERSIONED_ORDER, &loss_order, None, |value| {
        assert_eq!(
            Order::try_new(value, &signer, SigningForm::Raw),
            Err(OrderError::MetadataMismatch)
        );
    });

    let unit = (0..metadata.type_count())
        .map(TypeId::new)
        .find(|id| {
            matches!(metadata.resolve_definition(*id), Ok(TypeDef::Tuple(items)) if items.is_empty())
        })
        .expect("the metadata has the unit type");
    let extra: Vec<u8> = [&[0_u8][..], &compact_id(unit), &[0, 0]].concat();
    let fields_len_at = offset_of(limit_buy.name) + limit_buy.name.len();
    assert_eq!(subtensor_metadata::METADATA[fields_len_at], 0);
    let mut with_field = [
        &subtensor_metadata::METADATA[..fields_len_at],
        &[4_u8],
        &extra,
        &subtensor_metadata::METADATA[fields_len_at + 1..],
    ]
    .concat();
    let _ = &mut with_field;
    proven_in(&with_field, VERSIONED_ORDER, &buy_order, None, |value| {
        assert_eq!(
            Order::try_new(value, &signer, SigningForm::Raw),
            Err(OrderError::MetadataMismatch)
        );
    });
}

#[test]
fn relayer_bounded_vec_path_is_checked() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let fields = order_fields(&metadata, 0);
    let relayer_field = fields.iter().find(|candidate| candidate.name == Some(b"relayer")).unwrap();
    let TypeDef::Variant(option_variants) = metadata.resolve_definition(relayer_field.ty).unwrap()
    else {
        panic!("relayer is an Option");
    };
    let some_variant = option_variants.by_index(1).unwrap().unwrap();
    let bounded_vec_ty = some_variant.fields.iter().next().unwrap().unwrap().ty;
    let portable = metadata.resolve(bounded_vec_ty).unwrap();
    let terminal = portable.path.iter().last().unwrap().unwrap();
    assert_eq!(terminal, b"BoundedVec");
    let segment = offset_of(terminal);
    let renamed = edited(|bytes| bytes[segment] ^= 1);

    let (encoded, signer) = order_row(0);
    let mut relayer = 0..0;
    proven_in(subtensor_metadata::METADATA, VERSIONED_ORDER, &encoded, None, |value| {
        relayer = field_span(value, b"relayer");
    });
    let one_relayer: Vec<u8> = [1_u8, 4_u8].into_iter().chain(signer).collect();
    let changed = [&encoded[..relayer.start], &one_relayer, &encoded[relayer.end..]].concat();
    proven_in(&renamed, VERSIONED_ORDER, &changed, None, |value| {
        assert_eq!(
            Order::try_new(value, &signer, SigningForm::Raw),
            Err(OrderError::Schema(SchemaError::MetadataMismatch))
        );
    });
}
