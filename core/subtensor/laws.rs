//! Universal laws for weight storage indices, EVM alias binding rules, call preimage records,
//! versioned order fields, authorization profiles/descriptors/seeds, and pure error conversions.

use bittensor_subtensor::authorization::falcon::{
    DeriveError as FalconDeriveError, Falcon512Mode, Falcon1024Mode, FalconProfile, Header512Ref,
    Header1024Ref, SignerAddress512Ref, SignerAddress1024Ref,
};
use bittensor_subtensor::authorization::hashed::{
    self, Descriptor as HashedDescriptor, DescriptorError, HashedScheme,
    ProofRef as HashedProofRef, SignerAddressRef as HashedSignerAddressRef,
};
use bittensor_subtensor::authorization::message::{EnvelopeParseError, EnvelopeRef};
use bittensor_subtensor::authorization::mldsa::{
    DeriveError as MlDsaDeriveError, HeaderRef as MlDsaHeaderRef, MlDsaProfile,
    SignerAddressRef as MlDsaSignerAddressRef,
};
use bittensor_subtensor::authorization::pq_descriptor::{
    self, PqDescriptor, PqDescriptorError, PqProfile,
};
use bittensor_subtensor::authorization::receiving::DecodeError as ReceivingDecodeError;
use bittensor_subtensor::authorization::{
    self, DerivedSeed, MASTER_SEED_BYTES, MasterSeed, Profile, RegistrationDescriptor,
    RegistrationError, RotationMode,
};
use bittensor_subtensor::call_preimage::{RELATION_BYTES, Relation, RelationError};
use bittensor_subtensor::evm_aliases::{
    self, ACCOUNT_ID_BYTES, ADDRESS_BYTES, AliasError, EvmAccountBinding,
};
use bittensor_subtensor::pq_keys::signature::SubtensorSignature;
use bittensor_subtensor::pq_keys::{self, KeyAlg, KeyCommitment, PqScheme};
use bittensor_subtensor::signing_transaction::authority::AuthorityError;
use bittensor_subtensor::signing_transaction::{BoundHeader, PrepareError};
use bittensor_subtensor::versioned_order::{
    AuthorizedOrder, MAX_LEDGER_SIGN_BYTES, Order, PayloadError, SignatureError, SigningForm,
};
use bittensor_subtensor::weights::{
    self, MAX_MECHANISMS_PER_SUBNET, MAX_SUBNETS, NetUid, NetUidStorageIndex, StorageIndexError,
};

/// `NetUid` and `NetUidStorageIndex` constructors, getters, and `From` impls are exact bijections.
pub fn net_uid_and_storage_index_conversions_are_bijections(
    raw: u16,
    netuid: NetUid,
    index: NetUidStorageIndex,
) {
    assert_eq!(NetUid::new(raw).get(), raw);
    assert_eq!(NetUid::from(raw), NetUid::new(raw));
    assert_eq!(u16::from(netuid), netuid.get());
    assert_eq!(NetUidStorageIndex::new(raw).get(), raw);
    assert_eq!(NetUidStorageIndex::from(raw), NetUidStorageIndex::new(raw));
    assert_eq!(u16::from(index), index.get());
}

