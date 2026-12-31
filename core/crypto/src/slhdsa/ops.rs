//! Top-level FIPS 205 `SLH-DSA-SHAKE-128s` key generation, signing, and verification operations.

use bittensor_timing::DataIndependentTiming;

use crate::slhdsa::hash::{self, Adrs};
use crate::slhdsa::tree::{self, XmssSignTarget};
use crate::slhdsa::{self, SignError};
use crate::wipe;

/// Mask extracting the 54-bit hypertree index (`h - h' = 63 - 9 = 54`).
const IDX_TREE_MASK: u64 = (1_u64 << 54_u32) - 1;

/// Mask extracting the 9-bit leaf index (`h' = 9`).
const IDX_LEAF_MASK: u64 = (1_u64 << 9_u32) - 1;

/// Bytes holding the 54-bit `idx_tree` in the `H_msg` digest (`ceil(54 / 8) = 7`).
const TREE_INDEX_BYTES: usize = 7;

/// Bytes holding the 9-bit `idx_leaf` in the `H_msg` digest (`ceil(9 / 8) = 2`).
const LEAF_INDEX_BYTES: usize = 2;

/// Words of dead stack cleared below keygen and sign (`512 * 4 = 2,048` bytes).
const STACK_WIPE_WORDS: usize = 512;

/// Splits the 30-byte `H_msg` digest into `(md[21], idx_tree[54 bits], idx_leaf[9 bits])`.
fn split_digest(digest: &[u8; hash::DIGEST_BYTES]) -> ([u8; hash::FORS_MD_BYTES], u64, u32) {
    let Some((md, rest)) = digest.split_first_chunk::<{ hash::FORS_MD_BYTES }>() else {
        return ([0_u8; hash::FORS_MD_BYTES], 0, 0);
    };
    let Some((&[t0, t1, t2, t3, t4, t5, t6], leaf_bytes)) =
        rest.split_first_chunk::<TREE_INDEX_BYTES>()
    else {
        return (*md, 0, 0);
    };
    let Some(&[l0, l1]) = leaf_bytes.first_chunk::<LEAF_INDEX_BYTES>() else { return (*md, 0, 0) };
    let idx_tree = u64::from_be_bytes([0, t0, t1, t2, t3, t4, t5, t6]) & IDX_TREE_MASK;
    let idx_leaf =
        u32::from(u16::from_be_bytes([l0, l1])) & crate::cast::truncate_u64_to_u32(IDX_LEAF_MASK);
    (*md, idx_tree, idx_leaf)
}

