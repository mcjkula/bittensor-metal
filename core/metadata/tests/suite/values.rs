//! Value cursors and the typed encoder over added types: depth budgets, failure atomicity,
//! short output and the choices an aggregate keeps.

use bittensor_metadata::cursor::{CursorError, Node, Shape, ValueCursor};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::StorageEntryType;
use bittensor_metadata::encoder::EncodeError;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::value::Scalar;
use bittensor_scale::compact;

use crate::builder::{self, FirstTypes, WireField, WireVariant};

/// Returns the pinned metadata with 65 nested one-child aggregates of `kind` (1 enum, 2
/// sequence, 3 array) over a `u8`, from the type count on.
fn ladder(kind: u8, count: u32) -> Vec<u8> {
    let mut definitions = Vec::new();
    for index in 1..=65_u32 {
        definitions.push(ladder_level(kind, count.checked_add(index).unwrap()));
    }
    definitions.push(builder::primitive(Primitive::U8));
    builder::with_added_types(&definitions, None)
}

/// One level of a ladder of `kind` around `child`.
fn ladder_level(kind: u8, child: u32) -> Vec<u8> {
    match kind {
        1 => builder::variant(&[WireVariant {
            name: b"V",
            index: 0,
            fields: &[WireField::unnamed(child)],
        }]),
        2 => builder::sequence(child),
        _ => builder::array(1, child),
    }
}

/// Requires the bulk read of `cursor`, `branch_count` aggregates over a leaf, to report each
/// node one level below the last.
fn check_bulk_depths<'bytes>(
    mut cursor: ValueCursor<'bytes, Metadata<'bytes>>,
    branch_count: usize,
) {
    let mut visited = 0_usize;
    let mut done = false;
    while !done {
        let mut nodes = [None; 7];
        let batch = cursor.next_nodes(|node, slot| *slot = Some(node), &mut nodes).unwrap();
        for node in &nodes[..batch.written] {
            assert_eq!(usize::from(node.unwrap().depth), visited);
            visited = visited.checked_add(1).unwrap();
        }
        done = batch.done;
    }
    assert_eq!(Some(visited), branch_count.checked_add(1));
}

/// Requires skipping the children of the first or second node of `cursor` to finish the value,
/// or to fail unchanged past the nesting limit.
fn check_skips<'bytes>(cursor: &ValueCursor<'bytes, Metadata<'bytes>>, branch_count: usize) {
    for opened in [1_u8, 2] {
        let mut skipped = *cursor;
        for _ in 0..opened {
            assert!(skipped.next_node().unwrap().is_some());
        }
        let before = skipped;
        if branch_count == 65 {
            assert_eq!(skipped.skip(), Err(CursorError::NestingTooDeep));
            assert_eq!(skipped, before);
        } else {
            assert_eq!(skipped.skip(), Ok(true));
            assert_eq!(skipped.next_node(), Ok(None));
        }
    }
}

/// Requires `encoder`, over a ladder of `kind` with `branch_count` aggregates, to open them all
/// and take the leaf, or to fail unchanged past the nesting limit.
fn check_encoder_depth(mut encoder: EncoderCursor<'_>, kind: u8, branch_count: usize) {
    let mut output = [0xA5_u8; 66];
    for _ in 0..branch_count.min(64) {
        let _: usize = push_one(&mut encoder, kind, &mut output).unwrap();
    }
    if branch_count == 65 {
        let before = encoder;
        let output_before = output;
        assert_eq!(push_one(&mut encoder, kind, &mut output), Err(EncodeError::NestingTooDeep));
        assert_eq!(encoder, before);
        assert_eq!(output, output_before);
    } else {
        let written = encoder.push_primitive(&Scalar::U8(42), &mut output).unwrap();
        assert_eq!(output[written.checked_sub(1).unwrap()], 42);
        assert_eq!(encoder.done(), Ok(true));
    }
}

/// Pushes the aggregate of `kind` that opens one child.
fn push_one(
    encoder: &mut EncoderCursor<'_>,
    kind: u8,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    match kind {
        1 => encoder.push_variant(0, output),
        2 => encoder.push_sequence(1, output),
        _ => encoder.push_array(output),
    }
}

