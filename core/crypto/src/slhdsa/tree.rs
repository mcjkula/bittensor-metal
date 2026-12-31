//! Iterative, zero-recursion WOTS+, XMSS, and FORS engines for FIPS 205 `SLH-DSA-SHAKE-128s`.

use zeroize::Zeroizing;

use crate::slhdsa::hash::{self, Adrs};
use crate::wipe::SecretBytes;

/// Winternitz base `w = 16` minus one (`15` steps per WOTS+ chain).
const WOTS_MAX_DIGIT: u8 = 15;

/// Bytes of one WOTS+ signature (`35 * 16 = 560`).
pub(crate) const WOTS_SIG_BYTES: usize = hash::WOTS_DIGITS_BYTES * hash::N;

/// Bytes of one XMSS authentication path (`9 * 16 = 144`).
pub(crate) const XMSS_AUTH_BYTES: usize = hash::H_PRIME * hash::N;

/// Bytes of one XMSS signature (`(35 + 9) * 16 = 704`).
pub(crate) const XMSS_SIG_BYTES: usize = WOTS_SIG_BYTES + XMSS_AUTH_BYTES;

/// Bytes of one FORS tree signature (`(1 + 12) * 16 = 208`).
pub(crate) const FORS_TREE_SIG_BYTES: usize = (1 + hash::FORS_A) * hash::N;

/// Bytes of the complete FORS signature (`14 * 208 = 2,912`).
pub(crate) const FORS_SIG_BYTES: usize = hash::FORS_K * FORS_TREE_SIG_BYTES;

/// Bytes of message-derived base-16 WOTS+ digits (`len1 = 32`).
const WOTS_MESSAGE_DIGITS_BYTES: usize = 2 * hash::N;

/// Bytes of checksum base-16 WOTS+ digits (`len2 = 3`).
const WOTS_CHECKSUM_DIGITS_BYTES: usize = 3;

/// Bytes grouped into each pair of 12-bit FORS leaf indices (`3` bytes -> `2` indices).
const FORS_PAIR_BYTES: usize = 3;

/// Target leaf and output slice for signing during a single-pass XMSS treehash.
pub(crate) struct XmssSignTarget<'output> {
    /// Leaf index `idx_leaf` (`0..512`) being signed.
    pub leaf: u32,
    /// 16-byte message (`PK_FORS` or previous layer root) signed by `WOTS+`.
    pub message: [u8; hash::N],
    /// Destination 704-byte XMSS signature slot (`sig_wots[560] || auth[144]`).
    pub output: &'output mut [u8; XMSS_SIG_BYTES],
}

/// Converts a 16-byte message into `len = 35` base-16 WOTS+ digits (`len1 = 32`, `len2 = 3`).
pub(crate) fn wots_digits(message: [u8; hash::N]) -> [u8; hash::WOTS_DIGITS_BYTES] {
    let mut digits = [0_u8; hash::WOTS_DIGITS_BYTES];
    let mut checksum: u16 = 0;
    if let Some((msg_digits, csum_digits)) =
        digits.split_first_chunk_mut::<WOTS_MESSAGE_DIGITS_BYTES>()
    {
        let (pairs, _) = msg_digits.as_chunks_mut::<2>();
        // reason: 16 message bytes unpack into 16 nibble pairs (32 digits).
        for (pair, &byte) in pairs.iter_mut().zip(message.iter()) {
            let high = byte >> 4_u32;
            let low = byte & 0x0F;
            *pair = [high, low];
            checksum = checksum.wrapping_add(u16::from(WOTS_MAX_DIGIT.wrapping_sub(high)));
            checksum = checksum.wrapping_add(u16::from(WOTS_MAX_DIGIT.wrapping_sub(low)));
        }
        let [high_byte, low_byte] = checksum.to_be_bytes();
        if let Some(tail) = csum_digits.first_chunk_mut::<WOTS_CHECKSUM_DIGITS_BYTES>() {
            *tail = [high_byte & 0x0F, low_byte >> 4_u32, low_byte & 0x0F];
        }
    }
    digits
}

