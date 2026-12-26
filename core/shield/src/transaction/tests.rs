extern crate alloc;

use alloc::vec::Vec;
use core::ptr;

use crypto::hash;
use metadata::decode::census;
use metadata::decode::open::Metadata;
use metadata::proof::generate::{Generator, TransactionParts};
use metadata::proof::transaction::Transaction;
use metadata::proof::wire::DigestFields;
use metadata::trie::TrieError;
use runtime::extrinsic::era::{Era, MortalEra};
use runtime::extrinsic::signed::{Address, AddressSigner, MultiSignature};
use subtensor::authorization;
use vectors::table::Row;
use vectors::{call_preimage, foreign, shield, signing};

use super::*;
use crate::proof;

/// The SCALE prefix of a 1,184-byte sequence: compact 1,184 in two bytes.
const KEY_PREFIX: [u8; 2] = [0x81, 0x12];

/// A proof lookup that always reports a missing node.
struct EmptyLookup;

impl<'metadata> Lookup<'metadata> for EmptyLookup {
    fn lookup(&self, _: &[u8; 32]) -> Result<&'metadata [u8], TrieError> {
        Err(TrieError::ProofNodeMissing)
    }
}

/// Parses a hex vector cell into an owned byte vector.
fn cell(row: &Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).unwrap();
    let mut bytes = alloc::vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut bytes).unwrap();
    bytes
}

/// Encodes `id` as a SCALE compact integer.
fn encode_compact_id(id: TypeId) -> Vec<u8> {
    let mut buffer = [0_u8; compact::MAX_ENCODED_BYTES];
    let len = compact::encode_into(u128::from(id.get()), &mut buffer).unwrap();
    Vec::from(&buffer[..len])
}

/// A byte sequence of `len` copies of `fill`, SCALE-encoded at the front of the buffer, and the
/// encoding's length.
fn encoded_bytes(len: usize, fill: u8) -> ([u8; kem::ENCAPSULATION_KEY_BYTES + 8], usize) {
    let mut buffer = [0_u8; kem::ENCAPSULATION_KEY_BYTES + 8];
    let prefix = compact::encode_into(u128::try_from(len).unwrap(), &mut buffer).unwrap();
    let end = prefix.checked_add(len).unwrap();
    buffer[prefix..end].fill(fill);
    (buffer, end)
}

#[test]
fn next_key_requires_canonical_complete_bytes_and_a_valid_ml_kem_768_key() {
    let (mut encoded, len) = encoded_bytes(kem::ENCAPSULATION_KEY_BYTES, 0);
    assert_eq!(encoded[..2], KEY_PREFIX);
    let mut scratch = kem::Scratch::EMPTY;
    let key = decode_next_key(&encoded[..len], &mut scratch).unwrap();
    assert!(ptr::eq(key.as_ptr(), encoded[2..].as_ptr()));
    for short in 0..len {
        assert_eq!(decode_next_key(&encoded[..short], &mut scratch), Err(BindError::Malformed));
    }
    encoded[len] = 0;
    assert_eq!(decode_next_key(&encoded[..=len], &mut scratch), Err(BindError::Malformed));
    let mut noncanonical = [0_u8; kem::ENCAPSULATION_KEY_BYTES + 4];
    let four_byte_length = u32::try_from((kem::ENCAPSULATION_KEY_BYTES << 2_u32) | 2).unwrap();
    *noncanonical.first_chunk_mut().unwrap() = four_byte_length.to_le_bytes();
    assert_eq!(decode_next_key(&noncanonical, &mut scratch), Err(BindError::Malformed));
    for wrong in [0, kem::ENCAPSULATION_KEY_BYTES - 1, kem::ENCAPSULATION_KEY_BYTES + 1] {
        let (short, short_len) = encoded_bytes(wrong, 0);
        assert_eq!(decode_next_key(&short[..short_len], &mut scratch), Err(BindError::InvalidKey));
    }
    let (high, high_len) = encoded_bytes(kem::ENCAPSULATION_KEY_BYTES, 0xFF);
    assert_eq!(decode_next_key(&high[..high_len], &mut scratch), Err(BindError::InvalidKey));
}

#[test]
fn next_key_expires_at_is_one_complete_little_endian_u32() {
    let encoded = [0x78, 0x56, 0x34, 0x12, 0];
    assert_eq!(decode_next_key_expires_at(&encoded[..4]), Ok(0x1234_5678));
    assert_eq!(decode_next_key_expires_at(&[0; 4]), Ok(0));
    assert_eq!(decode_next_key_expires_at(&[0xFF; 4]), Ok(u32::MAX));
    for short in 0..4 {
        assert_eq!(decode_next_key_expires_at(&encoded[..short]), Err(BindError::Malformed));
    }
    assert_eq!(decode_next_key_expires_at(&encoded), Err(BindError::Malformed));
}

#[test]
fn the_outer_call_carries_a_compact_length_and_its_ciphertext() {
    assert_eq!(call_len(0), Some(3));
    assert_eq!(call_len(63), Some(66));
    assert_eq!(call_len(64), Some(68));
    assert_eq!(call_len(ciphertext::MAX_CALL_BYTES), Some(8_196));
    assert_eq!(call_len(16_383), Some(16_387));
    assert_eq!(call_len(16_384), Some(16_390));
    assert_eq!(call_len(ciphertext::MAX_CIPHERTEXT_BYTES), Some(32_774));
    assert_eq!(call_len(usize::MAX - 4), None);
    if let Some(beyond_u32) = usize::try_from(u32::MAX).ok().and_then(|max| max.checked_add(1)) {
        assert_eq!(call_len(beyond_u32 - 1), Some(2 + 5 + (beyond_u32 - 1)));
        assert_eq!(call_len(beyond_u32), None);
    }
}

#[test]
fn bounds_assume_the_longest_signature_and_reject_an_oversized_inner_extrinsic() {
    let measured = bounds(10, 20, 30).unwrap();
    let selected = bounds_for(&BoundsInput {
        inner_mode: AuthorizationMode::Classical(SigningScheme::Ecdsa),
        inner_extension_len: 10,
        inner_call_len: 20,
        outer_mode: AuthorizationMode::Classical(SigningScheme::Ecdsa),
        outer_extension_len: 30,
    })
    .unwrap();
    assert_eq!(measured, selected);
    let inner = signed::encoded_len(SigningScheme::Ecdsa, 10, 20).unwrap();
    assert_eq!(measured.inner_extrinsic, inner);
    let call = call_len(ciphertext::encoded_len(inner).unwrap()).unwrap();
    assert_eq!(measured.outer_call, call);
    assert_eq!(
        measured.final_extrinsic,
        signed::encoded_len(SigningScheme::Ecdsa, 30, call).unwrap()
    );
    assert_eq!(bounds(0, ciphertext::MAX_CIPHERTEXT_BYTES, 0), Err(BoundsError::TooLarge));
    assert_eq!(bounds(usize::MAX, 0, 0), Err(BoundsError::TooLarge));
}

