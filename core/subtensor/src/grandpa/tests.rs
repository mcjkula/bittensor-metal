//! Unit and adversarial tests for Subtensor post-quantum GRANDPA finality and warp sync.

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;

use bittensor_scale::compact;

use super::*;

fn push_compact(value: usize, output: &mut Vec<u8>) {
    let mut buffer = [0_u8; 5];
    let len = compact::encode_into(u128::from(u32::try_from(value).unwrap()), &mut buffer).unwrap();
    output.extend_from_slice(&buffer[..len]);
}

fn encode_pq_authority(scheme: Option<ConsensusSchemeId>, raw_pk: &[u8], output: &mut Vec<u8>) {
    match scheme {
        None => {
            output.push(0);
            output.extend_from_slice(raw_pk);
        }
        Some(tag) => {
            output.push(1);
            output.push(tag.tag());
            push_compact(raw_pk.len(), output);
            output.extend_from_slice(raw_pk);
        }
    }
}

fn encode_canonical_authorities(list: &[(Option<ConsensusSchemeId>, &[u8], u64)]) -> Vec<u8> {
    let mut encoded = Vec::new();
    push_compact(list.len(), &mut encoded);
    for &(scheme, pk, weight) in list {
        encode_pq_authority(scheme, pk, &mut encoded);
        encoded.extend_from_slice(&weight.to_le_bytes());
    }
    encoded
}

fn encode_legacy_authorities(list: &[([u8; 32], u64)]) -> Vec<u8> {
    let mut encoded = Vec::new();
    push_compact(list.len(), &mut encoded);
    for &(pk, weight) in list {
        encoded.extend_from_slice(&pk);
        encoded.extend_from_slice(&weight.to_le_bytes());
    }
    encoded
}

fn encode_pq_sig(scheme: Option<ConsensusSchemeId>, raw_sig: &[u8], output: &mut Vec<u8>) {
    match scheme {
        None => {
            if raw_sig.starts_with(&wire::SIGNATURE_ESCAPE_PREFIX) {
                output.extend_from_slice(&[0xFF, 0xFF, 0x00]);
            }
            output.extend_from_slice(raw_sig);
        }
        Some(tag) => {
            output.extend_from_slice(&[0xFF, 0xFF, tag.tag()]);
            output.extend_from_slice(raw_sig);
        }
    }
}

fn encode_canonical_justification(
    round: u64,
    target: &CommitTarget,
    votes: &[(Option<ConsensusSchemeId>, &[u8], &[u8])],
) -> Vec<u8> {
    let mut encoded = Vec::new();
    encoded.extend_from_slice(&round.to_le_bytes());
    encoded.extend_from_slice(&target.hash);
    encoded.extend_from_slice(&target.number.to_le_bytes());
    push_compact(votes.len(), &mut encoded);
    for &(scheme, pk, sig) in votes {
        encoded.extend_from_slice(&target.hash);
        encoded.extend_from_slice(&target.number.to_le_bytes());
        encode_pq_sig(scheme, sig, &mut encoded);
        encode_pq_authority(scheme, pk, &mut encoded);
    }
    push_compact(0, &mut encoded);
    encoded
}

fn encode_header(parent: &[u8; 32], number: u32, consensus_logs: &[Vec<u8>]) -> Vec<u8> {
    let mut encoded = Vec::new();
    encoded.extend_from_slice(parent);
    push_compact(usize::try_from(number).unwrap(), &mut encoded);
    encoded.extend_from_slice(&[0xAA_u8; 32]);
    encoded.extend_from_slice(&[0xBB_u8; 32]);
    push_compact(consensus_logs.len(), &mut encoded);
    for log in consensus_logs {
        encoded.push(4);
        encoded.extend_from_slice(&grandpa::GRANDPA_ENGINE_ID);
        push_compact(log.len(), &mut encoded);
        encoded.extend_from_slice(log);
    }
    encoded
}

fn ed_keypair(seed_byte: u8) -> (ed25519::Seed, [u8; 32]) {
    let mut seed = ed25519::Seed::ZERO;
    seed.fill(&[seed_byte; 32]);
    let pk = seed.public_key().bytes;
    (seed, pk)
}

