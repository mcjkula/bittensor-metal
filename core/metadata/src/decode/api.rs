//! Runtime APIs, the outer enum types and custom values.

use crate::decode::header::Version;
use crate::decode::pallet::{self, MethodParam};
use crate::decode::{self, DecodeError, Scope};
use crate::registry::sequence::{Counted, Element};
use crate::registry::{TypeId, wire};

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One runtime API: its name and its methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeApi<'bytes> {
    /// Name of the API.
    pub name: &'bytes [u8],
    /// The methods.
    pub methods: Counted<'bytes, RuntimeApiMethod<'bytes>>,
}

impl<'bytes> RuntimeApi<'bytes> {
    /// Returns the result type of `method_name` on runtime API `api_name` without staging
    /// [`RuntimeApi`] or [`RuntimeApiMethod`] on the stack.
    pub(crate) fn output_type_by_name(
        input: &'bytes [u8],
        scope: Scope,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<Option<TypeId>, DecodeError> {
        let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
        for _ in 0..count {
            let (name, after_name) = wire::text(rest).map_err(decode::malformed)?;
            if name == api_name {
                return find_method_output_type(after_name, scope, method_name);
            }
            let (_, after_methods) = skip_methods(after_name, scope)?;
            rest = skip_api_tail(after_methods, scope)?;
        }
        Ok(None)
    }

    /// Returns the runtime API named `name` among the counted APIs at the front of `input`, if
    /// there is one.
    pub(crate) fn by_name(
        input: &'bytes [u8],
        scope: Scope,
        name: &[u8],
    ) -> Result<Option<Self>, DecodeError> {
        let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
        for _ in 0..count {
            let (api_name, after_name) = wire::text(rest).map_err(decode::malformed)?;
            if api_name == name {
                let (methods, after_methods) = skip_methods(after_name, scope)?;
                let _ = skip_api_tail(after_methods, scope)?;
                return Ok(Some(Self { name: api_name, methods }));
            }
            let (_, after_methods) = skip_methods(after_name, scope)?;
            rest = skip_api_tail(after_methods, scope)?;
        }
        Ok(None)
    }

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Returns the method named `name`, if the API has one.
    pub fn method_by_name(
        &self,
        name: &[u8],
    ) -> Result<Option<RuntimeApiMethod<'bytes>>, DecodeError> {
        let scope = self.methods.context();
        let mut rest = self.methods.bytes();
        for _ in 0..self.methods.len() {
            let (method_name, after_name) = wire::text(rest).map_err(decode::malformed)?;
            if method_name == name {
                let (params, after_params) = skip_params(after_name, scope.type_count)?;
                let (output_ty, after_output) =
                    wire::type_id(after_params, scope.type_count).map_err(decode::malformed)?;
                let after_docs = wire::skip_strings(after_output).map_err(decode::malformed)?;
                let _ = pallet::skip_item_deprecation(after_docs, scope.version)?;
                return Ok(Some(RuntimeApiMethod { name: method_name, params, output_ty }));
            }
            let (_, after_params) = skip_params(after_name, scope.type_count)?;
            let (_, after_output) =
                wire::type_id(after_params, scope.type_count).map_err(decode::malformed)?;
            let after_docs = wire::skip_strings(after_output).map_err(decode::malformed)?;
            rest = pallet::skip_item_deprecation(after_docs, scope.version)?;
        }
        Ok(None)
    }
}

