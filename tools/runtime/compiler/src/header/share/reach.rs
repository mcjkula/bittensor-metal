//! The reach of one pathless type's declarations: which of them each input, declaration and
//! the extrinsic hold, and whether two of them meet in one value.
use metadata::depth::Depth;
use metadata::registry::TypeId;

use crate::cast;
use crate::header::layout::{Field, FieldType, Struct};
use crate::header::share::{self, Isolation, Names};
use crate::header::{LowerError, OperationNames, spelling};
use crate::model::Model;
use crate::model::operation::OperationKind;

/// How the reaches of a list of fields combine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Combination {
    /// The fields are parts of one value, all present at once.
    Parts,
    /// The fields are alternatives of a union, one present at a time.
    Alternatives,
}

/// How many inputs or declarations a scan for coexisting declarations reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scan {
    /// Every one, so that every conflict marks its declarations.
    All,
    /// Up to the first that holds two declarations.
    First,
}

/// The declarations of one type an input reaches: the one reached directly, the one reached
/// through the outer call, and whether two of them meet in one value.
///
/// A position is a declaration index, the declaration count for none, or one more for many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Reach {
    /// The declaration reached directly.
    pub local: usize,
    /// The declaration reached through the outer call.
    pub call: usize,
    /// Whether two declarations of the type meet in one value.
    pub coexists: bool,
}

/// The result of one pass over the declarations' reaches.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pass {
    /// Whether a reach moved.
    pub changed: bool,
    /// Whether a declaration holds two of the type.
    pub coexists: bool,
}

/// The reach of one type's declarations, solved over every declaration and input.
#[derive(Debug)]
pub(crate) struct Pair<'pair> {
    /// The declarations by name.
    pub names: &'pair Names,
    /// The declarations.
    pub nodes: &'pair [Struct],
    /// The reach of each declaration.
    pub flags: Vec<Reach>,
    /// The outer call.
    pub outer_call: TypeId,
    /// Each declaration's isolation.
    pub isolation: Vec<Isolation>,
    /// Whether a conflict marks the isolation of the declarations it meets.
    pub collecting: bool,
}

impl Pair<'_> {
    /// Returns the position of no declaration.
    pub(crate) const fn none(&self) -> usize {
        self.nodes.len()
    }

    /// Returns the reach of nothing.
    pub(crate) const fn empty(&self) -> Reach {
        Reach { local: self.none(), call: self.none(), coexists: false }
    }

    /// Returns the own reach of the `index`-th declaration while the type at `type_index` is
    /// solved, with `selected` the one declaration being decided.
    pub(crate) fn own(&self, index: usize, type_index: usize, selected: Option<usize>) -> Reach {
        let node = self.nodes.get(index).and_then(|node| node.type_index);
        let local = match (node.map(cast::widen_u32_to_usize) == Some(type_index), selected) {
            (false, _) => self.none(),
            (true, Some(member)) => usize::from(index != member),
            (true, None) => index,
        };
        Reach { local, call: self.none(), coexists: false }
    }

    /// Returns the reach of `left` and `right` together.
    pub(crate) fn combine(
        &mut self,
        left: &Reach,
        right: &Reach,
        combination: Combination,
    ) -> Reach {
        let empty = self.empty();
        if *left == empty {
            return *right;
        }
        if *right == empty {
            return *left;
        }
        let parts = combination == Combination::Parts;
        let local = parts && self.conflict(left.local, right.local);
        let left_call = parts && self.conflict(left.local, right.call);
        let right_call = parts && self.conflict(left.call, right.local);
        let met = local || left_call || right_call;
        Reach {
            local: self.alternatives(left.local, right.local),
            call: self.alternatives(left.call, right.call),
            coexists: left.coexists || right.coexists || met,
        }
    }

    /// Returns the reach of `values`, combined as `combination`, nested `depth` below a
    /// declaration.
    pub(crate) fn fields(
        &mut self,
        values: &[Field],
        combination: Combination,
        depth: Depth,
    ) -> Result<Reach, LowerError> {
        let mut result = self.empty();
        for field in values {
            let flags = match &field.ty {
                FieldType::Fields(children) => {
                    let below = depth.descend().map_err(spelling::too_deep)?;
                    self.fields(children, Combination::Parts, below)?
                }
                FieldType::UnionFields(children) => {
                    let below = depth.descend().map_err(spelling::too_deep)?;
                    self.fields(children, Combination::Alternatives, below)?
                }
                FieldType::Named(_)
                | FieldType::Pointer { target: _, many: _ }
                | FieldType::Scalar(_)
                | FieldType::Size
                | FieldType::Slice => match share::referenced(&field.ty) {
                    Some(name) => self.name(name),
                    None => self.empty(),
                },
            };
            result = self.combine(&result, &flags, combination);
        }
        Ok(result)
    }

    /// Returns the position of more than one declaration.
    const fn many(&self) -> usize {
        self.nodes.len().saturating_add(1)
    }

    /// Returns the position that stands for `left` or `right`.
    const fn alternatives(&self, left: usize, right: usize) -> usize {
        if left == self.none() {
            return right;
        }
        if right == self.none() || left == right {
            return left;
        }
        self.many()
    }

    /// Returns whether `left` and `right` meet as two declarations, marking both.
    fn conflict(&mut self, left: usize, right: usize) -> bool {
        let both = left != self.none() && right != self.none();
        let result = both && (left != right || left == self.many());
        if result && self.collecting {
            for position in [left, right] {
                if let Some(value) = self.isolation.get_mut(position) {
                    *value = Isolation::Coexists;
                }
            }
        }
        result
    }

    /// Returns the reach of the declaration `name`.
    fn name(&self, name: &str) -> Reach {
        let Some(index) = self.names.get(name) else { return self.empty() };
        let (Some(&flags), Some(node)) = (self.flags.get(index), self.nodes.get(index)) else {
            return self.empty();
        };
        if node.type_id != Some(self.outer_call) {
            return flags;
        }
        Reach {
            local: self.none(),
            call: self.alternatives(flags.local, flags.call),
            coexists: flags.coexists,
        }
    }
}

