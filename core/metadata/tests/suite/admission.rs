//! Opening altered metadata: the pinned metadata with types, names or bodies changed, and what
//! initialization admits or rejects.

use bittensor_metadata::decode::census::{self, SizeError};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::StorageEntryType;
use bittensor_metadata::decode::{DecodeError, OpenError};
use bittensor_metadata::depth::{self, Depth};
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::registry::{Primitive, TypeDef, field, portable};
use bittensor_scale::compact;

use crate::builder::{self, FirstTypes, RegistryExtent};

/// How the enum of the name-validation test breaks its names, if it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NameFault {
    /// Every name is distinct.
    Distinct,
    /// The last variant's two fields share a name.
    DuplicateField,
    /// The last variant is named as the first.
    DuplicateVariant,
    /// The last variant names one field and not the other.
    MixedFields,
}

#[test]
fn initialization_indexes_reordered_portable_ids_and_rejects_sparse_duplicates() {
    let FirstTypes { type_count: _, first, second } = builder::first_types();
    let mut sparse = Vec::from(subtensor_metadata::METADATA);
    sparse[first] = 8;
    assert_eq!(builder::opens(&sparse), Err(builder::MALFORMED));
    let mut duplicate = Vec::from(subtensor_metadata::METADATA);
    duplicate[second] = 0;
    assert_eq!(builder::opens(&duplicate), Err(builder::MALFORMED));
    let mut reordered = Vec::from(subtensor_metadata::METADATA);
    reordered[first] = 4;
    reordered[second] = 0;
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(&reordered, &mut work).unwrap();
    assert_eq!(metadata.resolve(builder::id(1)).unwrap().type_id, builder::id(1));
    assert_eq!(metadata.resolve(builder::id(0)).unwrap().type_id, builder::id(0));
    let path: Vec<&[u8]> =
        metadata.path(builder::id(1)).unwrap().iter().map(Result::unwrap).collect();
    assert_eq!(path, [&b"sp_core"[..], b"crypto", b"AccountId32"]);
    assert!(metadata.path(builder::id(0)).unwrap().is_empty());
}

#[test]
fn initialization_rejects_split_extrinsic_and_outer_call_authorities() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let header = metadata.extrinsic_header().unwrap();
    let versions_end = builder::offset_of(subtensor_metadata::METADATA, header.supported_versions)
        + header.supported_versions.len();
    let call_at = versions_end + builder::compact_of(header.address_ty.get()).len();
    let call = header.call_ty.get();
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let replacement = if call + 1 < count
        && builder::compact_of(call + 1).len() == builder::compact_of(call).len()
    {
        call + 1
    } else {
        call - 1
    };
    let mut altered = Vec::from(subtensor_metadata::METADATA);
    builder::replace_compact_at(call, replacement, call_at, &mut altered);
    assert_eq!(builder::opens(&altered), Err(builder::MALFORMED));
}

#[test]
fn initialization_rejects_unmapped_outer_call_names_indexes_and_field_types() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let TypeDef::Variant(variants) = metadata.resolve_definition(metadata.call_ty()).unwrap()
    else {
        panic!("the outer call is an enum");
    };
    let system = variants.by_name(b"System").unwrap().unwrap();
    let mut renamed = Vec::from(subtensor_metadata::METADATA);
    renamed[builder::offset_of(subtensor_metadata::METADATA, system.name)] = b'X';
    assert_eq!(builder::opens(&renamed), Err(builder::MALFORMED));
    let fields = system.fields.bytes();
    let index_at = builder::offset_of(subtensor_metadata::METADATA, fields) + fields.len();
    assert_eq!(subtensor_metadata::METADATA[index_at], system.index);
    let mut reindexed = Vec::from(subtensor_metadata::METADATA);
    reindexed[index_at] = 0xFF;
    assert_eq!(builder::opens(&reindexed), Err(builder::MALFORMED));
    let field = system.fields.iter().next().unwrap().unwrap();
    assert_eq!(field.name, None);
    let field_at = builder::offset_of(subtensor_metadata::METADATA, fields) + 1;
    let field_id = field.ty.get();
    let replacement =
        if field_id + 1 < metadata.type_count() { field_id + 1 } else { field_id - 1 };
    let mut retyped = Vec::from(subtensor_metadata::METADATA);
    builder::replace_compact_at(field_id, replacement, field_at, &mut retyped);
    assert_eq!(builder::opens(&retyped), Err(builder::MALFORMED));
}

