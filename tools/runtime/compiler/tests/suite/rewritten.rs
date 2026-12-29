//! Metadata evolution tests that add types to the pinned registry or rewrite its entries.

use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::registry::{TypeDef, TypeId, portable};
use bittensor_metadata::value::walk;
use bittensor_runtime_compiler::header::layout::FieldType;
use bittensor_runtime_compiler::header::{self, Target};
use bittensor_runtime_compiler::model::operation::OperationDefinition;
use bittensor_runtime_compiler::model::{self, Model, PathOwnership};

use crate::patch::{self, Naming};

/// Appends the entry `id`: the unit tuple, a compact of it, `str`, or the record `UnitRecord`
/// of a `marker` unit and a `text` string.
fn push_unit_entry(writer: &mut Vec<u8>, count: u32, index: u32) {
    patch::push_compact(writer, patch::added(count, index));
    match index {
        3 => {
            patch::push_compact(writer, 1);
            patch::push_text(writer, b"UnitRecord");
        }
        _ => patch::push_compact(writer, 0),
    }
    writer.push(0);
    match index {
        0 => writer.extend_from_slice(&[4, 0]),
        1 => {
            writer.push(6);
            patch::push_compact(writer, count);
        }
        2 => writer.extend_from_slice(&[5, 2]),
        _ => {
            writer.push(0);
            patch::push_compact(writer, 2);
            for (field, name) in [b"marker".as_slice(), b"text"].into_iter().enumerate() {
                writer.push(1);
                patch::push_text(writer, name);
                patch::push_compact(
                    writer,
                    patch::added(count, patch::added(1, u32::try_from(field).unwrap())),
                );
                writer.extend_from_slice(&[0, 0]);
            }
        }
    }
    writer.push(0);
}

#[test]
fn compact_unit_records_remain_inhabited_after_metadata_admission() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let (first, end, count) = patch::registry(subtensor_metadata::METADATA);
    let method = base.runtime_api_method_by_name(b"Core", b"execute_block").unwrap().unwrap();
    let params: Vec<_> = method.params.into_iter().map(Result::unwrap).collect();
    assert_eq!(params.len(), 1);
    assert_eq!(params[0].name, b"block");
    let argument_type_at = patch::after(
        patch::offset_in(subtensor_metadata::METADATA, params[0].name),
        params[0].name.len(),
    );
    let argument_type_end = patch::after(
        argument_type_at,
        patch::read_compact(&subtensor_metadata::METADATA[argument_type_at..]).0,
    );

    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..5]);
    patch::push_compact(&mut bytes, patch::added(count, 4));
    bytes.extend_from_slice(&subtensor_metadata::METADATA[first..end]);
    for index in 0..4 {
        push_unit_entry(&mut bytes, count, index);
    }
    bytes.extend_from_slice(&subtensor_metadata::METADATA[end..argument_type_at]);
    patch::push_compact(&mut bytes, patch::added(count, 3));
    bytes.extend_from_slice(&subtensor_metadata::METADATA[argument_type_end..]);
    let mut changed_workspace = Vec::new();
    let value = patch::open(&bytes, &mut changed_workspace);
    let record = TypeId::new(patch::added(count, 3));
    walk::validate(&value, record, &[12, b'a', b'b', b'c']).unwrap();
    let model = model::derive(&value).unwrap();
    assert!(model.type_by_id(record).unwrap().inhabited);
    let target = header::lower(&model).unwrap();
    let operation = target
        .operations
        .iter()
        .find(|operation| operation.source == "Core.execute_block")
        .unwrap();
    let input = operation.input.as_ref().unwrap();
    assert_eq!(input.fields.len(), 1);
    assert!(matches!(input.fields[0].ty, FieldType::Named(_)));
}

