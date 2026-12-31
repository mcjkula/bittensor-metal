//! The pinned metadata opened and queried across its registry, pallets, and extensions.

use bittensor_metadata::decode::header::Version;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::Pallet;
use bittensor_metadata::decode::{
    DecodeError, FixedSizeError, ItemError, OpenError, QueryError, Scope, VariantError, census,
};
use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::field::Field;
use bittensor_metadata::registry::sequence::Element as _;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId, portable};
use bittensor_scale::{compact, sequence};

/// The malformed-metadata error of a rejected open.
const MALFORMED: OpenError = OpenError::MalformedMetadata(DecodeError::Malformed);

/// Bytes of the metadata magic and version ahead of the type registry.
const HEADER_BYTES: usize = 5;

/// The pinned metadata's transaction extensions, in the order a signed v4 extrinsic encodes them.
const EXTENSIONS: [(&[u8], u32); 14] = [
    (b"CheckNonZeroSender", 451),
    (b"CheckSpecVersion", 452),
    (b"CheckTxVersion", 453),
    (b"CheckGenesis", 454),
    (b"CheckMortality", 455),
    (b"CheckNonce", 457),
    (b"CheckWeight", 458),
    (b"ChargeTransactionPayment", 461),
    (b"SudoTransactionExtension", 462),
    (b"CheckShieldedTxValidity", 463),
    (b"SubtensorTransactionExtension", 464),
    (b"DrandPriority", 465),
    (b"CheckPqBinding", 466),
    (b"CheckMetadataHash", 467),
];

fn workspace(bytes: &[u8]) -> Vec<u8> {
    vec![0_u8; census::workspace_len(bytes).unwrap()]
}

/// Returns the offset of `part` within `whole`, which must contain it.
fn offset_of(whole: &[u8], part: &[u8]) -> usize {
    part.as_ptr().addr().checked_sub(whole.as_ptr().addr()).unwrap()
}

fn position(haystack: &[u8], needle: &[u8]) -> usize {
    (0..haystack.len()).find(|&start| haystack[start..].starts_with(needle)).unwrap()
}

fn sum(left: usize, right: usize) -> usize {
    left.checked_add(right).unwrap()
}

/// Returns the bytes of the registry's type count and its offset just past them.
fn type_count() -> (u32, usize) {
    let after_header = &subtensor_metadata::METADATA[HEADER_BYTES..];
    let (count, rest) = compact::decode::<u32>(after_header).unwrap();
    (count, offset_of(subtensor_metadata::METADATA, rest))
}

fn compact_bytes(value: u32) -> Vec<u8> {
    let mut encoded = [0_u8; 5];
    let len = compact::encode_into(u128::from(value), &mut encoded).unwrap();
    Vec::from(&encoded[..len])
}

/// Returns the named field of a composite, which must have it.
fn field_named<'bytes>(definition: &TypeDef<'bytes>, name: &[u8]) -> Field<'bytes> {
    let TypeDef::Composite(fields) = *definition else { panic!("not a composite") };
    for field in &fields {
        let field = field.unwrap();
        if field.name == Some(name) {
            return field;
        }
    }
    panic!("no such field")
}

/// Returns the offsets of `spec_version` and `transaction_version` in the encoded runtime
/// version `value`, which follows the `sp_version::RuntimeVersion` field order.
fn integer_offsets(value: &[u8]) -> [usize; 2] {
    let (spec_name_len, rest) = compact::decode::<u32>(value).unwrap();
    let rest = &rest[usize::try_from(spec_name_len).unwrap()..];
    let (impl_name_len, rest) = compact::decode::<u32>(rest).unwrap();
    let rest = &rest[usize::try_from(impl_name_len).unwrap()..];
    let spec_version = sum(offset_of(value, rest), 4);
    let (api_count, rest) = compact::decode::<u32>(&rest[12..]).unwrap();
    let apis_len = usize::try_from(api_count).unwrap().checked_mul(12).unwrap();
    [spec_version, sum(offset_of(value, rest), apis_len)]
}

#[test]
fn the_pinned_metadata_retains_its_supported_extrinsic_versions() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    assert_eq!(metadata.extrinsic().unwrap().header.supported_versions, &[4, 5]);
}