/// `mechanism_storage_index` and `split_mechanism_storage_index` form an exact bijection over the
/// accepted `(netuid < 4096, mecid < 16)` domain and reject every out-of-range input.
pub fn mechanism_storage_index_round_trips_and_partitions_domain(
    netuid: NetUid,
    mecid: u8,
    storage_index: NetUidStorageIndex,
) {
    match weights::mechanism_storage_index(netuid, mecid) {
        Ok(encoded) => {
            assert!(netuid.get() < MAX_SUBNETS);
            assert!(mecid < MAX_MECHANISMS_PER_SUBNET);
            assert_eq!(encoded.get(), u16::from(mecid) * MAX_SUBNETS + netuid.get());
            assert_eq!(weights::split_mechanism_storage_index(encoded), (netuid, mecid));
        }
        Err(StorageIndexError::InvalidNetUid) => assert!(netuid.get() >= MAX_SUBNETS),
        Err(StorageIndexError::InvalidMechanism) => {
            assert!(netuid.get() < MAX_SUBNETS);
            assert!(mecid >= MAX_MECHANISMS_PER_SUBNET);
        }
    }
    let (split_netuid, split_mecid) = weights::split_mechanism_storage_index(storage_index);
    assert!(split_netuid.get() < MAX_SUBNETS);
    assert!(split_mecid < MAX_MECHANISMS_PER_SUBNET);
    assert_eq!(weights::mechanism_storage_index(split_netuid, split_mecid), Ok(storage_index));
}

/// `evm_aliases` zero detection and alias truncation preserve the 20-byte prefix and reject zeros.
pub fn evm_alias_zero_detection_and_try_evm_alias_enforce_nonzero_prefix(
    account: [u8; ACCOUNT_ID_BYTES],
    address: [u8; ADDRESS_BYTES],
) {
    let alias = evm_aliases::evm_alias(&account);
    assert_eq!(alias[0], account[0]);
    assert_eq!(alias[19], account[19]);
    let zero_addr = [0_u8; ADDRESS_BYTES];
    assert_eq!(evm_aliases::is_zero_address(&address), address == zero_addr);
    if evm_aliases::is_zero_address(&alias) {
        assert!(matches!(evm_aliases::try_evm_alias(&account), Err(AliasError::ZeroAddress)));
    } else {
        assert!(matches!(evm_aliases::try_evm_alias(&account), Ok(valid) if valid == alias));
    }
}

/// `evm_aliases::decode_owner` partitions zero addresses, wrong lengths, prefix mismatches, and
/// valid 32-byte owners.
pub fn evm_alias_decode_owner_partitions_all_inputs(
    address: [u8; ADDRESS_BYTES],
    owner_bytes: [u8; ACCOUNT_ID_BYTES],
    encoded: &[u8],
) {
    let zero_addr = [0_u8; ADDRESS_BYTES];
    if address == zero_addr {
        assert!(matches!(
            evm_aliases::decode_owner(&address, encoded),
            Err(AliasError::ZeroAddress)
        ));
    } else if encoded.len() != ACCOUNT_ID_BYTES {
        assert!(matches!(
            evm_aliases::decode_owner(&address, encoded),
            Err(AliasError::InvalidValue)
        ));
    } else if evm_aliases::evm_alias(&owner_bytes) == address {
        assert!(matches!(
            evm_aliases::decode_owner(&address, &owner_bytes),
            Ok(owner) if owner == owner_bytes
        ));
    } else {
        assert!(matches!(
            evm_aliases::decode_owner(&address, &owner_bytes),
            Err(AliasError::AliasMismatch)
        ));
    }
}

/// `EvmAccountBinding` exposes its account, disables Ethereum authority only when bound, and
/// enforces native origin authorization rules.
pub fn evm_account_binding_enforces_ethereum_and_native_origin_policy(
    binding: EvmAccountBinding,
    address: [u8; ADDRESS_BYTES],
    who: [u8; ACCOUNT_ID_BYTES],
) {
    let expected_origin = !evm_aliases::is_zero_address(&address)
        && evm_aliases::evm_alias(&who) == address
        && match binding {
            EvmAccountBinding::Bound(owner) => who == owner,
            EvmAccountBinding::Legacy(_) => true,
        };
    match binding {
        EvmAccountBinding::Bound(owner) => {
            assert_eq!(*binding.account_id(), owner);
            assert!(!binding.is_ethereum_authority_allowed());
        }
        EvmAccountBinding::Legacy(owner) => {
            assert_eq!(*binding.account_id(), owner);
            assert!(binding.is_ethereum_authority_allowed());
        }
    }
    assert_eq!(binding.authorizes_native_origin(&address, &who), expected_origin);
}

