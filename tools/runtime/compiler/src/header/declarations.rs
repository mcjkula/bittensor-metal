//! The names of each operation's encoder and decoder, the functions of the header's final
//! section, and the integer macros.
use metadata::registry::TypeDef;

use crate::header::function::{Declaration, Function, Parameter, Passing};
use crate::header::layout::{Field, FieldType, Scalar, Struct};
use crate::header::spelling::{self, Lowering};
use crate::header::{self, Extrinsic, Input, Integer, LowerError, OperationNames, Output, input};
use crate::model::DecodedRole;
use crate::model::operation::{
    Operation, OperationDefinition, OperationKind, OperationName, SignedTags,
};
use crate::names::Case;
use crate::{cast, growth};

/// Bytes of a call's pallet and call indices.
const CALL_INDEX_BYTES: u32 = 2;

/// Words of an extrinsic cursor's `size_t` storage.
const CURSOR_SIZE_WORDS: u32 = 3;

/// Words of an extrinsic cursor's `uint32_t` storage.
const CURSOR_U32_WORDS: u32 = 4;

/// One signature scheme of the extrinsic: the names its encoder and signer take.
#[derive(Debug, Clone, Copy)]
struct Scheme {
    /// The scheme, as the functions spell it.
    name: &'static str,
    /// The signature type.
    signature: &'static str,
    /// The secret type of the signer.
    secret: &'static str,
    /// The signer's secret parameter.
    secret_name: &'static str,
    /// The signer's entropy type, for a scheme that takes entropy.
    entropy: Option<&'static str>,
    /// The upstream source of the signer.
    sign_source: &'static str,
}

/// The signature schemes of the extrinsic, in the order of their functions.
const SCHEMES: [Scheme; header::SIGNATURE_SCHEMES] = [
    Scheme {
        name: "ed25519",
        signature: "BittensorMetalEd25519Signature",
        secret: "BittensorMetalEd25519Seed",
        secret_name: "seed",
        entropy: None,
        sign_source: "extrinsic.ed25519.sign",
    },
    Scheme {
        name: "sr25519",
        signature: "BittensorMetalSr25519Signature",
        secret: "BittensorMetalSr25519Keypair",
        secret_name: "keypair",
        entropy: Some("BittensorMetalSr25519SigningEntropy"),
        sign_source: "extrinsic.sr25519.sign",
    },
    Scheme {
        name: "ecdsa",
        signature: "BittensorMetalEcdsaSignature",
        secret: "BittensorMetalEcdsaPrivateKey",
        secret_name: "private_key",
        entropy: None,
        sign_source: "extrinsic.ecdsa.sign",
    },
];

/// The operation name of the extrinsic, whose functions carry no names.
const EXTRINSIC: OperationName<'static> = OperationName { namespace: b"", operation: b"" };

/// Appends `declaration` to `declarations`.
fn append(declarations: &mut Vec<Declaration>, declaration: Declaration) -> Result<(), LowerError> {
    growth::push(declarations, declaration, header::MAX_DECLARATIONS).map_err(LowerError::Growth)
}

/// Appends the function `name` of `parameters` to `declarations`.
fn append_function(
    declarations: &mut Vec<Declaration>,
    name: &str,
    parameters: Vec<Parameter>,
    source: &str,
) -> Result<(), LowerError> {
    let function = Function { name: String::from(name), parameters, source: String::from(source) };
    append(declarations, Declaration::Function(function))
}

/// Returns the struct `name` of `fields`, which lays out no type.
fn plain_struct(name: &str, fields: Vec<Field>, source: &str) -> Struct {
    Struct {
        name: String::from(name),
        fields,
        source: String::from(source),
        type_id: None,
        type_index: None,
        view: None,
        is_input: false,
    }
}

/// Returns the extrinsic function that ends in `suffix`.
fn extrinsic_function(lowering: &Lowering<'_, '_>, suffix: &str) -> Result<String, LowerError> {
    spelling::function_name(lowering, OperationKind::Extrinsic, &EXTRINSIC, suffix)
}