/// Returns the pinned metadata with `System.remark` taking a sequence of a new zero-sized type,
/// a `CompilerUnit` composite when `named`, else the unit tuple.
fn remark_of_units(base: &Metadata<'_>, named: Naming) -> Vec<u8> {
    let (first, end, count) = patch::registry(subtensor_metadata::METADATA);
    let remark = base.call_by_name(b"System", b"remark").unwrap().unwrap();
    let field = remark.call.fields.into_iter().next().unwrap().unwrap();
    let name = field.name.unwrap();
    let type_at = patch::after(patch::offset_in(subtensor_metadata::METADATA, name), name.len());
    let (type_len, ty) = patch::read_compact(&subtensor_metadata::METADATA[type_at..]);
    assert_eq!(ty, field.ty.get());
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..5]);
    patch::push_compact(&mut bytes, patch::added(count, 2));
    bytes.extend_from_slice(&subtensor_metadata::METADATA[first..type_at]);
    patch::push_compact(&mut bytes, patch::added(count, 1));
    bytes.extend_from_slice(&subtensor_metadata::METADATA[patch::after(type_at, type_len)..end]);
    patch::push_compact(&mut bytes, count);
    match named {
        Naming::Named => {
            patch::push_compact(&mut bytes, 1);
            patch::push_text(&mut bytes, b"CompilerUnit");
            bytes.extend_from_slice(&[0, 0, 0, 0]);
        }
        Naming::Pathless => {
            patch::push_compact(&mut bytes, 0);
            bytes.extend_from_slice(&[0, 4, 0, 0]);
        }
    }
    patch::push_compact(&mut bytes, patch::added(count, 1));
    bytes.extend_from_slice(&[0, 0, 2]);
    patch::push_compact(&mut bytes, count);
    bytes.push(0);
    bytes.extend_from_slice(&subtensor_metadata::METADATA[end..]);
    bytes
}

#[test]
fn admitted_zero_sized_sequence_inputs_use_length_only_slice_carriers() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let count = base.type_count();
    for named in [Naming::Pathless, Naming::Named] {
        let bytes = remark_of_units(&base, named);
        let mut changed_workspace = Vec::new();
        let changed = patch::open(&bytes, &mut changed_workspace);
        let remark = changed.call_by_name(b"System", b"remark").unwrap().unwrap();
        let field = remark.call.fields.into_iter().next().unwrap().unwrap();
        assert_eq!(field.ty, TypeId::new(patch::added(count, 1)));
        let model = model::derive(&changed).unwrap();
        assert_eq!(model.type_by_id(TypeId::new(count)).unwrap().fixed_size, Some(0));
        let never =
            model.type_by_id(patch::type_by_path(&changed, &[b"sp_core", b"Void"])).unwrap();
        assert!(!never.inhabited);
        assert_ne!(never.fixed_size, Some(0));
        let expected_slice = match named {
            Naming::Pathless => {
                "typedef struct BtSubtensorUnitSlice {\n  size_t len;\n} BtSubtensorUnitSlice;"
            }
            Naming::Named => {
                "typedef struct BtSubtensorCompilerUnitSlice {\n  size_t len;\n} BtSubtensorCompilerUnitSlice;"
            }
        };
        assert!(patch::header_of(&model).contains(expected_slice));
    }
}

#[test]
fn aliased_bit_order_types_keep_their_original_paths() {
    let (first, end, count) = patch::registry(subtensor_metadata::METADATA);
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..5]);
    patch::push_compact(&mut bytes, patch::added(count, 5));
    bytes.extend_from_slice(&subtensor_metadata::METADATA[first..end]);
    for index in 0..5 {
        patch::push_compact(&mut bytes, patch::added(count, index));
        let order = index == 1 || index == 2;
        if order {
            patch::push_compact(&mut bytes, 3);
            for segment in [b"bitvec".as_slice(), b"order", b"Lsb0"] {
                patch::push_text(&mut bytes, segment);
            }
        } else {
            patch::push_compact(&mut bytes, 0);
        }
        bytes.push(0);
        match index {
            0 => bytes.extend_from_slice(&[5, 3]),
            1 | 2 => bytes.extend_from_slice(&[4, 0]),
            _ => {
                bytes.push(7);
                patch::push_compact(&mut bytes, count);
                patch::push_compact(&mut bytes, patch::added(count, index.checked_sub(2).unwrap()));
            }
        }
        bytes.push(0);
    }
    assert_eq!(subtensor_metadata::METADATA.last(), Some(&0));
    bytes.extend_from_slice(
        &subtensor_metadata::METADATA[end..patch::before(subtensor_metadata::METADATA.len(), 1)],
    );
    patch::push_compact(&mut bytes, 2);
    for (index, name) in [b"AliasBitsA".as_slice(), b"AliasBitsB"].into_iter().enumerate() {
        patch::push_text(&mut bytes, name);
        patch::push_compact(&mut bytes, patch::added(count, 3) + u32::try_from(index).unwrap());
        patch::push_text(&mut bytes, &[0]);
    }
    let mut workspace = Vec::new();
    let value = patch::open(&bytes, &mut workspace);
    let model = model::derive(&value).unwrap();
    let _: Target<'_> = header::lower(&model).unwrap();
    for offset in 1..3 {
        let ty = model.type_by_id(TypeId::new(patch::added(count, offset))).unwrap();
        assert_eq!(ty.path, [b"bitvec".as_slice(), b"order", b"Lsb0"]);
        assert_eq!(ty.source.type_id, TypeId::new(patch::added(count, offset)));
    }
    let alias = model.type_by_id(TypeId::new(patch::added(count, 2))).unwrap();
    assert_eq!(alias.path_ownership, PathOwnership::Alias);
}