#[test]
fn index_stores_the_exact_definition_boundary_used_by_resolution() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let RegistryExtent { type_count: count, types_at, pallets_at: _ } =
        builder::registry_extent(subtensor_metadata::METADATA);
    let mut rest = &subtensor_metadata::METADATA[types_at..];
    let mut last = None;
    for _ in 0..count {
        let (decoded, after) = portable::decode_portable_type(rest, count).unwrap();
        last = Some(decoded);
        rest = after;
    }
    let direct = last.unwrap();
    assert_eq!(direct.type_id, builder::id(count - 1));
    assert_eq!(metadata.resolve(direct.type_id).unwrap().type_def, direct.type_def);
}

/// Returns the pinned metadata with one more path segment of `len` bytes `x` on the first type.
fn with_long_path_segment(len: usize) -> Vec<u8> {
    let FirstTypes { type_count: _, first, second: _ } = builder::first_types();
    let (_, rest) = compact::decode::<u32>(&subtensor_metadata::METADATA[first..]).unwrap();
    let path_count_at = builder::offset_of(subtensor_metadata::METADATA, rest);
    let (path_count, mut segments) = compact::decode::<u32>(rest).unwrap();
    let path_at = builder::offset_of(subtensor_metadata::METADATA, segments);
    for _ in 0..path_count {
        let (segment_len, after) = compact::decode::<u32>(segments).unwrap();
        segments = &after[usize::try_from(segment_len).unwrap()..];
    }
    let path_end = builder::offset_of(subtensor_metadata::METADATA, segments);
    let mut output = Vec::from(&subtensor_metadata::METADATA[..path_count_at]);
    builder::push_compact(u128::from(path_count.checked_add(1).unwrap()), &mut output);
    output.extend_from_slice(&subtensor_metadata::METADATA[path_at..path_end]);
    builder::push_compact(u128::try_from(len).unwrap(), &mut output);
    output.resize(output.len().checked_add(len).unwrap(), b'x');
    output.extend_from_slice(&subtensor_metadata::METADATA[path_end..]);
    output
}

#[test]
fn metadata_accepts_native_byte_extents_without_representation_caps() {
    let FirstTypes { type_count: _, first, second } = builder::first_types();
    let first_path_count = {
        let (_, rest) = compact::decode::<u32>(&subtensor_metadata::METADATA[first..]).unwrap();
        compact::decode::<u32>(rest).unwrap().0
    };
    let original_delta = second - first - 2;
    let lengths = [
        2046 - original_delta - 2,
        2047 - original_delta - 2,
        2048 - original_delta - 2,
        4096,
        1_048_575 - subtensor_metadata::METADATA.len() - 4,
        1_048_576 - subtensor_metadata::METADATA.len() - 4,
        1_048_577 - subtensor_metadata::METADATA.len() - 4,
        1_048_577,
    ];
    for (case, segment_len) in lengths.into_iter().enumerate() {
        let changed = with_long_path_segment(segment_len);
        if (4..=6).contains(&case) {
            assert_eq!(changed.len(), 1_048_575 + case - 4);
        }
        let required = census::workspace_len(&changed).unwrap();
        let mut work = vec![0_u8; required + 4];
        for alignment in 0..4 {
            let context = Metadata::init(&changed, &mut work[alignment..][..required]).unwrap();
            let path = context.resolve(builder::id(0)).unwrap().path;
            let last = path.iter().nth(usize::try_from(first_path_count).unwrap()).unwrap();
            assert_eq!(last.unwrap().len(), segment_len);
            assert_eq!(path.len(), first_path_count + 1);
            check_remark(&context);
        }
    }
}