/// Extracts all `k = 14` 12-bit FORS leaf indices from the 21-byte FORS message digest `md`.
pub(crate) fn fors_indices(md: &[u8; hash::FORS_MD_BYTES]) -> [u32; hash::FORS_K] {
    let mut indices = [0_u32; hash::FORS_K];
    let (triples, _) = md.as_chunks::<FORS_PAIR_BYTES>();
    let (pairs, _) = indices.as_chunks_mut::<2>();
    // reason: 21 digest bytes split into 7 triples matching 7 pairs (14 FORS indices).
    for (pair, &[b0, b1, b2]) in pairs.iter_mut().zip(triples) {
        let first = (u32::from(b0) << 4_u32) | (u32::from(b1) >> 4_u32);
        let second = (u32::from(b1 & 0x0F) << 8_u32) | u32::from(b2);
        *pair = [first, second];
    }
    indices
}

/// Returns `0xFF` iff `left == right` and `0x00` otherwise, without branches.
const fn equal_mask_u8(left: u8, right: u8) -> u8 {
    let diff = u32::from_le_bytes([left ^ right, 0, 0, 0]);
    let is_nonzero = (diff | diff.wrapping_neg()) >> 31_u32;
    let [low, ..] = is_nonzero.to_le_bytes();
    low.wrapping_sub(1)
}

/// Computes a WOTS+ public key leaf at `(adrs.layer, adrs.tree, key_pair)` and streams all 35
/// chain endpoints directly into `T_35` without allocating a 560-byte temporary array.
fn wots_pkgen(
    sk_seed: [u8; hash::N],
    pk_seed: [u8; hash::N],
    base_adrs: &Adrs,
    key_pair: u32,
) -> [u8; hash::N] {
    let mut sk_adrs = *base_adrs;
    sk_adrs.write_type_and_clear(hash::ADRS_WOTS_PRF);
    sk_adrs.write_key_pair(key_pair);

    let mut chain_adrs = *base_adrs;
    chain_adrs.write_type_and_clear(hash::ADRS_WOTS_HASH);
    chain_adrs.write_key_pair(key_pair);

    let mut pk_adrs = *base_adrs;
    pk_adrs.write_type_and_clear(hash::ADRS_WOTS_PK);
    pk_adrs.write_key_pair(key_pair);
    let mut pk_hasher = hash::t_init_secret(pk_seed, &pk_adrs);

    let mut state = Zeroizing::new(SecretBytes::<{ hash::N }>::ZERO);
    for chain_index in 0_u32..u32::try_from(hash::WOTS_DIGITS_BYTES).unwrap_or(35) {
        sk_adrs.write_chain(chain_index);
        *state.expose_secret_mut() = hash::f_or_prf_secret(pk_seed, &sk_adrs, sk_seed);
        chain_adrs.write_chain(chain_index);
        for step in 0_u32..u32::from(WOTS_MAX_DIGIT) {
            chain_adrs.write_hash(step);
            *state.expose_secret_mut() =
                hash::f_or_prf_secret(pk_seed, &chain_adrs, *state.expose_secret());
        }
        pk_hasher.update(state.expose_secret());
    }
    hash::t_finish_secret(pk_hasher)
}