/// Returns the extrinsic function of each scheme that ends in `suffix`.
fn scheme_functions(
    lowering: &Lowering<'_, '_>,
    suffix: &str,
) -> Result<[String; header::SIGNATURE_SCHEMES], LowerError> {
    let [ed25519, sr25519, ecdsa] = SCHEMES;
    Ok([
        extrinsic_function(lowering, &format!("{}_{suffix}", ed25519.name))?,
        extrinsic_function(lowering, &format!("{}_{suffix}", sr25519.name))?,
        extrinsic_function(lowering, &format!("{}_{suffix}", ecdsa.name))?,
    ])
}

/// Returns whether the model's extrinsic declares `MultiAddress::Raw`.
fn has_raw_address(lowering: &Lowering<'_, '_>) -> bool {
    lowering.model.operations.iter().any(|operation| {
        matches!(
            operation.definition,
            OperationDefinition::Extrinsic {
                supported_versions: _,
                parameters: _,
                tags: SignedTags { address: _, raw_address: Some(_), signatures: _ },
            }
        )
    })
}

/// Returns the names of the runtime's extrinsic declarations.
pub(crate) fn extrinsic(lowering: &Lowering<'_, '_>) -> Result<Extrinsic, LowerError> {
    let prefix = &lowering.runtime_name.type_prefix;
    let raw_address_encode_functions = if has_raw_address(lowering) {
        Some(scheme_functions(lowering, "raw_address_encode")?)
    } else {
        None
    };
    Ok(Extrinsic {
        extensions_type: format!("{prefix}TransactionExtensions"),
        cursor_function: extrinsic_function(lowering, "decode")?,
        cursor_next_function: extrinsic_function(lowering, "cursor_next")?,
        cursor_type: format!("{prefix}ExtrinsicCursor"),
        encode_functions: scheme_functions(lowering, "encode")?,
        raw_address_encode_functions,
        sign_functions: scheme_functions(lowering, "sign")?,
    })
}

/// Returns the names of each operation, lowering the input fields of each.
pub(crate) fn operation_names(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
) -> Result<Vec<OperationNames>, LowerError> {
    let count = lowering.model.operations.len();
    let mut writer = growth::with_room(count, count).map_err(LowerError::Growth)?;
    for operation in &lowering.model.operations {
        let source = format!(
            "{}.{}",
            spelling::text(operation.name.namespace),
            spelling::text(operation.name.operation)
        );
        let input = if input::has_input_declaration(operation.kind()) {
            let mut input = input_declaration(lowering, operation)?;
            input.fields = input::parameter_fields(lowering, declarations, operation)?;
            Some(input)
        } else {
            None
        };
        let output = match operation.output() {
            Some(_) => Some(output_declaration(lowering, operation)?),
            None => None,
        };
        growth::push(&mut writer, OperationNames { input, output, source }, count)
            .map_err(LowerError::Growth)?;
    }
    Ok(writer)
}

/// Returns the encoder of `operation`, before its fields.
fn input_declaration(
    lowering: &Lowering<'_, '_>,
    operation: &Operation<'_>,
) -> Result<Input, LowerError> {
    let suffix = match operation.kind() {
        OperationKind::Call => "Arguments",
        OperationKind::Storage => "Key",
        OperationKind::RuntimeApi | OperationKind::ViewFunction | OperationKind::Extension => {
            "Input"
        }
        OperationKind::Constant
        | OperationKind::Event
        | OperationKind::PalletError
        | OperationKind::CustomValue
        | OperationKind::Extrinsic => return Err(LowerError::Malformed),
    };
    Ok(Input {
        function: spelling::function_name(lowering, operation.kind(), &operation.name, "encode")?,
        ty: spelling::append_role(
            &spelling::operation_type_base(lowering, &operation.name)?,
            operation.name.operation,
            suffix,
        )?,
        fields: Vec::new(),
    })
}