/// Finds `method_name` in the counted runtime API methods at `input` in one pass without staging
/// [`RuntimeApiMethod`].
fn find_method_output_type(
    input: &[u8],
    scope: Scope,
    method_name: &[u8],
) -> Result<Option<TypeId>, DecodeError> {
    let (count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    for _ in 0..count {
        let (name, after_name) = wire::text(rest).map_err(decode::malformed)?;
        let (_, after_params) = skip_params(after_name, scope.type_count)?;
        let (output_ty, after_output) =
            wire::type_id(after_params, scope.type_count).map_err(decode::malformed)?;
        let after_docs = wire::skip_strings(after_output).map_err(decode::malformed)?;
        let after_method = pallet::skip_item_deprecation(after_docs, scope.version)?;
        if name == method_name {
            return Ok(Some(output_ty));
        }
        rest = after_method;
    }
    Ok(None)
}

/// Validates and skips the counted runtime API methods at `input` without staging
/// [`RuntimeApiMethod`] structs on the stack.
fn skip_methods(
    input: &[u8],
    scope: Scope,
) -> Result<(Counted<'_, RuntimeApiMethod<'_>>, &[u8]), DecodeError> {
    let (count, start) = wire::length(input).map_err(decode::malformed)?;
    let mut rest = start;
    for _ in 0..count {
        let (_, after_name) = wire::text(rest).map_err(decode::malformed)?;
        let (_, after_params) = skip_params(after_name, scope.type_count)?;
        let (_, after_output) =
            wire::type_id(after_params, scope.type_count).map_err(decode::malformed)?;
        let after_docs = wire::skip_strings(after_output).map_err(decode::malformed)?;
        rest = pallet::skip_item_deprecation(after_docs, scope.version)?;
    }
    let slice = start.get(..wire::consumed(start, rest)).ok_or(DecodeError::Malformed)?;
    Ok((Counted::from_parts(count, slice, scope), rest))
}

/// Validates and skips the counted method parameters at `input` without staging [`MethodParam`].
fn skip_params(
    input: &[u8],
    type_count: u32,
) -> Result<(Counted<'_, MethodParam<'_>>, &[u8]), DecodeError> {
    let (count, start) = wire::length(input).map_err(decode::malformed)?;
    let mut rest = start;
    for _ in 0..count {
        let (_, after_name) = wire::text(rest).map_err(decode::malformed)?;
        let (_, after_ty) = wire::type_id(after_name, type_count).map_err(decode::malformed)?;
        rest = after_ty;
    }
    let slice = start.get(..wire::consumed(start, rest)).ok_or(DecodeError::Malformed)?;
    Ok((Counted::from_parts(count, slice, type_count), rest))
}

/// Validates and skips the docs, version and deprecation tail of a runtime API.
pub(crate) fn skip_api_tail(input: &[u8], scope: Scope) -> Result<&[u8], DecodeError> {
    let rest = wire::skip_strings(input).map_err(decode::malformed)?;
    match scope.version {
        Version::V15 => Ok(rest),
        Version::V16 => {
            let (_, rest) = wire::compact_u32(rest).map_err(decode::malformed)?;
            pallet::skip_item_deprecation(rest, Version::V16)
        }
    }
}

/// Skips the docs, version and deprecation tail of a runtime API during pass 2 without
/// re-validating UTF-8 already checked in pass 1.
pub(crate) fn skip_api_tail_unchecked(input: &[u8], scope: Scope) -> Result<&[u8], DecodeError> {
    let rest = wire::skip_strings_unchecked(input).map_err(decode::malformed)?;
    match scope.version {
        Version::V15 => Ok(rest),
        Version::V16 => {
            let (_, rest) = wire::compact_u32(rest).map_err(decode::malformed)?;
            pallet::skip_item_deprecation_unchecked(rest, Version::V16)
        }
    }
}

impl<'bytes> Element<'bytes> for RuntimeApi<'bytes> {
    type Context = Scope;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: Scope) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (name, rest) = wire::text(input).map_err(decode::malformed)?;
        let (methods, rest) = Counted::decode(rest, context)?;
        let rest = wire::skip_strings(rest).map_err(decode::malformed)?;
        let rest = match context.version {
            Version::V15 => rest,
            Version::V16 => {
                let (_, rest) = wire::compact_u32(rest).map_err(decode::malformed)?;
                pallet::skip_item_deprecation(rest, Version::V16)?
            }
        };
        Ok((RuntimeApi { name, methods }, rest))
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// One method of a runtime API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeApiMethod<'bytes> {
    /// Name of the method.
    pub name: &'bytes [u8],
    /// The parameters.
    pub params: Counted<'bytes, MethodParam<'bytes>>,
    /// Type of the result.
    pub output_ty: TypeId,
}

impl<'bytes> Element<'bytes> for RuntimeApiMethod<'bytes> {
    type Context = Scope;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: Scope) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (name, rest) = wire::text(input).map_err(decode::malformed)?;
        let (params, rest) = Counted::decode(rest, context.type_count)?;
        let (output_ty, rest) =
            wire::type_id(rest, context.type_count).map_err(decode::malformed)?;
        let rest = wire::skip_strings(rest).map_err(decode::malformed)?;
        let rest = pallet::skip_item_deprecation(rest, context.version)?;
        Ok((RuntimeApiMethod { name, params, output_ty }, rest))
    }
}

/// The outer enum types of the runtime: frame-metadata's `OuterEnums`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OuterEnums {
    /// Type of the runtime call.
    pub call: TypeId,
    /// Type of the runtime event.
    pub event: TypeId,
    /// Type of the runtime error.
    pub error: TypeId,
}

/// One custom value: its key, its type and its encoded value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomValueMetadata<'bytes> {
    /// Key of the value.
    pub key: &'bytes [u8],
    /// Type of the value.
    pub ty: TypeId,
    /// The encoded value.
    pub value: &'bytes [u8],
}

