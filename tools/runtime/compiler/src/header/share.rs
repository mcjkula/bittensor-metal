//! The sharing of pathless input declarations: two declarations of one pathless type become
//! one where no input can hold both at once, so each signature keeps one C type per role.
use core::{mem, slice};

use crate::header::layout::{Field, FieldType, PointerTarget, Struct};
use crate::header::share::reach::{Pair, Scan};
use crate::header::{LowerError, OperationNames};
use crate::model::Model;
use crate::model::operation::OperationKind;
use crate::{cast, growth};

mod reach;

/// Whether a declaration of a pathless type can take the place of its type's other declarations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Isolation {
    /// Not decided yet.
    Undecided,
    /// No input holds it beside another declaration of its type.
    Isolated,
    /// An input holds it beside another declaration of its type.
    Coexists,
}

/// The declarations by name, sorted.
#[derive(Debug)]
struct Names {
    /// Each declaration's name with its index.
    sorted: Vec<(String, usize)>,
}

/// A breadth-first walk over the declarations fields refer to.
#[derive(Debug)]
struct Visit<'visit> {
    /// The declarations by name.
    names: &'visit Names,
    /// The stamp each declaration was last queued under.
    stamps: &'visit mut [usize],
    /// The queued declarations, in order.
    queue: &'visit mut [usize],
    /// How many are queued.
    count: usize,
    /// The stamp of this walk.
    stamp: usize,
}

/// The tables of one sharing pass over the declarations.
#[derive(Debug)]
struct Sharing<'sharing, 'metadata> {
    /// The model.
    model: &'sharing Model<'metadata>,
    /// Whether each type's declarations collapse into one.
    shared: Vec<bool>,
    /// Each declaration's isolation.
    local_nodes: Vec<Isolation>,
    /// Per type, the first declaration a walk met, or the first declaration of the type.
    first: Vec<usize>,
    /// Per type, the walk that last met it, or how many declarations it has.
    type_stamps: Vec<usize>,
    /// Per declaration, the walk that last queued it.
    node_stamps: Vec<usize>,
    /// The queue of a walk.
    queue: Vec<usize>,
}

const _: () = assert!(size_of::<Isolation>() == 1, "one byte per declaration");

impl Names {
    /// Returns the index of every declaration of `nodes` by name.
    fn try_new(nodes: &[Struct]) -> Result<Self, LowerError> {
        let mut sorted = growth::with_room(nodes.len(), nodes.len()).map_err(LowerError::Growth)?;
        for (index, node) in nodes.iter().enumerate() {
            growth::push(&mut sorted, (node.name.clone(), index), nodes.len())
                .map_err(LowerError::Growth)?;
        }
        sorted.sort_unstable();
        Ok(Self { sorted })
    }

    /// Returns the index of the declaration `name`.
    fn get(&self, name: &str) -> Option<usize> {
        let found =
            self.sorted.binary_search_by(|(candidate, _)| candidate.as_str().cmp(name)).ok()?;
        self.sorted.get(found).map(|&(_, index)| index)
    }
}

impl Visit<'_> {
    /// Queues the declaration `name`, once.
    fn name(&mut self, name: &str) {
        let Some(index) = self.names.get(name) else { return };
        let Some(stamp) = self.stamps.get_mut(index) else { return };
        if *stamp == self.stamp {
            return;
        }
        *stamp = self.stamp;
        let Some(slot) = self.queue.get_mut(self.count) else { return };
        *slot = index;
        self.count = self.count.saturating_add(1);
    }

    /// Queues every declaration `values` refer to, in field order, a field's nested fields
    /// before the fields after it.
    fn fields(&mut self, values: &[Field]) {
        let mut pending: Vec<slice::Iter<'_, Field>> = vec![values.iter()];
        // Bound: each field of the finite tree is read once.
        while let Some(top) = pending.last_mut() {
            let Some(field) = top.next() else {
                let _: Option<slice::Iter<'_, Field>> = pending.pop();
                continue;
            };
            if let Some(name) = referenced(&field.ty) {
                self.name(name);
            }
            if let Some(children) = nested(&field.ty) {
                pending.push(children.iter());
            }
        }
    }

    /// Returns the `read`-th queued declaration.
    fn queued(&self, read: usize) -> Option<usize> {
        self.queue.get(..self.count)?.get(read).copied()
    }
}