/// Spends one pass over every declaration's reach, stopping at the first that holds two
/// declarations of the type unless `scan` reads them all.
pub(crate) fn settle_pass(
    pair: &mut Pair<'_>,
    type_index: usize,
    selected: Option<usize>,
    scan: Scan,
) -> Result<Pass, LowerError> {
    let mut pass = Pass { changed: false, coexists: false };
    for (index, node) in pair.nodes.iter().enumerate() {
        let own = pair.own(index, type_index, selected);
        let current = pair.flags.get(index).copied().ok_or(LowerError::Malformed)?;
        let inner = pair.fields(&node.fields, Combination::Parts, Depth::ROOT)?;
        let inner = pair.combine(&own, &inner, Combination::Parts);
        let next = pair.combine(&current, &inner, Combination::Alternatives);
        let moved = next.local != current.local || next.call != current.call;
        pass.changed = pass.changed || moved;
        let flag = pair.flags.get_mut(index).ok_or(LowerError::Malformed)?;
        *flag = Reach { local: next.local, call: next.call, coexists: false };
        if next.coexists {
            pass.coexists = true;
            if scan == Scan::First {
                break;
            }
        }
    }
    Ok(pass)
}

/// Returns whether an input holds two declarations of the type being solved.
pub(crate) fn inputs_coexist(
    pair: &mut Pair<'_>,
    operations: &[OperationNames],
    scan: Scan,
) -> Result<bool, LowerError> {
    let mut coexists = false;
    for input in operations.iter().filter_map(|operation| operation.input.as_ref()) {
        if !pair.fields(&input.fields, Combination::Parts, Depth::ROOT)?.coexists {
            continue;
        }
        coexists = true;
        if scan == Scan::First {
            break;
        }
    }
    Ok(coexists)
}

/// Returns the reach of the extrinsic: the outer call's declarations and the extensions'
/// inputs together.
pub(crate) fn extrinsic(
    pair: &mut Pair<'_>,
    model: &Model<'_>,
    operations: &[OperationNames],
) -> Result<Reach, LowerError> {
    let mut extrinsic = pair.empty();
    for index in 0..pair.nodes.len() {
        let is_call =
            pair.nodes.get(index).is_some_and(|node| node.type_id == Some(model.outer_call));
        let flags = pair.flags.get(index).copied();
        if let (true, Some(flags)) = (is_call, flags) {
            extrinsic = pair.combine(&extrinsic, &flags, Combination::Parts);
        }
    }
    // reason: one entry of `operations` per operation of the model.
    for (operation, names) in model.operations.iter().zip(operations) {
        let (OperationKind::Extension, Some(input)) = (operation.kind(), &names.input) else {
            continue;
        };
        let reach = pair.fields(&input.fields, Combination::Parts, Depth::ROOT)?;
        extrinsic = pair.combine(&extrinsic, &reach, Combination::Parts);
    }
    Ok(extrinsic)
}

const _: () = assert!(size_of::<Reach>() == 24, "two positions and a flag per declaration");
