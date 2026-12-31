//! Link-isolated streaming sign/verify helpers for Subtensor `v607` `pallet-pq-keys` migrated
//! transactions (`ML-DSA-65`, `ML-DSA-44`, `SLH-DSA-SHAKE-128s`, `P-384 Rolling`, and
//! `P-384 RollingTransition`).
//!
//! Each algorithm streams `(MIGRATED_TX_DOMAIN, account, call, extension, implicit)` directly
//! without materializing the payload in RAM, and references only its own cryptographic primitive.

use bittensor_crypto::hash::keccak::Shake256;
use bittensor_crypto::hash::sha2::Sha384;
use bittensor_crypto::mldsa::{self, ml44};
use bittensor_crypto::{p384, slhdsa};
use bittensor_runtime::message::Payload;
use zeroize::Zeroizing;

use crate::pq_keys;

/// Exact length byte of [`pq_keys::PQ_TRANSACTION_CONTEXT`] (`32`).
const PQ_CONTEXT_LEN_BYTE: u8 = 32;

/// Number of borrowed segments in a streamed migrated transaction payload.
const MIGRATED_PARTS_LEN: usize = 5;

const _: () = assert!(
    pq_keys::PQ_TRANSACTION_CONTEXT.len() == 32 && PQ_CONTEXT_LEN_BYTE == 32,
    "PQ_TRANSACTION_CONTEXT is 32 bytes"
);

/// Streams `mu = SHAKE256(tr || [0x00, 32] || PQ_TRANSACTION_CONTEXT || MIGRATED_TX_DOMAIN ||
/// account || call || extension || implicit, 64)` without allocating a payload buffer.
fn stream_pq_tx_mu_secret(
    tr: &[u8; mldsa::TR_BYTES],
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    output_mu: &mut [u8; mldsa::MU_BYTES],
) {
    let mut xof = Zeroizing::new(Shake256::EMPTY);
    xof.update(tr);
    xof.update(&[0_u8, PQ_CONTEXT_LEN_BYTE]);
    xof.update(pq_keys::PQ_TRANSACTION_CONTEXT);
    xof.update(pq_keys::MIGRATED_TX_DOMAIN);
    xof.update(account);
    xof.update(payload.call);
    xof.update(payload.extension);
    xof.update(payload.implicit);
    let mut reader = Zeroizing::new(xof.reader());
    reader.squeeze(output_mu);
}

/// Public-input variant of [`stream_pq_tx_mu_secret`] for verification.
fn stream_pq_tx_mu_public(
    tr: &[u8; mldsa::TR_BYTES],
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    output_mu: &mut [u8; mldsa::MU_BYTES],
) {
    let mut xof = Shake256::EMPTY;
    xof.update_public(tr);
    xof.update_public(&[0_u8, PQ_CONTEXT_LEN_BYTE]);
    xof.update_public(pq_keys::PQ_TRANSACTION_CONTEXT);
    xof.update_public(pq_keys::MIGRATED_TX_DOMAIN);
    xof.update_public(account);
    xof.update_public(payload.call);
    xof.update_public(payload.extension);
    xof.update_public(payload.implicit);
    let mut reader = xof.reader_public();
    reader.squeeze_public(output_mu);
}

/// Signs a `v607` migrated transaction payload with ML-DSA-65 without copying the payload.
// laws: unverified -- streams SHAKE256 mu and invokes ML-DSA-65 signing
pub fn mldsa65_migrated(
    secret_key: &mldsa::SigningKey,
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    rnd: &[u8; mldsa::RND_BYTES],
    scratch: &mut mldsa::SignScratch,
    output_signature: &mut [u8; mldsa::SIGNATURE_BYTES],
) -> Result<(), mldsa::SignError> {
    let mut tr = [0_u8; mldsa::TR_BYTES];
    secret_key.tr(&mut tr);
    let mut mu = [0_u8; mldsa::MU_BYTES];
    stream_pq_tx_mu_secret(&tr, account, payload, &mut mu);
    secret_key.sign_mu(&mu, rnd, scratch, output_signature)
}