/// `Relation::to_record` and `Relation::try_from_record` round-trip every relation and partition
/// raw 20-byte workspace records by their presence and index words.
pub fn relation_record_encoding_round_trips_and_validates_presence(
    relation: Relation,
    raw: [u8; RELATION_BYTES],
) {
    let encoded = relation.to_record();
    assert_eq!(Relation::try_from_record(&encoded), Some(relation));
    let presence = u32::from_le_bytes([raw[12], raw[13], raw[14], raw[15]]);
    let index = u32::from_le_bytes([raw[16], raw[17], raw[18], raw[19]]);
    match Relation::try_from_record(&raw) {
        Some(decoded) => {
            assert_eq!(decoded.to_record(), raw);
            match decoded.preimage_index {
                None => {
                    assert_eq!(presence, 0);
                    assert_eq!(index, 0);
                }
                Some(preimage) => {
                    assert_eq!(presence, 1);
                    assert_eq!(preimage, index);
                }
            }
        }
        None => assert!((presence != 0 || index != 0) && presence != 1),
    }
}

/// `SigningForm` and `Order` getters preserve form bytes and readable message length shortening.
pub fn versioned_order_signing_form_and_lengths_stay_consistent(
    byte: u8,
    form: SigningForm,
    order: &Order,
) {
    assert_eq!(SigningForm::try_from_byte(form.byte()), Some(form));
    match SigningForm::try_from_byte(byte) {
        Some(parsed) => {
            assert!(byte <= 2);
            assert_eq!(parsed.byte(), byte);
        }
        None => assert!(byte > 2),
    }
    let payload_len = order.payload_len();
    let message_len = order.message_len();
    if order.form_byte() == SigningForm::Readable.byte() && payload_len > MAX_LEDGER_SIGN_BYTES {
        assert_eq!(message_len, 32);
    } else {
        assert_eq!(message_len, payload_len);
    }
}

/// Equal `AuthorizedOrder` records expose identical nonce, subnet, and terms version.
pub fn authorized_order_getters_respect_equality(
    first: &AuthorizedOrder,
    second: &AuthorizedOrder,
) {
    if first == second {
        assert_eq!(first.nonce(), second.nonce());
        assert_eq!(first.netuid(), second.netuid());
        assert_eq!(first.terms_version(), second.terms_version());
    }
}

/// `BoundHeader` accessors forward every field of its underlying `MortalHeader` and preserve
/// the encoded header slice across copy.
pub fn bound_header_accessors_match_underlying_mortal_header(header: &BoundHeader<'_>) {
    let mortal = header.mortal();
    assert_eq!(*header.block_hash(), mortal.block_hash);
    assert_eq!(header.number(), mortal.number);
    assert_eq!(header.period(), mortal.period);
    let copied = *header;
    assert_eq!(copied.encoded().len(), header.encoded().len());
}

/// `Profile` wire-tag parser inverts `version` and `wire_tag` across all eight profiles.
pub fn authorization_profile_version_and_tag_round_trip(version: u8, tag: u8, profile: Profile) {
    assert_eq!(
        Profile::parse_version_and_tag(profile.version(), profile.wire_tag()),
        Some(profile)
    );
    if let Some(parsed) = Profile::parse_version_and_tag(version, tag) {
        assert_eq!(parsed.version(), version);
        assert_eq!(parsed.wire_tag(), tag);
    }
}