fn ml44_keypair(seed_byte: u8) -> (ml44::VerifyingKey, ml44::SigningKey) {
    let mut kg = Box::new(ml44::KeygenScratch::EMPTY);
    let mut pk = ml44::VerifyingKey::ZERO;
    let mut sk = ml44::SigningKey::ZERO;
    ml44::SigningKey::generate_into(&[seed_byte; 32], &mut kg, &mut pk, &mut sk);
    (pk, sk)
}

#[test]
fn canonical_signature_escape_accepts_ff_ff_and_rejects_non_canonical_escape() {
    let mut escaped = Vec::from([0xFF_u8, 0xFF, 0x00]);
    let mut inner = [0x12_u8; 64];
    inner[0] = 0xFF;
    inner[1] = 0xFF;
    escaped.extend_from_slice(&inner);
    let (decoded, rest) = AuthoritySignature::decode_canonical_prefix(&escaped).unwrap();
    assert_eq!(decoded, AuthoritySignature::Legacy(&inner));
    assert_eq!(rest, []);

    escaped[3] = 0x00;
    assert_eq!(
        AuthoritySignature::decode_canonical_prefix(&escaped),
        Err(PqGrandpaError::Malformed)
    );
}

#[test]
fn legacy_v498_justification_verifies_on_classical_set() {
    let (seed, pk) = ed_keypair(7);
    let auth_bytes = encode_legacy_authorities(&[(pk, 1)]);
    let authorities = PqAuthorities::decode(&auth_bytes, AuthorityFormat::Legacy).unwrap();
    assert!(!authorities.is_pq_activated());

    let h10_bytes = encode_header(&[0_u8; 32], 10, &[]);
    let h10 = Header::decode(&h10_bytes).unwrap();
    let target = CommitTarget { hash: h10.hash(), number: 10 };
    let payload = engine::localized_precommit_payload(&target.hash, target.number, 5, 0);
    let sig = seed.sign(&payload).unwrap().bytes;

    let mut legacy_just = Vec::new();
    legacy_just.extend_from_slice(&5_u64.to_le_bytes());
    legacy_just.extend_from_slice(&target.hash);
    legacy_just.extend_from_slice(&target.number.to_le_bytes());
    push_compact(1, &mut legacy_just);
    legacy_just.extend_from_slice(&target.hash);
    legacy_just.extend_from_slice(&target.number.to_le_bytes());
    legacy_just.extend_from_slice(&sig);
    legacy_just.extend_from_slice(&pk);
    push_compact(0, &mut legacy_just);

    let mut scratch = Box::new(VerifyScratch::EMPTY);
    let mut ws = [0_u8; 64];
    let verified =
        verify_justification(&legacy_just, 0, &authorities, &mut scratch, &mut ws).unwrap();
    assert_eq!(verified, VerifiedJustification { round: 5, target, precommit_count: 1 });
}