#[test]
fn bind_rejects_mismatched_inner_and_outer_metadata_digests() {
    let call = cell(&call_preimage::PREIMAGE.rows().next().unwrap(), "preimage");
    let tx_row = signing::TRANSACTION.rows().next().unwrap();
    let extension = cell(&tx_row, "extension");
    let base_implicit = cell(&tx_row, "implicit");
    let hash_offset = base_implicit.len() - 32;

    let mut work = alloc::vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let make_proof = |prefix: u16| {
        let info = DigestFields {
            spec_version: metadata.spec_version(),
            spec_name: metadata.spec_name(),
            base58_prefix: prefix,
            decimals: 9,
            token_symbol: b"TAO",
        };
        let mut implicit = base_implicit.clone();
        *implicit.first_chunk_mut::<4>().unwrap() = metadata.spec_version().to_le_bytes();
        *implicit[4..].first_chunk_mut::<4>().unwrap() =
            metadata.transaction_version().to_le_bytes();
        let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
        let generator = Generator::transaction(&metadata, &parts, None, &info).unwrap();
        let mut scratch = alloc::vec![0_u8; generator.scratch_len()];
        let mut proof = alloc::vec![0_u8; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut proof).unwrap();
        proof.truncate(written.len);
        *implicit[hash_offset..].first_chunk_mut::<32>().unwrap() = written.digest;
        (proof, implicit)
    };

    let (inner_proof, inner_implicit) = make_proof(metadata.ss58_prefix());
    let (outer_proof, outer_implicit) = make_proof(metadata.ss58_prefix() + 1);
    let mut inner_work = alloc::vec![0_u8; Transaction::workspace_len(&inner_proof).unwrap()];
    let inner_tx =
        Transaction::open(&inner_proof, &call, &extension, &inner_implicit, &mut inner_work)
            .unwrap();
    let mut outer_work = alloc::vec![0_u8; Transaction::workspace_len(&outer_proof).unwrap()];
    let outer_tx =
        Transaction::open(&outer_proof, &call, &extension, &outer_implicit, &mut outer_work)
            .unwrap();

    let account = [0_u8; ss58::ACCOUNT_ID_BYTES];
    let inner = Inner { parts: inner_tx.parts(), mortal: None, account: &account };
    let outer = Outer { parts: outer_tx.parts(), encoded_header: &[], account: &account };
    let mut scratch = kem::Scratch::EMPTY;
    assert_eq!(bind(&inner, &outer, &EmptyLookup, &mut scratch), Err(BindError::MetadataMismatch));
}

/// Finds a zero-sized non-void type in `metadata` that stays a distinct proof leaf.
fn find_non_void_zero_sized(metadata: &Metadata<'_>) -> TypeId {
    if let Some(id) = (0..metadata.type_count()).map(TypeId::new).find(|&id| {
        metadata.fixed_encoded_len(id) == Ok(Some(0))
            && matches!(
                metadata.resolve_definition(id),
                Ok(TypeDef::Composite(fields)) if !fields.is_empty()
            )
    }) {
        return id;
    }
    if let Some(id) = (0..metadata.type_count()).map(TypeId::new).find(|&id| {
        metadata.fixed_encoded_len(id) == Ok(Some(0))
            && matches!(metadata.resolve_definition(id), Ok(TypeDef::Array { len: 0, ty: _ }))
    }) {
        return id;
    }
    (0..metadata.type_count())
        .map(TypeId::new)
        .find(|&id| {
            metadata.fixed_encoded_len(id) == Ok(Some(0))
                && matches!(
                    metadata.resolve_definition(id),
                    Ok(TypeDef::Tuple(items)) if !items.is_empty()
                )
        })
        .unwrap()
}

/// Runs `checked_nonce` on a generated transaction proof built from `meta_bytes`.
fn run_checked_nonce_for_metadata(
    meta_bytes: &[u8],
    call: &[u8],
    extension: &[u8],
    base_implicit: &[u8],
) -> Result<u32, NonceError> {
    let hash_offset = base_implicit.len() - 32;
    let mut work = alloc::vec![0_u8; census::workspace_len(meta_bytes).unwrap()];
    let metadata = Metadata::init(meta_bytes, &mut work).unwrap();
    let info = DigestFields {
        spec_version: metadata.spec_version(),
        spec_name: metadata.spec_name(),
        base58_prefix: metadata.ss58_prefix(),
        decimals: 9,
        token_symbol: b"TAO",
    };
    let mut implicit = Vec::from(base_implicit);
    *implicit.first_chunk_mut::<4>().unwrap() = metadata.spec_version().to_le_bytes();
    *implicit[4..].first_chunk_mut::<4>().unwrap() = metadata.transaction_version().to_le_bytes();
    let parts = TransactionParts { call, extension, implicit: &implicit };
    let generator = Generator::transaction(&metadata, &parts, None, &info).unwrap();
    let mut scratch = alloc::vec![0_u8; generator.scratch_len()];
    let mut proof = alloc::vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut scratch, &mut proof).unwrap();
    proof.truncate(written.len);
    *implicit[hash_offset..].first_chunk_mut::<32>().unwrap() = written.digest;
    let mut tx_work = alloc::vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
    let tx = Transaction::open(&proof, call, extension, &implicit, &mut tx_work).unwrap();
    checked_nonce(tx.parts())
}