/// `Profile` SDK-code parser inverts `sdk_crypto_type` and rotation/carrier/size predicates agree.
pub fn authorization_profile_sdk_code_and_sizes_are_consistent(sdk_code: u8, profile: Profile) {
    assert_eq!(Profile::parse_sdk_crypto_type(profile.sdk_crypto_type()), Some(profile));
    if let Some(parsed) = Profile::parse_sdk_crypto_type(sdk_code) {
        assert_eq!(parsed.sdk_crypto_type(), sdk_code);
    }
    assert_eq!(profile.is_rotating(), profile.rotation_mode() == RotationMode::Rotating);
    assert_eq!(profile.is_fixed(), profile.rotation_mode() == RotationMode::Fixed);
    assert_ne!(profile.is_rotating(), profile.is_fixed());
    assert_eq!(profile.uses_carrier_signature(), profile.version() == pq_descriptor::VERSION);
    assert!(
        profile.descriptor_bytes() == hashed::DESCRIPTOR_BYTES
            || profile.descriptor_bytes() == pq_descriptor::DESCRIPTOR_BYTES
    );
    assert!(profile.header_bytes() <= profile.proof_bytes());
    assert!(
        profile.commitment_bytes() == hashed::COMMITMENT_BYTES
            || profile.commitment_bytes() == pq_descriptor::COMMITMENT_BYTES
    );
}

/// `PqProfile` parser, family/rotation predicates, domain separator, and wire lengths agree.
pub fn pq_profile_parser_predicates_and_lengths_agree(byte: u8, pq: PqProfile) {
    assert_eq!(PqProfile::parse(pq.as_byte()), Some(pq));
    if let Some(parsed) = PqProfile::parse(byte) {
        assert_eq!(parsed.as_byte(), byte);
    }
    assert_ne!(pq.is_rotating(), pq.is_fixed());
    assert_ne!(pq.is_mldsa(), pq.is_falcon());
    assert_eq!(
        pq.account_domain().len(),
        if pq.is_mldsa() {
            pq_descriptor::MLDSA_ACCOUNT_DOMAIN.len()
        } else {
            pq_descriptor::FALCON_ACCOUNT_DOMAIN.len()
        }
    );
    assert_eq!(pq.proof_bytes(), pq.header_bytes() + pq.signature_bytes());
    assert!(pq.header_bytes() > pq.public_key_bytes());
}

/// `MlDsaProfile` and `FalconProfile` parsers, predicates, and `PqProfile` conversions agree.
pub fn mldsa_and_falcon_profiles_convert_faithfully(
    byte: u8,
    mldsa_profile: MlDsaProfile,
    falcon_profile: FalconProfile,
) {
    assert_eq!(MlDsaProfile::parse(mldsa_profile.as_byte()), Some(mldsa_profile));
    if let Some(parsed) = MlDsaProfile::parse(byte) {
        assert_eq!(parsed.as_byte(), byte);
    }
    assert_ne!(mldsa_profile.is_rotating(), mldsa_profile.is_fixed());
    assert_eq!(mldsa_profile.to_pq_profile().as_byte(), mldsa_profile.as_byte());

    assert_eq!(FalconProfile::parse(falcon_profile.as_byte()), Some(falcon_profile));
    if let Some(parsed) = FalconProfile::parse(byte) {
        assert_eq!(parsed.as_byte(), byte);
    }
    assert_ne!(falcon_profile.is_rotating(), falcon_profile.is_fixed());
    assert_eq!(falcon_profile.to_pq_profile().as_byte(), falcon_profile.as_byte());
}

/// `Falcon512Mode` and `Falcon1024Mode` parsers and profile conversions preserve wire tags.
pub fn falcon_512_and_1024_modes_convert_faithfully(
    byte: u8,
    mode_512: Falcon512Mode,
    mode_1024: Falcon1024Mode,
) {
    assert_eq!(Falcon512Mode::parse(mode_512.as_byte()), Some(mode_512));
    if let Some(parsed) = Falcon512Mode::parse(byte) {
        assert_eq!(parsed.as_byte(), byte);
    }
    assert_eq!(mode_512.to_falcon_profile().as_byte(), mode_512.as_byte());
    assert_eq!(mode_512.to_pq_profile(), mode_512.to_falcon_profile().to_pq_profile());

    assert_eq!(Falcon1024Mode::parse(mode_1024.as_byte()), Some(mode_1024));
    if let Some(parsed) = Falcon1024Mode::parse(byte) {
        assert_eq!(parsed.as_byte(), byte);
    }
    assert_eq!(mode_1024.to_falcon_profile().as_byte(), mode_1024.as_byte());
    assert_eq!(mode_1024.to_pq_profile(), mode_1024.to_falcon_profile().to_pq_profile());
}