/// Requires `metadata` to encode a `System::remark` of three bytes.
fn check_remark(metadata: &Metadata<'_>) {
    let call = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    let mut call_bytes = [0_u8; 8];
    let mut encoder = EncoderCursor::init_call(metadata, b"System", b"remark", 8).unwrap();
    assert_eq!(encoder.push_encoded(b"\x0c\x01\x02\x03", &mut call_bytes), Ok(6));
    let len = encoder.finalize(&mut call_bytes).unwrap();
    assert_eq!(&call_bytes[..len], &[call.pallet_index, call.call_index, 12, 1, 2, 3]);
}

#[test]
fn metadata_accepts_native_extension_identifier_extents() {
    let mut original_work = builder::workspace(subtensor_metadata::METADATA);
    let original = Metadata::init(subtensor_metadata::METADATA, &mut original_work).unwrap();
    let extension =
        original.transaction_extension_cursor().unwrap().next(&original).unwrap().unwrap();
    let name_at = builder::offset_of(subtensor_metadata::METADATA, extension.identifier);
    let prefix = builder::compact_of(u32::try_from(extension.identifier.len()).unwrap()).len();
    for length in [1_048_575_usize, 1_048_577] {
        let mut changed = Vec::from(&subtensor_metadata::METADATA[..name_at - prefix]);
        builder::push_compact(u128::try_from(length).unwrap(), &mut changed);
        changed.resize(changed.len() + length, b'x');
        changed.extend_from_slice(
            &subtensor_metadata::METADATA[name_at + extension.identifier.len()..],
        );
        let required = census::workspace_len(&changed).unwrap();
        let mut work = vec![0_u8; required + 4];
        for alignment in 0..4 {
            let context = Metadata::init(&changed, &mut work[alignment..][..required]).unwrap();
            let mut extensions = context.transaction_extension_cursor().unwrap();
            let first_extension = extensions.next(&context).unwrap().unwrap();
            assert_eq!(first_extension.identifier.len(), length);
            assert_eq!(first_extension.ty, extension.ty);
            assert_eq!(first_extension.implicit, extension.implicit);
        }
    }
}

#[test]
fn initialization_rejects_trailing_truncated_and_malformed_bodies() {
    let required = census::workspace_len(subtensor_metadata::METADATA).unwrap();
    let mut trailing = Vec::from(subtensor_metadata::METADATA);
    trailing.push(0);
    assert_eq!(census::workspace_len(&trailing), Ok(required));
    let truncated = &subtensor_metadata::METADATA[..subtensor_metadata::METADATA.len() - 1];
    assert_eq!(
        census::workspace_len(truncated),
        Err(SizeError::MalformedMetadata(DecodeError::Malformed))
    );
    let mut work = vec![0_u8; required];
    assert_eq!(Metadata::init(&trailing, &mut work), Err(builder::MALFORMED));
    assert_eq!(Metadata::init(truncated, &mut work), Err(builder::MALFORMED));
    let FirstTypes { type_count: _, first, second: _ } = builder::first_types();
    let mut malformed = Vec::from(subtensor_metadata::METADATA);
    malformed[first] = 8;
    assert_eq!(builder::opens(&malformed), Err(builder::MALFORMED));
    let valid = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let account = valid.storage_entry_by_name(b"System", b"Account").unwrap().unwrap();
    let StorageEntryType::Map(map) = account.entry.ty else { panic!("Account is a map") };
    let hashers = map.hashers;
    let hasher_at = builder::offset_of(subtensor_metadata::METADATA, hashers);
    for index in [7_u8, 0xFF] {
        let mut altered = Vec::from(subtensor_metadata::METADATA);
        altered[hasher_at] = index;
        let unknown = DecodeError::UnknownStorageHasher { index };
        assert_eq!(census::workspace_len(&altered), Err(SizeError::MalformedMetadata(unknown)));
        let mut altered_work = vec![0_u8; required];
        let opened = Metadata::init(&altered, &mut altered_work);
        assert_eq!(opened, Err(OpenError::MalformedMetadata(unknown)));
    }
}

