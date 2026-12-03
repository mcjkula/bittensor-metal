//! The C target model: the declarations of the generated header, lowered from one model, with
//! their upstream sources kept for collision reports.

use metadata::registry::TypeId;

use crate::growth::GrowError;
use crate::header::collision::CollisionError;
use crate::header::function::Declaration;
use crate::header::layout::{Field, Struct};
use crate::header::spelling::{Lowering, Prior};
use crate::model::{Identity, Model};
use crate::names::{NameError, RuntimeName, RustNameError};

pub mod collision;
mod declarations;
mod dynamic;
mod fixed;
pub mod function;
mod input;
pub mod layout;
pub mod render;
mod share;
mod spelling;
#[cfg(test)]
mod tests;
mod view;

/// Most declarations of one list of the target.
pub const MAX_DECLARATIONS: usize = 1 << 20;

/// Most fields of one declaration, and most parameters of one function.
pub const MAX_FIELDS: usize = 1 << 16;

/// Number of signature schemes of the extrinsic: ed25519, sr25519 and ECDSA.
pub const SIGNATURE_SCHEMES: usize = 3;

/// Reasons a model is not lowered to the C target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LowerError {
    /// The names are not checked; the inner error says why.
    Collision(CollisionError),
    /// Two declarations take one C name; [`collision::find`] names them.
    DuplicateName,
    /// Two types take one generated C type name.
    DuplicateType {
        /// The type that took the name first.
        first: TypeId,
        /// The type that took it second.
        second: TypeId,
    },
    /// A collection of the target did not grow; the inner error says why.
    Growth(GrowError),
    /// The model holds a definition the C target has no form for.
    Malformed,
    /// A name is not derived; the inner error says why.
    Name(NameError),
    /// Fields nest deeper than the metadata allows types to.
    NestingTooDeep,
    /// Type naming failed; the inner error says why.
    RustName(Box<RustNameError>),
    /// An encoded size or an array length does not fit its integer.
    SizeOverflow,
}

/// The encoder of an operation's input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    /// The function.
    pub function: String,
    /// The struct of its arguments.
    pub ty: String,
    /// The fields of that struct.
    pub fields: Vec<Field>,
}

/// The decoder of an operation's output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// The function.
    pub function: String,
    /// The type it decodes into.
    pub ty: String,
}

/// The C names of one operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationNames {
    /// The encoder, for an operation with an input.
    pub input: Option<Input>,
    /// The decoder, for an operation with an output.
    pub output: Option<Output>,
    /// `namespace.operation`.
    pub source: String,
}

/// One integer macro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Integer {
    /// The macro name.
    pub name: String,
    /// The value.
    pub value: usize,
    /// The upstream operation or variant it was derived from.
    pub source: String,
}

/// The names of the runtime's extrinsic declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extrinsic {
    /// The struct of the transaction extensions' inputs.
    pub extensions_type: String,
    /// The function that opens an extrinsic cursor.
    pub cursor_function: String,
    /// The function that advances it.
    pub cursor_next_function: String,
    /// The cursor struct.
    pub cursor_type: String,
    /// The encoders of a signed extrinsic, one per signature scheme.
    pub encode_functions: [String; SIGNATURE_SCHEMES],
    /// The encoders of a signed extrinsic carrying `MultiAddress::Raw`, when declared.
    pub raw_address_encode_functions: Option<[String; SIGNATURE_SCHEMES]>,
    /// The signers, one per signature scheme.
    pub sign_functions: [String; SIGNATURE_SCHEMES],
}

/// The C declarations of one runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target<'metadata> {
    /// The names the runtime's declarations start with.
    pub runtime_name: RuntimeName,
    /// The runtime identity.
    pub identity: Identity<'metadata>,
    /// The extrinsic declarations.
    pub extrinsic: Extrinsic,
    /// The model index of the outer call.
    pub outer_call_type_index: u32,
    /// The names of each operation, in model order.
    pub operations: Vec<OperationNames>,
    /// The integer macros.
    pub integers: Vec<Integer>,
    /// The structs of fixed size.
    pub fixed_types: Vec<Struct>,
    /// The input structs of dynamic size.
    pub dynamic_types: Vec<Struct>,
    /// The decoded views.
    pub view_types: Vec<Struct>,
    /// The functions and the structs they introduce.
    pub declarations: Vec<Declaration>,
}

/// Returns the C target of `model`, every name of it checked against every other.
pub fn lower<'metadata>(model: &Model<'metadata>) -> Result<Target<'metadata>, LowerError> {
    let target = lower_target(model)?;
    if collision::find(model, &target).map_err(LowerError::Collision)?.is_some() {
        return Err(LowerError::DuplicateName);
    }
    Ok(target)
}

/// Returns the C target of `model` before its names are checked.
pub fn lower_target<'metadata>(model: &Model<'metadata>) -> Result<Target<'metadata>, LowerError> {
    let runtime_name =
        RuntimeName::derive(model.identity.runtime_name).map_err(LowerError::Name)?;
    let type_names = spelling::derive_type_names(model)?;
    let lowering = Lowering {
        runtime_name: &runtime_name,
        model,
        type_names: &type_names,
        prior: Prior::EMPTY,
    };
    let extrinsic = declarations::extrinsic(&lowering)?;
    let mut dynamic_types = input::types(&lowering)?;
    let mut operations = declarations::operation_names(&lowering, &mut dynamic_types)?;
    share::isolated_inputs(model, &mut dynamic_types, &mut operations)?;
    let fixed_types = fixed::types(&lowering, &operations)?;
    let reserved = spelling::reserved_path_names(&lowering)?;
    let view_lowering = Lowering {
        runtime_name: &runtime_name,
        model,
        type_names: &type_names,
        prior: Prior { fixed: &fixed_types, dynamic: &dynamic_types, reserved: &reserved },
    };
    let view_types = dynamic::view_types(&view_lowering, &mut operations)?;
    let declarations = declarations::final_section(
        &lowering,
        &extrinsic,
        &operations,
        &dynamic_types,
        &view_types,
    )?;
    let integers = declarations::integers(&lowering, &dynamic_types, &view_types)?;
    let outer_call_type_index = model.type_index(model.outer_call).ok_or(LowerError::Malformed)?;
    Ok(Target {
        runtime_name,
        identity: model.identity,
        extrinsic,
        outer_call_type_index,
        operations,
        integers,
        fixed_types,
        dynamic_types,
        view_types,
        declarations,
    })
}

const _: () = assert!(size_of::<OperationNames>() == 144, "the names of one operation");
const _: () = assert!(size_of::<Integer>() == 56, "a macro name, a value and a source");