#[test]
fn the_transaction_extension_cursor_follows_the_pinned_order() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let mut extensions = metadata.transaction_extension_cursor().unwrap();
    for (identifier, ty) in EXTENSIONS {
        let extension = extensions.next(&metadata).unwrap().unwrap();
        assert_eq!(extension.identifier, identifier);
        assert_eq!(extension.ty, TypeId::new(ty));
    }
    assert_eq!(extensions.next(&metadata), Ok(None));
}

#[test]
fn the_supported_extrinsic_version_order_is_kept() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let versions = metadata.extrinsic().unwrap().header.supported_versions;
    let at = offset_of(subtensor_metadata::METADATA, versions);
    let mut altered = Vec::from(subtensor_metadata::METADATA);
    altered[at] = 5;
    altered[sum(at, 1)] = 4;
    let mut altered_work = workspace(&altered);
    let reordered = Metadata::init(&altered, &mut altered_work).unwrap();
    assert_eq!(reordered.extrinsic().unwrap().header.supported_versions, &[5, 4]);
}

#[test]
fn a_registry_string_that_is_not_utf8_is_rejected() {
    let mut work = workspace(subtensor_metadata::METADATA);
    // reason: 0xff is never legal in UTF-8, so overwriting one byte of a registry string
    // invalidates that string and leaves every length, offset and type id unchanged.
    let markers: [&[u8]; 4] = [b"sufficients", b"providers", b"add_stake", b"See [`Pallet::"];
    for marker in markers {
        let mut corrupted = Vec::from(subtensor_metadata::METADATA);
        corrupted[position(subtensor_metadata::METADATA, marker)] = 0xFF;
        assert_eq!(Metadata::init(&corrupted, &mut work), Err(MALFORMED));
    }
}

#[test]
fn the_pinned_metadata_is_borrowed_and_reports_its_runtime_version() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    assert_eq!(metadata.bytes().as_ptr(), subtensor_metadata::METADATA.as_ptr());
    assert_eq!(metadata.bytes().len(), subtensor_metadata::METADATA.len());
    assert_eq!(metadata.spec_name(), b"node-subtensor");
    assert_eq!(metadata.spec_version(), 607);
    assert_eq!(metadata.transaction_version(), 3);
    assert_eq!(metadata.ss58_prefix(), 42);
    assert_eq!(metadata.type_count(), 994);
    assert!((0..994).any(|index| metadata.extrinsic_type_accessible(index)));
}

#[test]
fn directory_lookups_find_storage_entries_and_calls_by_name() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let entry = metadata.storage_entry_by_name(b"SubtensorModule", b"TotalNetworks").unwrap();
    assert_eq!(entry.unwrap().entry.name, b"TotalNetworks");
    assert_eq!(metadata.storage_entry_by_name(b"SubtensorModule", b"not_an_entry"), Ok(None));
    assert_eq!(metadata.storage_entry_by_name(b"not_a_pallet", b"TotalNetworks"), Ok(None));
    assert!(metadata.call_by_name(b"System", b"remark").unwrap().is_some());
    assert_eq!(metadata.call_by_name(b"System", b"not_a_call"), Ok(None));
}

#[test]
fn open_borrows_its_source_and_reports_the_exact_workspace() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let size = work.len();
    let mut required = 0;
    let metadata =
        Metadata::open(subtensor_metadata::METADATA, &mut work, &mut required).unwrap().unwrap();
    assert_eq!(metadata.bytes(), subtensor_metadata::METADATA);
    assert_eq!(metadata.bytes().as_ptr(), subtensor_metadata::METADATA.as_ptr());
    assert_eq!(required, size);
}

#[test]
fn the_workspace_size_covers_every_starting_alignment_exactly() {
    let required = census::workspace_len(subtensor_metadata::METADATA).unwrap();
    let mut allocation = vec![0_u8; sum(required, 4)];
    let mut worst = None;
    for offset in 0..4 {
        let window = &mut allocation[offset..sum(offset, required)];
        if window.as_ptr().align_offset(4) == 3 {
            worst = Some(offset);
        }
        let metadata = Metadata::init(subtensor_metadata::METADATA, window).unwrap();
        assert_eq!(metadata.bytes().as_ptr(), subtensor_metadata::METADATA.as_ptr());
    }
    let offset = worst.unwrap();
    let short = &mut allocation[offset..sum(offset, required.checked_sub(1).unwrap())];
    assert_eq!(
        Metadata::init(subtensor_metadata::METADATA, short),
        Err(OpenError::InsufficientWorkspace)
    );
}