#[test]
fn checked_nonce_requires_void_implicit_type_and_canonical_check_nonce_path() {
    let call = cell(&call_preimage::PREIMAGE.rows().next().unwrap(), "preimage");
    let tx_row = signing::TRANSACTION.rows().next().unwrap();
    let extension = cell(&tx_row, "extension");
    let base_implicit = cell(&tx_row, "implicit");
    let run_checked_nonce = |meta_bytes: &[u8]| {
        run_checked_nonce_for_metadata(meta_bytes, &call, &extension, &base_implicit)
    };

    let _: u32 = run_checked_nonce(subtensor_metadata::METADATA).unwrap();

    let mut work = alloc::vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let non_void_zero_sized = find_non_void_zero_sized(&metadata);
    let check_nonce_ext = metadata
        .extrinsic()
        .unwrap()
        .extensions
        .iter()
        .map(Result::unwrap)
        .find(|ext| ext.identifier == CHECK_NONCE)
        .unwrap();

    let mut old_ext = Vec::new();
    let mut length_buffer = [0_u8; compact::MAX_ENCODED_BYTES];
    let length_bytes =
        compact::encode_into(u128::try_from(CHECK_NONCE.len()).unwrap(), &mut length_buffer)
            .unwrap();
    old_ext.extend_from_slice(&length_buffer[..length_bytes]);
    old_ext.extend_from_slice(CHECK_NONCE);
    old_ext.extend_from_slice(&encode_compact_id(check_nonce_ext.ty));
    let implicit_offset_in_pattern = old_ext.len();
    old_ext.extend_from_slice(&encode_compact_id(check_nonce_ext.implicit));

    let position = (0..=subtensor_metadata::METADATA.len() - old_ext.len())
        .find(|&index| subtensor_metadata::METADATA[index..index + old_ext.len()] == old_ext)
        .unwrap();
    let replacement = encode_compact_id(non_void_zero_sized);
    let implicit_start = position + implicit_offset_in_pattern;
    let implicit_end = position + old_ext.len();
    let non_void_meta = [
        &subtensor_metadata::METADATA[..implicit_start],
        &replacement,
        &subtensor_metadata::METADATA[implicit_end..],
    ]
    .concat();

    assert_eq!(
        run_checked_nonce(&non_void_meta),
        Err(NonceError::InvalidType(SchemaError::MetadataMismatch))
    );

    let portable = metadata.resolve(check_nonce_ext.ty).unwrap();
    let terminal = portable.path.iter().last().unwrap().unwrap();
    let offset = terminal.as_ptr().addr() - subtensor_metadata::METADATA.as_ptr().addr();
    let mut bad_path_meta = Vec::from(subtensor_metadata::METADATA);
    bad_path_meta[offset] ^= 1;
    assert_eq!(
        run_checked_nonce(&bad_path_meta),
        Err(NonceError::InvalidType(SchemaError::MetadataMismatch))
    );
}

/// Returns the fixed-length bytes of the sequential ML-KEM-768 vector field.
fn ml_kem_key<const N: usize>(field: &str) -> [u8; N] {
    let row = foreign::ML_KEM768
        .rows()
        .find(|row| row.get("id").unwrap().as_str() == "sequential")
        .unwrap();
    row.get(field).unwrap().parse_bytes().unwrap()
}

/// Encodes a synthetic signed extrinsic of `mode` with `extension` and `call` using
/// `signed::write_address_parts`, returning the exact wire bytes.
fn encode_mode_extrinsic(mode: AuthorizationMode, extension: &[u8], call: &[u8]) -> Vec<u8> {
    let account = [0x11_u8; ss58::ACCOUNT_ID_BYTES];
    let raw_proof = match mode {
        AuthorizationMode::Classical(_) => Vec::new(),
        AuthorizationMode::Profile(profile) => alloc::vec![0xA5_u8; profile.proof_bytes()],
    };
    let (address_tag, address) = match mode {
        AuthorizationMode::Classical(_) => (0_u8, Address::Id(&account)),
        AuthorizationMode::Profile(_) => (2_u8, Address::Raw(&raw_proof)),
    };
    let ed_sig = authorization::CARRIER_SIGNATURE;
    let sr_sig = [0x5B_u8; 64];
    let ecdsa_sig = [0x6C_u8; 65];
    let (signature_tag, signature) = match mode.signature_scheme() {
        SigningScheme::Ed25519 => (0_u8, MultiSignature::Ed25519(&ed_sig)),
        SigningScheme::Sr25519 => (1_u8, MultiSignature::Sr25519(&sr_sig)),
        SigningScheme::Ecdsa => (2_u8, MultiSignature::Ecdsa(&ecdsa_sig)),
    };
    let signer = AddressSigner { address_tag, address, signature_tag, signature };
    let expected_len = mode.extrinsic_len(extension.len(), call.len()).unwrap();
    let mut output = alloc::vec![0_u8; expected_len];
    let written = signed::write_address_parts(&signer, extension, call, &mut output).unwrap();
    assert_eq!(written, expected_len);
    output
}

/// Checks that `bounds_for`, `seal`, `ciphertext::unshield`, and outer extrinsic encoding match
/// byte-for-byte for `(inner_mode, outer_mode)`.
fn assert_profile_pair_round_trip(
    ek: &[u8; kem::ENCAPSULATION_KEY_BYTES],
    dk: &[u8; kem::DECAPSULATION_KEY_BYTES],
    inner_mode: AuthorizationMode,
    outer_mode: AuthorizationMode,
    index: u8,
) {
    let call_encoding = CallEncoding { pallet_index: 30, call_index: 1 };
    let inner_ext = [0x01_u8; 19];
    let inner_call = [0x02_u8; 43];
    let outer_ext = [0x03_u8; 21];
    let measured = bounds_for(&BoundsInput {
        inner_mode,
        inner_extension_len: inner_ext.len(),
        inner_call_len: inner_call.len(),
        outer_mode,
        outer_extension_len: outer_ext.len(),
    })
    .unwrap();
    let inner_wire = encode_mode_extrinsic(inner_mode, &inner_ext, &inner_call);
    assert_eq!(inner_wire.len(), measured.inner_extrinsic);

    let mut scratch = Scratch::EMPTY;
    let mut outer_call_buf = alloc::vec![0xCC_u8; ciphertext::MAX_CIPHERTEXT_BYTES + 16];
    let mut unshielded_buf = alloc::vec![0xCC_u8; ciphertext::MAX_CIPHERTEXT_BYTES];
    let seed = [index.wrapping_add(1); kem::SEED_BYTES];
    let nonce = [index.wrapping_add(0x20); aead::NONCE_BYTES];
    let sealed_call_len =
        seal(call_encoding, ek, &inner_wire, &seed, &nonce, &mut scratch, &mut outer_call_buf)
            .unwrap();
    assert_eq!(sealed_call_len, measured.outer_call);
    assert_eq!(&outer_call_buf[..2], &[30, 1]);

    let (ct_len, ct_bytes) = compact::decode::<u32>(&outer_call_buf[2..sealed_call_len]).unwrap();
    assert_eq!(usize::try_from(ct_len).unwrap(), ct_bytes.len());
    let opened_len = ciphertext::unshield(dk, ct_bytes, &mut scratch, &mut unshielded_buf).unwrap();
    assert_eq!(&unshielded_buf[..opened_len], inner_wire.as_slice());

    let final_wire =
        encode_mode_extrinsic(outer_mode, &outer_ext, &outer_call_buf[..sealed_call_len]);
    assert_eq!(final_wire.len(), measured.final_extrinsic);
}

