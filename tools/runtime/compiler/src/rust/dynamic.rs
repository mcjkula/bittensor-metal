//! The inputs of dynamic size.
//!
//! The operations with variable inputs, and the structs of the header inputs they reach,
//! each lowered into one native type of the interface and its
//! `#[repr(C)]` twin of the C package.
extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use metadata::decode::pallet::StorageHasher;
use metadata::depth::Depth;

use crate::model;
use crate::rust::layout::Element;
use crate::rust::naming::ItemPath;
use crate::rust::source::Package;
use crate::rust::{self, RenderError, storage};

pub mod export;
pub mod lowering;
pub mod native;

/// The bytes of a pointer on a 32-bit target.
pub const NARROW_POINTER: u32 = 4;

/// The bytes of a pointer on a 64-bit target.
pub const WIDE_POINTER: u32 = 8;

/// The bytes of a Metadata V16 view function's query ID.
const QUERY_ID_BYTES: usize = 32;

/// How one field of a header input encodes, and what holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Form {
    /// A scalar or a fixed layout, encoded as it is.
    Fixed(Element),
    /// A scalar or a fixed layout that holds one unsigned integer, encoded as its compact.
    Compact {
        /// The scalar or the layout.
        element: Element,
        /// The field accesses from the layout to its integer, each with its leading `.`.
        access: String,
    },
    /// An array of scalars or fixed layouts.
    Array {
        /// The scalar or the layout.
        element: Element,
        /// The number of elements.
        len: u32,
    },
    /// A SCALE string, held as borrowed UTF-8.
    Utf8,
    /// A sequence of fixed or compact elements, held as a slice.
    Elements(Box<Self>),
    /// A sequence of dynamic items, held as the items an encoder reads one at a time.
    Items(Box<Self>),
    /// Substrate's Era, represented in C by an index and the mortal payload byte.
    Era,
    /// A struct of fields, by its index in [`Dynamic::composites`].
    Composite(usize),
}

const _: () = assert!(size_of::<Form>() == 40, "an element with its access, or a box");

/// How one field encodes: its form, or the `Option` of its form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Encoding {
    /// The form itself.
    Value(Form),
    /// An `Option` of the form, held as an `Option`.
    Optional(Form),
}

const _: () = assert!(size_of::<Encoding>() == 48, "a form and whether it is optional");

/// One field of a dynamic struct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The Rust name.
    pub name: String,
    /// The upstream name.
    pub source: String,
    /// The upstream type.
    pub ty: String,
    /// How it encodes.
    pub encoding: Encoding,
}

const _: () = assert!(size_of::<Member>() == 120, "three names and an encoding");

/// One struct of a dynamic header input, and the native type that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composite {
    /// Where both types are declared, each in its package.
    pub path: ItemPath,
    /// The C struct the twin mirrors.
    pub c_name: String,
    /// What the struct holds, for its doc comment.
    pub source: String,
    /// The fields, in C order; none for an enum.
    pub members: Vec<Member>,
    /// The variants, for an enum.
    pub variants: Option<Vec<Variant>>,
    /// The C size and alignment where a pointer is 4 bytes, then where it is 8.
    pub layout: [(u32, u32); 2],
}

const _: () =
    assert!(size_of::<Composite>() == 160, "a place, two names, members, variants and layouts");

/// One variant of an enum of a header input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// The Rust name.
    pub name: String,
    /// The upstream name.
    pub source: String,
    /// The index that encodes it.
    pub index: u8,
    /// The member of the C union that holds its fields, when it carries data.
    pub alternative: Option<String>,
    /// The fields that carry data, in C order.
    pub members: Vec<Member>,
    /// The C size and alignment of its fields where a pointer is 4 bytes, then where it is 8.
    pub layout: [(u32, u32); 2],
}

const _: () = assert!(
    size_of::<Variant>() == 120,
    "two names, an index, an alternative, members and layouts"
);

/// The operation that encodes an input, with the bytes before its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputKind {
    /// A call prefixed with its pallet and call indices.
    Call([u8; 2]),
    /// A runtime API method with a bare SCALE input.
    RuntimeApi,
    /// The largest encodings of the explicit and implicit extension values, in that order.
    Extension([u32; 2]),
    /// A view function prefixed with its metadata query ID.
    ViewFunction([u8; QUERY_ID_BYTES]),
    /// A single-part storage key whose hasher keeps the encoded part.
    Storage {
        /// The hashed pallet and entry names.
        prefix: [u8; model::STORAGE_PREFIX_BYTES],
        /// The hasher of the part.
        hasher: StorageHasher,
    },
}

impl InputKind {
    /// Returns the Rust name of the input.
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::Call(_) => "Arguments",
            Self::Storage { prefix: _, hasher: _ } => "Key",
            Self::Extension(_) | Self::RuntimeApi | Self::ViewFunction(_) => "Input",
        }
    }

    /// Returns the parameter name of the C input.
    pub const fn parameter(&self) -> &'static str {
        match self {
            Self::Call(_) => "arguments",
            Self::Storage { prefix: _, hasher: _ } => "key",
            Self::Extension(_) | Self::RuntimeApi | Self::ViewFunction(_) => "inputs",
        }
    }
}

/// Where the encoding of an operation's input is lowered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputRoot {
    /// A native input and its C twin, by index in [`Dynamic::composites`].
    Composite(usize),
    /// Arguments visited by the checked call walker, by index in the model's operations.
    CheckedCall(usize),
    /// Runtime API or view parameters visited by the checked traversal.
    CheckedInput(usize),
}

