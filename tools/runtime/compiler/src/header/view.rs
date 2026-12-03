//! The names of decoded views and of the cursors and items they derive.
use metadata::registry::{TypeDef, TypeId};

use crate::header::LowerError;
use crate::header::layout::Struct;
use crate::header::spelling::{self, Lowering};
use crate::model::DecodedRole;
use crate::names::{self, Case};

/// The Pascal and snake stems of a view before its role word is chosen.
pub(crate) struct ViewStem<'stem> {
    /// The `PascalCase` stem.
    pub pascal: String,
    /// The `snake_case` stem.
    pub snake: String,
    /// The last upstream segment of the stem.
    pub terminal: &'stem [u8],
}

/// The names a decoded view derives for its cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ViewName {
    /// The `PascalCase` base.
    pub base_pascal: String,
    /// The `snake_case` base.
    pub base_snake: String,
    /// The item type, when the item is not a declaration of its own.
    pub item_type: String,
    /// The function that advances the cursor.
    pub next_function: String,
}

/// The name of a dynamic declaration, with the names of its cursor when it is a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DynamicName {
    /// The C type.
    pub ty: String,
    /// The cursor names.
    pub view: Option<ViewName>,
}

impl DynamicName {
    /// Returns the name `ty` without cursor names.
    pub(crate) const fn plain(ty: String) -> Self {
        Self { ty, view: None }
    }

    /// Returns the name `declaration` holds.
    pub(crate) fn of(declaration: &Struct) -> Self {
        Self {
            ty: declaration.name.clone(),
            view: declaration.view.as_ref().map(|view| ViewName {
                base_pascal: view.base_pascal.clone(),
                base_snake: view.base_snake.clone(),
                item_type: view.item_type.clone(),
                next_function: view.next_function.clone(),
            }),
        }
    }
}

/// Returns the view name of a decoded type whose stems and last segment are given.
pub(crate) fn name(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    base: ViewStem<'_>,
    current: &[Struct],
) -> Result<DynamicName, LowerError> {
    let role = spelling::decoded_role(lowering, id)?;
    let definition = &spelling::require(lowering, id)?.source.type_def;
    let owner_id =
        lowering.model.path_owner(id).map(|owner| owner.value.source.type_id).unwrap_or(id);
    let ty = if role == DecodedRole::Value {
        let clean = spelling::sanitize_coined(lowering, &base.pascal, definition);
        if lowering.prior.occupied(current, &clean, owner_id) {
            format!("{clean}{}", spelling::kind_noun(definition))
        } else {
            clean
        }
    } else {
        spelling::append_role(&base.pascal, base.terminal, spelling::role_word(role))?
    };
    let clean_item = spelling::sanitize_coined(lowering, &base.pascal, definition);
    let item_type = if clean_item == ty || lowering.prior.any(current, &clean_item) {
        format!("{clean_item}Item")
    } else {
        clean_item
    };
    let next_function = format!("{}_cursor_next", base.snake);
    Ok(DynamicName {
        ty,
        view: Some(ViewName {
            base_pascal: base.pascal,
            base_snake: base.snake,
            item_type,
            next_function,
        }),
    })
}

/// Returns the view name of the path-owning type `id`.
pub(crate) fn path_view_name(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    current: &[Struct],
) -> Result<DynamicName, LowerError> {
    let base = ViewStem {
        pascal: spelling::type_name(lowering, id)?,
        snake: spelling::type_function_name(lowering, id)?,
        terminal: spelling::rust_type_name(lowering, id)?.as_bytes(),
    };
    name(lowering, id, base, current)
}

/// Returns the view name of `id` nested in `parent` at `segment`.
pub(crate) fn nested_view_name(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    parent: &DynamicName,
    segment: &[u8],
    current: &[Struct],
) -> Result<DynamicName, LowerError> {
    let view = parent.view.as_ref().ok_or(LowerError::Malformed)?;
    let pascal = spelling::spell(segment, Case::Pascal)?;
    let role = spelling::decoded_role(lowering, id)?;
    let definition = &spelling::require(lowering, id)?.source.type_def;
    let owner_id =
        lowering.model.path_owner(id).map(|owner| owner.value.source.type_id).unwrap_or(id);
    let stem_bytes = names::banned_stem(pascal.as_bytes()).unwrap_or(pascal.as_bytes());
    let stem = core::str::from_utf8(stem_bytes).unwrap_or("");
    let candidate_pascal = format!("{}{stem}", view.base_pascal);
    let candidate_snake = if stem.is_empty() {
        view.base_snake.clone()
    } else {
        format!("{}_{}", view.base_snake, spelling::spell(stem_bytes, Case::Snake)?)
    };
    let candidate_type = if role == DecodedRole::Value {
        candidate_pascal.clone()
    } else {
        spelling::append_role(&candidate_pascal, stem_bytes, spelling::role_word(role))?
    };
    let valid = !lowering.prior.occupied(current, &candidate_type, owner_id)
        && (role != DecodedRole::Value || names::banned_stem(candidate_type.as_bytes()).is_none());
    let base = if valid {
        ViewStem { pascal: candidate_pascal, snake: candidate_snake, terminal: stem_bytes }
    } else {
        let noun = spelling::kind_noun(definition);
        let fallback = format!("{stem}{noun}");
        let snake = spelling::spell(fallback.as_bytes(), Case::Snake)?;
        ViewStem {
            pascal: format!("{}{fallback}", view.base_pascal),
            snake: format!("{}_{snake}", view.base_snake),
            terminal: noun.as_bytes(),
        }
    };
    name(lowering, id, base, current)
}

/// Returns the name of the alternative `segment` of the view `parent`.
pub(crate) fn variant_parent_name(
    parent: &DynamicName,
    segment: &[u8],
) -> Result<DynamicName, LowerError> {
    let view = parent.view.as_ref().ok_or(LowerError::Malformed)?;
    let pascal = spelling::spell(segment, Case::Pascal)?;
    let snake = spelling::spell(pascal.as_bytes(), Case::Snake)?;
    let ty = format!("{}{pascal}", parent.ty);
    let view = ViewName {
        base_pascal: ty.clone(),
        base_snake: format!("{}_view_{snake}", view.base_snake),
        item_type: String::new(),
        next_function: String::new(),
    };
    Ok(DynamicName { ty, view: Some(view) })
}

/// Returns the view name of the dynamic item of the sequence or array `id`.
pub(crate) fn sequence_child_view_name(
    lowering: &Lowering<'_, '_>,
    id: TypeId,
    parent: &DynamicName,
    current: &[Struct],
) -> Result<Option<DynamicName>, LowerError> {
    let child = match spelling::require(lowering, id)?.source.type_def {
        TypeDef::Sequence(child) | TypeDef::Array { len: _, ty: child } => child,
        TypeDef::Composite(_)
        | TypeDef::Variant(_)
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Ok(None),
    };
    if spelling::require(lowering, child)?.fixed_size.is_some() {
        return Ok(None);
    }
    if lowering.model.path_owner(child).is_some() {
        return path_view_name(lowering, child, current).map(Some);
    }
    nested_view_name(lowering, child, parent, b"item", current).map(Some)
}