#[test]
fn bounds_for_and_seal_unshield_match_exact_wire_bytes_across_all_profiles() {
    let ek = ml_kem_key::<{ kem::ENCAPSULATION_KEY_BYTES }>("ek");
    let dk = ml_kem_key::<{ kem::DECAPSULATION_KEY_BYTES }>("dk");
    let pairs = [
        (
            AuthorizationMode::Classical(SigningScheme::Ed25519),
            AuthorizationMode::Classical(SigningScheme::Ed25519),
        ),
        (
            AuthorizationMode::Classical(SigningScheme::Sr25519),
            AuthorizationMode::Profile(Profile::MlDsa65Rotating),
        ),
        (
            AuthorizationMode::Profile(Profile::MlDsa65Rotating),
            AuthorizationMode::Classical(SigningScheme::Sr25519),
        ),
        (
            AuthorizationMode::Profile(Profile::HashedSr25519),
            AuthorizationMode::Profile(Profile::HashedSr25519),
        ),
        (
            AuthorizationMode::Profile(Profile::HashedEd25519),
            AuthorizationMode::Profile(Profile::Falcon512Rotating),
        ),
        (
            AuthorizationMode::Profile(Profile::Falcon512Rotating),
            AuthorizationMode::Profile(Profile::Falcon1024Rotating),
        ),
        (
            AuthorizationMode::Profile(Profile::Falcon512Fixed),
            AuthorizationMode::Profile(Profile::Falcon1024Fixed),
        ),
        (
            AuthorizationMode::Profile(Profile::MlDsa65Rotating),
            AuthorizationMode::Profile(Profile::MlDsa65Fixed),
        ),
        (
            AuthorizationMode::Classical(SigningScheme::Ecdsa),
            AuthorizationMode::Profile(Profile::HashedEd25519),
        ),
    ];
    for (index, (inner_mode, outer_mode)) in pairs.into_iter().enumerate() {
        assert_profile_pair_round_trip(
            &ek,
            &dk,
            inner_mode,
            outer_mode,
            u8::try_from(index).unwrap(),
        );
    }

    let classical = bounds_for(&BoundsInput {
        inner_mode: AuthorizationMode::Classical(SigningScheme::Sr25519),
        inner_extension_len: 19,
        inner_call_len: 43,
        outer_mode: AuthorizationMode::Classical(SigningScheme::Sr25519),
        outer_extension_len: 21,
    })
    .unwrap();
    let mldsa = bounds_for(&BoundsInput {
        inner_mode: AuthorizationMode::Profile(Profile::MlDsa65Rotating),
        inner_extension_len: 19,
        inner_call_len: 43,
        outer_mode: AuthorizationMode::Profile(Profile::MlDsa65Rotating),
        outer_extension_len: 21,
    })
    .unwrap();
    assert!(classical.inner_extrinsic < mldsa.inner_extrinsic);
    assert!(classical.final_extrinsic < mldsa.final_extrinsic);
}

#[test]
fn seal_crosses_compact_prefix_and_carrier_boundaries_with_reused_buffers() {
    let ek = ml_kem_key::<{ kem::ENCAPSULATION_KEY_BYTES }>("ek");
    let dk = ml_kem_key::<{ kem::DECAPSULATION_KEY_BYTES }>("dk");
    let call_encoding = CallEncoding { pallet_index: 0x1E, call_index: 0x01 };
    let mut scratch = Scratch::EMPTY;
    let mut outer_call = alloc::vec![0xCC_u8; ciphertext::MAX_CIPHERTEXT_BYTES + 16];
    let mut unshielded = alloc::vec![0xCC_u8; ciphertext::MAX_CIPHERTEXT_BYTES];

    for (target_ct_len, expected_prefix_len) in [
        (ciphertext::MAX_CALL_BYTES, 2_usize),
        (16_383, 2_usize),
        (16_384, 4_usize),
        (ciphertext::MAX_CIPHERTEXT_BYTES, 4_usize),
    ] {
        let plaintext_len = target_ct_len - ciphertext::OVERHEAD_BYTES;
        let mut inner = alloc::vec![0x3C_u8; plaintext_len];
        inner[0] = 0x84;
        inner[plaintext_len - 1] = 0x99;
        let written = seal(
            call_encoding,
            &ek,
            &inner,
            &[0x44; kem::SEED_BYTES],
            &[0x55; aead::NONCE_BYTES],
            &mut scratch,
            &mut outer_call,
        )
        .unwrap();
        assert_eq!(written, 2 + expected_prefix_len + target_ct_len);
        assert_eq!(&outer_call[..2], &[0x1E, 0x01]);
        let (ct_len, ct_bytes) = compact::decode::<u32>(&outer_call[2..written]).unwrap();
        assert_eq!(usize::try_from(ct_len).unwrap(), target_ct_len);
        assert_eq!(ct_bytes.len(), target_ct_len);
        let opened = ciphertext::unshield(&dk, ct_bytes, &mut scratch, &mut unshielded).unwrap();
        assert_eq!(&unshielded[..opened], inner.as_slice());
    }
}

#[test]
fn seal_rejects_short_buffer_oversized_inner_and_bad_key_atomically() {
    let ek = ml_kem_key::<{ kem::ENCAPSULATION_KEY_BYTES }>("ek");
    let call_encoding = CallEncoding { pallet_index: 0x1E, call_index: 0x01 };
    let mut scratch = Scratch::EMPTY;
    let mut outer_call = alloc::vec![0xCC_u8; ciphertext::MAX_CIPHERTEXT_BYTES + 16];

    let max_inner =
        alloc::vec![0x11_u8; ciphertext::MAX_CIPHERTEXT_BYTES - ciphertext::OVERHEAD_BYTES];
    assert_eq!(
        seal(
            call_encoding,
            &ek,
            &max_inner,
            &[0x44; kem::SEED_BYTES],
            &[0x55; aead::NONCE_BYTES],
            &mut scratch,
            &mut outer_call[..32_773],
        ),
        Err(SealError::TooLarge)
    );
    assert!(outer_call.iter().all(|&byte| byte == 0xCC));

    let oversized =
        alloc::vec![0x22_u8; ciphertext::MAX_CIPHERTEXT_BYTES + 1 - ciphertext::OVERHEAD_BYTES];
    assert_eq!(
        seal(
            call_encoding,
            &ek,
            &oversized,
            &[0x44; kem::SEED_BYTES],
            &[0x55; aead::NONCE_BYTES],
            &mut scratch,
            &mut outer_call,
        ),
        Err(SealError::TooLarge)
    );
    assert!(outer_call.iter().all(|&byte| byte == 0xCC));

    let bad_ek = [0xFF_u8; kem::ENCAPSULATION_KEY_BYTES];
    assert_eq!(
        seal(
            call_encoding,
            &bad_ek,
            &[1, 2, 3],
            &[0x44; kem::SEED_BYTES],
            &[0x55; aead::NONCE_BYTES],
            &mut scratch,
            &mut outer_call,
        ),
        Err(SealError::InvalidKey)
    );
    assert!(outer_call.iter().all(|&byte| byte == 0xCC));
}