/// One operation whose inputs are lowered through a dynamic encoder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputOperation {
    /// The module of the operation, below each package root.
    pub module: Vec<String>,
    /// The upstream name, for doc comments.
    pub source: String,
    /// The upstream namespace, for doc comments.
    pub namespace: String,
    /// The C export that encodes it.
    pub c_function: String,
    /// The operation and its wire prefix.
    pub kind: InputKind,
    /// The encoding of its input.
    pub root: InputRoot,
}

const _: () = assert!(
    size_of::<InputOperation>() == 152,
    "a module, three names, the operation kind and the root index"
);

/// Names the checked C arguments for the pallet and call selected by `indices`.
pub(crate) fn checked_call_name(indices: [u8; 2]) -> String {
    let [pallet, call] = indices;
    format!("call_{pallet}_{call}")
}

/// Names the checked C input of a runtime API method or view function.
pub(crate) fn checked_input_name(index: usize) -> String {
    format!("input_{index}")
}

impl InputOperation {
    /// Documents a runtime API, view function or storage entry and its namespace.
    pub fn document(&self, package: &mut Package) -> Result<(), RenderError> {
        let (family_doc, namespace, operation) = match &self.kind {
            InputKind::Storage { prefix: _, hasher: _ } => {
                storage::describe(package, &self.module, &self.namespace)?;
                package.module(&self.module)?.doc = format!("The storage entry `{}`.", self.source);
                return Ok(());
            }
            InputKind::Call(_) => return Ok(()),
            InputKind::Extension(_) => {
                package.module(&self.module)?.doc =
                    format!("The transaction extension `{}`.", self.source);
                return Ok(());
            }
            InputKind::RuntimeApi => {
                ("The runtime API methods, by API.", "runtime API", "runtime API method")
            }
            InputKind::ViewFunction(_) => {
                ("The view functions, by pallet.", "pallet", "view function")
            }
        };
        let family = self.module.get(..1).ok_or(RenderError::Malformed)?;
        package.module(family)?.doc = String::from(family_doc);
        let group = self.module.get(..2).ok_or(RenderError::Malformed)?;
        package.module(group)?.doc = format!("The {namespace} `{}`.", self.namespace);
        package.module(&self.module)?.doc = format!("The {operation} `{}`.", self.source);
        Ok(())
    }
}

/// The dynamic inputs of the target this renderer renders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dynamic {
    /// The upstream operation of each module a type is placed in.
    pub placed: BTreeMap<Vec<String>, String>,
    /// The structs, each after the structs it holds.
    pub composites: Vec<Composite>,
    /// The operations, in order of their root composite indices.
    pub operations: Vec<InputOperation>,
}

impl Dynamic {
    /// Returns the composite at `index`.
    pub fn composite(&self, index: usize) -> Result<&Composite, RenderError> {
        self.composites.get(index).ok_or(RenderError::Malformed)
    }

    /// Whether the runtime has an extension encoder that takes input from the caller.
    pub(crate) fn has_extensions(&self) -> bool {
        self.operations.iter().any(|operation| matches!(operation.kind, InputKind::Extension(_)))
    }

    /// Whether the lowered inputs include a Substrate Era.
    pub(crate) fn uses_era(&self) -> bool {
        self.composites.iter().any(|composite| {
            composite.all_members().iter().any(|member| *member.encoding.form() == Form::Era)
        })
    }

    /// Returns the indices of the fixed layouts the composites hold.
    pub fn layouts(&self) -> Result<Vec<usize>, RenderError> {
        let mut writer = BTreeSet::new();
        for composite in &self.composites {
            for member in composite.all_members() {
                held_layouts(member.encoding.form(), &mut writer, Depth::ROOT)?;
            }
        }
        Ok(writer.into_iter().collect())
    }
}

impl Encoding {
    /// Returns its form, whether it is optional or not.
    pub const fn form(&self) -> &Form {
        match self {
            Self::Value(form) | Self::Optional(form) => form,
        }
    }
}

impl Composite {
    /// Returns its members and those of its variants.
    pub fn all_members(&self) -> Vec<&Member> {
        let mut writer: Vec<&Member> = self.members.iter().collect();
        for variant in self.variants.iter().flatten() {
            writer.extend(&variant.members);
        }
        writer
    }
}

/// Adds the fixed layouts `encoding` holds, `depth` below a member, to `writer`.
fn held_layouts(
    encoding: &Form,
    writer: &mut BTreeSet<usize>,
    depth: Depth,
) -> Result<(), RenderError> {
    match encoding {
        Form::Fixed(Element::Layout(index))
        | Form::Array { element: Element::Layout(index), len: _ }
        | Form::Compact { element: Element::Layout(index), access: _ } => {
            let _: bool = writer.insert(*index);
        }
        Form::Elements(inner) | Form::Items(inner) => {
            held_layouts(inner, writer, depth.descend().map_err(rust::too_deep)?)?;
        }
        Form::Fixed(Element::Scalar(_))
        | Form::Array { element: Element::Scalar(_), len: _ }
        | Form::Compact { element: Element::Scalar(_), access: _ }
        | Form::Utf8
        | Form::Composite(_)
        | Form::Era => {}
    }
    Ok(())
}
