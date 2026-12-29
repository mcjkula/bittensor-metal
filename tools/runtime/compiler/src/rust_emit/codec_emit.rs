//! Generates `interface/src/codec.rs` and `interface/src/codec/{encode,decode,skip}.rs`:
//! zero-panic, zero-`unsafe` static-dispatch SCALE codecs with exact `Depth` enforcement.

extern crate alloc;

use alloc::collections::BTreeSet;

use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::model::operation::OperationDefinition;
use crate::model::{Model, analysis};
use crate::rust::File;
use crate::rust_emit::plan::Plan;
use crate::rust_emit::{self, EmitError, extrinsic_emit, schema};

mod decode;
mod encode;
mod skip;

/// Bitmask of optional `pub(crate)` codec helpers referenced by the generated crate.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct CodecFeatures(u16);

impl CodecFeatures {
    /// Emits `call_encoded_len` and `encode_call_into`.
    const CALL_HELPERS: u16 = 1 << 0;
    /// Emits `Sink::write_str`.
    const WRITE_STR: u16 = 1 << 1;
    /// Emits `Sink::write_byte_slice`.
    const WRITE_BYTE_SLICE: u16 = 1 << 2;
    /// Emits `decode_complete`.
    const DECODE_COMPLETE: u16 = 1 << 3;
    /// Emits `take_chunk`.
    const TAKE_CHUNK: u16 = 1 << 13;
    /// Emits `decode_bool`.
    const DECODE_BOOL: u16 = 1 << 4;
    /// Emits `decode_char`.
    const DECODE_CHAR: u16 = 1 << 5;
    /// Emits `decode_bytes`.
    const DECODE_BYTES: u16 = 1 << 6;
    /// Emits `decode_str`.
    const DECODE_STR: u16 = 1 << 7;
    /// Emits `encode_era`.
    const ENCODE_ERA: u16 = 1 << 8;
    /// Emits `decode_era`.
    const DECODE_ERA: u16 = 1 << 9;
    /// Emits `encode_bit_sequence`.
    const ENCODE_BITS: u16 = 1 << 10;
    /// Emits `decode_bit_sequence`.
    const DECODE_BITS: u16 = 1 << 11;
    /// Emits storage hashing variants on `Sink` and `encode_hashed_key`.
    const STORAGE_HASHER: u16 = 1 << 12;

    /// Returns whether any bit in `mask` is enabled.
    const fn has(self, mask: u16) -> bool {
        (self.0 & mask) != 0
    }

    /// Enables `flag`.
    const fn enable(&mut self, flag: u16) {
        self.0 |= flag;
    }
}

/// Emits `interface/src/codec.rs` and `interface/src/codec/{encode,decode,skip}.rs`.
pub(crate) fn emit(model: &Model<'_>, plan: &Plan, files: &mut Vec<File>) -> Result<(), EmitError> {
    let encode_ids = collect_encode_ids(model)?;
    let decode_ids = collect_decode_ids(model)?;
    let skip_ids = collect_skip_ids(model, plan, &decode_ids)?;
    let features = detect_features(model, plan, &encode_ids, &decode_ids, &skip_ids)?;
    let codec_root = render_codec_root(features);
    let encode_src = encode::render(model, plan, &encode_ids)?;
    let decode_src = decode::render(model, plan, &decode_ids)?;
    let skip_src = skip::render(model, &skip_ids)?;
    rust_emit::push_file(files, "interface/src/codec.rs", codec_root)?;
    rust_emit::push_file(files, "interface/src/codec/encode.rs", encode_src)?;
    rust_emit::push_file(files, "interface/src/codec/decode.rs", decode_src)?;
    rust_emit::push_file(files, "interface/src/codec/skip.rs", skip_src)?;
    Ok(())
}

/// Which reachability closure [`expand_closure`] is computing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClosureKind {
    /// Types called by `encode::encode_type_<id>`.
    Encode,
    /// Types called by `decode::decode_type_<id>`.
    Decode,
    /// Types called by `skip::skip_type_<id>`.
    Skip,
}

/// Detects which optional helpers in `interface/src/codec.rs` are called by generated code.
fn detect_features(
    model: &Model<'_>,
    plan: &Plan,
    encode_ids: &BTreeSet<TypeId>,
    decode_ids: &BTreeSet<TypeId>,
    skip_ids: &BTreeSet<TypeId>,
) -> Result<CodecFeatures, EmitError> {
    let mut features = CodecFeatures::default();
    if !plan.pallets().is_empty() {
        features.enable(CodecFeatures::CALL_HELPERS);
    }
    if !decode_ids.is_empty() {
        features.enable(CodecFeatures::DECODE_COMPLETE);
    }
    if !decode_ids.is_empty() || !skip_ids.is_empty() {
        features.enable(CodecFeatures::TAKE_CHUNK);
    }
    if model.operations.iter().any(|op| {
        matches!(
            &op.definition,
            OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers }
                if !hashers.is_empty()
        )
    }) {
        features.enable(CodecFeatures::STORAGE_HASHER);
    }
    scan_encode_features(model, encode_ids, &mut features)?;
    scan_decode_features(model, decode_ids, &mut features)?;
    scan_decode_features(model, skip_ids, &mut features)?;
    if features.has(CodecFeatures::WRITE_STR) {
        features.enable(CodecFeatures::WRITE_BYTE_SLICE);
    }
    Ok(features)
}

