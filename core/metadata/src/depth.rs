//! The nesting budget of every walk over metadata types.
//!
//! A walk starts at [`Depth::ROOT`] and spends one level for each type it enters below the root,
//! so a value nests at most [`MAX_TYPE_NESTING`] types below its root type.

use core::error::Error;
use core::fmt;

/// Deepest nesting of types below a root type that a walk enters.
pub const MAX_TYPE_NESTING: u8 = 64;

/// Bits of a [`Depth`] that hold the remaining levels.
const REMAINING_MASK: u8 = 0b0011_1111;

/// Bit of a [`Depth`] that marks the root.
const ROOT_FLAG: u8 = 0b0100_0000;

/// Levels that remain below a type entered one level under the root.
const MAX_REMAINING_NESTING: u8 = MAX_TYPE_NESTING - 1;

const _: () = assert!(
    MAX_REMAINING_NESTING <= REMAINING_MASK && REMAINING_MASK & ROOT_FLAG == 0,
    "the remaining levels and the root flag share one byte without overlap",
);

/// Reasons a walk may not enter a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthError {
    /// The type lies more than [`MAX_TYPE_NESTING`] levels below the root.
    NestingTooDeep,
}

impl fmt::Display for DepthError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::NestingTooDeep => "type nesting exceeds the limit",
        })
    }
}

impl Error for DepthError {}

/// The remaining nesting budget of a walk, packed in one byte.
///
/// The low six bits hold the levels that remain below the current type and bit six marks the
/// root. The packing is the stored layout of the depth in cursor state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Depth(u8);

impl Depth {
    /// The budget of a walk at its root type.
    pub const ROOT: Self = Self(MAX_REMAINING_NESTING | ROOT_FLAG);

    /// Returns the budget of a type `level` levels below the root.
    pub const fn try_from_level(level: u8) -> Result<Self, DepthError> {
        if level > MAX_TYPE_NESTING {
            return Err(DepthError::NestingTooDeep);
        }
        if level == 0 {
            return Ok(Self::ROOT);
        }
        #[expect(clippy::arithmetic_side_effects, reason = "level is at most MAX_TYPE_NESTING")]
        let remaining = MAX_TYPE_NESTING - level;
        Ok(Self(remaining))
    }

    /// Returns the levels that remain below the current type.
    #[must_use]
    pub const fn remaining(self) -> u8 {
        self.0 & REMAINING_MASK
    }

    /// Returns whether the budget is that of the root type.
    #[must_use]
    pub const fn is_root(self) -> bool {
        self.0 & ROOT_FLAG != 0
    }

    /// Returns the number of levels between the root and the current type.
    #[must_use]
    pub const fn level(self) -> u8 {
        if self.is_root() {
            return 0;
        }
        #[expect(
            clippy::arithmetic_side_effects,
            reason = "a nested budget keeps at most MAX_REMAINING_NESTING levels"
        )]
        let level = MAX_TYPE_NESTING - self.remaining();
        level
    }

    /// Accepts a subtree that nests `child_depth` levels below the current type.
    pub const fn require(self, child_depth: u8) -> Result<(), DepthError> {
        #[expect(
            clippy::arithmetic_side_effects,
            reason = "both terms stay at most MAX_TYPE_NESTING plus one"
        )]
        let available = self.remaining() + if self.is_root() { 1 } else { 0 };
        if child_depth > available {
            return Err(DepthError::NestingTooDeep);
        }
        Ok(())
    }

    /// Returns the budget one level below the current type.
    pub const fn descend(self) -> Result<Self, DepthError> {
        if self.is_root() {
            return Ok(Self(MAX_REMAINING_NESTING));
        }
        match self.remaining().checked_sub(1) {
            Some(remaining) => Ok(Self(remaining)),
            None => Err(DepthError::NestingTooDeep),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_depth_representation_enforces_the_metadata_nesting_limit() {
        let mut rooted = Depth::ROOT;
        for level in 0..MAX_TYPE_NESTING {
            assert_eq!(Depth::try_from_level(level), Ok(rooted));
            assert_eq!(rooted.level(), level);
            assert_eq!(rooted.require(1), Ok(()));
            rooted = rooted.descend().unwrap();
        }
        assert_eq!(Depth::try_from_level(MAX_TYPE_NESTING), Ok(rooted));
        assert_eq!(rooted.require(1), Err(DepthError::NestingTooDeep));
        assert_eq!(Depth::try_from_level(MAX_TYPE_NESTING + 1), Err(DepthError::NestingTooDeep));
        assert_eq!(rooted.descend(), Err(DepthError::NestingTooDeep));

        let mut forged = Depth(MAX_REMAINING_NESTING);
        for _ in 0..MAX_TYPE_NESTING - 1 {
            forged = forged.descend().unwrap();
        }
        assert_eq!(forged.descend(), Err(DepthError::NestingTooDeep));
    }

    #[test]
    fn the_largest_level_is_accepted_and_the_next_is_rejected() {
        assert_eq!(Depth::try_from_level(MAX_TYPE_NESTING).map(Depth::remaining), Ok(0));
        assert_eq!(Depth::try_from_level(MAX_TYPE_NESTING + 1), Err(DepthError::NestingTooDeep));
    }

    #[test]
    fn the_root_admits_one_level_more_than_its_first_child() {
        assert_eq!(Depth::ROOT.require(MAX_TYPE_NESTING), Ok(()));
        assert_eq!(Depth::ROOT.require(MAX_TYPE_NESTING + 1), Err(DepthError::NestingTooDeep));
        let child = Depth::ROOT.descend().unwrap();
        assert_eq!(child.require(MAX_TYPE_NESTING - 1), Ok(()));
        assert_eq!(child.require(MAX_TYPE_NESTING), Err(DepthError::NestingTooDeep));
    }

    #[test]
    fn every_level_round_trips_through_its_budget() {
        for level in 0..=u8::MAX {
            match Depth::try_from_level(level) {
                Ok(depth) => assert_eq!(depth.level(), level),
                Err(failure) => {
                    assert!(level > MAX_TYPE_NESTING);
                    assert_eq!(failure, DepthError::NestingTooDeep);
                }
            }
        }
    }
}