/// `HashedScheme` and `hashed::Descriptor` reject all-zero commitments and enforce rotation rules.
pub fn hashed_scheme_and_descriptor_enforce_commitment_rules(
    byte: u8,
    scheme: HashedScheme,
    commitment: [u8; hashed::COMMITMENT_BYTES],
    next: [u8; hashed::COMMITMENT_BYTES],
) {
    assert_eq!(HashedScheme::parse(scheme.as_byte()), Some(scheme));
    if let Some(parsed) = HashedScheme::parse(byte) {
        assert_eq!(parsed.as_byte(), byte);
    }
    let zero_32 = [0_u8; hashed::COMMITMENT_BYTES];
    match HashedDescriptor::try_new(scheme, &commitment) {
        Ok(descriptor) => {
            assert_ne!(commitment, zero_32);
            assert_eq!(descriptor.scheme(), scheme);
            assert_eq!(*descriptor.initial_commitment(), commitment);
            assert_eq!(
                RegistrationDescriptor::Classical(descriptor).encoded_len(),
                authorization::CLASSICAL_REGISTRATION_BYTES
            );
        }
        Err(failure) => {
            assert_eq!(failure, DescriptorError::ZeroCommitment);
            assert_eq!(commitment, zero_32);
        }
    }
    assert_eq!(
        HashedDescriptor::accepts_next_commitment(&commitment, &next),
        commitment != zero_32 && next != zero_32 && next != commitment
    );
}

/// `PqDescriptor::accepts_next_commitment` enforces rotating vs fixed commitment transitions.
pub fn pq_descriptor_accepts_next_commitment_enforces_rotation_policy(
    descriptor: &PqDescriptor,
    current: [u8; pq_descriptor::COMMITMENT_BYTES],
    next: [u8; pq_descriptor::COMMITMENT_BYTES],
) {
    let zero_64 = [0_u8; pq_descriptor::COMMITMENT_BYTES];
    let expected = if current == zero_64 || next == zero_64 {
        false
    } else if descriptor.profile().is_rotating() {
        next != current
    } else {
        current == *descriptor.initial_commitment() && next == current
    };
    assert_eq!(descriptor.accepts_next_commitment(&current, &next), expected);
}

/// `RegistrationDescriptor::from_pq` routes ML-DSA vs Falcon descriptors and reports 67 bytes.
pub fn registration_descriptor_from_pq_routes_family_and_length(descriptor: &PqDescriptor) {
    let reg = RegistrationDescriptor::from_pq(descriptor);
    assert_eq!(reg.encoded_len(), authorization::PQ_REGISTRATION_BYTES);
    if descriptor.profile().is_falcon() {
        assert_eq!(reg, RegistrationDescriptor::Falcon(*descriptor));
    } else {
        assert_eq!(reg, RegistrationDescriptor::MlDsa65(*descriptor));
    }
}

/// `MasterSeed` and `DerivedSeed` `fill` and `expose_secret` round-trip every 32-byte buffer.
pub fn master_and_derived_seeds_fill_and_expose_round_trip(
    master: &mut MasterSeed,
    derived: &mut DerivedSeed,
    master_bytes: [u8; MASTER_SEED_BYTES],
    derived_bytes: [u8; MASTER_SEED_BYTES],
) {
    master.fill(&master_bytes);
    assert_eq!(*master.expose_secret(), master_bytes);
    derived.fill(&derived_bytes);
    assert_eq!(*derived.expose_secret(), derived_bytes);
}