impl Sharing<'_, '_> {
    /// Returns a walk under `stamp`.
    const fn visit<'visit>(
        node_stamps: &'visit mut [usize],
        queue: &'visit mut [usize],
        names: &'visit Names,
        stamp: usize,
    ) -> Visit<'visit> {
        Visit { names, stamps: node_stamps, queue, count: 0, stamp }
    }

    /// Unshares each type two declarations of which one walk from an input, a declaration or
    /// the extrinsic meets.
    fn split_met_declarations(
        &mut self,
        names: &Names,
        nodes: &[Struct],
        operations: &[OperationNames],
    ) -> Result<(), LowerError> {
        let roots = operations.len().saturating_add(nodes.len()).saturating_add(1);
        let mut met = Vec::new();
        for root in 0..roots {
            let stamp = root.saturating_add(1);
            let mut visitor = Self::visit(&mut self.node_stamps, &mut self.queue, names, stamp);
            seed(&mut visitor, root, nodes, operations, self.model);
            met.clear();
            let mut read: usize = 0;
            // Bound: each declaration is queued at most once per walk.
            while let Some(node_index) = visitor.queued(read) {
                read = read.saturating_add(1);
                let node = nodes.get(node_index).ok_or(LowerError::Malformed)?;
                growth::push(&mut met, (node_index, type_index_of(node)?), nodes.len())
                    .map_err(LowerError::Growth)?;
                visitor.fields(&node.fields);
            }
            for &(node_index, index) in &met {
                self.meet(node_index, index, stamp)?;
            }
        }
        Ok(())
    }

    /// Records that the walk `stamp` met the declaration `node_index` of the type `index`.
    fn meet(&mut self, node_index: usize, index: usize, stamp: usize) -> Result<(), LowerError> {
        let type_stamp = self.type_stamps.get_mut(index).ok_or(LowerError::Malformed)?;
        let first = self.first.get_mut(index).ok_or(LowerError::Malformed)?;
        if *type_stamp != stamp {
            *type_stamp = stamp;
            *first = node_index;
            return Ok(());
        }
        if *first == node_index {
            return Ok(());
        }
        let earlier = *first;
        let shared = self.shared.get_mut(index).ok_or(LowerError::Malformed)?;
        *shared = false;
        for position in [earlier, node_index] {
            let local = self.local_nodes.get_mut(position).ok_or(LowerError::Malformed)?;
            *local = Isolation::Undecided;
        }
        Ok(())
    }

    /// Decides, for each pathless type and then for each of its undecided declarations, whether
    /// no input holds two of its declarations at once.
    fn solve_reach(
        &mut self,
        names: &Names,
        nodes: &[Struct],
        operations: &[OperationNames],
    ) -> Result<(), LowerError> {
        self.node_stamps.fill(0);
        let type_count = self.model.types.len();
        for subject in 0..type_count.saturating_add(nodes.len()) {
            let selected = subject.checked_sub(type_count);
            let type_index = match selected {
                Some(index) => type_index_of(nodes.get(index).ok_or(LowerError::Malformed)?)?,
                None => subject,
            };
            if !self.undecided_type(type_index)? {
                continue;
            }
            if let Some(index) = selected
                && !self.undecided_leaf(names, nodes, index, subject.saturating_add(1))?
            {
                continue;
            }
            let isolated = self.isolated(names, nodes, operations, type_index, selected)?;
            match selected {
                Some(index) => {
                    let local = self.local_nodes.get_mut(index).ok_or(LowerError::Malformed)?;
                    *local = if isolated { Isolation::Isolated } else { Isolation::Coexists };
                }
                None => {
                    let shared = self.shared.get_mut(type_index).ok_or(LowerError::Malformed)?;
                    *shared = isolated;
                }
            }
        }
        Ok(())
    }

    /// Returns whether the type at `type_index` is pathless, of dynamic size, not recursive and
    /// not shared yet.
    fn undecided_type(&self, type_index: usize) -> Result<bool, LowerError> {
        let ty = self.model.types.get(type_index).ok_or(LowerError::Malformed)?;
        let shared = self.shared.get(type_index).copied().unwrap_or(false);
        let solvable = ty.path.is_empty() && !ty.recursive && ty.fixed_size.is_none();
        Ok(solvable && !shared)
    }

    /// Returns whether the `index`-th declaration is undecided and refers to no declaration.
    fn undecided_leaf(
        &mut self,
        names: &Names,
        nodes: &[Struct],
        index: usize,
        stamp: usize,
    ) -> Result<bool, LowerError> {
        if self.local_nodes.get(index) != Some(&Isolation::Undecided) {
            return Ok(false);
        }
        let node = nodes.get(index).ok_or(LowerError::Malformed)?;
        let mut visitor = Self::visit(&mut self.node_stamps, &mut self.queue, names, stamp);
        visitor.fields(&node.fields);
        Ok(visitor.count == 0)
    }

    /// Returns whether no input and no part of the extrinsic holds two declarations of the type
    /// at `type_index`, or, with `selected`, the selected declaration beside another.
    fn isolated(
        &mut self,
        names: &Names,
        nodes: &[Struct],
        operations: &[OperationNames],
        type_index: usize,
        selected: Option<usize>,
    ) -> Result<bool, LowerError> {
        let mut pair = Pair {
            names,
            nodes,
            flags: Vec::new(),
            outer_call: self.model.outer_call,
            isolation: mem::take(&mut self.local_nodes),
            collecting: selected.is_none(),
        };
        let mut flags = filled(nodes.len(), pair.empty())?;
        for (index, flag) in flags.iter_mut().enumerate() {
            *flag = pair.own(index, type_index, selected);
        }
        pair.flags = flags;
        let first_scan = if selected.is_some() { Scan::First } else { Scan::All };
        let mut coexists = reach::inputs_coexist(&mut pair, operations, first_scan)?;
        let collect = selected.is_none()
            && self.has_undecided_leaf(names, nodes, &pair.isolation, type_index)?;
        pair.collecting = collect;
        let scan = if collect { Scan::All } else { Scan::First };
        let mut changed = true;
        // Bound: a pass that changes a reach moves a position toward many, and no position
        // moves back.
        while changed && (collect || !coexists) {
            let pass = reach::settle_pass(&mut pair, type_index, selected, scan)?;
            changed = pass.changed;
            coexists = coexists || pass.coexists;
            if collect || !coexists {
                coexists = reach::inputs_coexist(&mut pair, operations, scan)? || coexists;
            }
        }
        let extrinsic = reach::extrinsic(&mut pair, self.model, operations)?;
        self.local_nodes = pair.isolation;
        Ok(!coexists && !extrinsic.coexists)
    }

    /// Returns whether an undecided declaration of the type at `type_index` refers to no
    /// declaration.
    fn has_undecided_leaf(
        &mut self,
        names: &Names,
        nodes: &[Struct],
        isolation: &[Isolation],
        type_index: usize,
    ) -> Result<bool, LowerError> {
        // reason: `isolation` holds one entry per declaration.
        for (node, local) in nodes.iter().zip(isolation) {
            if type_index_of(node)? != type_index || *local != Isolation::Undecided {
                continue;
            }
            self.node_stamps.fill(0);
            let mut visitor = Self::visit(&mut self.node_stamps, &mut self.queue, names, 1);
            visitor.fields(&node.fields);
            if visitor.count == 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Keeps a type shared only when it has more than one declaration, and a declaration
    /// isolated only when it refers to no declaration and its type is not shared.
    fn settle(&mut self, names: &Names, nodes: &[Struct]) -> Result<(), LowerError> {
        self.first.fill(usize::MAX);
        self.type_stamps.fill(0);
        for (index, node) in nodes.iter().enumerate() {
            let type_index = type_index_of(node)?;
            let count = self.type_stamps.get_mut(type_index).ok_or(LowerError::Malformed)?;
            *count = count.saturating_add(1);
            let first = self.first.get_mut(type_index).ok_or(LowerError::Malformed)?;
            if *first == usize::MAX {
                *first = index;
            }
        }
        // reason: one count per type, as one shared flag per type.
        for (shared, &count) in self.shared.iter_mut().zip(&self.type_stamps) {
            *shared = *shared && count > 1;
        }
        self.node_stamps.fill(0);
        for (index, node) in nodes.iter().enumerate() {
            let shared = self.shared.get(type_index_of(node)?).copied().unwrap_or(false);
            let stamp = index.saturating_add(1);
            let mut visitor = Self::visit(&mut self.node_stamps, &mut self.queue, names, stamp);
            visitor.fields(&node.fields);
            let leaf = visitor.count == 0;
            let local = self.local_nodes.get_mut(index).ok_or(LowerError::Malformed)?;
            let isolated = *local == Isolation::Isolated && !shared && leaf;
            *local = if isolated { Isolation::Isolated } else { Isolation::Undecided };
        }
        Ok(())
    }

    /// Returns whether the `index`-th declaration collapses into the first of its type.
    fn collapses(&self, index: usize, node: &Struct) -> Result<bool, LowerError> {
        let type_index = type_index_of(node)?;
        let shared = self.shared.get(type_index).copied().unwrap_or(false);
        Ok(shared || self.local_nodes.get(index) == Some(&Isolation::Isolated))
    }

    /// Points every reference to a collapsing declaration at the first of its type.
    fn rewrite(
        &self,
        names: &Names,
        nodes: &mut [Struct],
        operations: &mut [OperationNames],
    ) -> Result<(), LowerError> {
        let mut replacement = filled(nodes.len(), None)?;
        // reason: one replacement per declaration.
        for (index, (slot, node)) in replacement.iter_mut().zip(nodes.iter()).enumerate() {
            if !self.collapses(index, node)? {
                continue;
            }
            let first = self.first.get(type_index_of(node)?).ok_or(LowerError::Malformed)?;
            *slot = Some(nodes.get(*first).ok_or(LowerError::Malformed)?.name.clone());
        }
        for node in nodes.iter_mut() {
            rewrite_fields(&mut node.fields, names, &replacement);
        }
        for input in operations.iter_mut().filter_map(|operation| operation.input.as_mut()) {
            rewrite_fields(&mut input.fields, names, &replacement);
        }
        Ok(())
    }

    /// Keeps the declarations an input, a type with a path or the outer call reaches, without
    /// those collapsed into another.
    fn retain_reached(
        &mut self,
        names: &Names,
        nodes: &mut Vec<Struct>,
        operations: &[OperationNames],
    ) -> Result<(), LowerError> {
        self.node_stamps.fill(0);
        let mut visitor = Self::visit(&mut self.node_stamps, &mut self.queue, names, 1);
        for input in operations.iter().filter_map(|operation| operation.input.as_ref()) {
            visitor.fields(&input.fields);
        }
        for node in nodes.iter() {
            let ty = self.model.types.get(type_index_of(node)?).ok_or(LowerError::Malformed)?;
            if !ty.path.is_empty() || node.type_id == Some(self.model.outer_call) {
                visitor.name(&node.name);
            }
        }
        let mut read: usize = 0;
        // Bound: each declaration is queued at most once.
        while let Some(index) = visitor.queued(read) {
            read = read.saturating_add(1);
            visitor.fields(&nodes.get(index).ok_or(LowerError::Malformed)?.fields);
        }
        let mut keep = filled(nodes.len(), false)?;
        // reason: one keep flag per declaration.
        for (index, (slot, node)) in keep.iter_mut().zip(nodes.iter()).enumerate() {
            let reached = self.node_stamps.get(index) == Some(&1);
            let first = self.first.get(type_index_of(node)?).copied();
            let replaced = self.collapses(index, node)? && first != Some(index);
            *slot = reached && !replaced;
        }
        let mut kept = keep.into_iter();
        nodes.retain(|_| kept.next().unwrap_or(false));
        Ok(())
    }
}

/// Collapses each pathless input declaration into the first declaration of its type wherever
/// no input holds two declarations of the type at once, rewrites every reference, and keeps
/// only the declarations an input reaches.
pub(crate) fn isolated_inputs(
    model: &Model<'_>,
    nodes: &mut Vec<Struct>,
    operations: &mut [OperationNames],
) -> Result<(), LowerError> {
    let names = Names::try_new(nodes)?;
    let type_count = model.types.len();
    let mut sharing = Sharing {
        model,
        shared: filled(type_count, false)?,
        local_nodes: filled(nodes.len(), Isolation::Undecided)?,
        first: filled(type_count, 0)?,
        type_stamps: filled(type_count, 0)?,
        node_stamps: filled(nodes.len(), 0)?,
        queue: filled(nodes.len(), 0)?,
    };
    // reason: one shared flag per type of the model.
    for (shared, ty) in sharing.shared.iter_mut().zip(&model.types) {
        *shared = ty.path.is_empty() && !ty.recursive && ty.fixed_size.is_none();
    }
    // reason: one isolation per declaration.
    for (local, node) in sharing.local_nodes.iter_mut().zip(nodes.iter()) {
        if sharing.shared.get(type_index_of(node)?).copied().unwrap_or(false) {
            *local = Isolation::Isolated;
        }
    }
    sharing.split_met_declarations(&names, nodes, operations)?;
    sharing.solve_reach(&names, nodes, operations)?;
    sharing.settle(&names, nodes)?;
    sharing.rewrite(&names, nodes, operations)?;
    sharing.retain_reached(&names, nodes, operations)
}

/// Returns the declaration name a field of type `ty` refers to.
fn referenced(ty: &FieldType) -> Option<&str> {
    match ty {
        FieldType::Named(name)
        | FieldType::Pointer { target: PointerTarget::Named(name), many: _ } => Some(name),
        FieldType::Pointer { target: _, many: _ }
        | FieldType::Fields(_)
        | FieldType::UnionFields(_)
        | FieldType::Scalar(_)
        | FieldType::Size
        | FieldType::Slice => None,
    }
}

/// Returns the fields a field of type `ty` nests.
fn nested(ty: &FieldType) -> Option<&[Field]> {
    match ty {
        FieldType::Fields(children) | FieldType::UnionFields(children) => Some(children),
        FieldType::Named(_)
        | FieldType::Pointer { target: _, many: _ }
        | FieldType::Scalar(_)
        | FieldType::Size
        | FieldType::Slice => None,
    }
}

/// Returns a vector of `count` copies of `value`.
fn filled<T: Clone>(count: usize, value: T) -> Result<Vec<T>, LowerError> {
    let mut output = growth::with_room(count, count).map_err(LowerError::Growth)?;
    output.resize(count, value);
    Ok(output)
}

/// Returns the model index of the type `node` lays out.
fn type_index_of(node: &Struct) -> Result<usize, LowerError> {
    node.type_index.map(cast::widen_u32_to_usize).ok_or(LowerError::Malformed)
}

/// Queues the roots of the walk `root`: an operation's input, one declaration, or, last, the
/// outer call's declarations and the extensions' inputs.
fn seed(
    visitor: &mut Visit<'_>,
    root: usize,
    nodes: &[Struct],
    operations: &[OperationNames],
    model: &Model<'_>,
) {
    if let Some(operation) = operations.get(root) {
        if let Some(input) = &operation.input {
            visitor.fields(&input.fields);
        }
        return;
    }
    if let Some(node) = root.checked_sub(operations.len()).and_then(|index| nodes.get(index)) {
        visitor.name(&node.name);
        return;
    }
    for node in nodes.iter().filter(|node| node.type_id == Some(model.outer_call)) {
        visitor.name(&node.name);
    }
    // reason: one entry of `operations` per operation of the model.
    for (operation, names) in model.operations.iter().zip(operations) {
        if let (OperationKind::Extension, Some(input)) = (operation.kind(), &names.input) {
            visitor.fields(&input.fields);
        }
    }
}

/// Points each reference of `fields`, at any depth, to a collapsing declaration at its
/// replacement.
fn rewrite_fields(fields: &mut [Field], names: &Names, replacement: &[Option<String>]) {
    let mut pending: Vec<slice::IterMut<'_, Field>> = vec![fields.iter_mut()];
    // Bound: each field of the finite tree is read once.
    while let Some(top) = pending.last_mut() {
        let Some(field) = top.next() else {
            let _: Option<slice::IterMut<'_, Field>> = pending.pop();
            continue;
        };
        match &mut field.ty {
            FieldType::Named(name)
            | FieldType::Pointer { target: PointerTarget::Named(name), many: _ } => {
                let found = names.get(name).and_then(|index| replacement.get(index)).cloned();
                if let Some(Some(value)) = found {
                    *name = value;
                }
            }
            FieldType::Fields(children) | FieldType::UnionFields(children) => {
                pending.push(children.iter_mut());
            }
            FieldType::Pointer { target: _, many: _ }
            | FieldType::Scalar(_)
            | FieldType::Size
            | FieldType::Slice => {}
        }
    }
}