/// Returns the pinned metadata with the path of every recursive type of `original` stripped,
/// keeping the outer call's when `root` is `Named`, and how many were stripped.
fn strip_recursive_paths(original: &Model<'_>, root: Naming) -> (Vec<u8>, usize) {
    let (first, end, count) = patch::registry(subtensor_metadata::METADATA);
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..first]);
    let mut stripped: usize = 0;
    let mut at = first;
    for _ in 0..count {
        let rest = portable::decode_portable_type(&subtensor_metadata::METADATA[at..end], count)
            .unwrap()
            .1;
        let entry_end = patch::before(end, rest.len());
        let (id_len, id) = patch::read_compact(&subtensor_metadata::METADATA[at..]);
        let path_start = patch::after(at, id_len);
        let (count_len, segments) =
            patch::read_compact(&subtensor_metadata::METADATA[path_start..]);
        let mut path_end = patch::after(path_start, count_len);
        for _ in 0..segments {
            let (text_len, text) = patch::read_compact(&subtensor_metadata::METADATA[path_end..]);
            path_end =
                patch::after(path_end, patch::after(text_len, usize::try_from(text).unwrap()));
        }
        let ty = original.type_by_id(TypeId::new(id));
        let kept_root = matches!(root, Naming::Named) && TypeId::new(id) == original.outer_call;
        let strip = ty.is_some_and(|ty| ty.recursive && !ty.path.is_empty()) && !kept_root;
        if strip {
            bytes.extend_from_slice(&subtensor_metadata::METADATA[at..path_start]);
            patch::push_compact(&mut bytes, 0);
            bytes.extend_from_slice(&subtensor_metadata::METADATA[path_end..entry_end]);
            stripped = patch::after(stripped, 1);
        } else {
            bytes.extend_from_slice(&subtensor_metadata::METADATA[at..entry_end]);
        }
        at = entry_end;
    }
    bytes.extend_from_slice(&subtensor_metadata::METADATA[end..]);
    (bytes, stripped)
}

#[test]
fn recursive_inputs_close_cycles_without_scale_info_paths() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let original = model::derive(&base).unwrap();
    for root in [Naming::Named, Naming::Pathless] {
        let (bytes, stripped) = strip_recursive_paths(&original, root);
        assert_ne!(stripped, 0);
        let mut changed_workspace = Vec::new();
        let changed = patch::open(&bytes, &mut changed_workspace);
        let model = model::derive(&changed).unwrap();
        assert_eq!(changed.type_count(), base.type_count());
        assert_eq!(model.types.len(), original.types.len());
        assert_eq!(model.operations.len(), original.operations.len());
        for index in 0..base.type_count() {
            let id = TypeId::new(index);
            assert_eq!(changed.resolve(id).unwrap().type_def, base.resolve(id).unwrap().type_def);
        }
        // reason: both models keep the same number of types, checked above.
        for (before, after) in original.types.iter().zip(&model.types) {
            assert_eq!(before.source.type_id, after.source.type_id);
            assert_eq!(before.recursive, after.recursive);
            assert_eq!(before.fixed_size, after.fixed_size);
            assert_eq!(before.reachable_from_input, after.reachable_from_input);
        }
        let header = patch::header_of(&model);
        let has_named_call = header.contains("BtSubtensorRuntimeCall");
        assert_eq!(has_named_call, matches!(root, Naming::Named));
    }
}

/// Appends the two equal types `alias` of one `value` field of `child`.
fn push_aliases(bytes: &mut Vec<u8>, count: u32, alias: &[u8], child: u32) {
    for index in 0..2 {
        patch::push_compact(bytes, patch::added(count, index));
        patch::push_compact(bytes, 1);
        patch::push_text(bytes, alias);
        bytes.extend_from_slice(&[0, 0, 4, 1]);
        patch::push_text(bytes, b"value");
        patch::push_compact(bytes, child);
        bytes.extend_from_slice(&[0, 0, 0]);
    }
}

