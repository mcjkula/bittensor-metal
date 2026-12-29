//! The root a proof's leaves and sibling hashes rebuild.

use bittensor_crypto::hash;

use crate::cast;
use crate::proof::record::{self, LeafRecord};
use crate::proof::wire::{self, Proof};
use crate::proof::{ProofError, merkle};

/// Maximum left-sibling slots needed for a `u32` binary tree: `tree_children` overflows at depth
/// 31, so pushed depths are `0..31`.
const WALK_LEVELS: usize = 31;

/// The leaves and sibling hashes the tree walk consumes, in order.
struct RootWalk<'proof, 'records, 'bytes> {
    /// The proof.
    proof: &'proof Proof<'bytes>,
    /// The leaf records in proof order, providing O(1) encoded leaf spans.
    records: &'records [[u8; record::RECORD_BYTES]],
    /// The encoded leaves bytes.
    leaves: &'bytes [u8],
    /// Leaves consumed.
    leaf_index: usize,
    /// Sibling hashes consumed.
    node_index: usize,
    /// Cached `(node_index, tree_level)` of the next unconsumed leaf target.
    target: Option<(u32, u32)>,
}

impl RootWalk<'_, '_, '_> {
    /// Refreshes the cached target node index and level for the current `leaf_index`.
    fn refresh_target(&mut self) {
        self.target = self
            .proof
            .leaf_index(self.leaf_index)
            .map(|target| (target, merkle::tree_level(target)));
    }

    /// Writes the hash of the next leaf directly into `output`.
    fn write_leaf_hash(&mut self, output: &mut [u8; wire::NODE_BYTES]) -> Result<(), ProofError> {
        let &wire = self.records.get(self.leaf_index).ok_or(ProofError::ProofGeometryMismatch)?;
        let start = LeafRecord::from_wire(wire).offset_usize();
        let next_index = self.leaf_index.checked_add(1).ok_or(ProofError::ProofMalformed)?;
        let end = match self.records.get(next_index) {
            Some(&next_wire) => LeafRecord::from_wire(next_wire).offset_usize(),
            None => self.leaves.len(),
        };
        let encoded = self.leaves.get(start..end).ok_or(ProofError::ProofMalformed)?;
        self.leaf_index = next_index;
        self.refresh_target();
        hash::blake3_public(encoded, output);
        Ok(())
    }

    /// Writes the next sibling hash into `output`.
    fn write_node_hash(&mut self, output: &mut [u8; wire::NODE_BYTES]) -> Result<(), ProofError> {
        let &node =
            self.proof.nodes.get(self.node_index).ok_or(ProofError::ProofGeometryMismatch)?;
        self.node_index = self.node_index.checked_add(1).ok_or(ProofError::ProofMalformed)?;
        *output = node;
        Ok(())
    }

    /// Either descends from `current` (returning its left child) or writes the node's hash into
    /// `output` and returns `None`.
    fn step(
        &mut self,
        current: u32,
        current_level: u32,
        output: &mut [u8; wire::NODE_BYTES],
    ) -> Result<Option<u32>, ProofError> {
        let Some((target, target_level)) = self.target else {
            self.write_node_hash(output)?;
            return Ok(None);
        };
        if target == current {
            self.write_leaf_hash(output)?;
            return Ok(None);
        }
        let Some(levels) = target_level.checked_sub(current_level) else {
            self.write_node_hash(output)?;
            return Ok(None);
        };
        if merkle::ancestor_index(target, levels) != Some(current) {
            self.write_node_hash(output)?;
            return Ok(None);
        }
        let [left, _] = merkle::tree_children(current).ok_or(ProofError::ProofGeometryMismatch)?;
        Ok(Some(left))
    }
}

/// Rebuilds the tree root from the leaves and sibling hashes, which it must consume exactly.
// reason: separates the 1 KB `left_siblings` tree-walk stack frame from `verify::compute_proof_digest`
// and proof initialization callers on Cortex-M33.
#[inline(never)]
pub(crate) fn lookup(
    proof: &Proof<'_>,
    records: &[[u8; record::RECORD_BYTES]],
) -> Result<[u8; wire::NODE_BYTES], ProofError> {
    let leaf_count = cast::widen_u32_to_usize(proof.leaves.len());
    if leaf_count == 0 || leaf_count != proof.leaf_indices.len() || leaf_count != records.len() {
        return Err(ProofError::ProofGeometryMismatch);
    }
    let mut state = RootWalk {
        proof,
        records,
        leaves: proof.leaves.bytes(),
        leaf_index: 0,
        node_index: 0,
        target: None,
    };
    state.refresh_target();
    let root = walk_tree(&mut state)?;
    let consumed =
        state.leaf_index == proof.leaf_indices.len() && state.node_index == proof.nodes.len();
    if !consumed {
        return Err(ProofError::ProofGeometryMismatch);
    }
    Ok(root)
}

/// Walks the tree from the root, depth first: a node on the way to the next leaf descends, the
/// next leaf is hashed, and any other node is the next sibling hash.
fn walk_tree(state: &mut RootWalk<'_, '_, '_>) -> Result<[u8; wire::NODE_BYTES], ProofError> {
    let mut left_siblings = [[0; wire::NODE_BYTES]; WALK_LEVELS];
    let mut depth: usize = 0;
    let mut current: u32 = 0;
    let mut node = [0_u8; wire::NODE_BYTES];
    // Bound: each pass consumes one leaf or sibling hash, or descends one of `WALK_LEVELS` levels.
    loop {
        let Ok(current_level) = u32::try_from(depth) else {
            return Err(ProofError::ProofGeometryMismatch);
        };
        if let Some(left) = state.step(current, current_level, &mut node)? {
            if depth == WALK_LEVELS {
                return Err(ProofError::ProofGeometryMismatch);
            }
            depth = depth.saturating_add(1);
            current = left;
            continue;
        }
        // Bound: each pass decrements `depth` by 1 until 0 or breaks on a left sibling.
        loop {
            let Some(top) = depth.checked_sub(1) else { return Ok(node) };
            let left = left_siblings.get_mut(top).ok_or(ProofError::ProofGeometryMismatch)?;
            if !current.is_multiple_of(2) {
                *left = node;
                current = current.checked_add(1).ok_or(ProofError::ProofGeometryMismatch)?;
                break;
            }
            let pair = [*left, node];
            hash::blake3_public(pair.as_flattened(), &mut node);
            current = current.checked_sub(1).ok_or(ProofError::ProofGeometryMismatch)? / 2;
            depth = top;
        }
    }
}