/// Verifies an ML-DSA-65 signature over a `v607` migrated transaction payload without copying.
// laws: unverified -- streams SHAKE256 mu and invokes ML-DSA-65 verification
#[must_use]
pub fn verify_mldsa65_migrated(
    public_key: &[u8; mldsa::PUBLIC_KEY_BYTES],
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    signature: &[u8; mldsa::SIGNATURE_BYTES],
    scratch: &mut mldsa::VerifyScratch,
) -> bool {
    let mut tr = [0_u8; mldsa::TR_BYTES];
    mldsa::compute_tr(public_key, &mut tr);
    let mut mu = [0_u8; mldsa::MU_BYTES];
    stream_pq_tx_mu_public(&tr, account, payload, &mut mu);
    mldsa::verify_mu(public_key, &mu, signature, scratch)
}

/// Signs a `v607` migrated transaction payload with ML-DSA-44 without copying the payload.
// laws: unverified -- streams SHAKE256 mu and invokes ML-DSA-44 signing
pub fn mldsa44_migrated(
    secret_key: &ml44::SigningKey,
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    rnd: &[u8; ml44::RND_BYTES],
    scratch: &mut ml44::SignScratch,
    output_signature: &mut [u8; ml44::SIGNATURE_BYTES],
) -> Result<(), mldsa::SignError> {
    let mut tr = [0_u8; ml44::TR_BYTES];
    secret_key.tr(&mut tr);
    let mut mu = [0_u8; ml44::MU_BYTES];
    stream_pq_tx_mu_secret(&tr, account, payload, &mut mu);
    secret_key.sign_mu(&mu, rnd, scratch, output_signature)
}

/// Verifies an ML-DSA-44 signature over a `v607` migrated transaction payload without copying.
// laws: unverified -- streams SHAKE256 mu and invokes ML-DSA-44 verification
#[must_use]
pub fn verify_mldsa44_migrated(
    public_key: &[u8; ml44::PUBLIC_KEY_BYTES],
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    signature: &[u8; ml44::SIGNATURE_BYTES],
    scratch: &mut ml44::VerifyScratch,
) -> bool {
    let mut tr = [0_u8; ml44::TR_BYTES];
    ml44::compute_tr(public_key, &mut tr);
    let mut mu = [0_u8; ml44::MU_BYTES];
    stream_pq_tx_mu_public(&tr, account, payload, &mut mu);
    ml44::verify_mu(public_key, &mu, signature, scratch)
}

/// Signs a `v607` migrated transaction payload deterministically with `SLH-DSA-SHAKE-128s` without
/// copying the payload.
// laws: unverified -- streams multi-part payload into SLH-DSA-SHAKE-128s signing
pub fn slhdsa_migrated(
    secret_key: &slhdsa::SigningKey,
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    output_signature: &mut [u8; slhdsa::SIGNATURE_BYTES],
) {
    let parts: [&[u8]; MIGRATED_PARTS_LEN] =
        [pq_keys::MIGRATED_TX_DOMAIN, account, payload.call, payload.extension, payload.implicit];
    let Ok(()) = secret_key.sign_deterministic_parts(
        pq_keys::PQ_TRANSACTION_CONTEXT,
        &parts,
        output_signature,
    ) else {
        return;
    };
}

/// Verifies an `SLH-DSA-SHAKE-128s` signature over a `v607` migrated transaction payload without
/// copying.
// laws: unverified -- streams multi-part payload into SLH-DSA-SHAKE-128s verification
#[must_use]
pub fn verify_slhdsa_migrated(
    public_key: &[u8; slhdsa::PUBLIC_KEY_BYTES],
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    signature: &[u8; slhdsa::SIGNATURE_BYTES],
) -> bool {
    let parts: [&[u8]; MIGRATED_PARTS_LEN] =
        [pq_keys::MIGRATED_TX_DOMAIN, account, payload.call, payload.extension, payload.implicit];
    slhdsa::verify_parts(public_key, pq_keys::PQ_TRANSACTION_CONTEXT, &parts, signature)
}