#[test]
fn workspace_sizing_rejects_a_portable_type_id_outside_the_registry() {
    let (count, types_at) = type_count();
    assert_eq!(subtensor_metadata::METADATA[types_at], 0);
    let mut altered = Vec::from(&subtensor_metadata::METADATA[..types_at]);
    altered.extend_from_slice(&compact_bytes(count));
    altered.extend_from_slice(&subtensor_metadata::METADATA[sum(types_at, 1)..]);
    assert_eq!(
        census::workspace_len(&altered),
        Err(census::SizeError::MalformedMetadata(DecodeError::Malformed))
    );
}

#[test]
fn type_resolution_rejects_the_first_id_outside_the_registry() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let count = metadata.type_count();
    let last = TypeId::new(count.checked_sub(1).unwrap());
    assert_eq!(metadata.resolve_definition(last).map(|_| ()), Ok(()));
    assert_eq!(metadata.resolve_definition(TypeId::new(count)), Err(QueryError::UnknownType));
}

#[test]
fn variant_queries_reject_a_type_that_is_not_an_enum_or_not_registered() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let scalar = TypeId::new(4);
    assert_eq!(metadata.resolve_definition(scalar), Ok(TypeDef::Primitive(Primitive::U32)));
    assert_eq!(metadata.variant_by_name(scalar, b"Absent"), Err(VariantError::NotVariant));
    assert_eq!(metadata.variant_index(scalar, b"Absent"), Err(VariantError::NotVariant));
    assert_eq!(metadata.variant_name(scalar, 0), Err(VariantError::NotVariant));
    let missing = TypeId::new(u32::MAX);
    assert_eq!(metadata.fixed_encoded_len(missing), Err(FixedSizeError::UnknownType));
    assert_eq!(
        metadata.zero_sized_at_depth(missing, Depth::ROOT),
        Err(FixedSizeError::UnknownType)
    );
    assert_eq!(metadata.resolve_definition(missing), Err(QueryError::UnknownType));
    assert_eq!(metadata.variant_by_name(missing, b"Absent"), Err(VariantError::UnknownType));
    assert_eq!(metadata.variant_index(missing, b"Absent"), Err(VariantError::UnknownType));
    assert_eq!(metadata.variant_name(missing, 0), Err(VariantError::UnknownType));
}

#[test]
fn variant_queries_distinguish_absent_names_and_indexes_of_an_enum() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let event = metadata.pallet_event_type(b"System").unwrap().unwrap();
    assert_eq!(metadata.variant_by_name(event, b"Absent"), Ok(None));
    assert_eq!(metadata.variant_index(event, b"Absent"), Ok(None));
    assert_eq!(metadata.variant_name(event, 255), Err(VariantError::VariantNotFound));
    let name = metadata.variant_name(event, 0).unwrap();
    assert_eq!(metadata.variant_index(event, name), Ok(Some(0)));
    assert_eq!(metadata.variant_by_name(event, name).unwrap().unwrap().name, name);
}

#[test]
fn initialization_validates_the_runtime_version_spec_name_as_utf8() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    assert_eq!(base.spec_name(), b"node-subtensor");
    let at = offset_of(subtensor_metadata::METADATA, base.spec_name());
    let mut altered_work = workspace(subtensor_metadata::METADATA);
    let invalid: [&[u8]; 4] =
        [&[0xFF], &[0xC0, 0xAF], &[0xED, 0xA0, 0x80], &[0xF4, 0x90, 0x80, 0x80]];
    for bytes in invalid {
        let mut altered = Vec::from(subtensor_metadata::METADATA);
        // reason: the spec name is longer than every replacement, so `bytes` is the shorter.
        for (slot, &byte) in altered[at..].iter_mut().zip(bytes) {
            *slot = byte;
        }
        assert_eq!(Metadata::init(&altered, &mut altered_work), Err(MALFORMED));
    }
    let mut altered = Vec::from(subtensor_metadata::METADATA);
    // reason: the spec name is longer than the three bytes of the euro sign.
    for (slot, &byte) in altered[at..].iter_mut().zip("\u{20ac}".as_bytes()) {
        *slot = byte;
    }
    let metadata = Metadata::init(&altered, &mut altered_work).unwrap();
    assert_eq!(metadata.spec_name(), &altered[at..sum(at, b"node-subtensor".len())]);
}