/// Records optional encode helpers referenced by `encode_ids`.
fn scan_encode_features(
    model: &Model<'_>,
    encode_ids: &BTreeSet<TypeId>,
    features: &mut CodecFeatures,
) -> Result<(), EmitError> {
    for &id in encode_ids {
        let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
        if ty.fixed_size == Some(0) {
            continue;
        }
        if schema::is_raw_byte_sequence(model, id)? {
            features.enable(CodecFeatures::WRITE_BYTE_SLICE);
            continue;
        }
        if schema::is_string_type(model, id)? {
            features.enable(CodecFeatures::WRITE_STR);
            continue;
        }
        let canonical = model.canonical_id(id);
        if schema::match_builtin(model, canonical) == Some(schema::Builtin::Era) {
            features.enable(CodecFeatures::ENCODE_ERA);
            continue;
        }
        match ty.source.type_def {
            TypeDef::Primitive(Primitive::Str) => features.enable(CodecFeatures::WRITE_STR),
            TypeDef::BitSequence(_) => features.enable(CodecFeatures::ENCODE_BITS),
            TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_) => {}
        }
    }
    Ok(())
}

/// Records optional decode helpers referenced by `decode_ids`.
fn scan_decode_features(
    model: &Model<'_>,
    decode_ids: &BTreeSet<TypeId>,
    features: &mut CodecFeatures,
) -> Result<(), EmitError> {
    for &id in decode_ids {
        let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
        if ty.fixed_size == Some(0) {
            continue;
        }
        if schema::is_raw_byte_sequence(model, id)? {
            features.enable(CodecFeatures::DECODE_BYTES);
            continue;
        }
        if schema::is_string_type(model, id)? {
            features.enable(CodecFeatures::DECODE_STR);
            continue;
        }
        let canonical = model.canonical_id(id);
        if schema::match_builtin(model, canonical) == Some(schema::Builtin::Era) {
            features.enable(CodecFeatures::DECODE_ERA);
            continue;
        }
        match ty.source.type_def {
            TypeDef::Primitive(Primitive::Bool) => features.enable(CodecFeatures::DECODE_BOOL),
            TypeDef::Primitive(Primitive::Char) => features.enable(CodecFeatures::DECODE_CHAR),
            TypeDef::Primitive(Primitive::Str) => features.enable(CodecFeatures::DECODE_STR),
            TypeDef::BitSequence(_) => features.enable(CodecFeatures::DECODE_BITS),
            TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_) => {}
        }
    }
    Ok(())
}

/// Collects all `TypeId`s reachable from any input encoder.
fn collect_encode_ids(model: &Model<'_>) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut seeds = vec![model.outer_call];
    for operation in &model.operations {
        push_operation_encode_seeds(model, &operation.definition, &mut seeds)?;
    }
    for ext in extrinsic_emit::collect_extensions(model)? {
        if let Some(exp) = ext.explicit_input {
            seeds.push(exp.ty);
        }
        if let Some(imp) = ext.implicit_input {
            seeds.push(imp.ty);
        }
    }
    expand_closure(model, seeds, ClosureKind::Encode)
}

/// Appends data-carrying input parameter types of one operation to `seeds`.
fn push_operation_encode_seeds(
    model: &Model<'_>,
    definition: &OperationDefinition<'_>,
    seeds: &mut Vec<TypeId>,
) -> Result<(), EmitError> {
    let parameters = match definition {
        OperationDefinition::Call { parameters, indices: _ }
        | OperationDefinition::Storage { parameters, output: _, prefix: _, hashers: _ }
        | OperationDefinition::RuntimeApi { parameters, output: _ }
        | OperationDefinition::ViewFunction { parameters, output: _, query_id: _ } => parameters,
        OperationDefinition::Constant { output: _, value: _ }
        | OperationDefinition::CustomValue { output: _, value: _ }
        | OperationDefinition::Event { output: _ }
        | OperationDefinition::PalletError { output: _ }
        | OperationDefinition::Extension { parameters: _, implicit_version: _ }
        | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ } => {
            return Ok(());
        }
    };
    for param in parameters {
        if model.type_carries_data(param.ty).map_err(|_err| EmitError::Malformed)? {
            seeds.push(param.ty);
        }
    }
    Ok(())
}

/// Collects all `TypeId`s reachable from any decoded output (including recursive `.decode()`).
fn collect_decode_ids(model: &Model<'_>) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut seeds = Vec::new();
    for operation in &model.operations {
        if let Some(output) = operation.output() {
            seeds.push(output);
        }
    }
    expand_closure(model, seeds, ClosureKind::Decode)
}

