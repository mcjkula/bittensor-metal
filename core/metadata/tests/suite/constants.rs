//! Runtime constants the metadata reads at open, replaced by ladders of wrappers: which
//! wrappers it admits and how deep.

use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::field::{Field, Fields};
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::value::{self, CompactKind};

use crate::builder::{self, WireField};

/// The runtime-constant ladders and whether the metadata opens with each.
const CASES: [ConstantCase; 23] = [
    case(Wrapped::Prefix, 1, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::Prefix, 63, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::Prefix, 64, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::Prefix, 65, Form::Unnamed, Terminal::Own, Expect::Rejected),
    case(Wrapped::Prefix, 1, Form::Named, Terminal::Own, Expect::Rejected),
    case(Wrapped::Prefix, 1, Form::Tuple, Terminal::Own, Expect::Rejected),
    case(Wrapped::Prefix, 1, Form::Multiple, Terminal::Own, Expect::Rejected),
    case(Wrapped::Prefix, 1, Form::Unnamed, Terminal::Wrong, Expect::Rejected),
    case(Wrapped::Version, 1, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::Version, 65, Form::Unnamed, Terminal::Own, Expect::Rejected),
    case(Wrapped::Version, 1, Form::Named, Terminal::Own, Expect::Rejected),
    case(Wrapped::Version, 1, Form::Tuple, Terminal::Own, Expect::Rejected),
    case(Wrapped::Version, 1, Form::Multiple, Terminal::Own, Expect::Rejected),
    case(Wrapped::SpecName, 62, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::SpecName, 63, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::SpecName, 64, Form::Unnamed, Terminal::Own, Expect::Rejected),
    case(Wrapped::SpecName, 1, Form::Named, Terminal::Own, Expect::Rejected),
    case(Wrapped::SpecName, 1, Form::Tuple, Terminal::Own, Expect::Rejected),
    case(Wrapped::SpecName, 1, Form::Unnamed, Terminal::Wrong, Expect::Rejected),
    case(Wrapped::SpecVersion, 62, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::SpecVersion, 63, Form::Unnamed, Terminal::Own, Expect::Accepted),
    case(Wrapped::SpecVersion, 64, Form::Unnamed, Terminal::Own, Expect::Rejected),
    case(Wrapped::SpecVersion, 1, Form::Unnamed, Terminal::Wrong, Expect::Rejected),
];

/// What a runtime-constant ladder wraps and how its first level holds the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Unnamed,
    Named,
    Tuple,
    Multiple,
}

/// Which runtime constant a ladder replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wrapped {
    Prefix,
    Version,
    SpecName,
    SpecVersion,
}

/// Whether a ladder ends in the type of the constant it replaces or in another primitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Terminal {
    Own,
    Wrong,
}

/// Whether the metadata with a ladder opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    Accepted,
    Rejected,
}

/// One runtime-constant ladder.
#[derive(Debug, Clone, Copy)]
struct ConstantCase {
    /// The constant the ladder replaces.
    target: Wrapped,
    /// Its levels.
    levels: u32,
    /// How its first level holds the next.
    form: Form,
    /// What it ends in.
    terminal: Terminal,
    /// Whether the metadata opens.
    expect: Expect,
}

/// The type and name of a runtime constant or of a field of one.
#[derive(Debug, Clone, Copy)]
struct Named<'bytes> {
    /// The type.
    ty: TypeId,
    /// The name, in the metadata bytes.
    name: &'bytes [u8],
}

/// The runtime constants of the pinned metadata a ladder replaces.
#[derive(Debug, Clone, Copy)]
struct Constants<'bytes> {
    /// `System::SS58Prefix`.
    prefix: Named<'bytes>,
    /// `System::Version`.
    version: Named<'bytes>,
    /// The `spec_name` field of `System::Version`.
    spec_name: Named<'bytes>,
    /// The `spec_version` field of `System::Version`.
    spec_version: Named<'bytes>,
    /// The string `spec_name` wraps.
    string: TypeId,
}

impl<'bytes> Constants<'bytes> {
    /// The constant or field `target` names.
    const fn wrapped(&self, target: Wrapped) -> Named<'bytes> {
        match target {
            Wrapped::Prefix => self.prefix,
            Wrapped::Version => self.version,
            Wrapped::SpecName => self.spec_name,
            Wrapped::SpecVersion => self.spec_version,
        }
    }

    /// The type `case`'s ladder ends in.
    const fn terminal(&self, case: ConstantCase) -> TypeId {
        match (case.terminal, case.target) {
            (Terminal::Wrong, Wrapped::Prefix) => self.spec_version.ty,
            (Terminal::Wrong, _) => self.prefix.ty,
            (Terminal::Own, Wrapped::SpecName) => self.string,
            (Terminal::Own, target) => self.wrapped(target).ty,
        }
    }
}

/// One runtime-constant ladder.
const fn case(
    target: Wrapped,
    levels: u32,
    form: Form,
    terminal: Terminal,
    expect: Expect,
) -> ConstantCase {
    ConstantCase { target, levels, form, terminal, expect }
}

/// Returns `count` plus `offset`.
fn added(count: u32, offset: u32) -> u32 {
    count.checked_add(offset).unwrap()
}

/// One level of a wrapper ladder, in `form`, around `child`.
fn wrapper(form: Form, child: u32) -> Vec<u8> {
    let children = if form == Form::Multiple { 2 } else { 1 };
    match form {
        Form::Tuple => builder::tuple(&[child]),
        Form::Named => builder::composite(&[WireField { name: Some(b"x"), ty: child }]),
        Form::Unnamed | Form::Multiple => {
            builder::composite(&vec![WireField::unnamed(child); children])
        }
    }
}