/// Computes BOTH the 560-byte WOTS+ signature on `message` AND its WOTS+ public key leaf in one
/// constant-step pass (`15` hashes per chain, branchless capture at each chain's digit).
fn wots_sign_and_pk(
    message: [u8; hash::N],
    sk_seed: [u8; hash::N],
    pk_seed: [u8; hash::N],
    base_adrs: &Adrs,
    key_pair: u32,
    output_wots: &mut [u8; WOTS_SIG_BYTES],
) -> [u8; hash::N] {
    let digits = wots_digits(message);
    let mut sk_adrs = *base_adrs;
    sk_adrs.write_type_and_clear(hash::ADRS_WOTS_PRF);
    sk_adrs.write_key_pair(key_pair);

    let mut chain_adrs = *base_adrs;
    chain_adrs.write_type_and_clear(hash::ADRS_WOTS_HASH);
    chain_adrs.write_key_pair(key_pair);

    let mut pk_adrs = *base_adrs;
    pk_adrs.write_type_and_clear(hash::ADRS_WOTS_PK);
    pk_adrs.write_key_pair(key_pair);
    let mut pk_hasher = hash::t_init_secret(pk_seed, &pk_adrs);

    let mut state = Zeroizing::new(SecretBytes::<{ hash::N }>::ZERO);
    let mut captured = Zeroizing::new(SecretBytes::<{ hash::N }>::ZERO);
    let (sig_chunks, _) = output_wots.as_chunks_mut::<{ hash::N }>();
    let mut chain_index: u32 = 0;
    // reason: `digits` and `sig_chunks` both have `hash::WOTS_DIGITS_BYTES` (35) entries.
    for (&digit, sig_slot) in digits.iter().zip(sig_chunks.iter_mut()) {
        sk_adrs.write_chain(chain_index);
        *state.expose_secret_mut() = hash::f_or_prf_secret(pk_seed, &sk_adrs, sk_seed);
        *captured.expose_secret_mut() = *state.expose_secret();
        chain_adrs.write_chain(chain_index);
        for step in 0_u8..WOTS_MAX_DIGIT {
            chain_adrs.write_hash(u32::from(step));
            *state.expose_secret_mut() =
                hash::f_or_prf_secret(pk_seed, &chain_adrs, *state.expose_secret());
            let mask = equal_mask_u8(step.wrapping_add(1), digit);
            // reason: both `captured` and `state` hold `hash::N` (16) bytes.
            for (target, &source) in
                captured.expose_secret_mut().iter_mut().zip(state.expose_secret().iter())
            {
                *target = (*target & !mask) | (source & mask);
            }
        }
        *sig_slot = *captured.expose_secret();
        pk_hasher.update(state.expose_secret());
        chain_index = chain_index.wrapping_add(1);
    }
    hash::t_finish_secret(pk_hasher)
}

/// Reconstructs a WOTS+ public key from `sig_wots` and `message` on public verification inputs.
fn wots_pk_from_sig(
    sig_wots: &[u8; WOTS_SIG_BYTES],
    message: [u8; hash::N],
    pk_seed: [u8; hash::N],
    base_adrs: &Adrs,
    key_pair: u32,
) -> [u8; hash::N] {
    let digits = wots_digits(message);
    let mut chain_adrs = *base_adrs;
    chain_adrs.write_type_and_clear(hash::ADRS_WOTS_HASH);
    chain_adrs.write_key_pair(key_pair);

    let mut pk_adrs = *base_adrs;
    pk_adrs.write_type_and_clear(hash::ADRS_WOTS_PK);
    pk_adrs.write_key_pair(key_pair);
    let mut pk_hasher = hash::t_init_public(pk_seed, &pk_adrs);

    let (sig_chunks, _) = sig_wots.as_chunks::<{ hash::N }>();
    let mut chain_index: u32 = 0;
    // reason: `digits` and `sig_chunks` both have `hash::WOTS_DIGITS_BYTES` (35) entries.
    for (&digit, sig_chunk) in digits.iter().zip(sig_chunks.iter()) {
        chain_adrs.write_chain(chain_index);
        let mut node = *sig_chunk;
        for step in digit..WOTS_MAX_DIGIT {
            chain_adrs.write_hash(u32::from(step));
            node = hash::f_public(pk_seed, &chain_adrs, node);
        }
        pk_hasher.update_public(&node);
        chain_index = chain_index.wrapping_add(1);
    }
    hash::t_finish_public(pk_hasher)
}