/// Collects the exact `TypeId`s called by `skip::skip_type_<id>` (extrinsic parts + decoded
/// sequences, cursor arrays, and recursive view wrappers).
fn collect_skip_ids(
    model: &Model<'_>,
    plan: &Plan,
    decode_ids: &BTreeSet<TypeId>,
) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut seeds = vec![model.outer_call];
    collect_extrinsic_skip_seeds(model, &mut seeds);
    collect_decode_skip_seeds(model, plan, decode_ids, &mut seeds)?;
    expand_closure(model, seeds, ClosureKind::Skip)
}

/// Appends extrinsic address/signature/call and explicit extension types to skip `seeds`.
fn collect_extrinsic_skip_seeds(model: &Model<'_>, seeds: &mut Vec<TypeId>) {
    for operation in &model.operations {
        match &operation.definition {
            OperationDefinition::Extrinsic { parameters, supported_versions: _, tags: _ } => {
                for param in parameters {
                    seeds.push(param.ty);
                }
            }
            OperationDefinition::Extension { parameters, implicit_version: _ } => {
                if let Some(explicit) = parameters.first() {
                    seeds.push(explicit.ty);
                }
            }
            OperationDefinition::Call { indices: _, parameters: _ }
            | OperationDefinition::Constant { output: _, value: _ }
            | OperationDefinition::CustomValue { output: _, value: _ }
            | OperationDefinition::Event { output: _ }
            | OperationDefinition::PalletError { output: _ }
            | OperationDefinition::RuntimeApi { parameters: _, output: _ }
            | OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ }
            | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => {}
        }
    }
}

/// Appends decoded view wrappers, sequence element types, and cursor-array element types to
/// skip `seeds`.
fn collect_decode_skip_seeds(
    model: &Model<'_>,
    plan: &Plan,
    decode_ids: &BTreeSet<TypeId>,
    seeds: &mut Vec<TypeId>,
) -> Result<(), EmitError> {
    for &id in decode_ids {
        let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
        let direct_scalar = ty.fixed_size == Some(0)
            || schema::is_raw_byte_sequence(model, id)?
            || schema::is_string_type(model, id)?;
        let delegated = schema::transparent_container_inner(model, id).is_some()
            || model.canonical_id(id) != id
            || schema::match_builtin(model, id).is_some();
        if direct_scalar || delegated {
            continue;
        }
        if plan.is_view_wrapper(model, id) {
            seeds.push(id);
            continue;
        }
        match ty.source.type_def {
            TypeDef::Sequence(elem) => seeds.push(elem),
            TypeDef::Array { len, ty: elem } if schema::is_array_cursor(model, len, elem)? => {
                seeds.push(elem);
            }
            TypeDef::Array { len: _, ty: _ }
            | TypeDef::Composite(_)
            | TypeDef::Variant(_)
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => {}
        }
    }
    Ok(())
}

/// Expands `pending` into its transitive `TypeId` closure for `kind`.
fn expand_closure(
    model: &Model<'_>,
    mut pending: Vec<TypeId>,
    kind: ClosureKind,
) -> Result<BTreeSet<TypeId>, EmitError> {
    let mut visited = BTreeSet::new();
    let mut children = Vec::new();
    // Bound: each `TypeId` in `model` enters `visited` at most once.
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
        if stops_closure(model, id, ty, kind)? {
            continue;
        }
        if let Some(inner) = schema::transparent_container_inner(model, id) {
            pending.push(inner);
            continue;
        }
        let canonical = model.canonical_id(id);
        if canonical != id {
            pending.push(canonical);
            continue;
        }
        children.clear();
        analysis::definition_children(&ty.source.type_def, &mut children)
            .map_err(|_err| EmitError::Malformed)?;
        for &child in &children {
            if kind != ClosureKind::Skip && !child_is_called(model, ty, child)? {
                continue;
            }
            pending.push(child);
        }
    }
    Ok(visited)
}

/// Returns whether `kind` handles `id` directly without calling any child codec function.
fn stops_closure(
    model: &Model<'_>,
    id: TypeId,
    ty: &crate::model::Type<'_>,
    kind: ClosureKind,
) -> Result<bool, EmitError> {
    if ty.fixed_size == Some(0) {
        return Ok(true);
    }
    if matches!(ty.source.type_def, TypeDef::Compact(_) | TypeDef::BitSequence(_)) {
        return Ok(true);
    }
    if schema::is_raw_byte_sequence(model, id)? || schema::is_string_type(model, id)? {
        return Ok(true);
    }
    let canonical = model.canonical_id(id);
    if schema::match_builtin(model, canonical).is_some() {
        return Ok(true);
    }
    if kind != ClosureKind::Skip && schema::is_fieldless_variant(model, canonical)? {
        return Ok(true);
    }
    if let TypeDef::Array { len: _, ty: elem } = ty.source.type_def
        && schema::is_byte_array(model, elem)?
    {
        return Ok(true);
    }
    Ok(false)
}

/// Returns whether `encode_type_<parent>` / `decode_type_<parent>` calls a codec for `child`.
fn child_is_called(
    model: &Model<'_>,
    parent: &crate::model::Type<'_>,
    child: TypeId,
) -> Result<bool, EmitError> {
    if matches!(
        parent.source.type_def,
        TypeDef::Tuple(_) | TypeDef::Sequence(_) | TypeDef::Array { len: _, ty: _ }
    ) {
        return Ok(true);
    }
    let id = parent.source.type_id;
    if schema::match_option(model, id).is_some() || schema::match_result(model, id).is_some() {
        return Ok(true);
    }
    model.type_carries_data(child).map_err(|_err| EmitError::Malformed)
}