#[test]
fn pq_justification_verifies_ml44_ml65_slhdsa_and_rejects_legacy_when_pq_active() {
    let (pk44, sk44) = ml44_keypair(0x44);
    let mut kg65 = Box::new(mldsa::KeygenScratch::EMPTY);
    let mut pk65 = mldsa::VerifyingKey::ZERO;
    let mut sk65 = mldsa::SigningKey::ZERO;
    mldsa::SigningKey::generate_into(&[0x65; 32], &mut kg65, &mut pk65, &mut sk65);
    let slh_seed = [0x55_u8; slhdsa::SEED_BYTES];
    let mut slh_pk = slhdsa::VerifyingKey::ZERO;
    let mut slh_sk = slhdsa::SigningKey::ZERO;
    slhdsa::SigningKey::generate_into(&slh_seed, &mut slh_pk, &mut slh_sk);
    let (ed_seed, ed_pk) = ed_keypair(9);

    let auth_bytes = encode_canonical_authorities(&[
        (Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), 1),
        (Some(ConsensusSchemeId::MlDsa65), pk65.as_bytes(), 1),
        (Some(ConsensusSchemeId::SlhDsaShake128s), slh_pk.as_bytes(), 1),
        (None, &ed_pk, 1),
    ]);
    let authorities = PqAuthorities::decode(&auth_bytes, AuthorityFormat::Canonical).unwrap();
    assert!(authorities.is_pq_activated() && !authorities.is_all_pq());

    let h_bytes = encode_header(&[0_u8; 32], 500, &[]);
    let header = Header::decode(&h_bytes).unwrap();
    let target = CommitTarget { hash: header.hash(), number: 500 };
    let payload = engine::localized_precommit_payload(&target.hash, target.number, 9, 4);

    let mut sign44 = Box::new(ml44::SignScratch::EMPTY);
    let mut sig44 = [0_u8; ml44::SIGNATURE_BYTES];
    sk44.sign_deterministic(GRANDPA_CONTEXT, &payload, &mut sign44, &mut sig44).unwrap();
    let mut sign65 = Box::new(mldsa::SignScratch::EMPTY);
    let mut sig65 = [0_u8; mldsa::SIGNATURE_BYTES];
    sk65.sign_deterministic(GRANDPA_CONTEXT, &payload, &mut sign65, &mut sig65).unwrap();
    let mut sig_slh = Box::new([0_u8; slhdsa::SIGNATURE_BYTES]);
    slh_sk.sign_deterministic(GRANDPA_CONTEXT, &payload, &mut sig_slh).unwrap();

    let just = encode_canonical_justification(
        9,
        &target,
        &[
            (Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), &sig44),
            (Some(ConsensusSchemeId::MlDsa65), pk65.as_bytes(), &sig65),
            (Some(ConsensusSchemeId::SlhDsaShake128s), slh_pk.as_bytes(), sig_slh.as_slice()),
        ],
    );
    let mut scratch = Box::new(VerifyScratch::EMPTY);
    let mut ws = [0_u8; 64];
    let verified = verify_justification(&just, 4, &authorities, &mut scratch, &mut ws).unwrap();
    assert_eq!(verified, VerifiedJustification { round: 9, target, precommit_count: 3 });

    let ed_sig = ed_seed.sign(&payload).unwrap().bytes;
    let mixed_vote = encode_canonical_justification(
        9,
        &target,
        &[
            (Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), &sig44),
            (Some(ConsensusSchemeId::MlDsa65), pk65.as_bytes(), &sig65),
            (None, &ed_pk, &ed_sig),
        ],
    );
    let verified_mixed =
        verify_justification(&mixed_vote, 4, &authorities, &mut scratch, &mut ws).unwrap();
    assert_eq!(verified_mixed, VerifiedJustification { round: 9, target, precommit_count: 3 });

    let weighted_mixed_bytes = encode_canonical_authorities(&[
        (None, &ed_pk, 3),
        (Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), 1),
    ]);
    let weighted_mixed =
        PqAuthorities::decode(&weighted_mixed_bytes, AuthorityFormat::Canonical).unwrap();
    let legacy_majority = encode_canonical_justification(9, &target, &[(None, &ed_pk, &ed_sig)]);
    let verified_majority =
        verify_justification(&legacy_majority, 4, &weighted_mixed, &mut scratch, &mut ws).unwrap();
    assert_eq!(verified_majority, VerifiedJustification { round: 9, target, precommit_count: 1 });

    let all_pq_bytes = encode_canonical_authorities(&[
        (Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), 1),
        (Some(ConsensusSchemeId::MlDsa65), pk65.as_bytes(), 1),
    ]);
    let all_pq = PqAuthorities::decode(&all_pq_bytes, AuthorityFormat::Canonical).unwrap();
    assert_eq!(
        verify_justification(&mixed_vote, 4, &all_pq, &mut scratch, &mut ws),
        Err(PqGrandpaError::UnknownVoter)
    );
}

fn ml44_fragment(
    parent: &[u8; 32],
    number: u32,
    round: u64,
    set_id: u64,
    logs: &[Vec<u8>],
    pk44: &ml44::VerifyingKey,
    sk44: &ml44::SigningKey,
) -> (Vec<u8>, Vec<u8>, [u8; 32]) {
    let h_bytes = encode_header(parent, number, logs);
    let header = Header::decode(&h_bytes).unwrap();
    let target = CommitTarget { hash: header.hash(), number };
    let mut sign44 = Box::new(ml44::SignScratch::EMPTY);
    let mut sig = [0_u8; ml44::SIGNATURE_BYTES];
    sk44.sign_deterministic(
        GRANDPA_CONTEXT,
        &engine::localized_precommit_payload(&target.hash, target.number, round, set_id),
        &mut sign44,
        &mut sig,
    )
    .unwrap();
    let just = encode_canonical_justification(
        round,
        &target,
        &[(Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), &sig)],
    );
    (h_bytes, just, target.hash)
}

