//! Operation lowering, function declaration generation, and integer macro collection for the C
//! header.

extern crate alloc;

use alloc::collections::BTreeSet;

use bittensor_metadata::registry::{TypeDef, TypeId};

use crate::header::function::{Declaration, Function, Parameter, Passing};
use crate::header::layout::{Alias, Field, FieldType, Struct};
use crate::header::lowering::{
    self, Carrier, ExtensionInputMode, Lowerer, OperationPlan, ParamField, StorageKeyPassing,
};
use crate::header::naming::{Role, SpelledOperation};
use crate::header::{
    self, Extrinsic, Input, Integer, LowerError, OperationNames, Output, builtins,
};
use crate::model::Model;
use crate::model::operation::{
    self, CallIndex, ImplicitVersion, Operation, OperationDefinition, SignedTags,
};
use crate::names::{self, Case, FieldName, RuntimeName};
use crate::{cast, growth};

/// Bytes of a call's pallet and call indices.
const CALL_INDEX_BYTES: usize = 2;

/// Byte size of the generated runtime extrinsic cursor (`BT_ALIGN(8) uint8_t storage[48];`).
pub(crate) const EXTRINSIC_CURSOR_BYTES: u32 = 48;

/// One signature scheme of the extrinsic: the names its encoder and signer take.
#[derive(Debug, Clone, Copy)]
struct Scheme {
    /// Scheme spelling inside function names.
    name: &'static str,
    /// Base `include/bittensor.h` signature carrier.
    signature: &'static str,
    /// Base `include/bittensor.h` secret carrier.
    secret: &'static str,
    /// Signer secret parameter name.
    secret_name: &'static str,
    /// Optional base `include/bittensor.h` signing entropy carrier.
    entropy: Option<&'static str>,
    /// Upstream source name for collision reporting.
    sign_source: &'static str,
}

/// The three signature schemes supported by Substrate extrinsics.
const SCHEMES: [Scheme; header::SIGNATURE_SCHEMES] = [
    Scheme {
        name: "ed25519",
        signature: "BtEd25519Signature",
        secret: "BtEd25519Seed",
        secret_name: "seed",
        entropy: None,
        sign_source: "extrinsic.ed25519.sign",
    },
    Scheme {
        name: "sr25519",
        signature: "BtSr25519Signature",
        secret: "BtSr25519Keypair",
        secret_name: "keypair",
        entropy: Some("BtSr25519SigningEntropy"),
        sign_source: "extrinsic.sr25519.sign",
    },
    Scheme {
        name: "ecdsa",
        signature: "BtEcdsaSignature",
        secret: "BtEcdsaPrivateKey",
        secret_name: "private_key",
        entropy: None,
        sign_source: "extrinsic.ecdsa.sign",
    },
];

/// Derives the extrinsic struct and function names for `runtime_name`.
pub(crate) fn extrinsic_names(model: &Model<'_>, runtime_name: &RuntimeName) -> Extrinsic {
    let fn_prefix = &runtime_name.fn_prefix;
    let ty_prefix = &runtime_name.type_prefix;
    let has_raw = model.operations.iter().any(|operation| {
        matches!(
            operation.definition,
            OperationDefinition::Extrinsic {
                tags: SignedTags { raw_address: Some(_), address: _, signatures: _ },
                supported_versions: _,
                parameters: _,
            }
        )
    });
    let encode_functions =
        SCHEMES.map(|scheme| format!("{fn_prefix}extrinsic_{}_encode", scheme.name));
    let sign_functions = SCHEMES.map(|scheme| format!("{fn_prefix}extrinsic_{}_sign", scheme.name));
    let raw_address_encode_functions = if has_raw {
        Some(
            SCHEMES
                .map(|scheme| format!("{fn_prefix}extrinsic_{}_raw_address_encode", scheme.name)),
        )
    } else {
        None
    };
    Extrinsic {
        extensions_type: format!("{ty_prefix}TransactionExtensions"),
        cursor_function: format!("{fn_prefix}extrinsic_decode"),
        cursor_next_function: format!("{fn_prefix}extrinsic_cursor_next"),
        cursor_type: format!("{ty_prefix}ExtrinsicCursor"),
        encode_functions,
        raw_address_encode_functions,
        sign_functions,
    }
}