#[test]
fn metadata_admission_rejects_an_unknown_sequence_child() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    for invalid in [false, true] {
        let element = if invalid { count + 1 } else { count - 1 };
        let encoded = builder::with_added_types(&[builder::sequence(element)], None);
        if invalid {
            let failure = SizeError::MalformedMetadata(DecodeError::Malformed);
            assert_eq!(census::workspace_len(&encoded), Err(failure));
        } else {
            let mut work = builder::workspace(&encoded);
            let metadata = Metadata::init(&encoded, &mut work).unwrap();
            let definition = metadata.resolve_definition(builder::id(count)).unwrap();
            assert_eq!(definition, TypeDef::Sequence(builder::id(count - 1)));
        }
    }
}

#[test]
fn native_metadata_indexes_preserve_high_wire_type_ids_and_dense_ranks() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let high = 1_u32 << 20_u32;
    let mut definitions =
        vec![builder::primitive(Primitive::U16); usize::try_from(high + 3 - count).unwrap()];
    definitions[usize::try_from(high + 1 - count).unwrap()] = builder::array(2, high + 2);
    definitions[usize::try_from(high - count).unwrap()] = builder::sequence(high + 1);
    let added = builder::with_added_types(&definitions, None);
    let mut pinned_work = builder::workspace(subtensor_metadata::METADATA);
    let source = Metadata::init(subtensor_metadata::METADATA, &mut pinned_work).unwrap();
    let extension = source.transaction_extension_cursor().unwrap().next(&source).unwrap().unwrap();
    let original_at = builder::offset_of(subtensor_metadata::METADATA, extension.identifier)
        + extension.identifier.len();
    let altered_at = original_at + added.len() - subtensor_metadata::METADATA.len();
    let old_length = builder::compact_of(extension.ty.get()).len();
    let mut bytes = Vec::from(&added[..altered_at]);
    bytes.extend(builder::compact_of(high));
    bytes.extend_from_slice(&added[altered_at + old_length..]);
    let mut work = builder::workspace(&bytes);
    let context = Metadata::init(&bytes, &mut work).unwrap();
    assert_eq!(context.type_count(), high + 3);
    assert_eq!(
        context.resolve_definition(builder::id(high)),
        Ok(TypeDef::Sequence(builder::id(high + 1)))
    );
    let high_index = usize::try_from(high).unwrap();
    assert!(context.extrinsic_type_accessible(high_index));
    assert!(context.extrinsic_type_accessible(high_index + 1));
    assert!(!context.extrinsic_type_accessible(high_index + 2));
    let rank = context.extrinsic_type_dense(builder::id(high)).unwrap().unwrap();
    assert_eq!(context.extrinsic_type_dense(builder::id(high + 1)), Ok(Some(rank + 1)));
}

#[test]
fn initialization_validates_selected_variant_documentation_before_indexed_lookup() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let context = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let call = context.call_encoding(b"System", b"remark").unwrap().unwrap();
    let mut reader = &subtensor_metadata::METADATA[call.next_field_offset..];
    for _ in 0..call.field_count {
        (_, reader) = field::decode_cursor(reader, context.type_count()).unwrap();
    }
    assert_eq!(reader[0], call.call_index);
    let (doc_count, reader) = compact::decode::<u32>(&reader[1..]).unwrap();
    assert_ne!(doc_count, 0);
    let (first_len, first) = compact::decode::<u32>(reader).unwrap();
    assert_ne!(first_len, 0);
    let mut changed = Vec::from(subtensor_metadata::METADATA);
    changed[builder::offset_of(subtensor_metadata::METADATA, first)] = 0xFF;
    let malformed = SizeError::MalformedMetadata(DecodeError::Malformed);
    assert_eq!(census::workspace_len(&changed), Err(malformed));
    assert_eq!(Metadata::init(&changed, &mut work), Err(builder::MALFORMED));
    let again = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let found = again.call_by_name(b"System", b"remark").unwrap().unwrap();
    assert_eq!(found.call.index, call.call_index);
}