/// Borrowed Hashed v1 and `BTHMSG01` envelope views preserve wire bytes and metadata under equality.
pub fn hashed_and_envelope_ref_views_respect_equality(
    signer_a: HashedSignerAddressRef<'_>,
    signer_b: HashedSignerAddressRef<'_>,
    proof_a: HashedProofRef<'_>,
    proof_b: HashedProofRef<'_>,
    env_a: &EnvelopeRef<'_>,
    env_b: &EnvelopeRef<'_>,
) {
    if signer_a == signer_b {
        assert_eq!(signer_a.scheme(), signer_b.scheme());
        assert_eq!(signer_a.as_bytes()[0], signer_b.as_bytes()[0]);
    }
    if proof_a == proof_b {
        assert_eq!(proof_a.as_bytes()[0], proof_b.as_bytes()[0]);
    }
    if env_a == env_b {
        assert_eq!(env_a.descriptor(), env_b.descriptor());
        assert_eq!(env_a.as_bytes()[0], env_b.as_bytes()[0]);
    }
}

/// Borrowed ML-DSA-65 header views preserve wire bytes and profile under equality.
pub fn mldsa_header_ref_views_respect_equality(
    header_a: MlDsaHeaderRef<'_>,
    header_b: MlDsaHeaderRef<'_>,
) {
    if header_a == header_b {
        assert_eq!(header_a.profile(), header_b.profile());
        assert_eq!(header_a.as_bytes()[0], header_b.as_bytes()[0]);
    }
}

/// Borrowed ML-DSA-65 signer-address views preserve wire bytes across copy.
pub fn mldsa_signer_ref_views_preserve_bytes_across_copy(signer: MlDsaSignerAddressRef<'_>) {
    let copied = signer;
    assert_eq!(copied.as_bytes()[0], signer.as_bytes()[0]);
}

/// Borrowed Falcon-512 header views preserve wire bytes and mode under equality.
pub fn falcon_512_header_ref_views_respect_equality(
    header_a: Header512Ref<'_>,
    header_b: Header512Ref<'_>,
) {
    if header_a == header_b {
        assert_eq!(header_a.mode(), header_b.mode());
        assert_eq!(header_a.as_bytes()[0], header_b.as_bytes()[0]);
    }
}

/// Borrowed Falcon-512 signer-address views preserve wire bytes under equality.
pub fn falcon_512_signer_ref_views_respect_equality(
    signer_a: SignerAddress512Ref<'_>,
    signer_b: SignerAddress512Ref<'_>,
) {
    if signer_a == signer_b {
        assert_eq!(signer_a.as_bytes()[0], signer_b.as_bytes()[0]);
    }
}

/// Borrowed Falcon-1024 header views preserve wire bytes and mode under equality.
pub fn falcon_1024_header_ref_views_respect_equality(
    header_a: Header1024Ref<'_>,
    header_b: Header1024Ref<'_>,
) {
    if header_a == header_b {
        assert_eq!(header_a.mode(), header_b.mode());
        assert_eq!(header_a.as_bytes()[0], header_b.as_bytes()[0]);
    }
}

/// Borrowed Falcon-1024 signer-address views preserve wire bytes under equality.
pub fn falcon_1024_signer_ref_views_respect_equality(
    signer_a: SignerAddress1024Ref<'_>,
    signer_b: SignerAddress1024Ref<'_>,
) {
    if signer_a == signer_b {
        assert_eq!(signer_a.as_bytes()[0], signer_b.as_bytes()[0]);
    }
}