/// Writes `node` into `auth_nodes[height]` when signing and `node_index` is the sibling of
/// `target_leaf` at `height`.
fn record_auth_sibling(
    auth_nodes: &mut [[u8; hash::N]],
    target_leaf: u32,
    height: usize,
    node_index: u32,
    node: [u8; hash::N],
) {
    let height_u32 = u32::try_from(height).unwrap_or(0);
    if node_index == (target_leaf.wrapping_shr(height_u32) ^ 1)
        && let Some(slot) = auth_nodes.get_mut(height)
    {
        *slot = node;
    }
}

/// Split XMSS target holding the WOTS+ signature slot and the 9 authentication-path node slots.
struct SplitXmssTarget<'output> {
    /// Target leaf index (`0..512`).
    leaf: u32,
    /// 16-byte message signed by WOTS+.
    message: [u8; hash::N],
    /// Destination 560-byte WOTS+ signature slot.
    wots_out: &'output mut [u8; WOTS_SIG_BYTES],
    /// Destination 9-node authentication path slice.
    auth_nodes: &'output mut [[u8; hash::N]],
}

/// Computes the root of an XMSS subtree (`512` leaves, height `9`) in one iterative bottom-up
/// treehash pass (`144` bytes stack); when `target` is `Some`, simultaneously writes the WOTS+
/// signature and 9-node authentication path for `target.leaf`.
pub(crate) fn xmss_treehash(
    sk_seed: [u8; hash::N],
    pk_seed: [u8; hash::N],
    base_adrs: &Adrs,
    target: Option<XmssSignTarget<'_>>,
) -> [u8; hash::N] {
    let mut stack = [[0_u8; hash::N]; hash::H_PRIME];
    let mut tree_adrs = *base_adrs;
    tree_adrs.write_type_and_clear(hash::ADRS_TREE);

    let mut split_target = match target {
        Some(sign) => match sign.output.split_first_chunk_mut::<WOTS_SIG_BYTES>() {
            Some((wots_out, auth_slice)) => {
                let (auth_nodes, _) = auth_slice.as_chunks_mut::<{ hash::N }>();
                Some(SplitXmssTarget {
                    leaf: sign.leaf,
                    message: sign.message,
                    wots_out,
                    auth_nodes,
                })
            }
            None => None,
        },
        None => None,
    };

    for leaf in 0_u32..hash::XMSS_LEAVES {
        let mut node = match split_target.as_mut() {
            Some(sign) if sign.leaf == leaf => {
                wots_sign_and_pk(sign.message, sk_seed, pk_seed, base_adrs, leaf, sign.wots_out)
            }
            _ => wots_pkgen(sk_seed, pk_seed, base_adrs, leaf),
        };
        let mut height: usize = 0;
        let mut node_index = leaf;
        if let Some(sign) = split_target.as_mut() {
            record_auth_sibling(sign.auth_nodes, sign.leaf, 0, node_index, node);
        }
        // Bound: `height` increases by 1 up to `hash::H_PRIME` (9).
        while height < hash::H_PRIME && (node_index & 1) == 1 {
            let left = stack.get(height).copied().unwrap_or([0_u8; hash::N]);
            node_index >>= 1_u32;
            height = height.wrapping_add(1);
            tree_adrs.write_tree_height(u32::try_from(height).unwrap_or(0));
            tree_adrs.write_tree_index(node_index);
            node = hash::h_secret(pk_seed, &tree_adrs, left, node);
            if height < hash::H_PRIME
                && let Some(sign) = split_target.as_mut()
            {
                record_auth_sibling(sign.auth_nodes, sign.leaf, height, node_index, node);
            }
        }
        if let Some(slot) = stack.get_mut(height) {
            *slot = node;
        } else {
            return node;
        }
    }
    [0_u8; hash::N]
}