/// Lowers every operation in `model` into `lowerer`, plus `TransactionExtensions` and
/// `ExtrinsicCursor`.
pub(crate) fn lower_all(
    lowerer: &mut Lowerer<'_, '_>,
    extrinsic: &Extrinsic,
) -> Result<(), LowerError> {
    let count = lowerer.model.operations.len();
    lowerer.op_plans = Vec::with_capacity(count);
    lowerer.op_names = Vec::with_capacity(count);
    let mut ext_fields = Vec::new();
    for index in 0..count {
        let operation = lowerer.model.operations.get(index).ok_or(LowerError::Malformed)?;
        let spelled = lowerer.spelled_ops.get(index).ok_or(LowerError::Malformed)?.clone();
        let source = format!(
            "{}.{}",
            lowering::ascii_text(operation.name.namespace),
            lowering::ascii_text(operation.name.operation)
        );
        let (plan, names) = lower_one(lowerer, index, operation, &spelled, &source)?;
        if let OperationPlan::Extension {
            ext_field_name,
            input_mode,
            encode_fn: _,
            explicit_ty: _,
            implicit_ty: _,
            implicit_version: _,
            operation_index: _,
        } = &plan
            && let Some(field) = extension_aggregate_field(ext_field_name, input_mode, operation)
        {
            growth::push(&mut ext_fields, field, header::MAX_FIELDS).map_err(LowerError::Growth)?;
        }
        lowerer.op_plans.push(plan);
        lowerer.op_names.push(names);
    }
    let extensions_struct = Struct {
        name: extrinsic.extensions_type.clone(),
        fields: ext_fields,
        source: String::from("extrinsic.transaction_extensions"),
        type_id: None,
        type_index: None,
        view: None,
        is_input: true,
    };
    lowering::insert_struct(lowerer, extensions_struct)?;
    let cursor_struct = Struct {
        name: extrinsic.cursor_type.clone(),
        fields: vec![Field {
            name: String::from("storage"),
            ty: FieldType::AlignedStorage(EXTRINSIC_CURSOR_BYTES),
            array_len: None,
            source: None,
        }],
        source: String::from("extrinsic.cursor"),
        type_id: None,
        type_index: None,
        view: None,
        is_input: false,
    };
    lowering::insert_struct(lowerer, cursor_struct)
}

/// Lowers one model operation into its [`OperationPlan`] and public [`OperationNames`].
fn lower_one(
    lowerer: &mut Lowerer<'_, '_>,
    index: usize,
    operation: &Operation<'_>,
    spelled: &SpelledOperation,
    source: &str,
) -> Result<(OperationPlan, OperationNames), LowerError> {
    match &operation.definition {
        OperationDefinition::Call { indices, parameters } => {
            lower_call(lowerer, *indices, parameters, spelled, source)
        }
        OperationDefinition::Storage { parameters, output, prefix, hashers } => {
            lower_storage(lowerer, parameters, *output, prefix, hashers, spelled, source)
        }
        OperationDefinition::Constant { output, value: _ } => {
            lower_embedded(lowerer, index, *output, spelled, source, EmbeddedKind::Constant)
        }
        OperationDefinition::CustomValue { output, value: _ } => {
            lower_embedded(lowerer, index, *output, spelled, source, EmbeddedKind::CustomValue)
        }
        OperationDefinition::Event { output } => {
            lower_decode_only(lowerer, *output, spelled, source, DecodeKind::Event)
        }
        OperationDefinition::PalletError { output } => {
            lower_decode_only(lowerer, *output, spelled, source, DecodeKind::PalletError)
        }
        OperationDefinition::RuntimeApi { parameters, output } => {
            lower_query(lowerer, index, parameters, *output, spelled, source, QueryKind::RuntimeApi)
        }
        OperationDefinition::ViewFunction { parameters, output, query_id: _ } => lower_query(
            lowerer,
            index,
            parameters,
            *output,
            spelled,
            source,
            QueryKind::ViewFunction,
        ),
        OperationDefinition::Extension { parameters, implicit_version } => lower_extension(
            lowerer,
            index,
            operation,
            parameters,
            *implicit_version,
            spelled,
            source,
        ),
        OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ } => Ok((
            OperationPlan::Extrinsic { operation_index: index },
            OperationNames { input: None, output: None, source: String::from(source) },
        )),
    }
}

/// Distinguishes constant vs custom value embedded decoders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EmbeddedKind {
    /// Pallet constant.
    Constant,
    /// Metadata custom value.
    CustomValue,
}

/// Distinguishes event vs pallet error decode-only operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecodeKind {
    /// Pallet event.
    Event,
    /// Pallet error.
    PalletError,
}

/// Distinguishes runtime API vs view function operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QueryKind {
    /// Runtime API method.
    RuntimeApi,
    /// Pallet view function.
    ViewFunction,
}