#[test]
fn pq_warp_proof_transitions_classical_to_pq_and_blocks_downgrade() {
    let (ed_seed, ed_pk) = ed_keypair(20);
    let (pk44, sk44) = ml44_keypair(0x21);
    let set0_bytes = encode_canonical_authorities(&[(None, &ed_pk, 1)]);
    let set1_bytes =
        encode_canonical_authorities(&[(Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), 1)]);
    let set0 = PqAuthorities::decode(&set0_bytes, AuthorityFormat::Canonical).unwrap();

    let mut sched_pq = Vec::from([LOG_SCHEDULED_CHANGE]);
    sched_pq.extend_from_slice(&set1_bytes);
    sched_pq.extend_from_slice(&0_u32.to_le_bytes());
    let h1_bytes = encode_header(&[0_u8; 32], 100, &[sched_pq]);
    let h1 = Header::decode(&h1_bytes).unwrap();
    let t1 = CommitTarget { hash: h1.hash(), number: 100 };
    let s1 = ed_seed
        .sign(&engine::localized_precommit_payload(&t1.hash, t1.number, 1, 0))
        .unwrap()
        .bytes;
    let j1 = encode_canonical_justification(1, &t1, &[(None, &ed_pk, &s1)]);

    let (h2_bytes, j2, h2_hash) = ml44_fragment(&h1.hash(), 200, 2, 1, &[], &pk44, &sk44);
    let mut warp = Vec::new();
    push_compact(2, &mut warp);
    warp.extend_from_slice(&h1_bytes);
    warp.extend_from_slice(&j1);
    warp.extend_from_slice(&h2_bytes);
    warp.extend_from_slice(&j2);
    warp.push(1);

    let mut scratch = Box::new(VerifyScratch::EMPTY);
    let mut ws = [0_u8; 64];
    let verified = verify_warp_proof(&warp, 0, &set0, &mut scratch, &mut ws).unwrap();
    assert_eq!(verified.set_id, 1);
    assert!(verified.authorities.is_all_pq());
    assert_eq!(verified.last_header.hash(), h2_hash);
    assert!(verified.is_finished);

    assert_eq!(
        verify_warp_proof(&[0x00, 0x01], 0, &set0, &mut scratch, &mut ws),
        Err(PqGrandpaError::Malformed)
    );

    let zero_set = encode_canonical_authorities(&[(None, &ed_pk, 0)]);
    let mut bad_sched = Vec::from([LOG_SCHEDULED_CHANGE]);
    bad_sched.extend_from_slice(&zero_set);
    bad_sched.extend_from_slice(&0_u32.to_le_bytes());
    let (hbad_bytes, jbad, _) = ml44_fragment(&h1.hash(), 201, 2, 1, &[bad_sched], &pk44, &sk44);
    let mut bad_warp = Vec::new();
    push_compact(1, &mut bad_warp);
    bad_warp.extend_from_slice(&hbad_bytes);
    bad_warp.extend_from_slice(&jbad);
    bad_warp.push(1);
    assert_eq!(
        verify_warp_proof(&bad_warp, 1, &verified.authorities, &mut scratch, &mut ws),
        Err(PqGrandpaError::InvalidAuthoritySet)
    );

    let mixed_bytes = encode_canonical_authorities(&[
        (Some(ConsensusSchemeId::MlDsa44), pk44.as_bytes(), 1),
        (None, &ed_pk, 1),
    ]);
    let mut sched_down = Vec::from([LOG_SCHEDULED_CHANGE]);
    sched_down.extend_from_slice(&mixed_bytes);
    sched_down.extend_from_slice(&0_u32.to_le_bytes());
    let (h_bad_bytes, j_bad, _) = ml44_fragment(&h1.hash(), 200, 2, 1, &[sched_down], &pk44, &sk44);

    let mut bad_warp = Vec::new();
    push_compact(2, &mut bad_warp);
    bad_warp.extend_from_slice(&h1_bytes);
    bad_warp.extend_from_slice(&j1);
    bad_warp.extend_from_slice(&h_bad_bytes);
    bad_warp.extend_from_slice(&j_bad);
    bad_warp.push(1);
    assert_eq!(
        verify_warp_proof(&bad_warp, 0, &set0, &mut scratch, &mut ws),
        Err(PqGrandpaError::AuthoritySetDowngrade)
    );
}