#[test]
fn validate_successor_authority_accepts_same_account_classical_and_hashed() {
    let account = [0x11_u8; ss58::ACCOUNT_ID_BYTES];
    let c0 = [0x01_u8; hashed::COMMITMENT_BYTES];
    let c1 = [0x02_u8; hashed::COMMITMENT_BYTES];
    let c2 = [0x03_u8; hashed::COMMITMENT_BYTES];

    for scheme in [SigningScheme::Ed25519, SigningScheme::Sr25519, SigningScheme::Ecdsa] {
        for (outer_nonce, inner_nonce) in [(0, 1), (u32::MAX - 1, u32::MAX)] {
            let pair = SuccessorAuthority {
                outer: TransactionAuthority {
                    account: &account,
                    nonce: outer_nonce,
                    authority: AccountAuthority::Classical(scheme),
                },
                inner: TransactionAuthority {
                    account: &account,
                    nonce: inner_nonce,
                    authority: AccountAuthority::Classical(scheme),
                },
            };
            assert_eq!(
                validate_successor_authority(&pair),
                Ok(ValidatedSuccessor::SameAccount { mode: AuthorizationMode::Classical(scheme) })
            );
        }
    }

    for (scheme, expected_profile) in [
        (HashedScheme::Sr25519, Profile::HashedSr25519),
        (HashedScheme::Ed25519, Profile::HashedEd25519),
    ] {
        for (outer_gen, inner_gen) in [(0, 1), (u64::MAX - 2, u64::MAX - 1)] {
            let pair = SuccessorAuthority {
                outer: TransactionAuthority {
                    account: &account,
                    nonce: 7,
                    authority: AccountAuthority::Hashed(HashedAuthority {
                        scheme,
                        generation: outer_gen,
                        current_commitment: &c0,
                        next_commitment: &c1,
                    }),
                },
                inner: TransactionAuthority {
                    account: &account,
                    nonce: 8,
                    authority: AccountAuthority::Hashed(HashedAuthority {
                        scheme,
                        generation: inner_gen,
                        current_commitment: &c1,
                        next_commitment: &c2,
                    }),
                },
            };
            assert_eq!(
                validate_successor_authority(&pair),
                Ok(ValidatedSuccessor::SameAccount {
                    mode: AuthorizationMode::Profile(expected_profile),
                })
            );
        }
    }
}

#[test]
fn validate_successor_authority_accepts_same_account_post_quantum() {
    let account = [0x11_u8; ss58::ACCOUNT_ID_BYTES];
    let c0 = [0x10_u8; pq_descriptor::COMMITMENT_BYTES];
    let c1 = [0x20_u8; pq_descriptor::COMMITMENT_BYTES];
    let c2 = [0x30_u8; pq_descriptor::COMMITMENT_BYTES];

    for (profile, expected_profile) in [
        (PqProfile::MlDsaRotating, Profile::MlDsa65Rotating),
        (PqProfile::Falcon512Rotating, Profile::Falcon512Rotating),
        (PqProfile::Falcon1024Rotating, Profile::Falcon1024Rotating),
    ] {
        let pair = SuccessorAuthority {
            outer: pq_tx(&account, 4, profile, 12, &c0, &c1),
            inner: pq_tx(&account, 5, profile, 13, &c1, &c2),
        };
        assert_eq!(
            validate_successor_authority(&pair),
            Ok(ValidatedSuccessor::SameAccount {
                mode: AuthorizationMode::Profile(expected_profile),
            })
        );
    }

    for (profile, expected_profile) in [
        (PqProfile::MlDsaFixed, Profile::MlDsa65Fixed),
        (PqProfile::Falcon512Fixed, Profile::Falcon512Fixed),
        (PqProfile::Falcon1024Fixed, Profile::Falcon1024Fixed),
    ] {
        let pair = SuccessorAuthority {
            outer: pq_tx(&account, 9, profile, 0, &c0, &c0),
            inner: pq_tx(&account, 10, profile, 0, &c0, &c0),
        };
        assert_eq!(
            validate_successor_authority(&pair),
            Ok(ValidatedSuccessor::SameAccount {
                mode: AuthorizationMode::Profile(expected_profile),
            })
        );
    }
}

/// Builds a Hashed v1 `sr25519` authority with the given account, nonce, generation, and
/// commitments.
fn hashed_tx<'bytes>(
    account: &'bytes [u8; ss58::ACCOUNT_ID_BYTES],
    nonce: u32,
    generation: u64,
    current_commitment: &'bytes [u8; hashed::COMMITMENT_BYTES],
    next_commitment: &'bytes [u8; hashed::COMMITMENT_BYTES],
) -> TransactionAuthority<'bytes> {
    TransactionAuthority {
        account,
        nonce,
        authority: AccountAuthority::Hashed(HashedAuthority {
            scheme: HashedScheme::Sr25519,
            generation,
            current_commitment,
            next_commitment,
        }),
    }
}

/// Builds a post-quantum authority with the given account, nonce, profile, generation, and
/// commitments.
fn pq_tx<'bytes>(
    account: &'bytes [u8; ss58::ACCOUNT_ID_BYTES],
    nonce: u32,
    profile: PqProfile,
    generation: u64,
    current_commitment: &'bytes [u8; pq_descriptor::COMMITMENT_BYTES],
    next_commitment: &'bytes [u8; pq_descriptor::COMMITMENT_BYTES],
) -> TransactionAuthority<'bytes> {
    TransactionAuthority {
        account,
        nonce,
        authority: AccountAuthority::PostQuantum(PostQuantumAuthority {
            profile,
            generation,
            current_commitment,
            next_commitment,
        }),
    }
}

