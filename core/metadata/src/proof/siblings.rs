//! The sibling hashes a proof includes: every node off the paths from the root to its leaves.

use crate::cast;
use crate::proof::leaf::Sink;
use crate::proof::{GenerateError, merkle, wire};

/// Levels of the proof-node walk; a tree of `u32` node indexes is at most 32 levels deep.
const WALK_LEVELS: usize = 32;

/// Children of a tree node.
const CHILD_COUNT: usize = 2;

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// What the proof-node walk does with each sibling node.
#[derive(Debug)]
pub(crate) enum NodeVisit<'sink, 'output, 'tree> {
    /// Counts them.
    Count(usize),
    /// Writes their hashes.
    Write {
        /// The node section.
        section: &'sink mut Sink<'output>,
        /// The tree.
        tree: &'tree [[u8; wire::NODE_BYTES]],
    },
}

/// The proof-node walk: the nodes still to visit, the next on top.
#[derive(Debug)]
pub(crate) struct ProofNodeTraversal {
    /// The nodes.
    stack: [u32; WALK_LEVELS],
    /// Number of nodes.
    len: usize,
}

impl NodeVisit<'_, '_, '_> {
    /// Visits the sibling node `index`.
    fn visit(&mut self, index: u32) -> Result<(), GenerateError> {
        match self {
            Self::Count(count) => *count = count.checked_add(1).ok_or(GenerateError::Overflow)?,
            Self::Write { section, tree } => {
                let node = tree.get(cast::widen_u32_to_usize(index));
                section.bytes(node.ok_or(GenerateError::ProofGeometryMismatch)?)?;
            }
        }
        Ok(())
    }
}

impl ProofNodeTraversal {
    /// A walk that starts at the root.
    pub(crate) const START: Self = Self { stack: [0; WALK_LEVELS], len: 1 };

    /// Walks to the leaf `target`, visiting every node on the way that is not its ancestor.
    pub(crate) fn advance(
        &mut self,
        target: u32,
        visit: &mut NodeVisit<'_, '_, '_>,
    ) -> Result<(), GenerateError> {
        let target_level = merkle::tree_level(target);
        // Bound: pops 1 node per pass and pushes at most 2 children per tree level up to `WALK_LEVELS`.
        while let Some(top) = self.len.checked_sub(1) {
            self.len = top;
            let &current = self.stack.get(top).ok_or(GenerateError::ProofGeometryMismatch)?;
            if target == current {
                return Ok(());
            }
            let current_level = merkle::tree_level(current);
            let ancestor = target_level
                .checked_sub(current_level)
                .and_then(|levels| merkle::ancestor_index(target, levels));
            if ancestor == Some(current) {
                self.push_children(top, current)?;
            } else {
                visit.visit(current)?;
            }
        }
        Err(GenerateError::ProofGeometryMismatch)
    }

    /// Visits every node left on the walk.
    pub(crate) fn finish(
        &mut self,
        visit: &mut NodeVisit<'_, '_, '_>,
    ) -> Result<(), GenerateError> {
        // Bound: each pass pops 1 node from `self.stack` until `self.len` reaches 0.
        while let Some(top) = self.len.checked_sub(1) {
            self.len = top;
            visit.visit(*self.stack.get(top).ok_or(GenerateError::ProofGeometryMismatch)?)?;
        }
        Ok(())
    }

    /// Puts the children of `current` on the stack at `top`, the left child on top.
    fn push_children(&mut self, top: usize, current: u32) -> Result<(), GenerateError> {
        let [left, right] =
            merkle::tree_children(current).ok_or(GenerateError::ProofGeometryMismatch)?;
        let end = top.checked_add(CHILD_COUNT).ok_or(GenerateError::ProofGeometryMismatch)?;
        let slots = self.stack.get_mut(top..end).ok_or(GenerateError::ProofGeometryMismatch)?;
        let [low, high] = slots else { return Err(GenerateError::ProofGeometryMismatch) };
        *low = right;
        *high = left;
        self.len = end;
        Ok(())
    }
}