#[test]
fn the_runtime_identity_reads_zero_integers_and_rejects_missing_fields() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let version = base.constant_by_names(b"System", b"Version").unwrap().unwrap();
    let prefix = base.constant_by_names(b"System", b"SS58Prefix").unwrap().unwrap();
    let value_at = offset_of(subtensor_metadata::METADATA, version.value);
    let mut changed = Vec::from(subtensor_metadata::METADATA);
    for offset in integer_offsets(version.value) {
        let at = sum(value_at, offset);
        changed[at..sum(at, 4)].fill(0);
    }
    let prefix_at = offset_of(subtensor_metadata::METADATA, prefix.value);
    changed[prefix_at..sum(prefix_at, prefix.value.len())].fill(0);
    let mut changed_work = workspace(&changed);
    let zero = Metadata::init(&changed, &mut changed_work).unwrap();
    assert_eq!(zero.spec_version(), 0);
    assert_eq!(zero.transaction_version(), 0);
    assert_eq!(zero.ss58_prefix(), 0);
    assert_eq!(zero.spec_name(), base.spec_name());
    assert_eq!(
        offset_of(&changed, zero.spec_name()),
        offset_of(subtensor_metadata::METADATA, base.spec_name())
    );
    let definition = base.resolve_definition(version.ty).unwrap();
    let names = [
        field_named(&definition, b"spec_version").name.unwrap(),
        field_named(&definition, b"transaction_version").name.unwrap(),
        prefix.name,
    ];
    for name in names {
        let mut renamed = Vec::from(subtensor_metadata::METADATA);
        renamed[offset_of(subtensor_metadata::METADATA, name)] = b'x';
        assert_eq!(Metadata::init(&renamed, &mut changed_work), Err(MALFORMED));
    }
    let following = Metadata::init(subtensor_metadata::METADATA, &mut changed_work).unwrap();
    assert_eq!(following.spec_version(), base.spec_version());
    assert_eq!(following.transaction_version(), base.transaction_version());
    assert_eq!(following.ss58_prefix(), base.ss58_prefix());
}

#[test]
fn named_item_lookups_report_what_is_missing() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    assert_eq!(
        metadata.storage_value_type(b"SubtensorModule", b"not_an_entry"),
        Err(ItemError::UnknownStorageEntry)
    );
    assert_eq!(
        metadata.constant_value(b"System", b"not_a_constant"),
        Err(ItemError::UnknownConstant)
    );
    assert_eq!(
        metadata.api_result_type(b"Core", b"not_a_method"),
        Err(ItemError::UnknownApiMethod)
    );
    assert_eq!(
        metadata.view_function_result_type(b"System", b"not_a_function"),
        Err(ItemError::UnknownViewFunction)
    );
    let constant = metadata.constant_value(b"System", b"SS58Prefix").unwrap();
    assert_eq!(constant.encoded, &[42, 0]);
    assert_eq!(metadata.api_result_type(b"Core", b"version").map(|_| ()), Ok(()));
    let encoding = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    assert_eq!(encoding.field_count, 1);
    let mut offset = encoding.next_field_offset;
    assert_eq!(metadata.next_field_type(&mut offset).map(|_| ()), Ok(()));
    let entry = metadata.storage_entry_encoding(b"System", b"Account").unwrap().unwrap();
    assert_eq!(metadata.byte_slice(entry.key.prefix), Ok(&b"System"[..]));
    assert_eq!(metadata.byte_slice(entry.key.name), Ok(&b"Account"[..]));
    assert_eq!(entry.key.field_count, 1);
}