#[test]
fn validate_successor_authority_rejects_same_account_rotating_violations() {
    let account = [0x22_u8; ss58::ACCOUNT_ID_BYTES];
    let zero_32 = [0_u8; hashed::COMMITMENT_BYTES];
    let c0_32 = [0x01_u8; hashed::COMMITMENT_BYTES];
    let c1_32 = [0x02_u8; hashed::COMMITMENT_BYTES];
    let c2_32 = [0x03_u8; hashed::COMMITMENT_BYTES];
    let mut c1_32_flipped = c1_32;
    c1_32_flipped[31] ^= 1;

    let c0_64 = [0x10_u8; pq_descriptor::COMMITMENT_BYTES];
    let c1_64 = [0x20_u8; pq_descriptor::COMMITMENT_BYTES];
    let c2_64 = [0x30_u8; pq_descriptor::COMMITMENT_BYTES];
    let mut c1_64_flipped = c1_64;
    c1_64_flipped[63] ^= 1;

    let outer = hashed_tx(&account, 5, 10, &c0_32, &c1_32);
    let inner = hashed_tx(&account, 6, 11, &c1_32, &c2_32);
    let cases = [
        (outer, hashed_tx(&account, 5, 11, &c1_32, &c2_32), SuccessorAuthorityError::NonceMismatch),
        (
            hashed_tx(&account, u32::MAX, 10, &c0_32, &c1_32),
            hashed_tx(&account, 0, 11, &c1_32, &c2_32),
            SuccessorAuthorityError::NonceOverflow,
        ),
        (
            outer,
            hashed_tx(&account, 6, 12, &c1_32, &c2_32),
            SuccessorAuthorityError::GenerationMismatch,
        ),
        (
            hashed_tx(&account, 5, u64::MAX - 1, &c0_32, &c1_32),
            hashed_tx(&account, 6, u64::MAX, &c1_32, &c2_32),
            SuccessorAuthorityError::GenerationOverflow,
        ),
        (
            outer,
            hashed_tx(&account, 6, 11, &c1_32_flipped, &c2_32),
            SuccessorAuthorityError::CommitmentMismatch,
        ),
        (
            outer,
            hashed_tx(&account, 6, 11, &c1_32, &zero_32),
            SuccessorAuthorityError::ZeroCommitment,
        ),
        (
            outer,
            hashed_tx(&account, 6, 11, &c1_32, &c1_32),
            SuccessorAuthorityError::UnchangedCommitment,
        ),
        (
            pq_tx(&account, 1, PqProfile::MlDsaRotating, 0, &c0_64, &c1_64),
            pq_tx(&account, 2, PqProfile::MlDsaRotating, 1, &c1_64_flipped, &c2_64),
            SuccessorAuthorityError::CommitmentMismatch,
        ),
        (
            hashed_tx(&account, 5, u64::MAX, &c0_32, &c1_32),
            inner,
            SuccessorAuthorityError::GenerationOverflow,
        ),
    ];
    for (case_outer, case_inner, expected) in cases {
        assert_eq!(
            validate_successor_authority(&SuccessorAuthority {
                outer: case_outer,
                inner: case_inner,
            }),
            Err(expected)
        );
    }
}

#[test]
fn validate_successor_authority_rejects_same_account_fixed_violations() {
    let account = [0x22_u8; ss58::ACCOUNT_ID_BYTES];
    let zero_64 = [0_u8; pq_descriptor::COMMITMENT_BYTES];
    let c0_64 = [0x10_u8; pq_descriptor::COMMITMENT_BYTES];
    let c1_64 = [0x20_u8; pq_descriptor::COMMITMENT_BYTES];

    let cases = [
        (
            pq_tx(&account, 1, PqProfile::Falcon512Fixed, 1, &c0_64, &c0_64),
            pq_tx(&account, 2, PqProfile::Falcon512Fixed, 0, &c0_64, &c0_64),
            SuccessorAuthorityError::NonZeroFixedGeneration,
        ),
        (
            pq_tx(&account, 1, PqProfile::MlDsaFixed, 0, &c0_64, &c1_64),
            pq_tx(&account, 2, PqProfile::MlDsaFixed, 0, &c0_64, &c0_64),
            SuccessorAuthorityError::FixedCommitmentChanged,
        ),
        (
            pq_tx(&account, 1, PqProfile::Falcon1024Fixed, 0, &c0_64, &c0_64),
            pq_tx(&account, 2, PqProfile::Falcon1024Fixed, 0, &c1_64, &c1_64),
            SuccessorAuthorityError::CommitmentMismatch,
        ),
        (
            pq_tx(&account, 1, PqProfile::MlDsaFixed, 0, &zero_64, &zero_64),
            pq_tx(&account, 2, PqProfile::MlDsaFixed, 0, &c0_64, &c0_64),
            SuccessorAuthorityError::ZeroCommitment,
        ),
    ];
    for (outer, inner, expected) in cases {
        assert_eq!(
            validate_successor_authority(&SuccessorAuthority { outer, inner }),
            Err(expected)
        );
    }
}

#[test]
fn validate_successor_authority_rejects_same_account_profile_mismatches() {
    let account = [0x22_u8; ss58::ACCOUNT_ID_BYTES];
    let c0_32 = [0x01_u8; hashed::COMMITMENT_BYTES];
    let c1_32 = [0x02_u8; hashed::COMMITMENT_BYTES];
    let c2_32 = [0x03_u8; hashed::COMMITMENT_BYTES];
    let c0_64 = [0x10_u8; pq_descriptor::COMMITMENT_BYTES];
    let c1_64 = [0x20_u8; pq_descriptor::COMMITMENT_BYTES];

    let cases = [
        (
            TransactionAuthority {
                account: &account,
                nonce: 1,
                authority: AccountAuthority::Classical(SigningScheme::Ed25519),
            },
            TransactionAuthority {
                account: &account,
                nonce: 2,
                authority: AccountAuthority::Classical(SigningScheme::Sr25519),
            },
        ),
        (
            TransactionAuthority {
                account: &account,
                nonce: 1,
                authority: AccountAuthority::Classical(SigningScheme::Sr25519),
            },
            hashed_tx(&account, 2, 0, &c0_32, &c1_32),
        ),
        (
            hashed_tx(&account, 1, 0, &c0_32, &c1_32),
            TransactionAuthority {
                account: &account,
                nonce: 2,
                authority: AccountAuthority::Hashed(HashedAuthority {
                    scheme: HashedScheme::Ed25519,
                    generation: 1,
                    current_commitment: &c1_32,
                    next_commitment: &c2_32,
                }),
            },
        ),
        (
            pq_tx(&account, 1, PqProfile::MlDsaRotating, 0, &c0_64, &c1_64),
            pq_tx(&account, 2, PqProfile::MlDsaFixed, 0, &c1_64, &c1_64),
        ),
    ];
    for (outer, inner) in cases {
        assert_eq!(
            validate_successor_authority(&SuccessorAuthority { outer, inner }),
            Err(SuccessorAuthorityError::ProfileMismatch)
        );
    }
}