/// The field of `RuntimeVersion` named `name`.
fn field_named<'bytes>(fields: &Fields<'bytes>, name: &[u8]) -> Field<'bytes> {
    for read in fields {
        let field = read.unwrap();
        if field.name == Some(name) {
            return field;
        }
    }
    panic!("RuntimeVersion has the field");
}

/// Returns the runtime constants of `base` a ladder replaces, after requiring their types.
fn constants<'bytes>(base: &Metadata<'bytes>) -> Constants<'bytes> {
    let prefix = base.constant_by_names(b"System", b"SS58Prefix").unwrap().unwrap();
    let version = base.constant_by_names(b"System", b"Version").unwrap().unwrap();
    let TypeDef::Composite(fields) = base.resolve_definition(version.ty).unwrap() else {
        panic!("RuntimeVersion is a composite");
    };
    let spec_name = field_named(&fields, b"spec_name");
    let spec_version = field_named(&fields, b"spec_version");
    let TypeDef::Composite(string_wrapper) = base.resolve_definition(spec_name.ty).unwrap() else {
        panic!("spec_name is a newtype");
    };
    assert_eq!(string_wrapper.len(), 1);
    let string_field = string_wrapper.iter().next().unwrap().unwrap();
    assert_eq!(string_field.name, None);
    assert_eq!(base.resolve_definition(string_field.ty), Ok(TypeDef::Primitive(Primitive::Str)));
    assert_eq!(base.resolve_definition(prefix.ty), Ok(TypeDef::Primitive(Primitive::U16)));
    assert_eq!(base.resolve_definition(spec_version.ty), Ok(TypeDef::Primitive(Primitive::U32)));
    Constants {
        prefix: Named { ty: prefix.ty, name: prefix.name },
        version: Named { ty: version.ty, name: version.name },
        spec_name: Named { ty: spec_name.ty, name: spec_name.name.unwrap() },
        spec_version: Named { ty: spec_version.ty, name: spec_version.name.unwrap() },
        string: string_field.ty,
    }
}

/// Returns `case`'s ladder from `count` on, ending in `terminal`.
fn ladder_definitions(case: ConstantCase, terminal: TypeId, count: u32) -> Vec<Vec<u8>> {
    let mut definitions = Vec::new();
    for index in 0..case.levels {
        let form = if index == 0 { case.form } else { Form::Unnamed };
        let next = index.checked_add(1).unwrap();
        let child = if next == case.levels { terminal.get() } else { added(count, next) };
        definitions.push(wrapper(form, child));
    }
    definitions
}

/// Requires the named or tuple ladder at `count` in `added_bytes` to decode as a compact.
fn check_compact_prefix(added_bytes: &[u8], count: u32) {
    let mut work = builder::workspace(added_bytes);
    let metadata = Metadata::init(added_bytes, &mut work).unwrap();
    let (compact, rest) =
        value::decode_compact(&metadata, builder::id(count), &[168], Depth::ROOT).unwrap();
    assert_eq!((compact.kind, compact.value), (CompactKind::U16, 42));
    assert_eq!(rest, &[0_u8; 0]);
}

/// Returns `added_bytes` with the type of `original` replaced by `case`'s ladder at `count`.
fn rewired(added_bytes: &[u8], original: &Named<'_>, case: ConstantCase, count: u32) -> Vec<u8> {
    let original_at = builder::offset_of(subtensor_metadata::METADATA, original.name)
        .checked_add(original.name.len());
    let shift = match case.target {
        Wrapped::Prefix | Wrapped::Version => {
            added_bytes.len().checked_sub(subtensor_metadata::METADATA.len())
        }
        Wrapped::SpecName | Wrapped::SpecVersion => {
            let grown = builder::compact_of(added(count, case.levels)).len();
            grown.checked_sub(builder::compact_of(count).len())
        }
    };
    let offset = original_at.unwrap().checked_add(shift.unwrap()).unwrap();
    let mut bytes = Vec::from(&added_bytes[..offset]);
    bytes.extend(builder::compact_of(count));
    let after = offset.checked_add(builder::compact_of(original.ty.get()).len()).unwrap();
    bytes.extend_from_slice(&added_bytes[after..]);
    bytes
}

#[test]
fn runtime_constants_retain_unnamed_wrapper_admission_and_exact_depth() {
    let mut base_work = builder::workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, &mut base_work).unwrap();
    let pinned = constants(&base);
    let count = base.type_count();
    for constant in CASES {
        let ladder = ladder_definitions(constant, pinned.terminal(constant), count);
        let added_bytes = builder::with_added_types(&ladder, None);
        if constant.target == Wrapped::Prefix && matches!(constant.form, Form::Named | Form::Tuple)
        {
            check_compact_prefix(&added_bytes, count);
        }
        let original = pinned.wrapped(constant.target);
        let bytes = rewired(&added_bytes, &original, constant, count);
        let mut work = builder::workspace(&bytes);
        let opened = Metadata::init(&bytes, &mut work);
        if constant.expect == Expect::Rejected {
            assert_eq!(opened, Err(builder::MALFORMED), "{constant:?}");
            continue;
        }
        let metadata = opened.unwrap();
        assert_eq!(metadata.ss58_prefix(), base.ss58_prefix());
        assert_eq!(metadata.spec_name(), base.spec_name());
        assert_eq!(metadata.spec_version(), base.spec_version());
        assert_eq!(metadata.transaction_version(), base.transaction_version());
    }
}