/// Rewrites the pinned metadata by stripping storage from existing pallets and appending `extra`
/// empty pallets, returning the mutated bytes, type count, and pallet-count byte offset.
fn build_directory_only_metadata(extra: u32) -> (Vec<u8>, usize, usize) {
    let mut reader = &subtensor_metadata::METADATA[HEADER_BYTES..];
    let (type_count_usize, after_count) = sequence::decode_length(reader).unwrap();
    reader = after_count;
    let type_count = u32::try_from(type_count_usize).unwrap();
    for _ in 0..type_count {
        let (_, after_type) = portable::decode_portable_type(reader, type_count).unwrap();
        reader = after_type;
    }
    let count_at = subtensor_metadata::METADATA.len() - reader.len();
    let scope = Scope { version: Version::V16, type_count };
    let (original_count, mut pallet_bytes) = sequence::decode_length(reader).unwrap();

    let mut changed = Vec::new();
    changed.extend_from_slice(&subtensor_metadata::METADATA[..count_at]);
    changed.extend_from_slice(&compact_bytes(u32::try_from(original_count).unwrap() + extra));

    let mut used = [false; 256];
    for _ in 0..original_count {
        let record_at = offset_of(subtensor_metadata::METADATA, pallet_bytes);
        let (pallet, after_pallet) = Pallet::decode(pallet_bytes, scope).unwrap();
        let record_end = offset_of(subtensor_metadata::METADATA, after_pallet);
        used[usize::from(pallet.index)] = true;
        if let Some(storage) = pallet.storage {
            let flag_at = offset_of(subtensor_metadata::METADATA, pallet.name) + pallet.name.len();
            let storage_end = offset_of(subtensor_metadata::METADATA, storage.entries.bytes())
                + storage.entries.bytes().len();
            changed.extend_from_slice(&subtensor_metadata::METADATA[record_at..flag_at]);
            changed.push(0);
            changed.extend_from_slice(&subtensor_metadata::METADATA[storage_end..record_end]);
        } else {
            changed.extend_from_slice(&subtensor_metadata::METADATA[record_at..record_end]);
        }
        pallet_bytes = after_pallet;
    }
    let trailer_at = subtensor_metadata::METADATA.len() - pallet_bytes.len();

    let mut added: u32 = 0;
    for (index, &taken) in used.iter().enumerate() {
        if taken {
            continue;
        }
        let name = format!("Extra{index}");
        changed.extend_from_slice(&compact_bytes(u32::try_from(name.len()).unwrap()));
        changed.extend_from_slice(name.as_bytes());
        changed.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0]);
        changed.push(u8::try_from(index).unwrap());
        changed.extend_from_slice(&[0, 1]);
        added += 1;
        if added == extra {
            break;
        }
    }
    assert_eq!(added, extra);
    changed.extend_from_slice(&subtensor_metadata::METADATA[trailer_at..]);
    (changed, type_count_usize, count_at)
}

#[test]
fn directory_only_metadata_exceeds_type_dense_staging_with_exact_workspace() {
    let (changed, type_count_usize, count_at) = build_directory_only_metadata(174);
    let type_count = u32::try_from(type_count_usize).unwrap();
    let scope = Scope { version: Version::V16, type_count };

    let (expected_count, mut expected_rest) =
        sequence::decode_length(&changed[count_at..]).unwrap();
    let mut expected_pallets = Vec::with_capacity(expected_count);
    for _ in 0..expected_count {
        let (pallet, after_pallet) = Pallet::decode(expected_rest, scope).unwrap();
        assert!(pallet.storage.is_none());
        expected_pallets.push((pallet.index, pallet.name));
        expected_rest = after_pallet;
    }

    let counts = census::count_workspace(&changed, &mut []).unwrap();
    assert_eq!(counts.type_count, type_count_usize);
    assert_eq!(counts.pallets, 206);
    assert_eq!(counts.storage, 0);
    assert!(counts.pallets * 24 > type_count_usize * size_of::<u32>());

    let required = census::workspace_len(&changed).unwrap();
    for factor in [1_usize, 2, 8] {
        let supplied = required * factor;
        let mut allocation = vec![0_u8; supplied + 3];
        for offset in 0..4 {
            let window = &mut allocation[offset..offset + supplied];
            let opened = Metadata::init(&changed, window).unwrap();
            assert_eq!(opened.type_count(), type_count);
            for &(index, name) in &expected_pallets {
                assert_eq!(opened.pallet_name(index), Ok(Some(name)));
            }
            assert_eq!(opened.spec_name(), b"node-subtensor");
            assert_eq!(opened.ss58_prefix(), 42);
            assert!(opened.call_by_name(b"System", b"remark").unwrap().is_some());
        }
    }
}