#[test]
fn validate_successor_authority_allows_independent_different_accounts() {
    let outer_account = [0xAA_u8; ss58::ACCOUNT_ID_BYTES];
    let inner_account = [0xBB_u8; ss58::ACCOUNT_ID_BYTES];
    let c0_32 = [0x01_u8; hashed::COMMITMENT_BYTES];
    let c1_32 = [0x02_u8; hashed::COMMITMENT_BYTES];
    let c0_64 = [0x10_u8; pq_descriptor::COMMITMENT_BYTES];
    let c1_64 = [0x20_u8; pq_descriptor::COMMITMENT_BYTES];

    let valid_pairs = [
        (
            TransactionAuthority {
                account: &outer_account,
                nonce: u32::MAX,
                authority: AccountAuthority::Classical(SigningScheme::Sr25519),
            },
            pq_tx(&inner_account, 0, PqProfile::MlDsaRotating, 42, &c0_64, &c1_64),
            ValidatedSuccessor::DifferentAccount {
                outer_mode: AuthorizationMode::Classical(SigningScheme::Sr25519),
                inner_mode: AuthorizationMode::Profile(Profile::MlDsa65Rotating),
            },
        ),
        (
            pq_tx(&outer_account, 100, PqProfile::Falcon512Fixed, 0, &c0_64, &c0_64),
            TransactionAuthority {
                account: &inner_account,
                nonce: 100,
                authority: AccountAuthority::Hashed(HashedAuthority {
                    scheme: HashedScheme::Ed25519,
                    generation: 0,
                    current_commitment: &c0_32,
                    next_commitment: &c1_32,
                }),
            },
            ValidatedSuccessor::DifferentAccount {
                outer_mode: AuthorizationMode::Profile(Profile::Falcon512Fixed),
                inner_mode: AuthorizationMode::Profile(Profile::HashedEd25519),
            },
        ),
    ];
    for (outer, inner, expected) in valid_pairs {
        assert_eq!(
            validate_successor_authority(&SuccessorAuthority { outer, inner }),
            Ok(expected)
        );
    }
}

#[test]
fn validate_successor_authority_checks_standalone_invariants_across_different_accounts() {
    let outer_account = [0xAA_u8; ss58::ACCOUNT_ID_BYTES];
    let inner_account = [0xBB_u8; ss58::ACCOUNT_ID_BYTES];
    let c0_64 = [0x10_u8; pq_descriptor::COMMITMENT_BYTES];
    let c1_64 = [0x20_u8; pq_descriptor::COMMITMENT_BYTES];
    let zero_64 = [0_u8; pq_descriptor::COMMITMENT_BYTES];
    let classical_outer = TransactionAuthority {
        account: &outer_account,
        nonce: 1,
        authority: AccountAuthority::Classical(SigningScheme::Ed25519),
    };
    let classical_inner = TransactionAuthority {
        account: &inner_account,
        nonce: 1,
        authority: AccountAuthority::Classical(SigningScheme::Ed25519),
    };

    let cases = [
        (
            classical_outer,
            pq_tx(&inner_account, 1, PqProfile::Falcon1024Fixed, 1, &c0_64, &c0_64),
            SuccessorAuthorityError::NonZeroFixedGeneration,
        ),
        (
            pq_tx(&outer_account, 1, PqProfile::MlDsaRotating, u64::MAX, &c0_64, &c1_64),
            classical_inner,
            SuccessorAuthorityError::GenerationOverflow,
        ),
        (
            classical_outer,
            pq_tx(&inner_account, 1, PqProfile::Falcon512Rotating, 0, &c0_64, &zero_64),
            SuccessorAuthorityError::ZeroCommitment,
        ),
        (
            classical_outer,
            pq_tx(&inner_account, 1, PqProfile::Falcon512Rotating, 0, &c0_64, &c0_64),
            SuccessorAuthorityError::UnchangedCommitment,
        ),
        (
            pq_tx(&outer_account, 1, PqProfile::Falcon512Fixed, 0, &c0_64, &c1_64),
            classical_inner,
            SuccessorAuthorityError::FixedCommitmentChanged,
        ),
    ];
    for (outer, inner, expected) in cases {
        assert_eq!(
            validate_successor_authority(&SuccessorAuthority { outer, inner }),
            Err(expected)
        );
    }
}

/// In-memory hash-addressed lookup over a slice of trie proof nodes.
struct NodeLookup<'nodes> {
    /// Decoded state proof nodes.
    nodes: &'nodes [Vec<u8>],
}

impl<'nodes> Lookup<'nodes> for NodeLookup<'nodes> {
    fn lookup(&self, expected: &[u8; 32]) -> Result<&'nodes [u8], TrieError> {
        for node in self.nodes {
            let mut digest = [0_u8; 32];
            hash::blake2_256_public(node, &mut digest);
            if &digest == expected {
                return Ok(node);
            }
        }
        Err(TrieError::ProofNodeMissing)
    }
}

/// Parses comma-separated hex proof nodes from a TSV cell.
fn proof_nodes(row: &Row, column: &str) -> Vec<Vec<u8>> {
    let text = row.get(column).unwrap().as_str();
    let mut nodes = Vec::new();
    for item in text.split(',') {
        let mut decoded = Vec::new();
        let bytes = item.as_bytes();
        let (pairs, _) = bytes.as_chunks::<2>();
        for &[high, low] in pairs {
            let hi = hex_nibble(high);
            let lo = hex_nibble(low);
            decoded.push((hi << 4_u8) | lo);
        }
        nodes.push(decoded);
    }
    nodes
}

/// Decodes one lowercase ASCII hex digit.
fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        _ => panic!("invalid hex digit"),
    }
}

/// Builds an extension buffer with `era` and `nonce` matching the FINNEY Shield fixture layout.
fn shield_extension(era: Era, nonce: u32) -> Vec<u8> {
    let mut output = Vec::new();
    let (era_buf, era_len) = era.to_wire();
    output.extend_from_slice(&era_buf[..era_len]);
    let mut nonce_buf = [0_u8; compact::MAX_ENCODED_BYTES];
    let nonce_len = compact::encode_into(u128::from(nonce), &mut nonce_buf).unwrap();
    output.extend_from_slice(&nonce_buf[..nonce_len]);
    output.extend_from_slice(&[0x00, 0x01]);
    output
}