/// Renders `interface/src/codec.rs` containing only helpers referenced by `features`.
fn render_codec_root(features: CodecFeatures) -> String {
    let mut output = String::new();
    output.push_str(CODEC_HEADER);
    if features.has(CodecFeatures::STORAGE_HASHER) {
        output.push_str("use bittensor_crypto::hash::xxhash::XxHash64;\n");
    }
    let depth_mask = CodecFeatures::DECODE_COMPLETE
        | CodecFeatures::DECODE_BYTES
        | CodecFeatures::ENCODE_ERA
        | CodecFeatures::DECODE_ERA
        | CodecFeatures::CALL_HELPERS;
    if features.has(depth_mask) {
        output.push_str("use bittensor_metadata::depth::Depth;\n");
    }
    if features.has(CodecFeatures::DECODE_BYTES | CodecFeatures::DECODE_STR) {
        output.push_str("use bittensor_scale::{compact, sequence};\n");
    } else {
        output.push_str("use bittensor_scale::compact;\n");
    }
    let decode_err_mask = CodecFeatures::DECODE_COMPLETE
        | CodecFeatures::TAKE_CHUNK
        | CodecFeatures::DECODE_ERA
        | CodecFeatures::DECODE_BITS;
    if features.has(decode_err_mask) {
        output.push_str("use crate::error::{DecodeError, EncodeError};\n");
    } else {
        output.push_str("use crate::error::EncodeError;\n");
    }
    output.push_str(CODEC_MODS);
    output.push_str(if features.has(CodecFeatures::STORAGE_HASHER) {
        SINK_WITH_HASHERS
    } else {
        SINK_CORE_ONLY
    });
    if features.has(CodecFeatures::WRITE_BYTE_SLICE) {
        output.push_str(SINK_WRITE_BYTE_SLICE);
    }
    if features.has(CodecFeatures::WRITE_STR) {
        output.push_str(SINK_WRITE_STR);
    }
    output.push_str("}\n\n");
    output.push_str(CODEC_MEASURE_PUBLISH);
    append_optional_codec_sections(features, &mut output);
    output
}

/// Appends optional helper functions enabled in `features` to `output`.
fn append_optional_codec_sections(features: CodecFeatures, output: &mut String) {
    if features.has(CodecFeatures::CALL_HELPERS) {
        output.push_str(CODEC_CALL_HELPERS);
    }
    if features.has(CodecFeatures::DECODE_COMPLETE) {
        output.push_str(CODEC_DECODE_COMPLETE);
    }
    if features.has(CodecFeatures::TAKE_CHUNK) {
        output.push_str(CODEC_TAKE_CHUNK);
    }
    if features.has(CodecFeatures::DECODE_BOOL) {
        output.push_str(CODEC_DECODE_BOOL);
    }
    if features.has(CodecFeatures::DECODE_CHAR) {
        output.push_str(CODEC_DECODE_CHAR);
    }
    if features.has(CodecFeatures::DECODE_BYTES) {
        output.push_str(CODEC_DECODE_BYTES);
    }
    if features.has(CodecFeatures::DECODE_STR) {
        output.push_str(CODEC_DECODE_STR);
    }
    if features.has(CodecFeatures::ENCODE_ERA) {
        output.push_str(CODEC_ENCODE_ERA);
    }
    if features.has(CodecFeatures::DECODE_ERA) {
        output.push_str(CODEC_DECODE_ERA);
    }
    if features.has(CodecFeatures::ENCODE_BITS) || features.has(CodecFeatures::DECODE_BITS) {
        output.push_str(CODEC_BIT_HELPERS);
    }
    if features.has(CodecFeatures::ENCODE_BITS) {
        output.push_str(CODEC_ENCODE_BITS);
    }
    if features.has(CodecFeatures::DECODE_BITS) {
        output.push_str(CODEC_DECODE_BITS);
    }
    if features.has(CodecFeatures::STORAGE_HASHER) {
        output.push_str(CODEC_STORAGE_HASHER);
    }
}

/// Top doc comment and mandatory imports of `interface/src/codec.rs`.
const CODEC_HEADER: &str = "\
//! Internal static-dispatch SCALE encoding, decoding, skipping, and streaming hashing.

use bittensor_crypto::hash::blake2b::Blake2b;
";

/// Submodule declarations of `interface/src/codec.rs`.
const CODEC_MODS: &str = "\n\
pub(crate) mod decode;
pub(crate) mod encode;
pub(crate) mod skip;
";

