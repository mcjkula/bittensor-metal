//! A contiguous part of the admitted metadata registry.

use metadata::registry::TypeId;
use metadata::registry::static_registry::{Definition, Entry, Records};

/// The original ids of the reachable types.
pub(crate) const IDS: [TypeId; 49] = [
    TypeId::new(771),
    TypeId::new(772),
    TypeId::new(773),
    TypeId::new(774),
    TypeId::new(775),
    TypeId::new(776),
    TypeId::new(777),
    TypeId::new(778),
    TypeId::new(779),
    TypeId::new(815),
    TypeId::new(816),
    TypeId::new(817),
    TypeId::new(818),
    TypeId::new(821),
    TypeId::new(822),
    TypeId::new(823),
    TypeId::new(824),
    TypeId::new(825),
    TypeId::new(826),
    TypeId::new(827),
    TypeId::new(831),
    TypeId::new(832),
    TypeId::new(833),
    TypeId::new(834),
    TypeId::new(835),
    TypeId::new(836),
    TypeId::new(837),
    TypeId::new(838),
    TypeId::new(840),
    TypeId::new(841),
    TypeId::new(848),
    TypeId::new(849),
    TypeId::new(852),
    TypeId::new(853),
    TypeId::new(855),
    TypeId::new(856),
    TypeId::new(859),
    TypeId::new(860),
    TypeId::new(861),
    TypeId::new(862),
    TypeId::new(863),
    TypeId::new(864),
    TypeId::new(865),
    TypeId::new(866),
    TypeId::new(867),
    TypeId::new(868),
    TypeId::new(869),
    TypeId::new(880),
    TypeId::new(881),
];

/// Definitions in the order of their original ids.
pub(crate) const ENTRIES: [Entry; 49] = [
    Entry {
        path: Records { start: 260_386, end: 260_386, count: 0 },
        definition: Definition::Sequence(TypeId::new(772)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_386, end: 260_393, count: 1 },
        definition: Definition::Variant(Records { start: 260_393, end: 260_414, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_414, end: 260_414, count: 0 },
        definition: Definition::Sequence(TypeId::new(504)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_414, end: 260_414, count: 0 },
        definition: Definition::Sequence(TypeId::new(174)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_414, end: 260_414, count: 0 },
        definition: Definition::Sequence(TypeId::new(740)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_414, end: 260_414, count: 0 },
        definition: Definition::Sequence(TypeId::new(731)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_414, end: 260_414, count: 0 },
        definition: Definition::Sequence(TypeId::new(166)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_414, end: 260_414, count: 0 },
        definition: Definition::Sequence(TypeId::new(779)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_414, end: 260_414, count: 0 },
        definition: Definition::Tuple(Records { start: 260_414, end: 260_417, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_417, end: 260_417, count: 0 },
        definition: Definition::Sequence(TypeId::new(816)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_417, end: 260_464, count: 4 },
        definition: Definition::Composite(Records { start: 260_464, end: 260_711, count: 9 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_711, end: 260_711, count: 0 },
        definition: Definition::Sequence(TypeId::new(818)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_711, end: 260_711, count: 0 },
        definition: Definition::Tuple(Records { start: 260_711, end: 260_714, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_714, end: 260_723, count: 1 },
        definition: Definition::Composite(Records { start: 260_723, end: 260_728, count: 1 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_728, end: 260_737, count: 1 },
        definition: Definition::Composite(Records { start: 260_737, end: 260_742, count: 1 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_742, end: 260_797, count: 4 },
        definition: Definition::Composite(Records { start: 260_797, end: 260_901, count: 3 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_901, end: 260_901, count: 0 },
        definition: Definition::Sequence(TypeId::new(825)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_901, end: 260_901, count: 0 },
        definition: Definition::Tuple(Records { start: 260_901, end: 260_904, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_904, end: 260_904, count: 0 },
        definition: Definition::Sequence(TypeId::new(827)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_904, end: 260_904, count: 0 },
        definition: Definition::Tuple(Records { start: 260_904, end: 260_907, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_907, end: 260_907, count: 0 },
        definition: Definition::Sequence(TypeId::new(832)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_907, end: 260_907, count: 0 },
        definition: Definition::Tuple(Records { start: 260_907, end: 260_910, count: 3 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 260_910, end: 260_962, count: 4 },
        definition: Definition::Composite(Records { start: 260_962, end: 261_139, count: 7 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_139, end: 261_139, count: 0 },
        definition: Definition::Sequence(TypeId::new(835)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_139, end: 261_191, count: 4 },
        definition: Definition::Composite(Records { start: 261_191, end: 261_286, count: 4 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_286, end: 261_286, count: 0 },
        definition: Definition::Sequence(TypeId::new(833)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_286, end: 261_286, count: 0 },
        definition: Definition::Sequence(TypeId::new(838)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_286, end: 261_286, count: 0 },
        definition: Definition::Tuple(Records { start: 261_286, end: 261_289, count: 3 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_289, end: 261_342, count: 4 },
        definition: Definition::Composite(Records { start: 261_342, end: 261_473, count: 6 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_473, end: 261_473, count: 0 },
        definition: Definition::Sequence(TypeId::new(840)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_473, end: 261_524, count: 4 },
        definition: Definition::Composite(Records { start: 261_524, end: 261_683, count: 7 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_683, end: 261_683, count: 0 },
        definition: Definition::Sequence(TypeId::new(848)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_683, end: 261_740, count: 4 },
        definition: Definition::Composite(Records { start: 261_740, end: 261_961, count: 10 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_961, end: 261_961, count: 0 },
        definition: Definition::Sequence(TypeId::new(852)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 261_961, end: 262_015, count: 4 },
        definition: Definition::Composite(Records { start: 262_015, end: 262_119, count: 4 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_119, end: 262_119, count: 0 },
        definition: Definition::Sequence(TypeId::new(855)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_119, end: 262_119, count: 0 },
        definition: Definition::Sequence(TypeId::new(860)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_119, end: 262_119, count: 0 },
        definition: Definition::Tuple(Records { start: 262_119, end: 262_122, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_122, end: 262_122, count: 0 },
        definition: Definition::Sequence(TypeId::new(862)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_122, end: 262_167, count: 3 },
        definition: Definition::Composite(Records { start: 262_167, end: 262_217, count: 3 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_217, end: 262_217, count: 0 },
        definition: Definition::Sequence(TypeId::new(864)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_217, end: 262_264, count: 3 },
        definition: Definition::Composite(Records { start: 262_264, end: 262_347, count: 4 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_347, end: 262_389, count: 3 },
        definition: Definition::Variant(Records { start: 262_389, end: 262_429, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_429, end: 262_429, count: 0 },
        definition: Definition::Sequence(TypeId::new(867)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_429, end: 262_469, count: 3 },
        definition: Definition::Composite(Records { start: 262_469, end: 262_592, count: 5 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_592, end: 262_599, count: 1 },
        definition: Definition::Variant(Records { start: 262_599, end: 262_620, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_620, end: 262_666, count: 3 },
        definition: Definition::Variant(Records { start: 262_666, end: 262_810, count: 2 }),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_810, end: 262_810, count: 0 },
        definition: Definition::Sequence(TypeId::new(881)),
        zero_depth: None,
    },
    Entry {
        path: Records { start: 262_810, end: 262_856, count: 2 },
        definition: Definition::Composite(Records { start: 262_856, end: 262_888, count: 2 }),
        zero_depth: None,
    },
];