impl<'bytes> Element<'bytes> for CustomValueMetadata<'bytes> {
    type Context = u32;
    type Error = DecodeError;
    const MALFORMED: DecodeError = DecodeError::Malformed;

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    fn decode(input: &'bytes [u8], context: u32) -> Result<(Self, &'bytes [u8]), DecodeError> {
        let (key, rest) = wire::text(input).map_err(decode::malformed)?;
        let (ty, rest) = wire::type_id(rest, context).map_err(decode::malformed)?;
        let (value, rest) = wire::bytes(rest).map_err(decode::malformed)?;
        Ok((CustomValueMetadata { key, ty, value }, rest))
    }
}

// laws: unverified -- derived Debug and PartialEq format or compare borrowed slices
/// What follows the extrinsic metadata: the runtime APIs, the outer enum types and the custom
/// values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeItems<'bytes> {
    /// The runtime APIs, in declaration order.
    pub apis: Counted<'bytes, RuntimeApi<'bytes>>,
    /// The outer enum types.
    pub outer: OuterEnums,
    /// The custom values, in declaration order.
    pub custom: Counted<'bytes, CustomValueMetadata<'bytes>>,
}

/// Decodes the runtime APIs, the outer enum types and the custom values at the front of `input`.
pub(crate) fn decode_runtime_items(
    input: &[u8],
    scope: Scope,
) -> Result<RuntimeItems<'_>, DecodeError> {
    let (apis, rest) = Counted::<RuntimeApi<'_>>::decode(input, scope)?;
    let (outer, rest) = decode_outer_enums(rest, scope.type_count)?;
    let (custom, _) = Counted::<CustomValueMetadata<'_>>::decode(rest, scope.type_count)?;
    Ok(RuntimeItems { apis, outer, custom })
}

/// Decodes the outer enum types.
pub(crate) fn decode_outer_enums(
    input: &[u8],
    type_count: u32,
) -> Result<(OuterEnums, &[u8]), DecodeError> {
    let (call, rest) = wire::type_id(input, type_count).map_err(decode::malformed)?;
    let (event, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    let (error, rest) = wire::type_id(rest, type_count).map_err(decode::malformed)?;
    Ok((OuterEnums { call, event, error }, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_api(encoded: &[u8], version: Version) {
        let scope = Scope { version, type_count: 1 };
        let (apis, rest) = Counted::<RuntimeApi<'_>>::decode(encoded, scope).unwrap();
        assert_eq!(rest, &[]);
        let mut items = apis.iter();
        let runtime_api = items.next().unwrap().unwrap();
        assert_eq!(runtime_api.name, b"A");
        let mut methods = runtime_api.methods.iter();
        let copied = methods.clone();
        let method = methods.next().unwrap().unwrap();
        assert_eq!(method.name, b"M");
        assert_eq!(method.name.as_ptr(), encoded[5..].as_ptr());
        assert_eq!(method.params.len(), 0);
        assert_eq!(method.output_ty, TypeId::new(0));
        assert_eq!(copied.clone().next(), Some(Ok(method)));
        assert_eq!(methods.next(), None);
        assert_eq!(items.next(), None);
        assert_eq!(runtime_api.method_by_name(b"M"), Ok(Some(method)));
        assert_eq!(runtime_api.method_by_name(b"N"), Ok(None));
        for length in 0..encoded.len() {
            assert_eq!(
                Counted::<RuntimeApi<'_>>::decode(&encoded[..length], scope),
                Err(DecodeError::Malformed)
            );
        }
    }

    #[test]
    fn v15_and_v16_runtime_api_metadata_retain_their_source_layout() {
        assert_api(&[4, 4, b'A', 4, 4, b'M', 0, 0, 0, 0], Version::V15);
        assert_api(&[4, 4, b'A', 4, 4, b'M', 0, 0, 0, 1, 0, 28, 1], Version::V16);
    }

    #[test]
    fn custom_metadata_values_accept_arbitrary_scale_bytes() {
        let encoded = [4_u8, 4, b'k', 0, 4, 0xFF];
        let (custom, rest) = Counted::<CustomValueMetadata<'_>>::decode(&encoded, 1).unwrap();
        assert_eq!(rest, &[]);
        let value = custom.iter().next().unwrap().unwrap();
        assert_eq!(value, CustomValueMetadata { key: b"k", ty: TypeId::new(0), value: &[0xFF] });
    }

    #[test]
    fn outer_enums_require_three_registered_types() {
        let (outer, rest) = decode_outer_enums(&[0, 4, 8, 9], 3).unwrap();
        assert_eq!(rest, &[9]);
        assert_eq!(outer.error, TypeId::new(2));
        assert_eq!(decode_outer_enums(&[0, 4, 12], 3), Err(DecodeError::Malformed));
        assert_eq!(decode_outer_enums(&[0, 4], 3), Err(DecodeError::Malformed));
    }
}