/// `Sink` definition with all storage-hasher variants enabled.
const SINK_WITH_HASHERS: &str = "\n\
/// Streaming SCALE output sink supporting measurement, direct writes, and storage key hashing.
pub(crate) enum Sink<'a> {
    /// Accumulates total encoded byte length without writing.
    Measure(usize),
    /// Writes directly into a pre-sized output slice.
    Write {
        /// Target output buffer.
        out: &'a mut [u8],
        /// Next write cursor position.
        pos: usize,
    },
    /// Streams bytes into BLAKE2b-128.
    Blake2_128(Blake2b<16>),
    /// Streams bytes into BLAKE2b-256.
    Blake2_256(Blake2b<32>),
    /// Streams bytes into Twox64 (seed 0).
    Twox64(XxHash64),
    /// Streams bytes into Twox128 (seeds 0, 1).
    Twox128(XxHash64, XxHash64),
    /// Streams bytes into Twox256 (seeds 0, 1, 2, 3).
    Twox256(XxHash64, XxHash64, XxHash64, XxHash64),
}

impl<'a> Sink<'a> {
    /// Creates a writing sink over `out`.
    pub(crate) const fn write(out: &'a mut [u8]) -> Self {
        Self::Write { out, pos: 0 }
    }

    /// Returns bytes measured or written so far.
    pub(crate) const fn position(&self) -> usize {
        match self {
            Self::Measure(len) => *len,
            Self::Write { pos, .. } => *pos,
            Self::Blake2_128(_)
            | Self::Blake2_256(_)
            | Self::Twox64(_)
            | Self::Twox128(_, _)
            | Self::Twox256(_, _, _, _) => 0,
        }
    }

    /// Writes one byte into the active sink.
    pub(crate) fn write_byte(&mut self, byte: u8) -> Result<(), EncodeError> {
        self.write_bytes(&[byte])
    }

    /// Writes `bytes` into the active sink.
    pub(crate) fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        match self {
            Self::Measure(len) => {
                *len = len.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
                Ok(())
            }
            Self::Write { out, pos } => {
                let end = pos.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
                let slot = out.get_mut(*pos..end).ok_or(EncodeError::OutputTooSmall { required: end })?;
                slot.copy_from_slice(bytes);
                *pos = end;
                Ok(())
            }
            Self::Blake2_128(hasher) => {
                hasher.update_public(bytes);
                Ok(())
            }
            Self::Blake2_256(hasher) => {
                hasher.update_public(bytes);
                Ok(())
            }
            Self::Twox64(h0) => {
                h0.update(bytes);
                Ok(())
            }
            Self::Twox128(h0, h1) => {
                h0.update(bytes);
                h1.update(bytes);
                Ok(())
            }
            Self::Twox256(h0, h1, h2, h3) => {
                h0.update(bytes);
                h1.update(bytes);
                h2.update(bytes);
                h3.update(bytes);
                Ok(())
            }
        }
    }

    /// Writes a canonical SCALE compact integer.
    pub(crate) fn write_compact(&mut self, value: u128) -> Result<(), EncodeError> {
        let mut buf = [0_u8; compact::MAX_ENCODED_BYTES];
        let written = compact::encode_into(value, &mut buf).map_err(|_| EncodeError::LengthOverflow)?;
        let bytes = buf.get(..written).ok_or(EncodeError::LengthOverflow)?;
        self.write_bytes(bytes)
    }
";

/// `Sink` definition when no storage entry uses key hashers (only `Measure`, `Write`, `Blake2_256`).
const SINK_CORE_ONLY: &str = "\n\
/// Streaming SCALE output sink supporting measurement, direct writes, and signing payload hashing.
pub(crate) enum Sink<'a> {
    /// Accumulates total encoded byte length without writing.
    Measure(usize),
    /// Writes directly into a pre-sized output slice.
    Write {
        /// Target output buffer.
        out: &'a mut [u8],
        /// Next write cursor position.
        pos: usize,
    },
    /// Streams bytes into BLAKE2b-256.
    Blake2_256(Blake2b<32>),
}

impl<'a> Sink<'a> {
    /// Creates a writing sink over `out`.
    pub(crate) const fn write(out: &'a mut [u8]) -> Self {
        Self::Write { out, pos: 0 }
    }

    /// Returns bytes measured or written so far.
    pub(crate) const fn position(&self) -> usize {
        match self {
            Self::Measure(len) => *len,
            Self::Write { pos, .. } => *pos,
            Self::Blake2_256(_) => 0,
        }
    }

    /// Writes one byte into the active sink.
    pub(crate) fn write_byte(&mut self, byte: u8) -> Result<(), EncodeError> {
        self.write_bytes(&[byte])
    }

    /// Writes `bytes` into the active sink.
    pub(crate) fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        match self {
            Self::Measure(len) => {
                *len = len.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
                Ok(())
            }
            Self::Write { out, pos } => {
                let end = pos.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
                let slot = out.get_mut(*pos..end).ok_or(EncodeError::OutputTooSmall { required: end })?;
                slot.copy_from_slice(bytes);
                *pos = end;
                Ok(())
            }
            Self::Blake2_256(hasher) => {
                hasher.update_public(bytes);
                Ok(())
            }
        }
    }

    /// Writes a canonical SCALE compact integer.
    pub(crate) fn write_compact(&mut self, value: u128) -> Result<(), EncodeError> {
        let mut buf = [0_u8; compact::MAX_ENCODED_BYTES];
        let written = compact::encode_into(value, &mut buf).map_err(|_| EncodeError::LengthOverflow)?;
        let bytes = buf.get(..written).ok_or(EncodeError::LengthOverflow)?;
        self.write_bytes(bytes)
    }