#[test]
fn metadata_cursors_preserve_depth_budgets_and_aggregate_failure_atomicity() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    for kind in [1_u8, 2, 3] {
        let bytes = ladder(kind, count);
        let mut work = builder::workspace(&bytes);
        let metadata = Metadata::init(&bytes, &mut work).unwrap();
        for root_index in [0_u32, 1, 2] {
            let root = builder::id(count + root_index);
            let branch_count = usize::try_from(65 - root_index).unwrap();
            let mut value_bytes = [if kind == 2 { 4 } else { 0 }; 66];
            let value_length = if kind == 3 { 1 } else { branch_count + 1 };
            value_bytes[value_length - 1] = 42;
            let mut decoded = ValueCursor::new(&metadata, root, &value_bytes[..value_length]);
            if branch_count != 65 {
                check_bulk_depths(decoded, branch_count);
            }
            check_skips(&decoded, branch_count);
            for index in 0..(branch_count + 1).min(65) {
                assert_eq!(usize::from(decoded.next_node().unwrap().unwrap().depth), index);
            }
            if branch_count == 65 {
                let before = decoded;
                assert_eq!(decoded.next_node(), Err(CursorError::NestingTooDeep));
                assert_eq!(decoded, before);
            } else {
                assert_eq!(decoded.next_node(), Ok(None));
            }
            check_encoder_depth(EncoderCursor::init_type(&metadata, root, 66), kind, branch_count);
        }
    }
}

/// Returns the pinned metadata with an array of two `u16` at the type count and the `u16` after.
fn u16_pair(count: u32) -> Vec<u8> {
    builder::with_added_types(
        &[builder::array(2, count.checked_add(1).unwrap()), builder::primitive(Primitive::U16)],
        None,
    )
}

#[test]
fn typed_encoder_preserves_pre_order_output_and_authentic_child_bounds() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let bytes = u16_pair(count);
    let mut work = builder::workspace(&bytes);
    let metadata = Metadata::init(&bytes, &mut work).unwrap();
    let mut output = [0xA5_u8; 4];
    let mut encoder = EncoderCursor::init_type(&metadata, builder::id(count), output.len());
    assert_eq!(encoder.push_array(&mut output), Ok(0));
    let before = encoder;
    assert_eq!(before.done(), Ok(false));
    assert_eq!(before.finalize(&mut output), Err(EncodeError::Incomplete));
    assert_eq!(encoder.push_primitive(&Scalar::U8(1), &mut output), Err(EncodeError::InvalidValue));
    assert_eq!(encoder, before);
    assert_eq!(output, [0xA5; 4]);
    assert_eq!(encoder.push_primitive(&Scalar::U16(0x1234), &mut output), Ok(2));
    assert_eq!(encoder.done(), Ok(false));
    assert_eq!(encoder.push_primitive(&Scalar::U16(0xABCD), &mut output), Ok(4));
    assert_eq!(output, [0x34, 0x12, 0xCD, 0xAB]);
    assert_eq!(encoder.done(), Ok(true));
    assert_eq!(encoder.finalize(&mut output), Ok(4));
}

#[test]
fn typed_encoder_reports_short_output_before_publication() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let bytes = u16_pair(count);
    let mut work = builder::workspace(&bytes);
    let metadata = Metadata::init(&bytes, &mut work).unwrap();
    for capacity in [1_usize, 3] {
        let mut output = [0xA5_u8; 4];
        let mut encoder = EncoderCursor::init_type(&metadata, builder::id(count), capacity);
        assert_eq!(encoder.push_array(&mut output[..capacity]), Ok(0));
        if capacity == 3 {
            assert_eq!(
                encoder.push_primitive(&Scalar::U16(0x1234), &mut output[..capacity]),
                Ok(2)
            );
        }
        let before = encoder;
        let output_before = output;
        let required = encoder.push_primitive(&Scalar::U16(0xABCD), &mut output[..capacity]);
        assert_eq!(
            required,
            Err(EncodeError::OutputTooSmall { required: if capacity == 3 { 4 } else { 2 } })
        );
        assert_eq!(encoder, before);
        assert_eq!(output, output_before);
    }
}

/// Requires the aggregate `root`, added type `index` of the fixed-arity test, to open with its
/// header and take two `u8` of `byte` unless it has no children.
fn check_fixed_arity(metadata: &Metadata<'_>, root: TypeId, index: u32, byte: TypeId) {
    let mut output = [0xA5_u8; 3];
    let mut encoder = EncoderCursor::init_type(metadata, root, output.len());
    let written = match index {
        0 => encoder.push_composite(&mut output),
        2 => encoder.push_variant(7, &mut output),
        3 | 4 => encoder.push_array(&mut output),
        _ => encoder.push_tuple(&mut output),
    };
    let start = usize::from(index == 2);
    assert_eq!(written, Ok(start));
    if index == 3 || index == 5 {
        assert_eq!(encoder.done(), Ok(true));
        return;
    }
    let first = start.checked_add(1).unwrap();
    let second = start.checked_add(2).unwrap();
    assert_eq!(encoder.expected_type(), Ok(Some(byte)));
    assert_eq!(encoder.push_primitive(&Scalar::U8(42), &mut output), Ok(first));
    assert_eq!(encoder.push_primitive(&Scalar::U8(43), &mut output), Ok(second));
    assert_eq!(encoder.done(), Ok(true));
    assert_eq!(&output[start..second], &[42, 43]);
    if index == 2 {
        assert_eq!(output[0], 7);
    }
}