/// Reconstructs an XMSS subtree root from `sig_xmss` and `message` on public inputs.
pub(crate) fn xmss_pk_from_sig(
    idx_leaf: u32,
    sig_xmss: &[u8; XMSS_SIG_BYTES],
    message: [u8; hash::N],
    pk_seed: [u8; hash::N],
    base_adrs: &Adrs,
) -> [u8; hash::N] {
    let Some((sig_wots, auth_slice)) = sig_xmss.split_first_chunk::<WOTS_SIG_BYTES>() else {
        return [0_u8; hash::N];
    };
    let mut node = wots_pk_from_sig(sig_wots, message, pk_seed, base_adrs, idx_leaf);
    let mut tree_adrs = *base_adrs;
    tree_adrs.write_type_and_clear(hash::ADRS_TREE);
    let (auth_nodes, _) = auth_slice.as_chunks::<{ hash::N }>();
    let mut node_index = idx_leaf;
    let mut height: u32 = 1;
    for &auth_node in auth_nodes {
        let is_right = (node_index & 1) == 1;
        node_index >>= 1_u32;
        tree_adrs.write_tree_height(height);
        tree_adrs.write_tree_index(node_index);
        node = if is_right {
            hash::h_public(pk_seed, &tree_adrs, auth_node, node)
        } else {
            hash::h_public(pk_seed, &tree_adrs, node, auth_node)
        };
        height = height.wrapping_add(1);
    }
    node
}

/// Computes one FORS Merkle tree (`4,096` leaves, height `12`) in a single iterative bottom-up
/// pass (`192` bytes stack), writing `sk` and its 12-node authentication path into `output_tree`
/// and returning the tree root.
fn fors_tree_sign_and_root(
    tree_index: u32,
    target_leaf: u32,
    sk_seed: [u8; hash::N],
    pk_seed: [u8; hash::N],
    fors_adrs: &Adrs,
    output_tree: &mut [u8; FORS_TREE_SIG_BYTES],
) -> [u8; hash::N] {
    let Some((sk_slot, auth_slice)) = output_tree.split_first_chunk_mut::<{ hash::N }>() else {
        return [0_u8; hash::N];
    };
    let (auth_nodes, _) = auth_slice.as_chunks_mut::<{ hash::N }>();
    let mut stack = [[0_u8; hash::N]; hash::FORS_A];
    let mut sk_adrs = *fors_adrs;
    sk_adrs.write_type_and_clear(hash::ADRS_FORS_PRF);
    sk_adrs.write_key_pair(fors_adrs.key_pair());

    let mut tree_adrs = *fors_adrs;
    let leaf_base = tree_index.wrapping_shl(hash::FORS_A_BITS);
    let mut sk = Zeroizing::new(SecretBytes::<{ hash::N }>::ZERO);

    for leaf in 0_u32..hash::FORS_LEAVES {
        let global_leaf = leaf_base.wrapping_add(leaf);
        sk_adrs.write_tree_index(global_leaf);
        *sk.expose_secret_mut() = hash::f_or_prf_secret(pk_seed, &sk_adrs, sk_seed);
        if leaf == target_leaf {
            *sk_slot = *sk.expose_secret();
        }
        tree_adrs.write_tree_height(0);
        tree_adrs.write_tree_index(global_leaf);
        let mut node = hash::f_or_prf_secret(pk_seed, &tree_adrs, *sk.expose_secret());
        let mut height: usize = 0;
        let mut node_index = leaf;
        record_auth_sibling(auth_nodes, target_leaf, 0, node_index, node);
        // Bound: `height` increases by 1 up to `hash::FORS_A` (12).
        while height < hash::FORS_A && (node_index & 1) == 1 {
            let left = stack.get(height).copied().unwrap_or([0_u8; hash::N]);
            node_index >>= 1_u32;
            height = height.wrapping_add(1);
            let height_u32 = u32::try_from(height).unwrap_or(0);
            tree_adrs.write_tree_height(height_u32);
            let shift = hash::FORS_A_BITS.wrapping_sub(height_u32);
            tree_adrs.write_tree_index(tree_index.wrapping_shl(shift).wrapping_add(node_index));
            node = hash::h_secret(pk_seed, &tree_adrs, left, node);
            if height < hash::FORS_A {
                record_auth_sibling(auth_nodes, target_leaf, height, node_index, node);
            }
        }
        if let Some(slot) = stack.get_mut(height) {
            *slot = node;
        } else {
            return node;
        }
    }
    [0_u8; hash::N]
}