/// Returns the decoder of `operation`, which has an output.
fn output_declaration(
    lowering: &Lowering<'_, '_>,
    operation: &Operation<'_>,
) -> Result<Output, LowerError> {
    let output = spelling::require(lowering, operation.output().ok_or(LowerError::Malformed)?)?;
    let function = spelling::function_name(lowering, operation.kind(), &operation.name, "decode")?;
    let terminal = operation.name.operation;
    let ty = match (output.fixed_size, header::fixed::direct_scalar(output), output.has_path()) {
        (None, _, true) => {
            let role =
                spelling::role_word(spelling::decoded_role(lowering, output.source.type_id)?);
            format!("{}{role}", spelling::type_name(lowering, output.source.type_id)?)
        }
        (None, _, false) => {
            let role =
                spelling::role_word(spelling::decoded_role(lowering, output.source.type_id)?);
            spelling::append_role(
                &spelling::operation_type_base(lowering, &operation.name)?,
                terminal,
                role,
            )?
        }
        (Some(_), Some(scalar), _) => String::from(scalar.c_name()),
        (Some(_), None, true) => spelling::type_name(lowering, output.source.type_id)?,
        (Some(_), None, false) => {
            let base = spelling::operation_type_base(lowering, &operation.name)?;
            spelling::sanitize_coined(lowering, &base, &output.source.type_def)
        }
    };
    Ok(Output { function, ty })
}

/// Returns the bytes of the call `operation` when every parameter is fixed.
pub(crate) fn call_encoded_size(
    lowering: &Lowering<'_, '_>,
    operation: &Operation<'_>,
) -> Result<Option<usize>, LowerError> {
    let mut size = CALL_INDEX_BYTES;
    for parameter in operation.parameters() {
        let Some(fixed) = spelling::require(lowering, parameter.ty)?.fixed_size else {
            return Ok(None);
        };
        size = size.checked_add(fixed).ok_or(LowerError::SizeOverflow)?;
    }
    Ok(Some(cast::widen_u32_to_usize(size)))
}

/// Returns the largest encoding of the call `operation` when every parameter has one.
pub(crate) fn call_max_encoded_size(
    lowering: &Lowering<'_, '_>,
    operation: &Operation<'_>,
) -> Result<Option<usize>, LowerError> {
    let mut size = CALL_INDEX_BYTES;
    for parameter in operation.parameters() {
        let Some(maximum) = spelling::require(lowering, parameter.ty)?.max_size else {
            return Ok(None);
        };
        size = size.checked_add(maximum).ok_or(LowerError::SizeOverflow)?;
    }
    Ok(Some(cast::widen_u32_to_usize(size)))
}

/// Returns the macro of the encoded bytes of the call `name`, or of its largest encoding.
fn call_size_name(
    lowering: &Lowering<'_, '_>,
    name: &OperationName<'_>,
    suffix: &str,
) -> Result<String, LowerError> {
    Ok(format!(
        "{}{}_{}_{suffix}",
        lowering.runtime_name.macro_prefix,
        spelling::spell(name.namespace, Case::Upper)?,
        spelling::spell(name.operation, Case::Upper)?
    ))
}

/// Returns the number of input parameters of `operation` that carry data.
fn input_field_count(
    lowering: &Lowering<'_, '_>,
    operation: &Operation<'_>,
) -> Result<usize, LowerError> {
    let mut count: usize = 0;
    for parameter in operation.input_parameters().map_err(spelling::model_error)? {
        if spelling::carries_data(lowering, parameter.ty)? {
            count = count.saturating_add(1);
        }
    }
    Ok(count)
}

/// Returns the integer macros: each call's size, then each wire index of the enums whose
/// declarations carry a kind.
pub(crate) fn integers(
    lowering: &Lowering<'_, '_>,
    dynamic_types: &[Struct],
    view_types: &[Struct],
) -> Result<Vec<Integer>, LowerError> {
    let mut writer = Vec::new();
    for operation in &lowering.model.operations {
        if operation.kind() != OperationKind::Call {
            continue;
        }
        let (value, suffix) = match call_encoded_size(lowering, operation)? {
            Some(size) => (size, "ENCODED_BYTES"),
            None => match call_max_encoded_size(lowering, operation)? {
                Some(size) => (size, "MAX_ENCODED_BYTES"),
                None => continue,
            },
        };
        let integer = Integer {
            name: call_size_name(lowering, &operation.name, suffix)?,
            value,
            source: format!(
                "{}.{}",
                spelling::text(operation.name.namespace),
                spelling::text(operation.name.operation)
            ),
        };
        growth::push(&mut writer, integer, header::MAX_DECLARATIONS).map_err(LowerError::Growth)?;
    }
    for structure in dynamic_types.iter().chain(view_types) {
        variant_indices(lowering, structure, &mut writer)?;
    }
    Ok(writer)
}