/// Requires the enum `ty` to refuse an absent variant unchanged and to take its empty one.
fn check_variant_choice(metadata: &Metadata<'_>, ty: TypeId) {
    let mut output = [0xA5_u8];
    let mut encoder = EncoderCursor::init_type(metadata, ty, output.len());
    assert_eq!(encoder.push_variant(1, &mut output), Err(EncodeError::InvalidValue));
    assert_eq!(output, [0xA5]);
    assert_eq!(encoder.push_variant(0, &mut output), Ok(1));
    assert_eq!(output, [0]);
    assert_eq!(encoder.done(), Ok(true));
}

#[test]
fn typed_encoder_derives_fixed_arity_and_retains_sequence_and_variant_choices() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let byte = count + 1;
    let named = [
        WireField { name: Some(b"first"), ty: byte },
        WireField { name: Some(b"second"), ty: byte },
    ];
    let definitions = [
        builder::composite(&named),
        builder::primitive(Primitive::U8),
        builder::variant(&[
            WireVariant { name: b"empty", index: 0, fields: &[] },
            WireVariant { name: b"pair", index: 7, fields: &named },
        ]),
        builder::array(0, byte),
        builder::array(2, byte),
        builder::tuple(&[]),
        builder::tuple(&[byte, byte]),
        builder::sequence(byte),
    ];
    let bytes = builder::with_added_types(&definitions, None);
    let mut work = builder::workspace(&bytes);
    let metadata = Metadata::init(&bytes, &mut work).unwrap();
    for index in [0_u32, 2, 3, 4, 5, 6] {
        check_fixed_arity(&metadata, builder::id(count + index), index, builder::id(byte));
    }
    check_variant_choice(&metadata, builder::id(count + 2));
    for (length, prefix_length) in [(0_usize, 1_usize), (63, 1), (64, 2), (16_383, 2), (16_384, 4)]
    {
        let mut prefix = [0_u8; 17];
        let mut sequence_encoder =
            EncoderCursor::init_type(&metadata, builder::id(count + 7), prefix.len());
        assert_eq!(sequence_encoder.push_sequence(length, &mut prefix), Ok(prefix_length));
        let (decoded, _) = compact::decode::<u32>(&prefix[..prefix_length]).unwrap();
        assert_eq!(usize::try_from(decoded).unwrap(), length);
    }
    let mut long_output = [0xA5_u8; 5];
    let mut long_encoder =
        EncoderCursor::init_type(&metadata, builder::id(count + 7), long_output.len());
    let too_long = usize::try_from(u64::from(u32::MAX) + 1).unwrap();
    assert_eq!(
        long_encoder.push_sequence(too_long, &mut long_output),
        Err(EncodeError::LengthOverflow)
    );
    assert_eq!(long_output, [0xA5; 5]);
}

#[test]
fn native_bulk_cursor_preserves_state_when_disposable_scratch_is_written() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let call = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    let encoded = [call.pallet_index, call.call_index, 0];
    let truncated = [call.pallet_index, call.call_index, 4];
    let mut valid = ValueCursor::new(&metadata, metadata.call_ty(), &encoded);
    let mut sentinel = valid.next_node().unwrap().unwrap();
    sentinel.depth = 0xA5;
    let mut scratch = [sentinel; 4];
    let mut values = ValueCursor::new(&metadata, metadata.call_ty(), &truncated);
    let before = values;
    let failure = values.next_nodes(|node, slot| *slot = node, &mut scratch);
    assert_eq!(failure, Err(CursorError::Malformed));
    assert_eq!(values, before);
    let mut remaining = 1_u32;
    while valid.next_node().unwrap().is_some() {
        remaining += 1;
    }
    assert_eq!(remaining, 3);
}