/// Computes `SIG_FORS` and `PK_FORS` in one minimal pass over all 14 FORS trees, streaming each
/// tree root straight into `T_14`.
pub(crate) fn fors_sign_and_pk(
    md: &[u8; hash::FORS_MD_BYTES],
    sk_seed: [u8; hash::N],
    pk_seed: [u8; hash::N],
    fors_adrs: &Adrs,
    output_fors: &mut [u8; FORS_SIG_BYTES],
) -> [u8; hash::N] {
    let indices = fors_indices(md);
    let mut roots_adrs = *fors_adrs;
    roots_adrs.write_type_and_clear(hash::ADRS_FORS_ROOTS);
    roots_adrs.write_key_pair(fors_adrs.key_pair());
    let mut roots_hasher = hash::t_init_secret(pk_seed, &roots_adrs);

    let (tree_slots, _) = output_fors.as_chunks_mut::<FORS_TREE_SIG_BYTES>();
    let mut tree_index: u32 = 0;
    // reason: `indices` and `tree_slots` both have `hash::FORS_K` (14) entries.
    for (&target_leaf, tree_slot) in indices.iter().zip(tree_slots.iter_mut()) {
        let root = fors_tree_sign_and_root(
            tree_index,
            target_leaf,
            sk_seed,
            pk_seed,
            fors_adrs,
            tree_slot,
        );
        roots_hasher.update(&root);
        tree_index = tree_index.wrapping_add(1);
    }
    hash::t_finish_secret(roots_hasher)
}

/// Reconstructs `PK_FORS` from `sig_fors` and `md` on public verification inputs.
pub(crate) fn fors_pk_from_sig(
    sig_fors: &[u8; FORS_SIG_BYTES],
    md: &[u8; hash::FORS_MD_BYTES],
    pk_seed: [u8; hash::N],
    fors_adrs: &Adrs,
) -> [u8; hash::N] {
    let indices = fors_indices(md);
    let mut roots_adrs = *fors_adrs;
    roots_adrs.write_type_and_clear(hash::ADRS_FORS_ROOTS);
    roots_adrs.write_key_pair(fors_adrs.key_pair());
    let mut roots_hasher = hash::t_init_public(pk_seed, &roots_adrs);

    let mut tree_adrs = *fors_adrs;
    let (tree_sigs, _) = sig_fors.as_chunks::<FORS_TREE_SIG_BYTES>();
    let mut tree_index: u32 = 0;
    // reason: `indices` and `tree_sigs` both have `hash::FORS_K` (14) entries.
    for (&leaf_idx, tree_sig) in indices.iter().zip(tree_sigs.iter()) {
        let Some((&sk_bytes, auth_slice)) = tree_sig.split_first_chunk::<{ hash::N }>() else {
            return [0_u8; hash::N];
        };
        let global_leaf = tree_index.wrapping_shl(hash::FORS_A_BITS).wrapping_add(leaf_idx);
        tree_adrs.write_tree_height(0);
        tree_adrs.write_tree_index(global_leaf);
        let mut node = hash::f_public(pk_seed, &tree_adrs, sk_bytes);
        let (auth_nodes, _) = auth_slice.as_chunks::<{ hash::N }>();
        let mut node_index = global_leaf;
        let mut height: u32 = 1;
        for &auth_node in auth_nodes {
            let is_right = (node_index & 1) == 1;
            node_index >>= 1_u32;
            tree_adrs.write_tree_height(height);
            tree_adrs.write_tree_index(node_index);
            node = if is_right {
                hash::h_public(pk_seed, &tree_adrs, auth_node, node)
            } else {
                hash::h_public(pk_seed, &tree_adrs, node, auth_node)
            };
            height = height.wrapping_add(1);
        }
        roots_hasher.update_public(&node);
        tree_index = tree_index.wrapping_add(1);
    }
    hash::t_finish_public(roots_hasher)
}