/// Appends a macro for each wire index of the enum `structure` lays out, when its first
/// field is the kind.
fn variant_indices(
    lowering: &Lowering<'_, '_>,
    structure: &Struct,
    writer: &mut Vec<Integer>,
) -> Result<(), LowerError> {
    let Some(index) = structure.type_index else { return Ok(()) };
    let ty =
        lowering.model.types.get(cast::widen_u32_to_usize(index)).ok_or(LowerError::Malformed)?;
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(()) };
    if structure.fields.first().is_none_or(|field| field.name != "kind") {
        return Ok(());
    }
    let type_name = spelling::spell(structure.name.as_bytes(), Case::Upper)?;
    for variant in &variants {
        let variant = variant.map_err(|_failure| LowerError::Malformed)?;
        let integer = Integer {
            name: format!("{type_name}_{}", spelling::spell(variant.name, Case::Upper)?),
            value: usize::from(variant.index),
            source: format!("{}.{}", structure.source, spelling::text(variant.name)),
        };
        growth::push(writer, integer, header::MAX_DECLARATIONS).map_err(LowerError::Growth)?;
    }
    Ok(())
}

/// Returns the header's final section: the view cursors, each operation's functions, the
/// transaction extensions and the extrinsic functions.
pub(crate) fn final_section(
    lowering: &Lowering<'_, '_>,
    extrinsic: &Extrinsic,
    operations: &[OperationNames],
    dynamic_types: &[Struct],
    view_types: &[Struct],
) -> Result<Vec<Declaration>, LowerError> {
    let mut writer = Vec::new();
    view_functions(lowering, view_types, &mut writer)?;
    // reason: one entry of `operations` per operation of the model.
    for (operation, names) in lowering.model.operations.iter().zip(operations) {
        if input::has_input_declaration(operation.kind()) {
            input_operation(lowering, operation, names, &mut writer)?;
        }
        if operation.output().is_some() {
            output_operation(lowering, operation, names, &mut writer)?;
        }
    }
    let mut extension_fields = Vec::new();
    // reason: one entry of `operations` per operation of the model.
    for (operation, names) in lowering.model.operations.iter().zip(operations) {
        if operation.kind() != OperationKind::Extension
            || input_field_count(lowering, operation)? == 0
        {
            continue;
        }
        let input = names.input.as_ref().ok_or(LowerError::Malformed)?;
        let field = Field {
            name: spelling::field_identifier(operation.name.operation)?,
            ty: FieldType::Named(input.ty.clone()),
            array_len: None,
            source: Some(spelling::text(operation.name.operation)),
        };
        growth::push(&mut extension_fields, field, header::MAX_FIELDS)
            .map_err(LowerError::Growth)?;
    }
    let extensions = plain_struct(
        &extrinsic.extensions_type,
        extension_fields,
        "extrinsic.transaction_extensions",
    );
    append(&mut writer, Declaration::Struct(Box::new(extensions)))?;
    extrinsic_functions(lowering, extrinsic, dynamic_types, &mut writer)?;
    Ok(writer)
}

/// Appends the extrinsic cursor, its functions, and each scheme's encoder and signer.
fn extrinsic_functions(
    lowering: &Lowering<'_, '_>,
    extrinsic: &Extrinsic,
    dynamic_types: &[Struct],
    writer: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    extrinsic_cursor(extrinsic, writer)?;
    let call_type = spelling::require(lowering, lowering.model.outer_call)?;
    let call_name = if lowering.model.path_owner(lowering.model.outer_call).is_some() {
        spelling::type_name(lowering, lowering.model.outer_call)?
    } else {
        dynamic_types
            .iter()
            .find(|declaration| declaration.type_id == Some(call_type.source.type_id))
            .ok_or(LowerError::Malformed)?
            .name
            .clone()
    };
    extrinsic_schemes(extrinsic, &call_name, writer)
}