/// Computes the 48-byte SHA-384 prehash for `SubtensorSignature::P384Rolling` over a `v607`
/// migrated transaction payload without copying.
// laws: unverified -- streams SHA-384 over multi-part payload
pub fn p384_rolling_prehash(
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    next: &[u8; pq_keys::HASH32_BYTES],
    output_prehash: &mut [u8; p384::PREHASH_BYTES],
) {
    let mut hasher = Sha384::EMPTY;
    hasher.update(pq_keys::P384_TRANSACTION_DOMAIN);
    hasher.update(pq_keys::MIGRATED_TX_DOMAIN);
    hasher.update(account);
    hasher.update(payload.call);
    hasher.update(payload.extension);
    hasher.update(payload.implicit);
    hasher.update(next);
    hasher.finalize(output_prehash);
}

/// Computes the 48-byte SHA-384 prehash for `SubtensorSignature::P384RollingTransition` over a
/// `v607` migrated transaction payload without copying.
// laws: unverified -- streams SHA-384 over multi-part payload
pub fn p384_transition_prehash(
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    next_alg_protocol_byte: u8,
    next_hash: &[u8; pq_keys::HASH32_BYTES],
    output_prehash: &mut [u8; p384::PREHASH_BYTES],
) {
    let mut hasher = Sha384::EMPTY;
    hasher.update(pq_keys::P384_TRANSITION_DOMAIN);
    hasher.update(pq_keys::MIGRATED_TX_DOMAIN);
    hasher.update(account);
    hasher.update(payload.call);
    hasher.update(payload.extension);
    hasher.update(payload.implicit);
    hasher.update(&[next_alg_protocol_byte]);
    hasher.update(next_hash);
    hasher.finalize(output_prehash);
}

/// Signs a `v607` `P384Rolling` transaction deterministically (RFC 6979 low-S) without copying.
// laws: unverified -- streams SHA-384 and invokes P-384 ECDSA signing
pub fn p384_rolling_migrated(
    private_key: &p384::PrivateKey,
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    next: &[u8; pq_keys::HASH32_BYTES],
    output_signature: &mut [u8; p384::SIGNATURE_BYTES],
) -> Result<(), p384::PrivateKeyError> {
    let mut prehash = [0_u8; p384::PREHASH_BYTES];
    p384_rolling_prehash(account, payload, next, &mut prehash);
    p384::sign_prehash(private_key, &prehash, output_signature)
}

/// Verifies a `v607` `P384Rolling` signature without copying.
// laws: unverified -- streams SHA-384 and invokes P-384 ECDSA verification
#[must_use]
pub fn verify_p384_rolling_migrated(
    public_key: &[u8; p384::PUBLIC_KEY_BYTES],
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    next: &[u8; pq_keys::HASH32_BYTES],
    signature: &[u8; p384::SIGNATURE_BYTES],
) -> bool {
    let mut prehash = [0_u8; p384::PREHASH_BYTES];
    p384_rolling_prehash(account, payload, next, &mut prehash);
    p384::verify_prehash(public_key, &prehash, signature)
}

/// Signs a `v607` `P384RollingTransition` transaction deterministically (RFC 6979 low-S).
// laws: unverified -- streams SHA-384 and invokes P-384 ECDSA signing
pub fn p384_transition_migrated(
    private_key: &p384::PrivateKey,
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    next_alg_protocol_byte: u8,
    next_hash: &[u8; pq_keys::HASH32_BYTES],
    output_signature: &mut [u8; p384::SIGNATURE_BYTES],
) -> Result<(), p384::PrivateKeyError> {
    let mut prehash = [0_u8; p384::PREHASH_BYTES];
    p384_transition_prehash(account, payload, next_alg_protocol_byte, next_hash, &mut prehash);
    p384::sign_prehash(private_key, &prehash, output_signature)
}

/// Verifies a `v607` `P384RollingTransition` signature without copying.
// laws: unverified -- streams SHA-384 and invokes P-384 ECDSA verification
#[must_use]
pub fn verify_p384_transition_migrated(
    public_key: &[u8; p384::PUBLIC_KEY_BYTES],
    account: &[u8; pq_keys::HASH32_BYTES],
    payload: &Payload<'_>,
    next_alg_protocol_byte: u8,
    next_hash: &[u8; pq_keys::HASH32_BYTES],
    signature: &[u8; p384::SIGNATURE_BYTES],
) -> bool {
    let mut prehash = [0_u8; p384::PREHASH_BYTES];
    p384_transition_prehash(account, payload, next_alg_protocol_byte, next_hash, &mut prehash);
    p384::verify_prehash(public_key, &prehash, signature)
}