/// Derives an `SLH-DSA-SHAKE-128s` key pair from `(sk_seed, sk_prf, pk_seed)`, wiping dead stack.
// reason: timing barrier keeping secret hashing from moving past DIT restoration.
#[inline(never)]
pub(crate) fn keygen_from_parts(
    sk_seed: [u8; hash::N],
    sk_prf: [u8; hash::N],
    pk_seed: [u8; hash::N],
    output_public: &mut [u8; slhdsa::PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; slhdsa::SECRET_KEY_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    let mut top_adrs = Adrs::ZERO;
    top_adrs.write_layer(u32::try_from(hash::LAYERS.wrapping_sub(1)).unwrap_or(6));
    let pk_root = tree::xmss_treehash(sk_seed, pk_seed, &top_adrs, None);
    if let Some((out_pk_seed, rest)) = output_public.split_first_chunk_mut::<{ hash::N }>()
        && let Some(out_pk_root) = rest.first_chunk_mut::<{ hash::N }>()
    {
        *out_pk_seed = pk_seed;
        *out_pk_root = pk_root;
    }
    if let Some((out_sk_seed, rest)) = output_secret.split_first_chunk_mut::<{ hash::N }>()
        && let Some((out_sk_prf, rest)) = rest.split_first_chunk_mut::<{ hash::N }>()
        && let Some((out_pk_seed, rest)) = rest.split_first_chunk_mut::<{ hash::N }>()
        && let Some(out_pk_root) = rest.first_chunk_mut::<{ hash::N }>()
    {
        *out_sk_seed = sk_seed;
        *out_sk_prf = sk_prf;
        *out_pk_seed = pk_seed;
        *out_pk_root = pk_root;
    }
    bittensor_timing::wipe_stack::<STACK_WIPE_WORDS>();
}

/// Signs concatenated `message_parts` under FIPS 205 pure-mode `context` using caller-supplied
/// `opt_rand` (pass `None` for deterministic mode), wiping dead stack frames before returning.
// reason: timing barrier keeping secret hashing from moving past DIT restoration.
#[inline(never)]
pub(crate) fn sign_parts_with_opt_rand(
    secret_key: &[u8; slhdsa::SECRET_KEY_BYTES],
    context: &[u8],
    message_parts: &[&[u8]],
    opt_rand: Option<&[u8; hash::N]>,
    output_signature: &mut [u8; slhdsa::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    if context.len() > slhdsa::MAX_CONTEXT_BYTES {
        wipe::bytes(output_signature);
        return Err(SignError::ContextTooLong);
    }
    let _timing_guard = DataIndependentTiming::enable();
    let ctx_len_byte = u8::try_from(context.len()).unwrap_or(0);
    sign_inner(secret_key, ctx_len_byte, context, message_parts, opt_rand, output_signature);
    bittensor_timing::wipe_stack::<STACK_WIPE_WORDS>();
    Ok(())
}

/// Core signing implementation inside the DIT guard.
fn sign_inner(
    secret_key: &[u8; slhdsa::SECRET_KEY_BYTES],
    ctx_len_byte: u8,
    context: &[u8],
    message_parts: &[&[u8]],
    opt_rand: Option<&[u8; hash::N]>,
    output_signature: &mut [u8; slhdsa::SIGNATURE_BYTES],
) {
    let Some((&sk_seed, rest)) = secret_key.split_first_chunk::<{ hash::N }>() else { return };
    let Some((&sk_prf, rest)) = rest.split_first_chunk::<{ hash::N }>() else { return };
    let Some((&pk_seed, rest)) = rest.split_first_chunk::<{ hash::N }>() else { return };
    let Some((&pk_root, _)) = rest.split_first_chunk::<{ hash::N }>() else { return };

    let chosen_rand = opt_rand.copied().unwrap_or(pk_seed);
    let randomness = hash::prf_msg_parts(sk_prf, chosen_rand, ctx_len_byte, context, message_parts);
    let Some((out_r, after_r)) = output_signature.split_first_chunk_mut::<{ hash::N }>() else {
        return;
    };
    let Some((out_fors, out_ht)) = after_r.split_first_chunk_mut::<{ tree::FORS_SIG_BYTES }>()
    else {
        return;
    };
    *out_r = randomness;

    let digest = hash::h_msg_parts_public(
        randomness,
        pk_seed,
        pk_root,
        ctx_len_byte,
        context,
        message_parts,
    );
    let (md, mut idx_tree, mut idx_leaf) = split_digest(&digest);

    let mut fors_adrs = Adrs::ZERO;
    fors_adrs.write_tree(idx_tree);
    fors_adrs.write_type_and_clear(hash::ADRS_FORS_TREE);
    fors_adrs.write_key_pair(idx_leaf);
    let mut current_root = tree::fors_sign_and_pk(&md, sk_seed, pk_seed, &fors_adrs, out_fors);

    let (xmss_slots, _) = out_ht.as_chunks_mut::<{ tree::XMSS_SIG_BYTES }>();
    let mut ht_adrs = Adrs::ZERO;
    let mut layer: u32 = 0;
    for xmss_slot in xmss_slots {
        ht_adrs.write_layer(layer);
        ht_adrs.write_tree(idx_tree);
        current_root = tree::xmss_treehash(
            sk_seed,
            pk_seed,
            &ht_adrs,
            Some(XmssSignTarget { leaf: idx_leaf, message: current_root, output: xmss_slot }),
        );
        idx_leaf = crate::cast::truncate_u64_to_u32(idx_tree & IDX_LEAF_MASK);
        idx_tree >>= hash::H_PRIME_BITS;
        layer = layer.wrapping_add(1);
    }
    let _ = current_root;
}

/// Verifies a FIPS 205 pure-mode `SLH-DSA-SHAKE-128s` signature over concatenated `message_parts`.
pub(crate) fn verify_parts_with_context(
    public_key: &[u8; slhdsa::PUBLIC_KEY_BYTES],
    context: &[u8],
    message_parts: &[&[u8]],
    signature: &[u8; slhdsa::SIGNATURE_BYTES],
) -> bool {
    let Ok(ctx_len_byte) = u8::try_from(context.len()) else { return false };
    let Some((&pk_seed, rest)) = public_key.split_first_chunk::<{ hash::N }>() else {
        return false;
    };
    let Some((&pk_root, _)) = rest.split_first_chunk::<{ hash::N }>() else { return false };
    let Some((&randomness, after_r)) = signature.split_first_chunk::<{ hash::N }>() else {
        return false;
    };
    let Some((sig_fors, sig_ht)) = after_r.split_first_chunk::<{ tree::FORS_SIG_BYTES }>() else {
        return false;
    };

    let digest = hash::h_msg_parts_public(
        randomness,
        pk_seed,
        pk_root,
        ctx_len_byte,
        context,
        message_parts,
    );
    let (md, mut idx_tree, mut idx_leaf) = split_digest(&digest);

    let mut fors_adrs = Adrs::ZERO;
    fors_adrs.write_tree(idx_tree);
    fors_adrs.write_type_and_clear(hash::ADRS_FORS_TREE);
    fors_adrs.write_key_pair(idx_leaf);
    let mut node = tree::fors_pk_from_sig(sig_fors, &md, pk_seed, &fors_adrs);

    let (xmss_sigs, _) = sig_ht.as_chunks::<{ tree::XMSS_SIG_BYTES }>();
    let mut ht_adrs = Adrs::ZERO;
    let mut layer: u32 = 0;
    for xmss_sig in xmss_sigs {
        ht_adrs.write_layer(layer);
        ht_adrs.write_tree(idx_tree);
        node = tree::xmss_pk_from_sig(idx_leaf, xmss_sig, node, pk_seed, &ht_adrs);
        idx_leaf = crate::cast::truncate_u64_to_u32(idx_tree & IDX_LEAF_MASK);
        idx_tree >>= hash::H_PRIME_BITS;
        layer = layer.wrapping_add(1);
    }
    node == pk_root
}
