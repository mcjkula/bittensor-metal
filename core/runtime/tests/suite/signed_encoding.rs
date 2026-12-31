//! The signed encoding of the pinned metadata, and its rejection when an authenticated byte
//! array holds another element type.

use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::schema::SchemaError;
use bittensor_runtime::encoding::{self, EncodingError, SignedEncoding, TagError, VariantError};
use bittensor_runtime::extrinsic::SigningScheme;

use crate::fixture;

/// The scale-info index of an array definition.
const ARRAY: u8 = 3;

/// The registry type of `primitive` in the pinned metadata.
fn primitive(wanted: Primitive) -> u32 {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    (0..metadata.type_count())
        .find(|index| {
            matches!(
                metadata.resolve(TypeId::new(*index)).map(|found| found.type_def),
                Ok(TypeDef::Primitive(found)) if found == wanted
            )
        })
        .expect("the metadata has the primitive")
}

/// The array definition of `length` elements of type `element`, as scale-info encodes it.
fn array(length: u32, element: u32) -> Vec<u8> {
    [&[ARRAY][..], &length.to_le_bytes(), &fixture::compact_bytes(u128::from(element))].concat()
}

#[test]
fn signed_encoding_requires_byte_arrays_through_authenticated_fields() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let header = metadata.extrinsic_header().unwrap();
    let signed = encoding::signed(&metadata, header.address_ty, header.signature_ty).unwrap();
    assert_eq!(signed, SignedEncoding { address: 0, ed25519: 0, sr25519: 1, ecdsa: 2 });
    for (scheme, tag) in
        [(SigningScheme::Ed25519, 0), (SigningScheme::Sr25519, 1), (SigningScheme::Ecdsa, 2)]
    {
        assert_eq!(signed.signature_tag(scheme), tag);
    }

    let byte = primitive(Primitive::U8);
    let boolean = primitive(Primitive::Bool);
    for length in [32, 64, 65] {
        let (encoded, count) = fixture::replaced(
            subtensor_metadata::METADATA,
            &array(length, byte),
            &array(length, boolean),
        );
        assert_ne!(count, 0);
        let mut changed_space = fixture::workspace(&encoded);
        let changed_metadata = fixture::open(&encoded, &mut changed_space);
        let changed_header = changed_metadata.extrinsic_header().unwrap();
        let rejected = encoding::signed(
            &changed_metadata,
            changed_header.address_ty,
            changed_header.signature_ty,
        );
        assert_eq!(
            rejected,
            Err(EncodingError::InvalidVariant(VariantError::InvalidField(
                SchemaError::MetadataMismatch
            )))
        );
    }
}

#[test]
fn address_tag_and_signature_tag_enforce_multi_address_and_multi_signature_paths() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let header = metadata.extrinsic_header().unwrap();
    assert_eq!(encoding::address_tag(&metadata), Ok(0));
    assert_eq!(encoding::signature_tag(&metadata, SigningScheme::Ed25519), Ok(0));

    // Mutate MultiAddress path segment: address_tag must reject, signature_tag still passes.
    let addr_portable = metadata.resolve(header.address_ty).unwrap();
    let addr_terminal = addr_portable.path.iter().last().unwrap().unwrap();
    let addr_offset = addr_terminal.as_ptr().addr() - subtensor_metadata::METADATA.as_ptr().addr();
    let mut bad_addr = Vec::from(subtensor_metadata::METADATA);
    bad_addr[addr_offset] ^= 1;
    let mut bad_addr_space = fixture::workspace(&bad_addr);
    let bad_addr_meta = fixture::open(&bad_addr, &mut bad_addr_space);
    assert_eq!(
        encoding::address_tag(&bad_addr_meta),
        Err(TagError::InvalidVariant(VariantError::InvalidField(SchemaError::MetadataMismatch)))
    );
    assert_eq!(
        encoding::raw_address_tag(&bad_addr_meta),
        Err(TagError::InvalidVariant(VariantError::InvalidField(SchemaError::MetadataMismatch)))
    );
    assert_eq!(
        encoding::raw_address_tag_of(&bad_addr_meta, header.address_ty),
        Err(EncodingError::InvalidPath(SchemaError::MetadataMismatch))
    );
    assert_eq!(encoding::signature_tag(&bad_addr_meta, SigningScheme::Ed25519), Ok(0));

    // Mutate MultiSignature path segment: signature_tag must reject, address_tag still passes.
    let sig_portable = metadata.resolve(header.signature_ty).unwrap();
    let sig_terminal = sig_portable.path.iter().last().unwrap().unwrap();
    let sig_offset = sig_terminal.as_ptr().addr() - subtensor_metadata::METADATA.as_ptr().addr();
    let mut bad_sig = Vec::from(subtensor_metadata::METADATA);
    bad_sig[sig_offset] ^= 1;
    let mut bad_sig_space = fixture::workspace(&bad_sig);
    let bad_sig_meta = fixture::open(&bad_sig, &mut bad_sig_space);
    assert_eq!(encoding::address_tag(&bad_sig_meta), Ok(0));
    assert_eq!(encoding::raw_address_tag(&bad_sig_meta), Ok(Some(2)));
    assert_eq!(
        encoding::signature_tag(&bad_sig_meta, SigningScheme::Ed25519),
        Err(TagError::InvalidVariant(VariantError::InvalidField(SchemaError::MetadataMismatch)))
    );

    // Classic `sp_runtime::MultiSignature` (spec 452) also passes and rejects mutated paths.
    let mut legacy_space = fixture::workspace(vectors::metadata::SUBTENSOR_SPEC452_V16);
    let legacy = fixture::open(vectors::metadata::SUBTENSOR_SPEC452_V16, &mut legacy_space);
    let legacy_header = legacy.extrinsic_header().unwrap();
    assert_eq!(
        encoding::signed(&legacy, legacy_header.address_ty, legacy_header.signature_ty),
        Ok(SignedEncoding { address: 0, ed25519: 0, sr25519: 1, ecdsa: 2 })
    );
    let legacy_sig = legacy.resolve(legacy_header.signature_ty).unwrap();
    let legacy_term = legacy_sig.path.iter().last().unwrap().unwrap();
    let legacy_off =
        legacy_term.as_ptr().addr() - vectors::metadata::SUBTENSOR_SPEC452_V16.as_ptr().addr();
    let mut bad_legacy = Vec::from(vectors::metadata::SUBTENSOR_SPEC452_V16);
    bad_legacy[legacy_off] ^= 1;
    let mut bad_legacy_space = fixture::workspace(&bad_legacy);
    let bad_legacy_meta = fixture::open(&bad_legacy, &mut bad_legacy_space);
    assert_eq!(
        encoding::signature_tag(&bad_legacy_meta, SigningScheme::Ed25519),
        Err(TagError::InvalidVariant(VariantError::InvalidField(SchemaError::MetadataMismatch)))
    );
}