";

/// Optional `Sink::write_byte_slice` method.
const SINK_WRITE_BYTE_SLICE: &str = "\n\
    /// Writes a byte slice as SCALE `Vec<u8>` (compact length + bytes).
    pub(crate) fn write_byte_slice(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        let count = u32::try_from(bytes.len()).map_err(|_| EncodeError::LengthOverflow)?;
        self.write_compact(u128::from(count))?;
        self.write_bytes(bytes)
    }
";

/// Optional `Sink::write_str` method.
const SINK_WRITE_STR: &str = "\n\
    /// Writes a UTF-8 string slice as SCALE `str`.
    pub(crate) fn write_str(&mut self, text: &str) -> Result<(), EncodeError> {
        self.write_byte_slice(text.as_bytes())
    }
";

/// `measure` and two-pass atomic `publish`.
const CODEC_MEASURE_PUBLISH: &str = "\
/// Measures the exact encoded length produced by `encode` while validating every field.
pub(crate) fn measure<F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>>(
    encode: F,
) -> Result<usize, EncodeError> {
    let mut sink = Sink::Measure(0);
    encode(&mut sink)?;
    Ok(sink.position())
}

/// Runs two-pass measure-then-write publication with failure atomicity (writes nothing if `out`
/// is shorter than the required length or if validation fails).
pub(crate) fn publish<F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>>(
    out: &mut [u8],
    encode: F,
) -> Result<usize, EncodeError> {
    let required = measure(&encode)?;
    let target = out.get_mut(..required).ok_or(EncodeError::OutputTooSmall { required })?;
    let mut writer = Sink::write(target);
    encode(&mut writer)?;
    Ok(required)
}
";

/// Shared call length & publication helpers called by every generated pallet call struct.
const CODEC_CALL_HELPERS: &str = "\n\
/// Measures the encoded length of a pallet call (2-byte prefix + fields).
pub(crate) fn call_encoded_len<F: Fn(Depth, &mut Sink<'_>) -> Result<(), EncodeError>>(
    pallet_index: u8,
    call_index: u8,
    encode_fields: F,
) -> Result<usize, EncodeError> {
    measure(|sink| {
        sink.write_bytes(&[pallet_index, call_index])?;
        let child = Depth::ROOT.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        encode_fields(child, sink)
    })
}

/// Encodes a pallet call (2-byte prefix + fields) atomically into `out`.
pub(crate) fn encode_call_into<F: Fn(Depth, &mut Sink<'_>) -> Result<(), EncodeError>>(
    pallet_index: u8,
    call_index: u8,
    out: &mut [u8],
    encode_fields: F,
) -> Result<usize, EncodeError> {
    publish(out, |sink| {
        sink.write_bytes(&[pallet_index, call_index])?;
        let child = Depth::ROOT.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        encode_fields(child, sink)
    })
}
";

/// `decode_complete` helper.
const CODEC_DECODE_COMPLETE: &str = "\n\
/// Decodes one complete value from `input`, rejecting trailing bytes.
pub(crate) fn decode_complete<'a, T>(
    input: &'a [u8],
    decode: fn(&'a [u8], Depth) -> Result<(T, &'a [u8]), DecodeError>,
) -> Result<T, DecodeError> {
    let (value, rest) = decode(input, Depth::ROOT)?;
    if !rest.is_empty() {
        return Err(DecodeError::TrailingBytes);
    }
    Ok(value)
}
";

/// `take_chunk` helper.
const CODEC_TAKE_CHUNK: &str = "\n\
/// Reads an exact `N`-byte chunk from the front of `input`.
pub(crate) fn take_chunk<const N: usize>(input: &[u8]) -> Result<([u8; N], &[u8]), DecodeError> {
    let Some((&chunk, rest)) = input.split_first_chunk::<N>() else {
        return Err(DecodeError::Malformed);
    };
    Ok((chunk, rest))
}
";

/// Optional `decode_bool` helper.
const CODEC_DECODE_BOOL: &str = "\n\
/// Decodes a canonical `bool` (`0` or `1`).
pub(crate) fn decode_bool(input: &[u8]) -> Result<(bool, &[u8]), DecodeError> {
    let ([byte], rest) = take_chunk::<1>(input)?;
    match byte {
        0 => Ok((false, rest)),
        1 => Ok((true, rest)),
        _ => Err(DecodeError::Malformed),
    }
}
";

/// Optional `decode_char` helper.
const CODEC_DECODE_CHAR: &str = "\n\
/// Decodes a canonical Unicode scalar `char` (`u32` LE).
pub(crate) fn decode_char(input: &[u8]) -> Result<(char, &[u8]), DecodeError> {
    let (bytes, rest) = take_chunk::<4>(input)?;
    let value = char::from_u32(u32::from_le_bytes(bytes)).ok_or(DecodeError::Malformed)?;
    Ok((value, rest))
}
";