/// Lowers one pallet call operation.
fn lower_call(
    lowerer: &mut Lowerer<'_, '_>,
    indices: CallIndex,
    parameters: &[operation::Parameter<'_>],
    spelled: &SpelledOperation,
    source: &str,
) -> Result<(OperationPlan, OperationNames), LowerError> {
    let encode_fn = spelled.encode_fn.clone().ok_or(LowerError::Malformed)?;
    let args_name = spelled.input_struct.clone().ok_or(LowerError::Malformed)?;
    let (fields, param_fields) = lower_param_fields(lowerer, parameters)?;
    let args_struct = if fields.is_empty() {
        None
    } else {
        lowering::insert_struct(
            lowerer,
            Struct {
                name: args_name.clone(),
                fields: fields.clone(),
                source: String::from(source),
                type_id: None,
                type_index: None,
                view: None,
                is_input: true,
            },
        )?;
        Some(args_name.clone())
    };
    let fixed_size = call_fixed_size(lowerer.model, parameters)?;
    let plan = OperationPlan::Call {
        indices,
        encode_fn: encode_fn.clone(),
        args_struct,
        args_fields: param_fields,
        fixed_size,
    };
    let names = OperationNames {
        input: Some(Input { function: encode_fn, ty: args_name, fields }),
        output: None,
        source: String::from(source),
    };
    Ok((plan, names))
}

/// Lowers one storage entry operation.
fn lower_storage(
    lowerer: &mut Lowerer<'_, '_>,
    parameters: &[operation::Parameter<'_>],
    output: TypeId,
    prefix: &[u8; crate::model::STORAGE_PREFIX_BYTES],
    hashers: &[bittensor_metadata::decode::pallet::StorageHasher],
    spelled: &SpelledOperation,
    source: &str,
) -> Result<(OperationPlan, OperationNames), LowerError> {
    let encode_fn = spelled.encode_fn.clone().ok_or(LowerError::Malformed)?;
    let decode_fn = spelled.decode_fn.clone().ok_or(LowerError::Malformed)?;
    let key_struct_name = spelled.input_struct.clone().ok_or(LowerError::Malformed)?;
    let key_params: Vec<TypeId> = parameters.iter().map(|param| param.ty).collect();
    let (fields, param_fields) = lower_param_fields(lowerer, parameters)?;
    let (key_passing, input_ty) = if param_fields.is_empty() {
        (StorageKeyPassing::Empty, key_struct_name)
    } else if param_fields.len() == 1
        && let Some(sole) = param_fields.first()
        && let Some(c_type) = direct_storage_key_type(lowerer, sole.ty)?
    {
        (StorageKeyPassing::Direct { ty: sole.ty, c_type: c_type.clone() }, c_type)
    } else {
        lowering::insert_struct(
            lowerer,
            Struct {
                name: key_struct_name.clone(),
                fields: fields.clone(),
                source: String::from(source),
                type_id: None,
                type_index: None,
                view: None,
                is_input: true,
            },
        )?;
        (
            StorageKeyPassing::Struct { name: key_struct_name.clone(), fields: param_fields },
            key_struct_name,
        )
    };
    let output_c_type = lowerer.ensure_standalone_c_name(output, Role::View)?;
    let plan = OperationPlan::Storage {
        prefix: *prefix,
        hashers: Vec::from(hashers),
        key_params,
        key_passing,
        encode_fn: encode_fn.clone(),
        decode_fn: decode_fn.clone(),
        output_ty: output,
        output_c_type: output_c_type.clone(),
    };
    let names = OperationNames {
        input: Some(Input { function: encode_fn, ty: input_ty, fields }),
        output: Some(Output { function: decode_fn, ty: unwrap_c_name(output_c_type) }),
        source: String::from(source),
    };
    Ok((plan, names))
}

/// Unwraps an optional C output type name into a `String` (`""` for unit outputs).
fn unwrap_c_name(name: Option<String>) -> String {
    match name {
        Some(text) => text,
        None => String::new(),
    }
}

/// Returns the direct C type name for a single non-array storage key, or `None` if it needs a
/// wrapper struct.
fn direct_storage_key_type(
    lowerer: &mut Lowerer<'_, '_>,
    ty: TypeId,
) -> Result<Option<String>, LowerError> {
    let carrier = lowerer.ensure_type(ty, Role::Input)?;
    match carrier {
        Carrier::Array { elem: _, len: _ } | Carrier::Unit => Ok(None),
        Carrier::Scalar(_)
        | Carrier::Slice
        | Carrier::Builtin(_)
        | Carrier::Wide(_)
        | Carrier::UnitEnum(_)
        | Carrier::Struct(_)
        | Carrier::Pointer(_) => {
            Ok(Some(String::from(carrier.c_type_name().ok_or(LowerError::Malformed)?)))
        }
    }
}

/// Lowers a constant or custom value embedded decoder.
fn lower_embedded(
    lowerer: &mut Lowerer<'_, '_>,
    index: usize,
    output: TypeId,
    spelled: &SpelledOperation,
    source: &str,
    kind: EmbeddedKind,
) -> Result<(OperationPlan, OperationNames), LowerError> {
    let decode_fn = spelled.decode_fn.clone().ok_or(LowerError::Malformed)?;
    let output_c_type = lowerer.ensure_standalone_c_name(output, Role::View)?;
    let plan = match kind {
        EmbeddedKind::Constant => OperationPlan::Constant {
            decode_fn: decode_fn.clone(),
            output_ty: output,
            output_c_type: output_c_type.clone(),
            operation_index: index,
        },
        EmbeddedKind::CustomValue => OperationPlan::CustomValue {
            decode_fn: decode_fn.clone(),
            output_ty: output,
            output_c_type: output_c_type.clone(),
            operation_index: index,
        },
    };
    let names = OperationNames {
        input: None,
        output: Some(Output { function: decode_fn, ty: unwrap_c_name(output_c_type) }),
        source: String::from(source),
    };
    Ok((plan, names))
}

/// Lowers an event or pallet error decoder.
fn lower_decode_only(
    lowerer: &mut Lowerer<'_, '_>,
    output: TypeId,
    spelled: &SpelledOperation,
    source: &str,
    kind: DecodeKind,
) -> Result<(OperationPlan, OperationNames), LowerError> {
    let decode_fn = spelled.decode_fn.clone().ok_or(LowerError::Malformed)?;
    let output_c_type = lowerer.ensure_standalone_c_name(output, Role::View)?;
    let plan = match kind {
        DecodeKind::Event => OperationPlan::Event {
            decode_fn: decode_fn.clone(),
            output_ty: output,
            output_c_type: output_c_type.clone(),
        },
        DecodeKind::PalletError => OperationPlan::PalletError {
            decode_fn: decode_fn.clone(),
            output_ty: output,
            output_c_type: output_c_type.clone(),
        },
    };
    let names = OperationNames {
        input: None,
        output: Some(Output { function: decode_fn, ty: unwrap_c_name(output_c_type) }),
        source: String::from(source),
    };
    Ok((plan, names))
}

/// Lowers a runtime API method or pallet view function.
fn lower_query(
    lowerer: &mut Lowerer<'_, '_>,
    index: usize,
    parameters: &[operation::Parameter<'_>],
    output: TypeId,
    spelled: &SpelledOperation,
    source: &str,
    kind: QueryKind,
) -> Result<(OperationPlan, OperationNames), LowerError> {
    let encode_fn = spelled.encode_fn.clone().ok_or(LowerError::Malformed)?;
    let decode_fn = spelled.decode_fn.clone().ok_or(LowerError::Malformed)?;
    let input_name = spelled.input_struct.clone().ok_or(LowerError::Malformed)?;
    let (fields, param_fields) = lower_param_fields(lowerer, parameters)?;
    let input_struct = if fields.is_empty() {
        None
    } else {
        lowering::insert_struct(
            lowerer,
            Struct {
                name: input_name.clone(),
                fields: fields.clone(),
                source: String::from(source),
                type_id: None,
                type_index: None,
                view: None,
                is_input: true,
            },
        )?;
        Some(input_name.clone())
    };
    let output_c_type = lowerer.ensure_standalone_c_name(output, Role::View)?;
    let plan = match kind {
        QueryKind::RuntimeApi => OperationPlan::RuntimeApi {
            encode_fn: encode_fn.clone(),
            input_struct,
            input_fields: param_fields,
            decode_fn: decode_fn.clone(),
            output_ty: output,
            output_c_type: output_c_type.clone(),
        },
        QueryKind::ViewFunction => OperationPlan::ViewFunction {
            encode_fn: encode_fn.clone(),
            input_struct,
            input_fields: param_fields,
            decode_fn: decode_fn.clone(),
            output_ty: output,
            output_c_type: output_c_type.clone(),
            operation_index: index,
        },
    };
    let names = OperationNames {
        input: Some(Input { function: encode_fn, ty: input_name, fields }),
        output: Some(Output { function: decode_fn, ty: unwrap_c_name(output_c_type) }),
        source: String::from(source),
    };
    Ok((plan, names))
}

/// Lowers one transaction extension, unwrapping single-field explicit wrapper structs.
fn lower_extension(
    lowerer: &mut Lowerer<'_, '_>,
    index: usize,
    operation: &Operation<'_>,
    parameters: &[operation::Parameter<'_>],
    implicit_version: Option<ImplicitVersion>,
    spelled: &SpelledOperation,
    source: &str,
) -> Result<(OperationPlan, OperationNames), LowerError> {
    let [explicit_param, implicit_param] = parameters else {
        return Err(LowerError::Malformed);
    };
    let encode_fn = spelled.encode_fn.clone().ok_or(LowerError::Malformed)?;
    let input_name = spelled.input_struct.clone().ok_or(LowerError::Malformed)?;
    let ext_field_name =
        names::c_field_identifier(operation.name.operation).map_err(LowerError::Name)?;
    let explicit_carries =
        lowerer.model.type_carries_data(explicit_param.ty).map_err(|_err| LowerError::Malformed)?;
    let implicit_carries = implicit_version.is_none()
        && lowerer
            .model
            .type_carries_data(implicit_param.ty)
            .map_err(|_err| LowerError::Malformed)?;
    let ExtensionInputParts { mode: input_mode, ty: input_ty, fields } =
        match (explicit_carries, implicit_carries) {
            (false, false) => ExtensionInputParts {
                mode: ExtensionInputMode::Empty,
                ty: input_name,
                fields: Vec::new(),
            },
            (true, false) => lower_ext_direct_explicit(lowerer, explicit_param.ty)?,
            (false, true) => lower_ext_direct_implicit(lowerer, implicit_param.ty)?,
            (true, true) => {
                lower_ext_pair(lowerer, explicit_param.ty, implicit_param.ty, input_name, source)?
            }
        };
    let plan = OperationPlan::Extension {
        encode_fn: encode_fn.clone(),
        ext_field_name,
        input_mode,
        explicit_ty: explicit_param.ty,
        implicit_ty: implicit_param.ty,
        implicit_version,
        operation_index: index,
    };
    let names = OperationNames {
        input: Some(Input { function: encode_fn, ty: input_ty, fields }),
        output: None,
        source: String::from(source),
    };
    Ok((plan, names))
}

/// Lowered input shape of one transaction extension.
struct ExtensionInputParts {
    /// How caller extension values are passed.
    mode: ExtensionInputMode,
    /// C input type name.
    ty: String,
    /// Fields of the extension input.
    fields: Vec<Field>,
}

/// Lowers an extension carrying only an explicit value.
fn lower_ext_direct_explicit(
    lowerer: &mut Lowerer<'_, '_>,
    explicit_ty: TypeId,
) -> Result<ExtensionInputParts, LowerError> {
    let unwrapped = builtins::unwrap_extension_explicit(lowerer.model, explicit_ty)?;
    let c_type = lowerer
        .ensure_standalone_c_name(unwrapped.ty, Role::Input)?
        .ok_or(LowerError::Malformed)?;
    let (ty, array_len) =
        lowerer.ensure_standalone_carrier(unwrapped.ty, Role::Input)?.to_field_type()?;
    let field = Field { name: String::from("value"), ty, array_len, source: None };
    Ok(ExtensionInputParts {
        mode: ExtensionInputMode::DirectExplicit {
            ty: unwrapped.ty,
            c_type: c_type.clone(),
            edges: unwrapped.edges,
        },
        ty: c_type,
        fields: vec![field],
    })
}

/// Lowers an extension carrying only an implicit value.
fn lower_ext_direct_implicit(
    lowerer: &mut Lowerer<'_, '_>,
    implicit_ty: TypeId,
) -> Result<ExtensionInputParts, LowerError> {
    let c_type =
        lowerer.ensure_standalone_c_name(implicit_ty, Role::Input)?.ok_or(LowerError::Malformed)?;
    let (ty, array_len) =
        lowerer.ensure_standalone_carrier(implicit_ty, Role::Input)?.to_field_type()?;
    let field = Field { name: String::from("implicit"), ty, array_len, source: None };
    Ok(ExtensionInputParts {
        mode: ExtensionInputMode::DirectImplicit { ty: implicit_ty, c_type: c_type.clone() },
        ty: c_type,
        fields: vec![field],
    })
}

/// Lowers an extension carrying both explicit and implicit values in one flat struct.
fn lower_ext_pair(
    lowerer: &mut Lowerer<'_, '_>,
    explicit_ty: TypeId,
    implicit_ty: TypeId,
    input_name: String,
    source: &str,
) -> Result<ExtensionInputParts, LowerError> {
    let unwrapped = builtins::unwrap_extension_explicit(lowerer.model, explicit_ty)?;
    let explicit_field = match unwrapped.field_name {
        Some(bytes) => names::c_field_identifier(bytes).map_err(LowerError::Name)?,
        None => String::from("value"),
    };
    let implicit_field = String::from("implicit");
    let exp_carrier = lowerer.ensure_field_carrier(unwrapped.ty, Role::Input)?;
    let (exp_ty, exp_len) = exp_carrier.to_field_type()?;
    let imp_carrier = lowerer.ensure_field_carrier(implicit_ty, Role::Input)?;
    let (imp_ty, imp_len) = imp_carrier.to_field_type()?;
    let pair_fields = vec![
        Field {
            name: explicit_field.clone(),
            ty: exp_ty,
            array_len: exp_len,
            source: unwrapped.field_name.map(lowering::ascii_text),
        },
        Field {
            name: implicit_field.clone(),
            ty: imp_ty,
            array_len: imp_len,
            source: Some(String::from("implicit")),
        },
    ];
    lowering::insert_struct(
        lowerer,
        Struct {
            name: input_name.clone(),
            fields: pair_fields.clone(),
            source: String::from(source),
            type_id: None,
            type_index: None,
            view: None,
            is_input: true,
        },
    )?;
    Ok(ExtensionInputParts {
        mode: ExtensionInputMode::Pair {
            struct_name: input_name.clone(),
            explicit_field,
            explicit_ty: unwrapped.ty,
            explicit_edges: unwrapped.edges,
            implicit_field,
            implicit_ty,
        },
        ty: input_name,
        fields: pair_fields,
    })
}

/// Builds the field inside `Bt<Stem>TransactionExtensions` for one data-carrying extension.
fn extension_aggregate_field(
    field_name: &str,
    mode: &ExtensionInputMode,
    operation: &Operation<'_>,
) -> Option<Field> {
    let type_name = match mode {
        ExtensionInputMode::Empty => return None,
        ExtensionInputMode::DirectExplicit { c_type, ty: _, edges: _ }
        | ExtensionInputMode::DirectImplicit { c_type, ty: _ } => c_type.clone(),
        ExtensionInputMode::Pair {
            struct_name,
            explicit_field: _,
            explicit_ty: _,
            explicit_edges: _,
            implicit_field: _,
            implicit_ty: _,
        } => struct_name.clone(),
    };
    Some(Field {
        name: String::from(field_name),
        ty: FieldType::Named(type_name),
        array_len: None,
        source: Some(lowering::ascii_text(operation.name.operation)),
    })
}

/// Lowers data-carrying operation parameters into C struct fields and `ParamField` descriptors.
fn lower_param_fields(
    lowerer: &mut Lowerer<'_, '_>,
    parameters: &[operation::Parameter<'_>],
) -> Result<(Vec<Field>, Vec<ParamField>), LowerError> {
    let total_count = parameters.len();
    let mut carried = Vec::new();
    for (orig_pos, param) in parameters.iter().enumerate() {
        if let Some(bytes) = param.name {
            let _: String = names::c_field_identifier(bytes).map_err(LowerError::Name)?;
        }
        if lowerer.model.type_carries_data(param.ty).map_err(|_err| LowerError::Malformed)? {
            carried.push((orig_pos, *param));
        }
    }
    let count = carried.len();
    let mut fields = growth::with_room(count, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    let mut params = growth::with_room(count, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    for (orig_pos, param) in carried {
        let carrier = lowerer.ensure_field_carrier(param.ty, Role::Input)?;
        let (ty, array_len) = carrier.to_field_type()?;
        let c_name = match param.name {
            Some(bytes) => names::c_field_identifier(bytes).map_err(LowerError::Name)?,
            None => format!("{}", FieldName::new(None, total_count, orig_pos)),
        };
        let source = param.name.map(lowering::ascii_text);
        growth::push(
            &mut fields,
            Field { name: c_name.clone(), ty, array_len, source },
            header::MAX_FIELDS,
        )
        .map_err(LowerError::Growth)?;
        growth::push(&mut params, ParamField { name: c_name, ty: param.ty }, header::MAX_FIELDS)
            .map_err(LowerError::Growth)?;
    }
    Ok((fields, params))
}

/// Appends every C function declaration (cursors, operations, extrinsics) to `output`.
pub(crate) fn append_functions(
    lowerer: &Lowerer<'_, '_>,
    extrinsic: &Extrinsic,
    outer_call_c_type: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    for cursor in &lowerer.cursors {
        let mut params = vec![Parameter::pointer(&cursor.cursor_name, "cursor")];
        if let Some(item_ty) = &cursor.item_c_type {
            params.push(Parameter::pointer(item_ty, "out_item"));
        }
        params.push(Parameter::pointer("BtBool", "out_has_item"));
        push_fn(&cursor.next_function, params, &cursor.cursor_name, output)?;
    }
    // reason: `op_plans`, `op_names`, and `spelled_ops` have one entry per operation.
    for ((plan, names), spelled) in
        lowerer.op_plans.iter().zip(&lowerer.op_names).zip(lowerer.spelled_ops)
    {
        append_operation_functions(plan, &names.source, spelled, output)?;
    }
    append_extrinsic_functions(extrinsic, outer_call_c_type, output)
}

/// Appends an embedded constant or custom-value decoder declaration.
fn append_embedded_fn(
    decode_fn: &str,
    output_c_type: Option<&str>,
    source: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let mut params = Vec::new();
    if let Some(out_ty) = output_c_type {
        params.push(Parameter::pointer(out_ty, "out_value"));
    }
    push_fn(decode_fn, params, source, output)
}

/// Appends the function declaration(s) of one [`OperationPlan`].
fn append_operation_functions(
    plan: &OperationPlan,
    source: &str,
    spelled: &SpelledOperation,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    match plan {
        OperationPlan::Call { encode_fn, args_struct, fixed_size, indices: _, args_fields: _ } => {
            append_call_fn(encode_fn, args_struct.as_deref(), *fixed_size, spelled, source, output)
        }
        OperationPlan::Storage {
            key_passing,
            encode_fn,
            decode_fn,
            output_c_type,
            prefix: _,
            hashers: _,
            key_params: _,
            output_ty: _,
        } => append_storage_fns(
            encode_fn,
            decode_fn,
            key_passing,
            output_c_type.as_deref(),
            source,
            output,
        ),
        OperationPlan::Constant { decode_fn, output_c_type, output_ty: _, operation_index: _ }
        | OperationPlan::CustomValue {
            decode_fn,
            output_c_type,
            output_ty: _,
            operation_index: _,
        } => append_embedded_fn(decode_fn, output_c_type.as_deref(), source, output),
        OperationPlan::Event { decode_fn, output_c_type, output_ty: _ }
        | OperationPlan::PalletError { decode_fn, output_c_type, output_ty: _ } => {
            append_external_decode_fn(decode_fn, output_c_type.as_deref(), source, output)
        }
        OperationPlan::RuntimeApi {
            encode_fn,
            input_struct,
            decode_fn,
            output_c_type,
            input_fields: _,
            output_ty: _,
        }
        | OperationPlan::ViewFunction {
            encode_fn,
            input_struct,
            decode_fn,
            output_c_type,
            input_fields: _,
            output_ty: _,
            operation_index: _,
        } => append_query_fns(
            encode_fn,
            decode_fn,
            input_struct.as_deref(),
            output_c_type.as_deref(),
            source,
            output,
        ),
        OperationPlan::Extension {
            encode_fn,
            input_mode,
            ext_field_name: _,
            explicit_ty: _,
            implicit_ty: _,
            implicit_version: _,
            operation_index: _,
        } => append_extension_fn(encode_fn, input_mode, source, output),
        OperationPlan::Extrinsic { operation_index: _ } => Ok(()),
    }
}

/// Appends a storage key encoder and value decoder pair.
fn append_storage_fns(
    encode_fn: &str,
    decode_fn: &str,
    key_passing: &StorageKeyPassing,
    output_c_type: Option<&str>,
    source: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let mut enc_params = Vec::new();
    match key_passing {
        StorageKeyPassing::Empty => {}
        StorageKeyPassing::Direct { c_type, ty: _ } => {
            enc_params.push(Parameter::constant(c_type, "key"));
        }
        StorageKeyPassing::Struct { name, fields: _ } => {
            enc_params.push(Parameter::constant(name, "key"));
        }
    }
    enc_params.push(Parameter::value("BtMutSlice", "out"));
    enc_params.push(Parameter::pointer("size_t", "out_written"));
    push_fn(encode_fn, enc_params, source, output)?;
    append_external_decode_fn(decode_fn, output_c_type, source, output)
}

/// Appends a runtime API or view function encoder and decoder pair.
fn append_query_fns(
    encode_fn: &str,
    decode_fn: &str,
    input_struct: Option<&str>,
    output_c_type: Option<&str>,
    source: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let mut enc_params = Vec::new();
    if let Some(input_ty) = input_struct {
        enc_params.push(Parameter::constant(input_ty, "input"));
    }
    enc_params.push(Parameter::value("BtMutSlice", "out"));
    enc_params.push(Parameter::pointer("size_t", "out_written"));
    push_fn(encode_fn, enc_params, source, output)?;
    append_external_decode_fn(decode_fn, output_c_type, source, output)
}

/// Appends one pallet call encoder declaration.
fn append_call_fn(
    encode_fn: &str,
    args_struct: Option<&str>,
    fixed_size: Option<usize>,
    spelled: &SpelledOperation,
    source: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let mut params = Vec::new();
    if let Some(args) = args_struct {
        params.push(Parameter::constant(args, "args"));
    }
    if fixed_size.is_some() {
        let base = spelled.call_macro_base.as_deref().ok_or(LowerError::Malformed)?;
        params.push(Parameter {
            type_name: String::from("uint8_t"),
            name: "out",
            passing: Passing::Array { extent: format!("{base}_BYTES") },
        });
    } else {
        params.push(Parameter::value("BtMutSlice", "out"));
        params.push(Parameter::pointer("size_t", "out_written"));
    }
    push_fn(encode_fn, params, source, output)
}

/// Appends one external `encoded: BtSlice` decoder declaration.
fn append_external_decode_fn(
    decode_fn: &str,
    output_c_type: Option<&str>,
    source: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let mut params = vec![Parameter::value("BtSlice", "encoded")];
    if let Some(out_ty) = output_c_type {
        params.push(Parameter::pointer(out_ty, "out_value"));
    }
    push_fn(decode_fn, params, source, output)
}

/// Appends one transaction extension encoder declaration.
fn append_extension_fn(
    encode_fn: &str,
    input_mode: &ExtensionInputMode,
    source: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let mut params = Vec::new();
    match input_mode {
        ExtensionInputMode::Empty => {}
        ExtensionInputMode::DirectExplicit { c_type, ty: _, edges: _ }
        | ExtensionInputMode::DirectImplicit { c_type, ty: _ } => {
            params.push(Parameter::constant(c_type, "input"));
        }
        ExtensionInputMode::Pair {
            struct_name,
            explicit_field: _,
            explicit_ty: _,
            explicit_edges: _,
            implicit_field: _,
            implicit_ty: _,
        } => params.push(Parameter::constant(struct_name, "input")),
    }
    params.push(Parameter::value("BtMutSlice", "value_out"));
    params.push(Parameter::pointer("size_t", "value_written"));
    params.push(Parameter::value("BtMutSlice", "implicit_out"));
    params.push(Parameter::pointer("size_t", "implicit_written"));
    push_fn(encode_fn, params, source, output)
}

/// Appends the extrinsic cursor and signature-scheme encoder/signer functions.
fn append_extrinsic_functions(
    extrinsic: &Extrinsic,
    call_name: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let cursor = &extrinsic.cursor_type;
    let extensions = &extrinsic.extensions_type;
    push_fn(
        &extrinsic.cursor_function,
        vec![Parameter::value("BtSlice", "encoded"), Parameter::pointer(cursor, "out_cursor")],
        "extrinsic",
        output,
    )?;
    push_fn(
        &extrinsic.cursor_next_function,
        vec![
            Parameter::pointer(cursor, "cursor"),
            Parameter::pointer("BtExtrinsicPart", "out_part"),
            Parameter::pointer("BtBool", "out_has_value"),
        ],
        "extrinsic.cursor.next",
        output,
    )?;
    // reason: one encoder per scheme, both of `SIGNATURE_SCHEMES` elements.
    for (function, scheme) in extrinsic.encode_functions.iter().zip(SCHEMES) {
        push_fn(
            function,
            vec![
                Parameter::constant(extensions, "extensions"),
                Parameter::constant("BtAccountId32", "account_id"),
                Parameter::constant(scheme.signature, "signature"),
                Parameter::constant(call_name, "call"),
                Parameter::value("BtMutSlice", "out"),
                Parameter::pointer("size_t", "out_written"),
            ],
            "extrinsic",
            output,
        )?;
    }
    // reason: one signer per scheme, both of `SIGNATURE_SCHEMES` elements.
    for (function, scheme) in extrinsic.sign_functions.iter().zip(SCHEMES) {
        let mut params = vec![
            Parameter::constant(extensions, "extensions"),
            Parameter::constant(call_name, "call"),
            Parameter::constant(scheme.secret, scheme.secret_name),
        ];
        if let Some(entropy) = scheme.entropy {
            params.push(Parameter::constant(entropy, "entropy"));
        }
        params.push(Parameter::value("BtMutSlice", "out"));
        params.push(Parameter::pointer("size_t", "out_written"));
        push_fn(function, params, scheme.sign_source, output)?;
    }
    if let Some(raw_functions) = &extrinsic.raw_address_encode_functions {
        // reason: one raw-address encoder per scheme, both of `SIGNATURE_SCHEMES` elements.
        for (function, scheme) in raw_functions.iter().zip(SCHEMES) {
            push_fn(
                function,
                vec![
                    Parameter::constant(extensions, "extensions"),
                    Parameter::value("BtSlice", "raw_address"),
                    Parameter::constant(scheme.signature, "signature"),
                    Parameter::constant(call_name, "call"),
                    Parameter::value("BtMutSlice", "out"),
                    Parameter::pointer("size_t", "out_written"),
                ],
                "extrinsic.raw_address",
                output,
            )?;
        }
    }
    Ok(())
}

/// Collects call encoded-size macros and enum variant discriminant macros.
pub(crate) fn collect_integers(
    model: &Model<'_>,
    runtime_name: &RuntimeName,
    spelled_ops: &[SpelledOperation],
    aliases: &[Alias],
    structs: &[Struct],
) -> Result<Vec<Integer>, LowerError> {
    let mut integers = Vec::new();
    // reason: `spelled_ops` holds one entry per operation of `model`.
    for (operation, spelled) in model.operations.iter().zip(spelled_ops) {
        let OperationDefinition::Call { indices: _, parameters } = &operation.definition else {
            continue;
        };
        let base = spelled.call_macro_base.as_deref().ok_or(LowerError::Malformed)?;
        let source = format!(
            "{}.{}",
            lowering::ascii_text(operation.name.namespace),
            lowering::ascii_text(operation.name.operation)
        );
        if let Some(fixed) = call_fixed_size(model, parameters)? {
            push_integer(format!("{base}_BYTES"), fixed, source, &mut integers)?;
        } else if let Some(maximum) = call_max_size(model, parameters)? {
            push_integer(format!("{base}_MAX_BYTES"), maximum, source, &mut integers)?;
        }
    }
    let mut emitted_variants: BTreeSet<TypeId> = BTreeSet::new();
    for alias in aliases {
        if let Some(id) = alias.type_id {
            emit_variant_macros(
                model,
                runtime_name,
                id,
                &alias.name,
                &alias.source,
                &mut emitted_variants,
                &mut integers,
            )?;
        }
    }
    for declaration in structs {
        if let Some(id) = declaration.type_id
            && declaration.fields.first().is_some_and(|field| field.name == "kind")
        {
            emit_variant_macros(
                model,
                runtime_name,
                id,
                &declaration.name,
                &declaration.source,
                &mut emitted_variants,
                &mut integers,
            )?;
        }
    }
    Ok(integers)
}

/// Emits `#define BT_<STEM>_<TYPE_UPPER>_<VARIANT_UPPER> <index>u` for a variant type `id`.
fn emit_variant_macros(
    model: &Model<'_>,
    runtime_name: &RuntimeName,
    id: TypeId,
    c_type_name: &str,
    source: &str,
    emitted: &mut BTreeSet<TypeId>,
    output: &mut Vec<Integer>,
) -> Result<(), LowerError> {
    let canonical = model.canonical_id(id);
    if !emitted.insert(canonical) {
        return Ok(());
    }
    let ty = model.type_by_id(canonical).ok_or(LowerError::Malformed)?;
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(()) };
    if builtins::match_option(model, canonical).is_some()
        || builtins::match_builtin(model, canonical).is_some()
    {
        return Ok(());
    }
    let tail = c_type_name.strip_prefix(&runtime_name.type_prefix).unwrap_or(c_type_name);
    let tail_upper = names::identifier(tail.as_bytes(), Case::Upper).map_err(LowerError::Name)?;
    for variant in &variants {
        let variant = variant.map_err(|_err| LowerError::Malformed)?;
        let variant_upper =
            names::identifier(variant.name, Case::Upper).map_err(LowerError::Name)?;
        let macro_name = format!("{}{tail_upper}_{variant_upper}", runtime_name.macro_prefix);
        let macro_source = format!("{source}.{}", lowering::ascii_text(variant.name));
        push_integer(macro_name, usize::from(variant.index), macro_source, output)?;
    }
    Ok(())
}

/// Returns the exact encoded byte length of a fixed-size call, or `None` if dynamic.
fn call_fixed_size(
    model: &Model<'_>,
    parameters: &[operation::Parameter<'_>],
) -> Result<Option<usize>, LowerError> {
    let mut total = CALL_INDEX_BYTES;
    for param in parameters {
        let ty = model.type_by_id(param.ty).ok_or(LowerError::Malformed)?;
        let Some(size) = ty.fixed_size else { return Ok(None) };
        total =
            total.checked_add(cast::widen_u32_to_usize(size)).ok_or(LowerError::SizeOverflow)?;
    }
    Ok(Some(total))
}

/// Returns the maximum encoded byte length of a bounded call, or `None` if unbounded.
fn call_max_size(
    model: &Model<'_>,
    parameters: &[operation::Parameter<'_>],
) -> Result<Option<usize>, LowerError> {
    let mut total = CALL_INDEX_BYTES;
    for param in parameters {
        let ty = model.type_by_id(param.ty).ok_or(LowerError::Malformed)?;
        let Some(size) = ty.max_size else { return Ok(None) };
        total =
            total.checked_add(cast::widen_u32_to_usize(size)).ok_or(LowerError::SizeOverflow)?;
    }
    Ok(Some(total))
}

/// Appends one integer macro within [`header::MAX_DECLARATIONS`].
fn push_integer(
    name: String,
    value: usize,
    source: String,
    output: &mut Vec<Integer>,
) -> Result<(), LowerError> {
    growth::push(output, Integer { name, value, source }, header::MAX_DECLARATIONS)
        .map_err(LowerError::Growth)
}

/// Appends one function declaration within [`header::MAX_DECLARATIONS`].
fn push_fn(
    name: &str,
    parameters: Vec<Parameter>,
    source: &str,
    output: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    lowering::push_decl(
        output,
        Declaration::Function(Function {
            name: String::from(name),
            parameters,
            source: String::from(source),
        }),
    )
}