/// Returns the pinned metadata with two equal types `AliasCount` of a `u32`, or, `Named`, two
/// equal types `AliasBytes` of an `AliasChild` byte sequence that `System.remark` takes, each
/// reached by a custom value.
fn equal_aliases(base: &Metadata<'_>, dynamic: Naming) -> Vec<u8> {
    let (first, end, count) = patch::registry(subtensor_metadata::METADATA);
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..5]);
    match dynamic {
        Naming::Named => {
            patch::push_compact(&mut bytes, patch::added(count, 3));
            let remark = base.call_by_name(b"System", b"remark").unwrap().unwrap();
            let field = remark.call.fields.into_iter().next().unwrap().unwrap();
            let name = field.name.unwrap();
            let type_at =
                patch::after(patch::offset_in(subtensor_metadata::METADATA, name), name.len());
            let (type_len, _) = patch::read_compact(&subtensor_metadata::METADATA[type_at..]);
            bytes.extend_from_slice(&subtensor_metadata::METADATA[first..type_at]);
            patch::push_compact(&mut bytes, patch::added(count, 1));
            bytes.extend_from_slice(
                &subtensor_metadata::METADATA[patch::after(type_at, type_len)..end],
            );
            push_aliases(&mut bytes, count, b"AliasBytes", patch::added(count, 2));
            patch::push_compact(&mut bytes, patch::added(count, 2));
            patch::push_compact(&mut bytes, 1);
            patch::push_text(&mut bytes, b"AliasChild");
            bytes.extend_from_slice(&[0, 2]);
            patch::push_compact(&mut bytes, 2);
            bytes.push(0);
        }
        Naming::Pathless => {
            patch::push_compact(&mut bytes, patch::added(count, 2));
            bytes.extend_from_slice(&subtensor_metadata::METADATA[first..end]);
            push_aliases(&mut bytes, count, b"AliasCount", 4);
        }
    }
    assert_eq!(subtensor_metadata::METADATA.last(), Some(&0));
    bytes.extend_from_slice(
        &subtensor_metadata::METADATA[end..patch::before(subtensor_metadata::METADATA.len(), 1)],
    );
    patch::push_compact(&mut bytes, 2);
    for (index, name) in [b"AliasCountA".as_slice(), b"AliasCountB"].into_iter().enumerate() {
        patch::push_text(&mut bytes, name);
        patch::push_compact(&mut bytes, patch::added(count, u32::try_from(index).unwrap()));
        match dynamic {
            Naming::Named => patch::push_text(&mut bytes, &[8, 1, 2]),
            Naming::Pathless => patch::push_text(&mut bytes, &[1, 0, 0, 0]),
        }
    }
    bytes
}

#[test]
fn equal_scale_info_aliases_keep_their_owner() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let count = base.type_count();
    for (dynamic, alias) in [(Naming::Pathless, b"AliasCount"), (Naming::Named, b"AliasBytes")] {
        let bytes = equal_aliases(&base, dynamic);
        let mut changed_workspace = Vec::new();
        let value = patch::open(&bytes, &mut changed_workspace);
        let model = model::derive(&value).unwrap();
        let first = TypeId::new(count);
        let second = TypeId::new(patch::added(count, 1));
        assert_eq!(model.path_owner(second).unwrap().value.source.type_id, first);
        assert_eq!(model.type_by_id(second).unwrap().path_ownership, PathOwnership::Alias);
        for id in [first, second] {
            assert_eq!(model.type_by_id(id).unwrap().path, [alias.as_slice()]);
        }
        let _: Target<'_> = header::lower(&model).unwrap();
    }
}