#[test]
fn storage_indexes_preserve_the_full_wire_count_beyond_packed_ranges() {
    let base_storage = builder::counts(subtensor_metadata::METADATA).storage;
    for total in [262_143_usize, 262_144, 262_145] {
        let extra = total - base_storage;
        let bytes = builder::with_extra_system_storage(extra);
        assert_eq!(builder::counts(&bytes).storage, total);
        let required = census::workspace_len(&bytes).unwrap();
        let mut work = vec![0_u8; required + 3];
        for alignment in 0..4 {
            let context = Metadata::init(&bytes, &mut work[alignment..][..required]).unwrap();
            for index in [0, extra / 2, extra - 1] {
                let name = format!("Zz{index:06}");
                let found =
                    context.storage_entry_by_name(b"System", name.as_bytes()).unwrap().unwrap();
                assert_eq!(found.entry.ty, StorageEntryType::Plain(builder::id(0)));
            }
            assert!(context.storage_entry_by_name(b"System", b"Account").unwrap().is_some());
            check_remark(&context);
        }
        assert_eq!(
            Metadata::init(&bytes, &mut work[..required - 1]),
            Err(OpenError::InsufficientWorkspace)
        );
    }
}

#[test]
fn extension_emptiness_admits_root_depth_without_longest_path_loss() {
    let FirstTypes { type_count: count, first: _, second: _ } = builder::first_types();
    let maximum = u32::from(depth::MAX_TYPE_NESTING);
    for levels in [0, maximum - 1, maximum, maximum + 1] {
        let mut definitions =
            vec![builder::tuple(&(1..=levels).map(|index| count + index).collect::<Vec<_>>())];
        for index in 1..=levels {
            definitions.push(if index == levels {
                builder::tuple(&[])
            } else {
                builder::tuple(&[count + index + 1])
            });
        }
        let changed = builder::with_added_types(&definitions, Some(0));
        let mut work = builder::workspace(&changed);
        let opened = Metadata::init(&changed, &mut work);
        if levels > maximum {
            assert_eq!(opened, Err(builder::MALFORMED));
            continue;
        }
        let metadata = opened.unwrap();
        let value =
            metadata.transaction_extension_cursor().unwrap().next(&metadata).unwrap().unwrap();
        assert_eq!(metadata.zero_sized_at_depth(value.ty, Depth::ROOT), Ok(true));
        assert_eq!(metadata.zero_sized_at_depth(value.implicit, Depth::ROOT), Ok(true));
        assert_eq!(metadata.fixed_encoded_len(value.ty), Ok(Some(0)));
    }
}

/// Returns the fields of the last variant: two `bool`, named `x` and `y` unless `fault` says
/// otherwise.
fn last_variant_fields(fault: NameFault) -> Vec<u8> {
    let mut fields = vec![8];
    for (field, name) in [(0_u8, b"x"), (1, b"y")] {
        let named = fault != NameFault::MixedFields || field == 0;
        fields.push(u8::from(named));
        if named {
            builder::push_bytes(
                if fault == NameFault::DuplicateField { b"x" } else { name },
                &mut fields,
            );
        }
        fields.extend_from_slice(&[0, 0, 0]);
    }
    fields
}