#[test]
fn raw_address_tag_resolves_multi_address_raw_and_handles_missing_or_wrong_element_type() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let header = metadata.extrinsic_header().unwrap();
    assert_eq!(encoding::raw_address_tag(&metadata), Ok(Some(2)));
    assert_eq!(encoding::raw_address_tag_in_view(&metadata.view()), Ok(Some(2)));
    assert_eq!(encoding::raw_address_tag_of(&metadata, header.address_ty), Ok(Some(2)));

    // Rename `MultiAddress::Raw` to `Oth`: raw address tag resolves to `Ok(None)`.
    let TypeDef::Variant(variants) = metadata.resolve(header.address_ty).unwrap().type_def else {
        panic!("MultiAddress is not a variant");
    };
    let raw_variant =
        variants.iter().map(Result::unwrap).find(|variant| variant.name == b"Raw").unwrap();
    let raw_name_offset =
        raw_variant.name.as_ptr().addr() - subtensor_metadata::METADATA.as_ptr().addr();
    let renamed =
        fixture::replaced_at(subtensor_metadata::METADATA, raw_name_offset, b"Raw", b"Oth");
    let mut renamed_space = fixture::workspace(&renamed);
    let renamed_meta = fixture::open(&renamed, &mut renamed_space);
    assert_eq!(encoding::raw_address_tag(&renamed_meta), Ok(None));
    assert_eq!(encoding::raw_address_tag_of(&renamed_meta, header.address_ty), Ok(None));

    // Mutate `Vec<u8>` element type to `bool`: `Raw` variant exists with wrong field type -> error.
    let raw_field = raw_variant.fields.iter().next().unwrap().unwrap();
    let TypeDef::Sequence(element_ty) = metadata.resolve(raw_field.ty).unwrap().type_def else {
        panic!("MultiAddress::Raw field is not a sequence");
    };
    let bool_ty = primitive(Primitive::Bool);
    let sequence_entry = [
        fixture::compact_bytes(u128::from(raw_field.ty.get())).as_slice(),
        &[0, 0, 2],
        fixture::compact_bytes(u128::from(element_ty.get())).as_slice(),
    ]
    .concat();
    let bad_sequence_entry = [
        fixture::compact_bytes(u128::from(raw_field.ty.get())).as_slice(),
        &[0, 0, 2],
        fixture::compact_bytes(u128::from(bool_ty)).as_slice(),
    ]
    .concat();
    assert_eq!(sequence_entry.len(), bad_sequence_entry.len());
    let (mutated, count) =
        fixture::replaced(subtensor_metadata::METADATA, &sequence_entry, &bad_sequence_entry);
    assert_eq!(count, 1);
    let mut mutated_space = fixture::workspace(&mutated);
    let mutated_meta = fixture::open(&mutated, &mut mutated_space);
    assert_eq!(
        encoding::raw_address_tag(&mutated_meta),
        Err(TagError::InvalidVariant(VariantError::InvalidField(SchemaError::MetadataMismatch)))
    );
    assert_eq!(
        encoding::raw_address_tag_of(&mutated_meta, header.address_ty),
        Err(EncodingError::InvalidVariant(VariantError::InvalidField(
            SchemaError::MetadataMismatch
        )))
    );
}