/// Generates a transaction proof covering `call` and `extension`, patches the metadata hash in
/// `base_implicit`, and returns `(proof, implicit)`.
fn generate_shield_proof(
    metadata: &Metadata<'_>,
    call: &[u8],
    extension: &[u8],
    base_implicit: &[u8],
) -> (Vec<u8>, Vec<u8>) {
    let info = DigestFields {
        spec_version: metadata.spec_version(),
        spec_name: metadata.spec_name(),
        base58_prefix: metadata.ss58_prefix(),
        decimals: 9,
        token_symbol: b"TAO",
    };
    let mut implicit = Vec::from(base_implicit);
    *implicit.first_chunk_mut::<4>().unwrap() = metadata.spec_version().to_le_bytes();
    *implicit[4..].first_chunk_mut::<4>().unwrap() = metadata.transaction_version().to_le_bytes();
    let outer_input = proof::call_input(metadata, extension, &implicit).unwrap();
    let inner_parts = TransactionParts { call, extension, implicit: &implicit };
    let generator =
        Generator::transaction(metadata, &inner_parts, Some(&outer_input), &info).unwrap();
    let mut gen_scratch = alloc::vec![0_u8; generator.scratch_len()];
    let mut encoded_proof = alloc::vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut gen_scratch, &mut encoded_proof).unwrap();
    encoded_proof.truncate(written.len);
    let hash_offset = implicit.len() - 32;
    *implicit[hash_offset..].first_chunk_mut::<32>().unwrap() = written.digest;
    (encoded_proof, implicit)
}

#[test]
fn bind_enforces_same_account_nonce_and_inner_expiry_rules() {
    let shield_row = shield::TRANSACTION.rows().next().unwrap();
    let header_row = signing::TRANSACTION.rows().next().unwrap();
    let outer_call = cell(&shield_row, "outer_call");
    let outer_implicit = cell(&shield_row, "outer_implicit");
    let outer_proof = cell(&shield_row, "outer_proof");
    let header = cell(&header_row, "encoded_header");
    let block_number =
        u64::try_from(header_row.get("block_number").unwrap().parse_unsigned().unwrap()).unwrap();
    let nodes = proof_nodes(&shield_row, "state_proof_nodes");
    let lookup = NodeLookup { nodes: &nodes };
    let era = Era::Mortal(MortalEra::new(MAX_ERA_PERIOD, block_number));

    let outer_ext = shield_extension(era, 10);
    let inner_ext = shield_extension(era, 11);
    let max_ext = shield_extension(era, u32::MAX);
    let work_len = Transaction::workspace_len(&outer_proof).unwrap();
    let (mut outer_work, mut inner_work, mut max_work) =
        (alloc::vec![0_u8; work_len], alloc::vec![0_u8; work_len], alloc::vec![0_u8; work_len]);
    let outer_tx =
        Transaction::open(&outer_proof, &outer_call, &outer_ext, &outer_implicit, &mut outer_work)
            .unwrap();
    let inner_tx =
        Transaction::open(&outer_proof, &outer_call, &inner_ext, &outer_implicit, &mut inner_work)
            .unwrap();
    let max_tx =
        Transaction::open(&outer_proof, &outer_call, &max_ext, &outer_implicit, &mut max_work)
            .unwrap();

    let account = [0x33_u8; ss58::ACCOUNT_ID_BYTES];
    let other_account = [0x44_u8; ss58::ACCOUNT_ID_BYTES];
    let mut scratch = kem::Scratch::EMPTY;

    let binding = bind(
        &Inner { parts: inner_tx.parts(), mortal: None, account: &account },
        &Outer { parts: outer_tx.parts(), encoded_header: &header, account: &account },
        &lookup,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(binding.header.period, MAX_ERA_PERIOD);
    assert_eq!(binding.next_key_expires_at, 8_973_659);

    let bad_inner_mortal = MortalHeader {
        block_hash: binding.header.block_hash,
        digest_offset: binding.header.digest_offset,
        number: u64::from(binding.next_key_expires_at),
        period: 4,
    };
    assert_eq!(
        bind(
            &Inner { parts: inner_tx.parts(), mortal: Some(bad_inner_mortal), account: &account },
            &Outer { parts: outer_tx.parts(), encoded_header: &header, account: &account },
            &lookup,
            &mut scratch,
        ),
        Err(BindError::ValidityMismatch)
    );
    assert_eq!(
        bind(
            &Inner { parts: inner_tx.parts(), mortal: None, account: &account },
            &Outer { parts: max_tx.parts(), encoded_header: &header, account: &account },
            &lookup,
            &mut scratch,
        ),
        Err(BindError::NonceMismatch)
    );
    let different = bind(
        &Inner { parts: inner_tx.parts(), mortal: None, account: &other_account },
        &Outer { parts: max_tx.parts(), encoded_header: &header, account: &account },
        &lookup,
        &mut scratch,
    )
    .unwrap();
    assert_eq!(different.next_key_expires_at, 8_973_659);
}

#[test]
fn bind_rejects_outer_immortal_and_period_above_max_era_period() {
    let shield_row = shield::TRANSACTION.rows().next().unwrap();
    let header_row = signing::TRANSACTION.rows().next().unwrap();
    let outer_call = cell(&shield_row, "outer_call");
    let outer_implicit = cell(&shield_row, "outer_implicit");
    let header = cell(&header_row, "encoded_header");
    let block_number =
        u64::try_from(header_row.get("block_number").unwrap().parse_unsigned().unwrap()).unwrap();
    let nodes = proof_nodes(&shield_row, "state_proof_nodes");
    let lookup = NodeLookup { nodes: &nodes };
    let account = [0x33_u8; ss58::ACCOUNT_ID_BYTES];
    let mut scratch = kem::Scratch::EMPTY;

    let mut meta_work =
        alloc::vec![0_u8; census::workspace_len(vectors::metadata::SUBTENSOR_SPEC452_V16).unwrap()];
    let metadata =
        Metadata::init(vectors::metadata::SUBTENSOR_SPEC452_V16, &mut meta_work).unwrap();

    for (era, expected) in [
        (Era::Mortal(MortalEra::new(16, block_number)), BindError::ValidityMismatch),
        (Era::Immortal, BindError::InvalidHeader(HeaderError::Malformed)),
    ] {
        let ext = shield_extension(era, 10);
        let (encoded_proof, implicit) =
            generate_shield_proof(&metadata, &outer_call, &ext, &outer_implicit);
        let mut work = alloc::vec![0_u8; Transaction::workspace_len(&encoded_proof).unwrap()];
        let tx =
            Transaction::open(&encoded_proof, &outer_call, &ext, &implicit, &mut work).unwrap();
        assert_eq!(
            bind(
                &Inner { parts: tx.parts(), mortal: None, account: &account },
                &Outer { parts: tx.parts(), encoded_header: &header, account: &account },
                &lookup,
                &mut scratch,
            ),
            Err(expected)
        );
    }
}