/// Optional `decode_bytes` helper.
const CODEC_DECODE_BYTES: &str = "\n\
/// Decodes a SCALE `Vec<u8>` byte slice.
pub(crate) fn decode_bytes<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let (len, rest) = sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let _ = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    }
    let Some((bytes, tail)) = rest.split_at_checked(len) else {
        return Err(DecodeError::Malformed);
    };
    Ok((bytes, tail))
}
";

/// Optional `decode_str` helper.
const CODEC_DECODE_STR: &str = "\n\
/// Decodes a SCALE UTF-8 `str` slice.
pub(crate) fn decode_str(input: &[u8]) -> Result<(&str, &[u8]), DecodeError> {
    let (len, rest) = sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let Some((bytes, tail)) = rest.split_at_checked(len) else {
        return Err(DecodeError::Malformed);
    };
    let text = core::str::from_utf8(bytes).map_err(|_| DecodeError::Malformed)?;
    Ok((text, tail))
}
";

/// Optional `encode_era` helper.
const CODEC_ENCODE_ERA: &str = "\n\
/// Encodes a validated Substrate `Era`.
pub(crate) fn encode_era(
    era: &bittensor_runtime::era::Era,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match *era {
        bittensor_runtime::era::Era::Immortal => sink.write_byte(0),
        bittensor_runtime::era::Era::Mortal(mortal) => {
            let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let _ = mortal.birth(0).map_err(|_| EncodeError::InvalidValue)?;
            let (bytes, len) = bittensor_runtime::era::Era::Mortal(mortal).to_wire();
            let slice = bytes.get(..len).ok_or(EncodeError::InvalidValue)?;
            sink.write_bytes(slice)
        }
    }
}
";

/// Optional `decode_era` helper.
const CODEC_DECODE_ERA: &str = "\n\
/// Decodes a Substrate `Era`.
pub(crate) fn decode_era(
    input: &[u8],
    depth: Depth,
) -> Result<(bittensor_runtime::era::Era, &[u8]), DecodeError> {
    let (decoded, consumed) = bittensor_runtime::era::decode(input).map_err(|_| DecodeError::Malformed)?;
    let rest = input.get(consumed..).ok_or(DecodeError::Malformed)?;
    if matches!(decoded, bittensor_runtime::era::Era::Mortal(_)) {
        let _ = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    }
    Ok((decoded, rest))
}
";

/// Optional shared `BitSequence` layout validation helpers.
const CODEC_BIT_HELPERS: &str = "\n\
/// Byte width of one `BitStore` element.
const fn bit_store_bytes(store: bittensor_metadata::registry::bits::BitStore) -> usize {
    match store {
        bittensor_metadata::registry::bits::BitStore::U8 => 1,
        bittensor_metadata::registry::bits::BitStore::U16 => 2,
        bittensor_metadata::registry::bits::BitStore::U32 => 4,
        bittensor_metadata::registry::bits::BitStore::U64 => 8,
    }
}

/// Computes exact storage byte length for `bit_length` bits in `store`.
fn bit_storage_len(
    bit_length: u32,
    store: bittensor_metadata::registry::bits::BitStore,
) -> Option<usize> {
    if bit_length > bittensor_metadata::registry::bits::MAX_BITS {
        return None;
    }
    let unit_bytes = bit_store_bytes(store);
    let unit_bits = u32::try_from(unit_bytes.checked_mul(8)?).ok()?;
    let units = usize::try_from(bit_length.div_ceil(unit_bits)).ok()?;
    units.checked_mul(unit_bytes)
}

/// Returns whether trailing unused bits in the final `store` word of `bytes` are zero.
fn bit_padding_zero(
    bytes: &[u8],
    bit_length: u32,
    store: bittensor_metadata::registry::bits::BitStore,
    order: bittensor_metadata::registry::bits::BitOrder,
) -> bool {
    let unit_bytes = bit_store_bytes(store);
    let Ok(unit_bits) = u32::try_from(unit_bytes.saturating_mul(8)) else { return false };
    let rem = bit_length % unit_bits;
    if rem == 0 {
        return true;
    }
    let Some(start) = bytes.len().checked_sub(unit_bytes) else { return false };
    let Some(last) = bytes.get(start..) else { return false };
    let mut word: u64 = 0;
    for (index, &byte) in last.iter().enumerate() {
        word |= u64::from(byte).unbounded_shl(u32::try_from(index.saturating_mul(8)).unwrap_or(0));
    }
    let active_mask = match order {
        bittensor_metadata::registry::bits::BitOrder::Lsb0 => {
            1_u64.unbounded_shl(rem).wrapping_sub(1)
        }
        bittensor_metadata::registry::bits::BitOrder::Msb0 => {
            let full = if unit_bits == 64 {
                u64::MAX
            } else {
                1_u64.unbounded_shl(unit_bits).wrapping_sub(1)
            };
            let unused = unit_bits.saturating_sub(rem);
            full & !1_u64.unbounded_shl(unused).wrapping_sub(1)
        }
    };
    (word & !active_mask) == 0
}
";