/// Returns the pinned metadata with a path on every pathless type and, after them, a byte, a
/// sequence of it, pathless unless `named`, and a `PathlessRecord` of `items` of that sequence,
/// which a custom value holds.
fn pathless_sequence(named: Naming) -> Vec<u8> {
    let (first, end, count) = patch::registry(subtensor_metadata::METADATA);
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..5]);
    patch::push_compact(&mut bytes, patch::added(count, 3));
    let mut at = first;
    for index in 0..count {
        let rest = portable::decode_portable_type(&subtensor_metadata::METADATA[at..end], count)
            .unwrap()
            .1;
        let entry_end = patch::before(end, rest.len());
        let path_start =
            patch::after(at, patch::read_compact(&subtensor_metadata::METADATA[at..]).0);
        if subtensor_metadata::METADATA[path_start] == 0 {
            bytes.extend_from_slice(&subtensor_metadata::METADATA[at..path_start]);
            patch::push_compact(&mut bytes, 1);
            patch::push_text(&mut bytes, format!("PathlessControl{index}").as_bytes());
            bytes.extend_from_slice(
                &subtensor_metadata::METADATA[patch::after(path_start, 1)..entry_end],
            );
        } else {
            bytes.extend_from_slice(&subtensor_metadata::METADATA[at..entry_end]);
        }
        at = entry_end;
    }
    let names = [b"PathlessByte".as_slice(), b"PathlessSequence", b"PathlessRecord"];
    for (index, name) in (0_u32..).zip(names) {
        patch::push_compact(&mut bytes, patch::added(count, index));
        if matches!(named, Naming::Named) || index != 1 {
            patch::push_compact(&mut bytes, 1);
            patch::push_text(&mut bytes, name);
        } else {
            patch::push_compact(&mut bytes, 0);
        }
        bytes.push(0);
        match index {
            0 => bytes.extend_from_slice(&[5, 3]),
            1 => {
                bytes.push(2);
                patch::push_compact(&mut bytes, count);
            }
            _ => {
                bytes.extend_from_slice(&[0, 4, 1]);
                patch::push_text(&mut bytes, b"items");
                patch::push_compact(&mut bytes, patch::added(count, 1));
                bytes.extend_from_slice(&[0, 0]);
            }
        }
        bytes.push(0);
    }
    assert_eq!(subtensor_metadata::METADATA.last(), Some(&0));
    bytes.extend_from_slice(
        &subtensor_metadata::METADATA[end..patch::before(subtensor_metadata::METADATA.len(), 1)],
    );
    patch::push_compact(&mut bytes, 1);
    patch::push_text(&mut bytes, b"PathlessSequence");
    patch::push_compact(&mut bytes, patch::added(count, 2));
    patch::push_text(&mut bytes, &[4, 42]);
    bytes
}

#[test]
fn a_pathless_sequence_uses_its_field_context_after_metadata_admission() {
    let count = patch::registry(subtensor_metadata::METADATA).2;
    let sequence = TypeId::new(patch::added(count, 1));
    for named in [Naming::Named, Naming::Pathless] {
        let is_named = matches!(named, Naming::Named);
        let bytes = pathless_sequence(named);
        let mut workspace = Vec::new();
        let value = patch::open(&bytes, &mut workspace);
        assert_eq!(value.type_count(), patch::added(count, 3));
        assert_eq!(value.path(sequence).unwrap().len(), u32::from(is_named));
        assert_eq!(
            value.resolve(sequence).unwrap().type_def,
            TypeDef::Sequence(TypeId::new(count))
        );
        walk::validate(&value, TypeId::new(patch::added(count, 2)), &[4, 42]).unwrap();
        let model = model::derive(&value).unwrap();
        let last = &model.operations.last().unwrap().definition;
        let OperationDefinition::CustomValue { output, value: custom } = last else {
            panic!("the last operation is not the custom value");
        };
        assert_eq!(*output, TypeId::new(patch::added(count, 2)));
        assert_eq!(*custom, [4, 42]);
        let empty_paths = model.types.iter().filter(|ty| ty.path.is_empty()).count();
        assert_eq!(empty_paths, usize::from(!is_named));
        assert_eq!(model.path_owner(sequence).is_some(), is_named);
        let ownership = model.type_by_id(sequence).unwrap().path_ownership;
        let expected = if is_named { PathOwnership::Owner } else { PathOwnership::Anonymous };
        assert_eq!(ownership, expected);
        let cursor = if is_named { "PathlessSequenceCursor" } else { "PathlessByteCursor" };
        let header = patch::header_of(&model);
        assert!(header.contains(&format!("BtSubtensor{cursor}")));
    }
}

#[test]
fn variant_inputs_keep_one_digest_item_input_role() {
    let mut workspace = Vec::new();
    let source = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let digest_item_id =
        patch::type_by_path(&source, &[b"sp_runtime", b"generic", b"digest", b"DigestItem"]);
    let model = model::derive(&source).unwrap();
    let target = header::lower(&model).unwrap();
    let roles = target
        .dynamic_types
        .iter()
        .filter(|declaration| {
            declaration.type_id == Some(digest_item_id)
                && declaration.source == "sp_runtime.generic.digest.DigestItem"
        })
        .count();
    assert_eq!(roles, 1);
}