/// Returns an enum of 256 variants `v0` to `v255`, the last with two fields, broken as `fault`
/// says.
fn many_variants(fault: NameFault) -> Vec<u8> {
    let mut definition = vec![1];
    builder::push_compact(256, &mut definition);
    for index in 0..=255_u8 {
        let name = if fault == NameFault::DuplicateVariant && index == 255 {
            String::from("v0")
        } else {
            format!("v{index}")
        };
        builder::push_bytes(name.as_bytes(), &mut definition);
        if index == 255 {
            definition.extend(last_variant_fields(fault));
        } else {
            definition.push(0);
        }
        definition.extend_from_slice(&[index, 0]);
    }
    definition
}

/// Requires the last type of `metadata` to be the enum of 256 variants, the last with two
/// fields.
fn check_many_variants(metadata: &Metadata<'_>) {
    let last = builder::id(metadata.type_count().checked_sub(1).unwrap());
    let TypeDef::Variant(variants) = metadata.resolve_definition(last).unwrap() else {
        panic!("the added type is an enum");
    };
    assert_eq!(variants.len(), 256);
    assert_eq!(variants.by_index(255).unwrap().unwrap().fields.len(), 2);
}

#[test]
fn variant_names_and_fields_validate_in_one_measured_scratch_region() {
    let faults = [
        NameFault::Distinct,
        NameFault::DuplicateField,
        NameFault::DuplicateVariant,
        NameFault::MixedFields,
    ];
    for fault in faults {
        let changed = builder::with_added_types(&[many_variants(fault)], None);
        let required = census::workspace_len(&changed).unwrap();
        let mut work = vec![0_u8; required + 3];
        for offset in 0..4 {
            let opened = Metadata::init(&changed, &mut work[offset..][..required]);
            if fault == NameFault::Distinct {
                check_many_variants(&opened.unwrap());
            } else {
                assert_eq!(opened, Err(builder::MALFORMED));
            }
        }
    }
}

/// Requires the pinned metadata to be rejected once the first name `target` after `section`
/// is renamed `replacement`.
fn renamed_is_malformed(section: usize, target: &[u8], replacement: &[u8]) {
    assert_eq!(target.len(), replacement.len());
    let mut encoded = builder::compact_of(u32::try_from(target.len()).unwrap());
    encoded.extend_from_slice(target);
    let offset = (section..subtensor_metadata::METADATA.len())
        .find(|&start| subtensor_metadata::METADATA[start..].starts_with(&encoded))
        .unwrap();
    let mut altered = Vec::from(subtensor_metadata::METADATA);
    let name_at = offset.checked_add(encoded.len()).unwrap().checked_sub(target.len()).unwrap();
    builder::overwrite(replacement, name_at, &mut altered);
    assert_eq!(builder::opens(&altered), Err(builder::MALFORMED));
}

#[test]
fn initialization_rejects_duplicate_and_missing_names_in_every_directory() {
    let pallets_at = builder::registry_extent(subtensor_metadata::METADATA).pallets_at;
    renamed_is_malformed(pallets_at, b"AllExtrinsicsLen", b"InherentsApplied");
    renamed_is_malformed(pallets_at, b"InitialMaxDifficulty", b"InitialEmissionValue");
    renamed_is_malformed(pallets_at, b"Version", b"Xersion");
    renamed_is_malformed(pallets_at, b"SS58Prefix", b"XS58Prefix");
    renamed_is_malformed(pallets_at, b"CheckMortality", b"CheckTxVersion");
    renamed_is_malformed(pallets_at, b"EthereumRuntimeRPCApi", b"TransactionPaymentApi");
    assert_eq!(subtensor_metadata::METADATA.last(), Some(&0));
    for (second, duplicate) in [(b'b', false), (b'a', true)] {
        let mut altered =
            Vec::from(&subtensor_metadata::METADATA[..subtensor_metadata::METADATA.len() - 1]);
        altered.extend_from_slice(&[0x08, 0x04, b'a', 0x00, 0x00, 0x04, second, 0x00, 0x00]);
        if duplicate {
            assert_eq!(builder::opens(&altered), Err(builder::MALFORMED));
        } else {
            assert_eq!(builder::opens(&altered), Ok(()));
        }
    }
}