/// Optional `encode_bit_sequence` helper.
const CODEC_ENCODE_BITS: &str = "\n\
/// Encodes a validated `BitSequence`.
pub(crate) fn encode_bit_sequence(
    value: &crate::cursor::BitSequence<'_>,
    store: bittensor_metadata::registry::bits::BitStore,
    order: bittensor_metadata::registry::bits::BitOrder,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let bit_len = u32::try_from(value.bit_len).map_err(|_| EncodeError::InvalidValue)?;
    let expected = bit_storage_len(bit_len, store).ok_or(EncodeError::InvalidValue)?;
    if value.bytes.len() != expected || !bit_padding_zero(value.bytes, bit_len, store, order) {
        return Err(EncodeError::InvalidValue);
    }
    sink.write_compact(u128::from(bit_len))?;
    sink.write_bytes(value.bytes)
}
";

/// Optional `decode_bit_sequence` helper.
const CODEC_DECODE_BITS: &str = "\n\
/// Decodes and validates a `BitSequence`.
pub(crate) fn decode_bit_sequence<'a>(
    input: &'a [u8],
    store: bittensor_metadata::registry::bits::BitStore,
    order: bittensor_metadata::registry::bits::BitOrder,
) -> Result<(crate::cursor::BitSequence<'a>, &'a [u8]), DecodeError> {
    let (bit_len_u32, rest): (u32, &'a [u8]) =
        compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    let expected = bit_storage_len(bit_len_u32, store).ok_or(DecodeError::Malformed)?;
    let Some((bytes, tail)) = rest.split_at_checked(expected) else {
        return Err(DecodeError::Malformed);
    };
    if !bit_padding_zero(bytes, bit_len_u32, store, order) {
        return Err(DecodeError::Malformed);
    }
    let bit_len = usize::try_from(bit_len_u32).map_err(|_| DecodeError::Malformed)?;
    Ok((crate::cursor::BitSequence { bit_len, bytes }, tail))
}
";

/// Optional `encode_hashed_key` storage key hasher.
const CODEC_STORAGE_HASHER: &str = "\n\
/// Streams one storage key component into `sink` under `hasher_tag` (`0`=Blake2_128,
/// `1`=Blake2_256, `2`=Blake2_128Concat, `3`=Twox128, `4`=Twox256, `5`=Twox64Concat,
/// `6`=Identity).
pub(crate) fn encode_hashed_key<F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>>(
    hasher_tag: u8,
    sink: &mut Sink<'_>,
    encode_raw: F,
) -> Result<(), EncodeError> {
    match sink {
        Sink::Measure(len) => {
            let raw_len = measure(&encode_raw)?;
            let added = match hasher_tag {
                0 | 3 => 16_usize,
                1 | 4 => 32_usize,
                2 => 16_usize.checked_add(raw_len).ok_or(EncodeError::LengthOverflow)?,
                5 => 8_usize.checked_add(raw_len).ok_or(EncodeError::LengthOverflow)?,
                6 => raw_len,
                _ => return Err(EncodeError::InvalidValue),
            };
            *len = len.checked_add(added).ok_or(EncodeError::LengthOverflow)?;
            Ok(())
        }
        Sink::Write { .. } => match hasher_tag {
            0 | 2 => {
                let mut h = Sink::Blake2_128(Blake2b::EMPTY);
                encode_raw(&mut h)?;
                if let Sink::Blake2_128(mut state) = h {
                    let mut digest = [0_u8; 16];
                    state.finalize_public(&mut digest);
                    sink.write_bytes(&digest)?;
                }
                if hasher_tag == 2 {
                    encode_raw(sink)?;
                }
                Ok(())
            }
            1 => {
                let mut h = Sink::Blake2_256(Blake2b::EMPTY);
                encode_raw(&mut h)?;
                if let Sink::Blake2_256(mut state) = h {
                    let mut digest = [0_u8; 32];
                    state.finalize_public(&mut digest);
                    sink.write_bytes(&digest)?;
                }
                Ok(())
            }
            3 => {
                let mut h = Sink::Twox128(XxHash64::with_seed(0), XxHash64::with_seed(1));
                encode_raw(&mut h)?;
                if let Sink::Twox128(h0, h1) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                    sink.write_bytes(&h1.finish().to_le_bytes())?;
                }
                Ok(())
            }
            4 => {
                let mut h = Sink::Twox256(
                    XxHash64::with_seed(0),
                    XxHash64::with_seed(1),
                    XxHash64::with_seed(2),
                    XxHash64::with_seed(3),
                );
                encode_raw(&mut h)?;
                if let Sink::Twox256(h0, h1, h2, h3) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                    sink.write_bytes(&h1.finish().to_le_bytes())?;
                    sink.write_bytes(&h2.finish().to_le_bytes())?;
                    sink.write_bytes(&h3.finish().to_le_bytes())?;
                }
                Ok(())
            }
            5 => {
                let mut h = Sink::Twox64(XxHash64::with_seed(0));
                encode_raw(&mut h)?;
                if let Sink::Twox64(h0) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                }
                encode_raw(sink)
            }
            6 => encode_raw(sink),
            _ => Err(EncodeError::InvalidValue),
        },
        _ => Err(EncodeError::InvalidValue),
    }
}
";
