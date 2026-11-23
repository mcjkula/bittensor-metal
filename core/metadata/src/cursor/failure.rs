//! The cursor's failure for each failure of the lookups and walks a step makes.

use crate::cursor::CursorError;
use crate::decode::{FixedSizeError, QueryError};
use crate::depth::DepthError;
use crate::registry::variant::Variants;
use crate::registry::wire::ViewError;
use crate::value::{ChildrenError, WalkError};

/// Maps a failed zero-size lookup to the cursor's failure.
pub(crate) const fn sized(failure: FixedSizeError) -> CursorError {
    match failure {
        FixedSizeError::Malformed => CursorError::Malformed,
        FixedSizeError::UnknownType => CursorError::UnknownType,
        FixedSizeError::NestingTooDeep => CursorError::NestingTooDeep,
    }
}

/// Maps an exhausted budget to a step that nests too deep.
pub(crate) const fn too_deep(_: DepthError) -> CursorError {
    CursorError::NestingTooDeep
}

/// Maps a malformed view to a malformed value.
pub(crate) const fn viewed(_: ViewError) -> CursorError {
    CursorError::Malformed
}

/// Returns the failure of a variant index an enum does not hold: a proof may leave the variant
/// out, while full metadata lists every variant.
pub(crate) const fn absent_variant(variants: &Variants<'_>) -> CursorError {
    match variants {
        Variants::Proof(_) => CursorError::UnknownType,
        Variants::Wire(_) | Variants::Indexed(_) => CursorError::Malformed,
    }
}

/// Maps a failed lookup to a failed step.
pub(crate) const fn looked_up(failure: QueryError) -> CursorError {
    match failure {
        QueryError::Malformed => CursorError::Malformed,
        QueryError::UnknownType => CursorError::UnknownType,
    }
}

/// Maps a failed walk to a failed step.
pub(crate) const fn walked(failure: WalkError) -> CursorError {
    match failure {
        WalkError::Malformed => CursorError::Malformed,
        WalkError::UnknownType => CursorError::UnknownType,
        WalkError::InvalidField => CursorError::InvalidField,
        WalkError::NestingTooDeep => CursorError::NestingTooDeep,
    }
}

/// Maps a rejected indexed child to a failed step.
pub(crate) const fn children(failure: ChildrenError) -> CursorError {
    match failure {
        ChildrenError::Unsupported => CursorError::InvalidCursor,
        ChildrenError::Malformed => CursorError::Malformed,
    }
}