/// Requires `node`, node `index` of a `System::remark` of three bytes, to cover its header in
/// `source` and to be the call, the remark, the sequence or one of its bytes.
fn check_remark_node(node: &Node<'_>, index: usize, source: &[u8]) {
    assert_eq!(node.encoded.as_ptr(), source[index..].as_ptr());
    assert_eq!(node.encoded, &source[index..=index]);
    let (value, child_count) = match index {
        0 | 1 => (Shape::Variant(0), 1),
        2 => (Shape::Sequence, 3),
        _ => {
            let byte = u8::try_from(index.checked_sub(2).unwrap()).unwrap();
            (Shape::Primitive(Scalar::U8(byte)), 0)
        }
    };
    assert_eq!(node.value, value);
    assert_eq!(node.child_count, child_count);
}

#[test]
fn streamed_aggregate_extents_cover_headers_and_require_exact_terminal_completion() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let call = [0_u8, 0, 12, 1, 2, 3];
    let trailing = [0_u8, 0, 12, 1, 2, 3, 0];
    for (case, source) in [&call[..], &trailing, &call[..5]].into_iter().enumerate() {
        let mut stream = ValueCursor::new(&metadata, metadata.call_ty(), source);
        let nodes = if case == 2 { 5 } else { 6 };
        for index in 0..nodes {
            let node = stream.next_node().unwrap().unwrap();
            check_remark_node(&node, index, source);
            if index + 1 < nodes {
                assert_eq!(stream.done(), Ok(false));
            }
        }
        if case == 0 {
            assert_eq!(stream.next_node(), Ok(None));
            assert_eq!(stream.done(), Ok(true));
        } else {
            let before = stream;
            assert_eq!(stream.next_node(), Err(CursorError::Malformed));
            assert_eq!(stream, before);
        }
    }
}

/// Checks that `type_id` is the nominal composite at `expected_path` around one `u64`.
fn check_nominal_u64(metadata: &Metadata<'_>, type_id: TypeId, expected_path: &[&[u8]; 3]) {
    let path: Vec<&[u8]> = metadata.path(type_id).unwrap().iter().map(Result::unwrap).collect();
    assert_eq!(path, expected_path);
    let encoded = [42_u8, 0, 0, 0, 0, 0, 0, 0];
    let mut cursor = ValueCursor::new(metadata, type_id, &encoded);
    let nominal = cursor.next_node().unwrap().unwrap();
    assert_eq!(
        (nominal.type_id, nominal.value, nominal.encoded),
        (type_id, Shape::Composite, &[][..])
    );
    let primitive = cursor.next_node().unwrap().unwrap();
    assert_eq!(primitive.value, Shape::Primitive(Scalar::U64(42)));
    assert_eq!((primitive.depth, primitive.encoded), (1, &encoded[..]));
    assert_eq!(cursor.next_node(), Ok(None));
}

#[test]
fn tao_and_alpha_balances_are_distinct_nominal_runtime_types() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    assert_eq!(metadata.spec_version(), 607);
    let tao = metadata.storage_value_type(b"Balances", b"TotalIssuance").unwrap();
    let alpha = metadata.storage_value_type(b"SubtensorModule", b"SubnetAlphaIn").unwrap();
    assert_ne!(tao, alpha);
    check_nominal_u64(&metadata, tao, &[b"subtensor_runtime_common", b"currency", b"TaoBalance"]);
    check_nominal_u64(
        &metadata,
        alpha,
        &[b"subtensor_runtime_common", b"currency", b"AlphaBalance"],
    );
}

#[test]
fn streamed_nominal_headers_preserve_cursor_state_on_every_primitive_truncation() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let entry = metadata.storage_entry_by_name(b"Balances", b"TotalIssuance").unwrap().unwrap();
    let StorageEntryType::Plain(type_id) = entry.entry.ty else { panic!("TotalIssuance is plain") };
    let encoded = [42_u8, 0, 0, 0, 0, 0, 0, 0];
    for length in 0..encoded.len() {
        let mut stream = ValueCursor::new(&metadata, type_id, &encoded[..length]);
        let header = stream.next_node().unwrap().unwrap();
        assert_eq!(header.value, Shape::Composite);
        assert_eq!(header.encoded, &[0_u8; 0]);
        let before = stream;
        assert_eq!(stream.next_node(), Err(CursorError::Malformed));
        assert_eq!(stream, before);
    }
}

