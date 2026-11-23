//! The root a proof's leaves and sibling hashes rebuild.

use crypto::hash;

use crate::proof::wire::{self, LookupEntry, Proof};
use crate::proof::{self, ProofError, merkle};
use crate::registry::sequence::CountedIter;

/// Levels of the tree walk; a tree of `u32` node indexes is at most 32 levels deep.
const WALK_LEVELS: usize = 32;

/// Children of a tree node.
const CHILDREN: usize = 2;

/// What the tree walk does at a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The node's hash is known.
    Hash([u8; wire::NODE_BYTES]),
    /// The walk descends to the node's children.
    Descend([u32; CHILDREN]),
}

/// The leaves and sibling hashes the tree walk consumes, in order.
struct RootWalk<'proof, 'bytes> {
    /// The proof.
    proof: &'proof Proof<'bytes>,
    /// The leaves not yet consumed.
    leaves: CountedIter<'bytes, LookupEntry<'bytes>>,
    /// Leaves consumed.
    leaf_index: usize,
    /// Sibling hashes consumed.
    node_index: usize,
}

impl RootWalk<'_, '_> {
    /// Returns the hash of the next leaf.
    fn next_leaf_hash(&mut self) -> Result<[u8; wire::NODE_BYTES], ProofError> {
        let entry = self.leaves.next().ok_or(ProofError::ProofGeometryMismatch)?;
        let entry = entry.map_err(proof::malformed)?;
        self.leaf_index = self.leaf_index.checked_add(1).ok_or(ProofError::ProofMalformed)?;
        let mut output = [0_u8; wire::NODE_BYTES];
        hash::blake3_public(entry.encoded, &mut output);
        Ok(output)
    }

    /// Returns the next sibling hash.
    fn next_node_hash(&mut self) -> Result<[u8; wire::NODE_BYTES], ProofError> {
        let &node =
            self.proof.nodes.get(self.node_index).ok_or(ProofError::ProofGeometryMismatch)?;
        self.node_index = self.node_index.checked_add(1).ok_or(ProofError::ProofMalformed)?;
        Ok(node)
    }

    /// Decides whether the walk at `current` takes a leaf, takes a sibling hash or descends.
    fn step(&mut self, current: u32) -> Result<Step, ProofError> {
        let Some(target) = self.proof.leaf_index(self.leaf_index) else {
            return self.next_node_hash().map(Step::Hash);
        };
        if target == current {
            return self.next_leaf_hash().map(Step::Hash);
        }
        let current_level = merkle::tree_level(current);
        let target_level = merkle::tree_level(target);
        let Some(levels) = target_level.checked_sub(current_level) else {
            return self.next_node_hash().map(Step::Hash);
        };
        if merkle::ancestor_index(target, levels) != Some(current) {
            return self.next_node_hash().map(Step::Hash);
        }
        let children = merkle::tree_children(current).ok_or(ProofError::ProofGeometryMismatch)?;
        Ok(Step::Descend(children))
    }
}

/// Rebuilds the tree root from the leaves and sibling hashes, which it must consume exactly.
// reason: separates the 1 KB `left_siblings` tree-walk stack frame from `verify::compute_proof_digest`
// and proof initialization callers on Cortex-M33.
#[inline(never)]
pub(crate) fn lookup(proof: &Proof<'_>) -> Result<[u8; wire::NODE_BYTES], ProofError> {
    let mut state = RootWalk { proof, leaves: proof.leaves.iter(), leaf_index: 0, node_index: 0 };
    let root = walk_tree(&mut state)?;
    let consumed = state.leaf_index == proof.leaf_indices.len()
        && state.node_index == proof.nodes.len()
        && state.leaves.next().is_none();
    if !consumed {
        return Err(ProofError::ProofGeometryMismatch);
    }
    Ok(root)
}

/// Walks the tree from the root, depth first: a node on the way to the next leaf descends, the
/// next leaf is hashed, and any other node is the next sibling hash.
fn walk_tree(state: &mut RootWalk<'_, '_>) -> Result<[u8; wire::NODE_BYTES], ProofError> {
    let mut left_siblings = [[0; wire::NODE_BYTES]; WALK_LEVELS];
    let mut depth: usize = 0;
    let mut current: u32 = 0;
    // Bound: each pass consumes one leaf or sibling hash, or descends one of 32 levels.
    loop {
        let mut node = match state.step(current)? {
            Step::Hash(node) => node,
            Step::Descend([left, _]) => {
                if depth == WALK_LEVELS {
                    return Err(ProofError::ProofGeometryMismatch);
                }
                depth = depth.saturating_add(1);
                current = left;
                continue;
            }
        };
        // Bound: each pass decrements `depth` by 1 until 0 or breaks on a left sibling.
        loop {
            let Some(top) = depth.checked_sub(1) else { return Ok(node) };
            let left = left_siblings.get_mut(top).ok_or(ProofError::ProofGeometryMismatch)?;
            if !current.is_multiple_of(2) {
                *left = node;
                current = current.checked_add(1).ok_or(ProofError::ProofGeometryMismatch)?;
                break;
            }
            node = merkle::blake3_pair(left, &node);
            current = current.checked_sub(1).ok_or(ProofError::ProofGeometryMismatch)? / 2;
            depth = top;
        }
    }
}
