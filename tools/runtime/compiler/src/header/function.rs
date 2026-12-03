//! The function declarations of the C target and the final section of the header.
use crate::header::layout::Struct;

/// How a C function takes one parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Passing {
    /// An array parameter.
    Array {
        /// The macro of its extent.
        extent: String,
    },
    /// A pointer to constant data.
    Constant,
    /// A pointer to mutable data.
    Mutable,
    /// By value.
    Value,
}

/// One parameter of a C function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    /// The C type.
    pub type_name: String,
    /// The C name.
    pub name: &'static str,
    /// How it is passed.
    pub passing: Passing,
}

impl Parameter {
    /// Returns `type_name name`, passed by value.
    pub(crate) fn value(type_name: &str, name: &'static str) -> Self {
        Self { type_name: String::from(type_name), name, passing: Passing::Value }
    }

    /// Returns `type_name *name`.
    pub(crate) fn pointer(type_name: &str, name: &'static str) -> Self {
        Self { type_name: String::from(type_name), name, passing: Passing::Mutable }
    }

    /// Returns `const type_name *name`.
    pub(crate) fn constant(type_name: &str, name: &'static str) -> Self {
        Self { type_name: String::from(type_name), name, passing: Passing::Constant }
    }
}

/// One C function declaration; each returns `BittensorMetalStatus`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    /// The C name.
    pub name: String,
    /// The parameters.
    pub parameters: Vec<Parameter>,
    /// The upstream operation or path it was derived from.
    pub source: String,
}

/// One declaration of the header's final section, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declaration {
    /// A function.
    Function(Function),
    /// A struct, boxed as it is three times the size of a function.
    Struct(Box<Struct>),
}

const _: () = assert!(size_of::<Parameter>() == 64, "a name, a passing and a type name");
const _: () = assert!(size_of::<Declaration>() == 72, "a function, or a boxed struct");