/// Returns the pinned metadata with an aggregate of `kind` (0 composite, 4 tuple, 1 enum) of
/// `field_count` `u8` fields added twice, or after another enum, then the `u8` and the unit.
fn indexed_compound(kind: u8, field_count: u32, count: u32) -> Vec<u8> {
    let byte = count.checked_add(2).unwrap();
    let fields = usize::try_from(field_count).unwrap();
    let unnamed = vec![WireField::unnamed(byte); fields];
    let one = [WireField::unnamed(count.checked_add(3).unwrap())];
    let definition = match kind {
        0 => builder::composite(&unnamed),
        4 => builder::tuple(&vec![byte; fields]),
        _ => builder::variant(&[
            WireVariant { name: b"many", index: 7, fields: &unnamed },
            WireVariant { name: b"empty", index: 255, fields: &[] },
            WireVariant { name: b"one", index: 2, fields: &one },
        ]),
    };
    let earlier = if kind == 1 {
        builder::variant(&[WireVariant { name: b"other", index: 99, fields: &one }])
    } else {
        definition.clone()
    };
    builder::with_added_types(
        &[earlier, definition, builder::primitive(Primitive::U8), builder::tuple(&[])],
        None,
    )
}

/// Opens the aggregate of `kind` (0 composite, 4 tuple, 1 enum, its variant 7).
fn push_header(
    encoder: &mut EncoderCursor<'_>,
    kind: u8,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    match kind {
        0 => encoder.push_composite(output),
        4 => encoder.push_tuple(output),
        _ => encoder.push_variant(7, output),
    }
}

#[test]
fn typed_encoder_indexed_compound_walks_preserve_group_bounds_and_copied_state() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    for kind in [0_u8, 4, 1] {
        for field_count in [1_u32, 8, 32, 128] {
            let bytes = indexed_compound(kind, field_count, count);
            let mut work = builder::workspace(&bytes);
            let metadata = Metadata::init(&bytes, &mut work).unwrap();
            assert_eq!(
                metadata.resolve_definition(builder::id(count + 2)),
                Ok(TypeDef::Primitive(Primitive::U8))
            );
            let root = builder::id(count + u32::from(kind == 1));
            if kind == 1 {
                assert_eq!(metadata.canonical_fixed_size(root), Ok(None));
            }
            let header_len = usize::from(kind == 1);
            let fields = usize::try_from(field_count).unwrap();
            let mut output = [0xA5_u8; 129];
            let capacity = fields + header_len;
            let mut encoder = EncoderCursor::init_type(&metadata, root, capacity);
            let header = push_header(&mut encoder, kind, &mut output[..capacity]);
            assert_eq!(header, Ok(header_len));
            let mut copied = encoder;
            assert_eq!(encoder.expected_type(), Ok(Some(builder::id(count + 2))));
            for index in 0..fields {
                let value = u8::try_from(index * 17 % 256).unwrap();
                let required =
                    encoder.push_primitive(&Scalar::U8(value), &mut output[..capacity]).unwrap();
                let mut copy_output = output;
                assert_eq!(
                    copied.push_primitive(&Scalar::U8(value), &mut copy_output[..capacity]),
                    Ok(required)
                );
                assert_eq!(encoder, copied);
                assert_eq!(output[header_len + index], value);
            }
            assert_eq!(encoder.finalize(&mut output[..capacity]), Ok(capacity));
            assert_eq!(encoder.done(), Ok(true));
            assert_eq!(copied.done(), Ok(true));
        }
    }
}

#[test]
fn native_value_encoder_retains_range_admission_inside_an_active_compound() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let base_work = &mut builder::workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, base_work).unwrap();
    let str_id = (0..count)
        .find(|&id| {
            base.resolve_definition(builder::id(id)) == Ok(TypeDef::Primitive(Primitive::Str))
        })
        .unwrap();
    let bytes =
        builder::with_added_types(&[builder::composite(&[WireField::unnamed(str_id)])], None);
    let mut work = builder::workspace(&bytes);
    let metadata = Metadata::init(&bytes, &mut work).unwrap();
    assert_eq!(
        metadata.resolve_definition(builder::id(str_id)),
        Ok(TypeDef::Primitive(Primitive::Str))
    );
    let mut output = [0xA5_u8; 64];
    let mut encoder = EncoderCursor::init_type(&metadata, builder::id(count), output.len());
    assert_eq!(encoder.push_composite(&mut output), Ok(0));
    let mut copied = encoder;
    let mut copied_output = output;
    assert_eq!(encoder.push_primitive(&Scalar::Str(b"abc"), &mut output), Ok(4));
    assert_eq!(copied.push_primitive(&Scalar::Str(b"abc"), &mut copied_output), Ok(4));
    assert_eq!(encoder.finalize(&mut output), Ok(4));
    assert_eq!(copied.finalize(&mut copied_output), Ok(4));
    assert_eq!(&output[..4], b"\x0cabc");
    assert_eq!(output, copied_output);
}
