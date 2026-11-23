//! Prefix traversal over sparse definitions and borrowed records.

use super::*;
use crate::cursor::ValueCursor;
use crate::registry::variant::Variant;
use crate::value::{WalkError, walk};

const EMPTY: Records = Records { start: 0, end: 0, count: 0 };
const UNIT: TypeId = TypeId::new(6);
const ARRAY: TypeId = TypeId::new(8);
const SEQUENCE: TypeId = TypeId::new(11);
const COMPOSITE: TypeId = TypeId::new(14);
const BYTE: TypeId = TypeId::new(20);
const UNKNOWN: TypeId = TypeId::new(5);
const UNREADABLE: TypeId = TypeId::new(21);
const ENUM: TypeId = TypeId::new(10);
const SOURCE_COUNT: u32 = 22;
const WIRE: Records = Records { start: 2, end: 16, count: 2 };

// A path segment "A", then one unnamed field of type 20.
static BYTES: &[u8] = &[4, b'A', 0, 80, 0, 0];
static IDS: [TypeId; 6] = [UNIT, ARRAY, SEQUENCE, COMPOSITE, BYTE, UNREADABLE];
static ENTRIES: [Entry; 6] = [
    Entry { path: EMPTY, definition: Definition::Tuple(EMPTY), zero_depth: Some(0) },
    Entry {
        path: EMPTY,
        definition: Definition::Array { len: u32::MAX, ty: UNIT },
        zero_depth: Some(1),
    },
    Entry { path: EMPTY, definition: Definition::Sequence(ARRAY), zero_depth: None },
    Entry {
        path: Records { start: 0, end: 2, count: 1 },
        definition: Definition::Composite(Records { start: 2, end: 6, count: 1 }),
        zero_depth: None,
    },
    Entry { path: EMPTY, definition: Definition::Primitive(Primitive::U8), zero_depth: None },
    Entry {
        path: EMPTY,
        definition: Definition::Tuple(Records { start: 7, end: 8, count: 1 }),
        zero_depth: None,
    },
];
static REGISTRY: StaticRegistry<'_> = StaticRegistry::new(22, &IDS, &ENTRIES, BYTES);

#[test]
fn the_path_and_field_payload_borrow_the_cursor_base() {
    let ty = REGISTRY.portable_type(COMPOSITE).unwrap();
    assert_eq!(ty.type_id, COMPOSITE);
    assert_eq!(ty.path.iter().next(), Some(Ok(&b"A"[..])));
    assert_eq!(ty.path.bytes().as_ptr(), REGISTRY.cursor_base().as_ptr());
    let TypeDef::Composite(fields) = ty.type_def else { panic!("expected a composite") };
    assert_eq!(fields.bytes().as_ptr(), REGISTRY.cursor_base()[2..].as_ptr());
    assert_eq!(fields.iter().next().unwrap().unwrap().ty, BYTE);
    let mut cursor = ValueCursor::new(&REGISTRY, COMPOSITE, &[42]);
    assert!(cursor.next_node().unwrap().is_some());
    assert!(cursor.next_node().unwrap().is_some());
    assert_eq!(cursor.next_node().unwrap(), None);
}

#[test]
fn sparse_ids_and_unreadable_ranges_keep_distinct_errors() {
    assert_eq!(REGISTRY.type_def(UNKNOWN), Err(QueryError::UnknownType));
    assert_eq!(REGISTRY.zero_sized(UNKNOWN, Depth::ROOT), Err(FixedSizeError::UnknownType));
    assert_eq!(REGISTRY.type_def(UNREADABLE), Err(QueryError::Malformed));
}

#[test]
fn wire_records_select_sparse_variants_without_consuming_the_suffix() {
    let bytes = [4, b'A', 4, b'X', 4, 0, 80, 0, 0, 19, 0, 4, b'Y', 0, 3, 0];
    let (first, rest) = Variant::decode(&bytes[2..], SOURCE_COUNT).unwrap();
    let (second, rest) = Variant::decode(rest, SOURCE_COUNT).unwrap();
    assert_eq!(rest, []);
    let ids = [ENUM, BYTE];
    let entries = [
        Entry { path: EMPTY, definition: Definition::Variant(WIRE), zero_depth: None },
        Entry { path: EMPTY, definition: Definition::Primitive(Primitive::U8), zero_depth: None },
    ];
    let registry = StaticRegistry::new(SOURCE_COUNT, &ids, &entries, &bytes);
    let TypeDef::Variant(variants) = registry.type_def(ENUM).unwrap() else {
        panic!("expected wire variants");
    };
    assert_eq!(variants.by_index(19), Ok(Some(first)));
    assert_eq!(variants.by_name(b"Y"), Ok(Some(second)));
    assert_eq!(variants.by_index(4), Ok(None));
    assert_eq!(first.fields.iter().next().unwrap().unwrap().ty, BYTE);
    assert_eq!(walk::decode(&registry, ENUM, &[19, 42, 0xA5]), Ok((&[19, 42][..], &[0xA5][..])));
}

#[test]
fn huge_repeated_units_keep_the_exact_depth_boundary() {
    let input = [3_u8, 0xFF, 0xFF, 0xFF, 0xFF, 0xA5];
    let two_levels_left = Depth::try_from_level(62).unwrap();
    let one_level_left = Depth::try_from_level(63).unwrap();
    assert_eq!(
        walk::decode_at_depth(&REGISTRY, SEQUENCE, &input, two_levels_left),
        Ok((&input[..5], &input[5..])),
    );
    assert_eq!(
        walk::decode_at_depth(&REGISTRY, SEQUENCE, &input, one_level_left),
        Err(WalkError::NestingTooDeep),
    );
    assert_eq!(
        walk::decode_at_depth(&REGISTRY, ARRAY, &input, one_level_left),
        Ok((&input[..0], &input[..])),
    );
}