/// Appends the extrinsic cursor struct and its open and next functions.
fn extrinsic_cursor(
    extrinsic: &Extrinsic,
    writer: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let cursor = &extrinsic.cursor_type;
    let storage = Field {
        name: String::from("storage"),
        ty: FieldType::Size,
        array_len: Some(CURSOR_SIZE_WORDS),
        source: None,
    };
    let words = Field {
        name: String::from("words"),
        ty: FieldType::Scalar(Scalar::U32),
        array_len: Some(CURSOR_U32_WORDS),
        source: None,
    };
    let mut cursor_fields = Vec::new();
    growth::push(&mut cursor_fields, storage, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    growth::push(&mut cursor_fields, words, header::MAX_FIELDS).map_err(LowerError::Growth)?;
    append(
        writer,
        Declaration::Struct(Box::new(plain_struct(cursor, cursor_fields, "extrinsic.cursor"))),
    )?;
    let open = vec![
        Parameter::value("BittensorMetalSlice", "encoded"),
        Parameter::pointer(cursor, "out_cursor"),
    ];
    append_function(writer, &extrinsic.cursor_function, open, "extrinsic")?;
    let next = vec![
        Parameter::pointer(cursor, "cursor"),
        Parameter::pointer("BittensorMetalExtrinsicPart", "out_part"),
        Parameter::pointer("BittensorMetalBool", "out_has_value"),
    ];
    append_function(writer, &extrinsic.cursor_next_function, next, "extrinsic.cursor.next")
}

/// Appends each signature scheme's extrinsic encoder, signer, and optional raw-address encoder.
fn extrinsic_schemes(
    extrinsic: &Extrinsic,
    call_name: &str,
    writer: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let extensions = &extrinsic.extensions_type;
    // reason: one encoder per scheme, both of SIGNATURE_SCHEMES elements.
    for (function, scheme) in extrinsic.encode_functions.iter().zip(SCHEMES) {
        let parameters = vec![
            Parameter::constant(extensions, "extensions"),
            Parameter::constant("BittensorMetalAccountId32", "account_id"),
            Parameter::constant(scheme.signature, "signature"),
            Parameter::constant(call_name, "call"),
            Parameter::value("BittensorMetalMutSlice", "out"),
            Parameter::pointer("size_t", "out_written"),
        ];
        append_function(writer, function, parameters, "extrinsic")?;
    }
    // reason: one signer per scheme, both of SIGNATURE_SCHEMES elements.
    for (function, scheme) in extrinsic.sign_functions.iter().zip(SCHEMES) {
        let mut parameters = vec![
            Parameter::constant(extensions, "extensions"),
            Parameter::constant(call_name, "call"),
            Parameter::constant(scheme.secret, scheme.secret_name),
        ];
        if let Some(entropy) = scheme.entropy {
            parameters.push(Parameter::constant(entropy, "entropy"));
        }
        parameters.push(Parameter::value("BittensorMetalMutSlice", "out"));
        parameters.push(Parameter::pointer("size_t", "out_written"));
        append_function(writer, function, parameters, scheme.sign_source)?;
    }
    if let Some(raw_functions) = &extrinsic.raw_address_encode_functions {
        // reason: one raw-address encoder per scheme, both of SIGNATURE_SCHEMES elements.
        for (function, scheme) in raw_functions.iter().zip(SCHEMES) {
            let parameters = vec![
                Parameter::constant(extensions, "extensions"),
                Parameter::value("BittensorMetalSlice", "raw_address"),
                Parameter::constant(scheme.signature, "signature"),
                Parameter::constant(call_name, "call"),
                Parameter::value("BittensorMetalMutSlice", "out"),
                Parameter::pointer("size_t", "out_written"),
            ];
            append_function(writer, function, parameters, "extrinsic.raw_address")?;
        }
    }
    Ok(())
}

/// Appends the input struct and the encoder of `operation`.
fn input_operation(
    lowering: &Lowering<'_, '_>,
    operation: &Operation<'_>,
    names: &OperationNames,
    writer: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let input = names.input.as_ref().ok_or(LowerError::Malformed)?;
    let carried = input_field_count(lowering, operation)? != 0;
    let mut parameters = Vec::new();
    if carried {
        let structure = plain_struct(&input.ty, input.fields.clone(), &names.source);
        append(writer, Declaration::Struct(Box::new(structure)))?;
        let name = match operation.kind() {
            OperationKind::Call => "arguments",
            OperationKind::Storage => "key",
            OperationKind::Constant
            | OperationKind::Event
            | OperationKind::PalletError
            | OperationKind::RuntimeApi
            | OperationKind::ViewFunction
            | OperationKind::CustomValue
            | OperationKind::Extrinsic
            | OperationKind::Extension => "inputs",
        };
        parameters.push(Parameter::constant(&input.ty, name));
    }
    if operation.kind() == OperationKind::Call && call_encoded_size(lowering, operation)?.is_some()
    {
        let extent = call_size_name(lowering, &operation.name, "ENCODED_BYTES")?;
        parameters.push(Parameter {
            type_name: String::from("uint8_t"),
            name: "out",
            passing: Passing::Array { extent },
        });
    } else if operation.kind() == OperationKind::Extension {
        parameters.push(Parameter::value("BittensorMetalMutSlice", "value_out"));
        parameters.push(Parameter::pointer("size_t", "value_written"));
        parameters.push(Parameter::value("BittensorMetalMutSlice", "implicit_out"));
        parameters.push(Parameter::pointer("size_t", "implicit_written"));
    } else {
        parameters.push(Parameter::value("BittensorMetalMutSlice", "out"));
        parameters.push(Parameter::pointer("size_t", "out_written"));
    }
    append_function(writer, &input.function, parameters, &names.source)
}

/// Appends the decoder of `operation`.
fn output_operation(
    lowering: &Lowering<'_, '_>,
    operation: &Operation<'_>,
    names: &OperationNames,
    writer: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    let decoder = names.output.as_ref().ok_or(LowerError::Malformed)?;
    let output = spelling::require(lowering, operation.output().ok_or(LowerError::Malformed)?)?;
    let embedded = matches!(operation.kind(), OperationKind::Constant | OperationKind::CustomValue);
    let mut parameters = Vec::new();
    if !embedded {
        parameters.push(Parameter::value("BittensorMetalSlice", "encoded"));
    }
    match output.fixed_size {
        Some(0) => {}
        Some(_) => parameters.push(Parameter::pointer(&decoder.ty, "out_value")),
        None => {
            let name = match spelling::decoded_role(lowering, output.source.type_id)? {
                DecodedRole::Value => "out_value",
                DecodedRole::View => "out_view",
                DecodedRole::Cursor => "out_cursor",
            };
            parameters.push(Parameter::pointer(&decoder.ty, name));
        }
    }
    append_function(writer, &decoder.function, parameters, &names.source)
}

/// Appends each sequence view's item struct, when it needs one, and its cursor's next
/// function.
fn view_functions(
    lowering: &Lowering<'_, '_>,
    views: &[Struct],
    writer: &mut Vec<Declaration>,
) -> Result<(), LowerError> {
    for view in views {
        let id = view.type_id.ok_or(LowerError::Malformed)?;
        let ty = spelling::require(lowering, id)?;
        if ty.recursive {
            continue;
        }
        let child = match ty.source.type_def {
            TypeDef::Sequence(child) | TypeDef::Array { len: _, ty: child } => child,
            TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => continue,
        };
        let carries_data = spelling::carries_data(lowering, child)?;
        let cursor = view.view.as_ref().ok_or(LowerError::Malformed)?;
        let child_type = spelling::require(lowering, child)?;
        let item_name = match (child_type.fixed_size, header::fixed::direct_scalar(child_type)) {
            (None, _) => cursor.item_value_type.clone().ok_or(LowerError::Malformed)?,
            (Some(_), _) if lowering.model.path_owner(child).is_some() => {
                spelling::type_name(lowering, child)?
            }
            (Some(_), Some(scalar)) => String::from(scalar.c_name()),
            (Some(_), None) => {
                if carries_data {
                    let value = header::fixed::field(lowering, child, b"value", 1)?
                        .ok_or(LowerError::Malformed)?;
                    let item = Struct {
                        name: cursor.item_type.clone(),
                        fields: vec![value],
                        source: view.source.clone(),
                        type_id: Some(child),
                        type_index: Some(
                            lowering.model.type_index(child).ok_or(LowerError::Malformed)?,
                        ),
                        view: None,
                        is_input: false,
                    };
                    append(writer, Declaration::Struct(Box::new(item)))?;
                }
                cursor.item_type.clone()
            }
        };
        let mut parameters = vec![Parameter::pointer(&view.name, "cursor")];
        if carries_data {
            parameters.push(Parameter::pointer(&item_name, "out_item"));
        }
        parameters.push(Parameter::pointer("BittensorMetalBool", "out_has_item"));
        append_function(writer, &cursor.next_function, parameters, &view.source)?;
    }
    Ok(())
}
