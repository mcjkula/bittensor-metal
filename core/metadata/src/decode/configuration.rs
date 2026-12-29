//! The runtime version and SS58 prefix, read from the `System` pallet's constants.
//!
//! These are the only names the core reads before an exact-runtime interface exists.

use bittensor_scale::primitive;

use crate::decode::DecodeError;
use crate::decode::pallet::Constant;
use crate::decode::resolve::TypeTables;
use crate::depth::Depth;
use crate::registry::wire::{self, ViewError};
use crate::registry::{Primitive, TypeDef, TypeId};
use crate::value::walk;

/// The pallet whose constants hold the runtime version and SS58 prefix.
pub(crate) const SYSTEM_PALLET: &[u8] = b"System";

/// The constant that holds the runtime version.
pub(crate) const VERSION_CONSTANT: &[u8] = b"Version";

/// The constant that holds the SS58 prefix.
pub(crate) const SS58_PREFIX_CONSTANT: &[u8] = b"SS58Prefix";

/// The runtime version field that names the runtime.
const SPEC_NAME: &[u8] = b"spec_name";

/// The runtime version field that versions the runtime.
const SPEC_VERSION: &[u8] = b"spec_version";

/// The runtime version field that versions the transaction format.
const TRANSACTION_VERSION: &[u8] = b"transaction_version";

/// The runtime's name and versions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RuntimeVersion<'bytes> {
    /// The runtime's name.
    pub spec_name: &'bytes [u8],
    /// The runtime's version.
    pub spec_version: u32,
    /// The transaction format version.
    pub transaction_version: u32,
}

/// The runtime version and the SS58 prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RuntimeConfiguration<'bytes> {
    /// The runtime's name and versions.
    pub version: RuntimeVersion<'bytes>,
    /// The SS58 address prefix.
    pub ss58_prefix: u16,
}

/// Decodes the runtime version and SS58 prefix from their constants, each consumed whole.
pub(crate) fn decode<'bytes>(
    types: &TypeTables<'_>,
    version: &Constant<'bytes>,
    ss58_prefix: &Constant<'bytes>,
) -> Result<RuntimeConfiguration<'bytes>, DecodeError> {
    let (decoded, rest) = decode_runtime_version(types, version.ty, version.value, Depth::ROOT)?;
    if !rest.is_empty() {
        return Err(DecodeError::Malformed);
    }
    let (prefix, after_prefix) = decode_integer::<u16>(
        types,
        ss58_prefix.ty,
        ss58_prefix.value,
        Primitive::U16,
        Depth::ROOT,
    )?;
    if !after_prefix.is_empty() {
        return Err(DecodeError::Malformed);
    }
    Ok(RuntimeConfiguration { version: decoded, ss58_prefix: prefix })
}

/// Follows `ty` through composites of one unnamed field, returning the definition reached and
/// the budget left there.
fn unwrap_unnamed<'tables>(
    types: &TypeTables<'tables>,
    ty: TypeId,
    depth: Depth,
) -> Result<(TypeDef<'tables>, Depth), DecodeError> {
    let mut current_ty = ty;
    let mut current_depth = depth;
    // Bound: each pass descends one level, so the depth budget ends the loop.
    loop {
        let Ok(definition) = types.resolve_definition(current_ty) else {
            return Err(DecodeError::Malformed);
        };
        if let TypeDef::Composite(fields) = definition
            && fields.len() == 1
        {
            let Some(Ok(field)) = fields.iter().next() else { return Err(DecodeError::Malformed) };
            if field.name.is_none() {
                current_ty = field.ty;
                current_depth = descend(current_depth)?;
                continue;
            }
        }
        return Ok((definition, current_depth));
    }
}

/// Decodes a runtime version: a composite holding `spec_name`, `spec_version` and
/// `transaction_version` once each among other named fields, which are skipped.
fn decode_runtime_version<'input>(
    types: &TypeTables<'_>,
    ty: TypeId,
    input: &'input [u8],
    depth: Depth,
) -> Result<(RuntimeVersion<'input>, &'input [u8]), DecodeError> {
    let (definition, current_depth) = unwrap_unnamed(types, ty, depth)?;
    let TypeDef::Composite(fields) = definition else { return Err(DecodeError::Malformed) };
    let mut spec_name = None;
    let mut spec_version = None;
    let mut transaction_version = None;
    let mut rest = input;
    for field in &fields {
        let field = field.map_err(viewed)?;
        let Some(name) = field.name else { return Err(DecodeError::Malformed) };
        let below = descend(current_depth)?;
        match name {
            SPEC_NAME => {
                if spec_name.is_some() {
                    return Err(DecodeError::Malformed);
                }
                let (value, after) = decode_string(types, field.ty, rest, below)?;
                spec_name = Some(value);
                rest = after;
            }
            SPEC_VERSION | TRANSACTION_VERSION => {
                let slot =
                    if name == SPEC_VERSION { &mut spec_version } else { &mut transaction_version };
                if slot.is_some() {
                    return Err(DecodeError::Malformed);
                }
                let (value, after) =
                    decode_integer::<u32>(types, field.ty, rest, Primitive::U32, below)?;
                *slot = Some(value);
                rest = after;
            }
            _ => {
                let Ok((_, after)) = walk::decode_at_depth(types, field.ty, rest, below) else {
                    return Err(DecodeError::Malformed);
                };
                rest = after;
            }
        }
    }
    let Some(spec_name) = spec_name else { return Err(DecodeError::Malformed) };
    let Some(spec_version) = spec_version else { return Err(DecodeError::Malformed) };
    let Some(transaction_version) = transaction_version else {
        return Err(DecodeError::Malformed);
    };
    Ok((RuntimeVersion { spec_name, spec_version, transaction_version }, rest))
}

/// Decodes a string held by `ty`, possibly through unnamed newtypes.
fn decode_string<'input>(
    types: &TypeTables<'_>,
    ty: TypeId,
    input: &'input [u8],
    depth: Depth,
) -> Result<(&'input [u8], &'input [u8]), DecodeError> {
    let (definition, _) = unwrap_unnamed(types, ty, depth)?;
    if definition != TypeDef::Primitive(Primitive::Str) {
        return Err(DecodeError::Malformed);
    }
    wire::text(input).map_err(viewed)
}

/// Decodes an integer of the primitive `expected` held by `ty`, possibly through unnamed
/// newtypes.
fn decode_integer<'input, T: primitive::Primitive>(
    types: &TypeTables<'_>,
    ty: TypeId,
    input: &'input [u8],
    expected: Primitive,
    depth: Depth,
) -> Result<(T, &'input [u8]), DecodeError> {
    let (definition, _) = unwrap_unnamed(types, ty, depth)?;
    if definition != TypeDef::Primitive(expected) {
        return Err(DecodeError::Malformed);
    }
    primitive::decode::<T>(input).map_err(rejected)
}

/// Descends one level of the budget.
fn descend(depth: Depth) -> Result<Depth, DecodeError> {
    depth.descend().map_err(rejected)
}

/// Maps a malformed view to malformed metadata.
const fn viewed(_: ViewError) -> DecodeError {
    DecodeError::Malformed
}

/// Maps a rejected value or an exhausted budget to malformed metadata.
fn rejected<T>(_: T) -> DecodeError {
    DecodeError::Malformed
}