/// Pure local error `From` impls preserve their wrapped inner error unchanged.
pub fn local_error_from_impls_preserve_inner(
    descriptor_err: DescriptorError,
    pq_descriptor_err: PqDescriptorError,
    payload_err: PayloadError,
    relation_err: RelationError,
) {
    assert_eq!(
        RegistrationError::from(descriptor_err),
        RegistrationError::InvalidHashedDescriptor(descriptor_err)
    );
    assert_eq!(
        RegistrationError::from(pq_descriptor_err),
        RegistrationError::InvalidPqDescriptor(pq_descriptor_err)
    );
    assert_eq!(
        EnvelopeParseError::from(descriptor_err),
        EnvelopeParseError::Descriptor(descriptor_err)
    );
    assert_eq!(
        ReceivingDecodeError::from(descriptor_err),
        ReceivingDecodeError::InvalidHashedDescriptor(descriptor_err)
    );
    assert_eq!(
        ReceivingDecodeError::from(pq_descriptor_err),
        ReceivingDecodeError::InvalidPqDescriptor(pq_descriptor_err)
    );
    assert_eq!(
        MlDsaDeriveError::from(pq_descriptor_err),
        MlDsaDeriveError::InvalidDescriptor(pq_descriptor_err)
    );
    assert_eq!(SignatureError::from(payload_err), SignatureError::Payload(payload_err));
    assert!(matches!(
        FalconDeriveError::from(pq_descriptor_err),
        FalconDeriveError::InvalidDescriptor(inner) if inner == pq_descriptor_err
    ));
    assert!(matches!(
        AuthorityError::from(descriptor_err),
        AuthorityError::InvalidHashedDescriptor(inner) if inner == descriptor_err
    ));
    assert!(matches!(
        AuthorityError::from(pq_descriptor_err),
        AuthorityError::InvalidPqDescriptor(inner) if inner == pq_descriptor_err
    ));
    assert!(matches!(
        PrepareError::from(relation_err),
        PrepareError::InvalidRelations(inner) if inner == relation_err
    ));
}

/// `pq_keys::{PqScheme, KeyAlg}` indices, protocol bytes, sizes, labels, and `KeyCommitment`
/// support predicate preserve their exact `v607` bijection and wire invariants.
pub fn pq_keys_scheme_alg_and_payload_laws(
    scheme: PqScheme,
    alg: KeyAlg,
    raw_byte: u8,
    hash: [u8; 32],
    genesis: [u8; 32],
    address: [u8; 20],
) {
    assert_eq!(PqScheme::parse_scale_index(scheme.scale_index()), Some(scheme));
    assert!(scheme.public_key_bytes() > 0 && scheme.signature_bytes() > 0);
    assert!(!scheme.binding_domain().is_empty());
    assert_eq!(KeyAlg::parse_scale_index(alg.scale_index()), Some(alg));
    assert_eq!(KeyAlg::parse_protocol_byte(alg.protocol_byte()), Some(alg));
    assert!(!alg.label().is_empty());
    assert_eq!(KeyAlg::from_pq_scheme(scheme).pq_scheme(), Some(scheme));
    if let Some(parsed) = KeyAlg::parse_protocol_byte(raw_byte) {
        assert_eq!(parsed.protocol_byte(), raw_byte);
    }
    let commitment = KeyCommitment { alg, hash };
    assert_eq!(
        commitment.is_supported(),
        hash != [0_u8; 32] && matches!(alg, KeyAlg::P384Rolling | KeyAlg::MlDsa65)
    );
    let h160_payload = pq_keys::h160_bind_pq_payload(&genesis, &address);
    assert_eq!(h160_payload[0], genesis[0]);
    assert_eq!(h160_payload[32], address[0]);
    assert_eq!(h160_payload[52], pq_keys::H160_BIND_DOMAIN[0]);
    assert_eq!(SubtensorSignature::Ed25519(&[0; 64]).encoded_len(), 65);
    assert_eq!(SubtensorSignature::Sr25519(&[0; 64]).encoded_len(), 65);
    assert_eq!(SubtensorSignature::Ecdsa(&[0; 65]).encoded_len(), 66);
}
