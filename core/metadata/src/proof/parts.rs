//! The transaction extensions a verified proof covers: their values, decoded against the proof,
//! and the commitments to the proof's digest and runtime version they must make.

use crate::cast;
use crate::cursor::{CursorError, ValueCursor};
use crate::depth::{self, Depth};
use crate::proof::verified::Verified;
use crate::proof::verify::{self, LeafView, Measurement, VerifiedView};
use crate::proof::wire::{self, SignedExtensions};
use crate::proof::{self, ProofError};
use crate::registry::path::Path;
use crate::registry::{self, TypeDef, TypeId};
use crate::value::walk;

/// Identifier of the extension that commits to the metadata digest.
const CHECK_METADATA_HASH: &[u8] = b"CheckMetadataHash";

/// Identifier of the extension that commits to the runtime version.
pub const CHECK_SPEC_VERSION: &[u8] = b"CheckSpecVersion";

/// Field of `CheckMetadataHash` that enables the commitment.
const MODE: &[u8] = b"mode";

/// Variant of [`MODE`] that enables the commitment.
const ENABLED: &[u8] = b"Enabled";

/// Variant of an `Option` that holds a value.
pub const SOME: &[u8] = b"Some";

/// Bytes of a `usize` in an extension's bounds.
const WORD_BYTES: usize = size_of::<usize>();

/// Words of one extension's bounds: the explicit end, the implicit end and the metadata offset.
const BOUND_WORDS: usize = 3;

/// Bytes of one extension's bounds in the workspace.
pub const EXTENSION_BOUNDS_BYTES: usize = BOUND_WORDS * WORD_BYTES;

/// Bytes of the runtime version `CheckSpecVersion` commits to.
const SPEC_VERSION_BYTES: usize = size_of::<u32>();

/// Bytes of the implicit value that commits to a digest: the `Some` tag and the digest.
const DIGEST_COMMITMENT_BYTES: usize = 33;

/// Where one extension's values end, and where its metadata starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionBounds {
    /// End of its explicit value in the extension bytes.
    pub explicit_end: usize,
    /// End of its implicit value in the implicit bytes.
    pub implicit_end: usize,
    /// Start of its metadata in the proof's extensions.
    pub metadata_offset: usize,
}

/// A value and its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Typed<'bytes> {
    /// The type.
    ty: TypeId,
    /// The encoded value.
    value: &'bytes [u8],
}

impl ExtensionBounds {
    /// No extension yet.
    const START: Self = Self { explicit_end: 0, implicit_end: 0, metadata_offset: 0 };

    /// Reads bounds without staging a temporary word array on the stack.
    #[inline]
    fn from_wire(wire: &[u8; EXTENSION_BOUNDS_BYTES]) -> Self {
        let Some((first, rest)) = wire.split_first_chunk::<WORD_BYTES>() else {
            return Self::START;
        };
        let Some((second, rest)) = rest.split_first_chunk::<WORD_BYTES>() else {
            return Self::START;
        };
        let Some((third, _)) = rest.split_first_chunk::<WORD_BYTES>() else { return Self::START };
        Self {
            explicit_end: usize::from_le_bytes(*first),
            implicit_end: usize::from_le_bytes(*second),
            metadata_offset: usize::from_le_bytes(*third),
        }
    }

    /// Writes the bounds.
    fn to_wire(self) -> [u8; EXTENSION_BOUNDS_BYTES] {
        let mut wire = [0_u8; EXTENSION_BOUNDS_BYTES];
        let words = [self.explicit_end, self.implicit_end, self.metadata_offset];
        let (chunks, _) = wire.as_chunks_mut::<WORD_BYTES>();
        // reason: the bounds are `BOUND_WORDS` words by layout.
        for (chunk, word) in chunks.iter_mut().zip(words) {
            *chunk = word.to_le_bytes();
        }
        wire
    }
}

/// One extension's identifier, types and values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionExtension<'bytes> {
    /// Identifier of the extension.
    pub identifier: &'bytes [u8],
    /// Type of its explicit value.
    pub explicit_type_id: TypeId,
    /// Type of its implicit value.
    pub implicit_type_id: TypeId,
    /// Its explicit value.
    pub explicit: &'bytes [u8],
    /// Its implicit value.
    pub implicit: &'bytes [u8],
}

/// A verified proof with the extension and implicit bytes it covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parts<'bytes> {
    /// The proof bytes.
    proof: &'bytes [u8],
    /// The explicit extension values, in order.
    extension: &'bytes [u8],
    /// The implicit extension values, in order.
    implicit: &'bytes [u8],
    /// The verified proof.
    view: VerifiedView<'bytes>,
    /// The bounds of each extension.
    bounds: &'bytes [[u8; EXTENSION_BOUNDS_BYTES]],
}

impl<'bytes> Parts<'bytes> {
    /// Returns the workspace bytes [`Self::open`] needs for `proof`.
    pub fn workspace_len(proof: &[u8]) -> Result<usize, ProofError> {
        Self::measured_workspace_len(&verify::measure(proof)?)
    }

    /// Returns the workspace bytes [`Self::open`] needs for a measured proof.
    pub fn measured_workspace_len(measurement: &Measurement<'_>) -> Result<usize, ProofError> {
        let count = measurement.proof.extrinsic.extension_count;
        bounds_bytes(count)?.checked_add(measurement.scratch_size).ok_or(ProofError::TooLarge)
    }

    /// Verifies a measured proof and the extension and implicit values it covers.
    pub fn open(
        proof: &'bytes [u8],
        measurement: &Measurement<'bytes>,
        extension: &'bytes [u8],
        implicit: &'bytes [u8],
        workspace: &'bytes mut [u8],
    ) -> Result<Self, ProofError> {
        let count = measurement.proof.extrinsic.extension_count;
        let (storage, scratch) = workspace
            .split_at_mut_checked(bounds_bytes(count)?)
            .ok_or(ProofError::ScratchTooSmall)?;
        let view = verify::verified_view(measurement, scratch)?;
        let (bounds, _) = storage.as_chunks_mut::<EXTENSION_BOUNDS_BYTES>();
        let leaf = view.leaf_view();
        decode_extensions(
            &leaf,
            &view.extrinsic().signed_extensions(),
            view.digest(),
            view.info().spec_version,
            extension,
            implicit,
            bounds,
        )?;
        Ok(Self { proof, extension, implicit, view, bounds })
    }

    /// Verifies a measured proof and its extension and implicit values into `workspace`, writes
    /// its [`Verified`] record into `output`, and returns its compact [`LeafView`].
    // reason: keeps 1 `Parts::open_into` frame separate from `verify_and_write_transaction` on Cortex-M33.
    #[inline(never)]
    pub fn open_into(
        proof: &'bytes [u8],
        measurement: &Measurement<'bytes>,
        extension: &'bytes [u8],
        implicit: &'bytes [u8],
        workspace: &'bytes mut [u8],
        output: &mut Verified,
    ) -> Result<LeafView<'bytes>, ProofError> {
        let count = measurement.proof.extrinsic.extension_count;
        let (storage, scratch) = workspace
            .split_at_mut_checked(bounds_bytes(count)?)
            .ok_or(ProofError::ScratchTooSmall)?;
        let leaf = verify::into(proof, measurement, scratch, output)?;
        let (bounds, _) = storage.as_chunks_mut::<EXTENSION_BOUNDS_BYTES>();
        decode_extensions(
            &leaf,
            &measurement.proof.extrinsic.signed_extensions(),
            output.digest(),
            output.spec_version(),
            extension,
            implicit,
            bounds,
        )?;
        Ok(leaf)
    }

    /// Rebuilds the parts [`Self::open`] returned from the proof that `verified` records, the
    /// same extension and implicit values, and the `workspace` it filled.
    pub fn reopen(
        proof: &'bytes [u8],
        extension: &'bytes [u8],
        implicit: &'bytes [u8],
        workspace: &'bytes [u8],
        verified: &Verified,
    ) -> Result<Self, ProofError> {
        let (storage, scratch) = workspace
            .split_at_checked(bounds_bytes(verified.extension_count)?)
            .ok_or(ProofError::ProofMalformed)?;
        let view = VerifiedView::reopen(proof, scratch, verified)?;
        let (bounds, _) = storage.as_chunks::<EXTENSION_BOUNDS_BYTES>();
        Ok(Self { proof, extension, implicit, view, bounds })
    }

    /// Returns these parts as integers: the proof's verification, for [`Self::reopen`].
    pub fn verified(&self) -> Result<Verified, ProofError> {
        self.view.verified(self.proof)
    }

    /// Returns these parts with other extension and implicit values, checked against the same
    /// proof, their bounds kept in `boundaries`.
    pub fn with_extensions<'other>(
        &self,
        extension: &'other [u8],
        implicit: &'other [u8],
        boundaries: &'other mut [[u8; EXTENSION_BOUNDS_BYTES]],
    ) -> Result<Parts<'other>, ProofError>
    where
        'bytes: 'other,
    {
        if boundaries.len() != self.extension_count() {
            return Err(ProofError::ProofMalformed);
        }
        let leaf = self.view.leaf_view();
        decode_extensions(
            &leaf,
            &self.view.extrinsic().signed_extensions(),
            self.view.digest(),
            self.view.info().spec_version,
            extension,
            implicit,
            boundaries,
        )?;
        let view = self.view.clone();
        Ok(Parts { proof: self.proof, extension, implicit, view, bounds: boundaries })
    }

    /// Returns these parts with the extension and implicit values whose bounds
    /// [`Self::with_extensions`] recorded in `boundaries`, which are not checked again.
    pub fn with_recorded_extensions<'other>(
        &self,
        extension: &'other [u8],
        implicit: &'other [u8],
        boundaries: &'other [[u8; EXTENSION_BOUNDS_BYTES]],
    ) -> Result<Parts<'other>, ProofError>
    where
        'bytes: 'other,
    {
        if boundaries.len() != self.extension_count() {
            return Err(ProofError::ProofMalformed);
        }
        let view = self.view.clone();
        Ok(Parts { proof: self.proof, extension, implicit, view, bounds: boundaries })
    }

    /// Returns the verified proof.
    pub const fn view(&self) -> &VerifiedView<'bytes> {
        &self.view
    }

    /// Returns the proof bytes.
    pub const fn proof(&self) -> &'bytes [u8] {
        self.proof
    }

    /// Returns the explicit extension values.
    pub const fn extension(&self) -> &'bytes [u8] {
        self.extension
    }

    /// Returns the implicit extension values.
    pub const fn implicit(&self) -> &'bytes [u8] {
        self.implicit
    }

    /// Returns the number of extensions.
    pub const fn extension_count(&self) -> usize {
        self.bounds.len()
    }

    /// Returns `call` once it is one value of the proof's call type.
    pub fn validate_call<'call>(&self, call: &'call [u8]) -> Result<&'call [u8], ProofError> {
        walk::validate(&self.view, self.view.call_ty(), call).map_err(ProofError::walk)?;
        Ok(call)
    }

    /// Returns the extension at `index`.
    pub fn extension_at(&self, index: usize) -> Result<TransactionExtension<'bytes>, ProofError> {
        let input = ExtensionSlice {
            extensions: self.view.extrinsic().extensions,
            extension: self.extension,
            implicit: self.implicit,
            bounds: self.bounds,
            synthetic_start: self.view.leaf_view().synthetic_base(),
        };
        extension_at_bounds(&input, index)
    }

    /// Returns the extension `identifier`, if the proof has it.
    pub fn extension_by_identifier(
        &self,
        identifier: &[u8],
    ) -> Result<Option<TransactionExtension<'bytes>>, ProofError> {
        for index in 0..self.extension_count() {
            let extension = self.extension_at(index)?;
            if extension.identifier == identifier {
                return Ok(Some(extension));
            }
        }
        Ok(None)
    }

    /// Returns a cursor over the explicit value of the extension at `index`.
    pub fn extension_value_cursor(
        &self,
        index: usize,
    ) -> Result<ValueCursor<'_, VerifiedView<'_>>, ProofError> {
        let extension = self.extension_at(index)?;
        Ok(ValueCursor::new(&self.view, extension.explicit_type_id, extension.explicit))
    }

    /// Returns a cursor over the implicit value of the extension at `index`.
    pub fn implicit_value_cursor(
        &self,
        index: usize,
    ) -> Result<ValueCursor<'_, VerifiedView<'_>>, ProofError> {
        let extension = self.extension_at(index)?;
        Ok(ValueCursor::new(&self.view, extension.implicit_type_id, extension.implicit))
    }

    /// Returns the path of `type_id`.
    pub fn path(&self, type_id: TypeId) -> Result<Path<'bytes>, ProofError> {
        self.view.path(type_id).map_err(proof::incomplete)
    }
}

/// Rebuilds the compact [`LeafView`] of a verified transaction from `proof`, `workspace` and
/// `verified`, skipping the extension bounds at the start of `workspace`.
pub fn leaf_view<'bytes>(
    proof: &'bytes [u8],
    workspace: &'bytes [u8],
    verified: &Verified,
) -> Result<LeafView<'bytes>, ProofError> {
    let (_, scratch) = workspace
        .split_at_checked(bounds_bytes(verified.extension_count)?)
        .ok_or(ProofError::ProofMalformed)?;
    LeafView::reopen(proof, scratch, verified)
}

/// Returns the extension at `index` directly from a verified transaction's buffers without
/// reconstructing [`Parts`] or [`VerifiedView`].
#[inline]
pub fn extension_at<'bytes>(
    proof: &'bytes [u8],
    extension: &'bytes [u8],
    implicit: &'bytes [u8],
    workspace: &'bytes [u8],
    verified: &Verified,
    index: usize,
) -> Result<TransactionExtension<'bytes>, ProofError> {
    let storage = workspace
        .get(..bounds_bytes(verified.extension_count)?)
        .ok_or(ProofError::ProofMalformed)?;
    let (bounds, _) = storage.as_chunks::<EXTENSION_BOUNDS_BYTES>();
    extension_at_recorded(proof, extension, implicit, bounds, verified, index)
}

/// Which value of a transaction extension to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionPart {
    /// The explicit value carried in the extrinsic.
    Explicit,
    /// The implicit value carried only in the signing payload.
    Implicit,
}

/// Returns the explicit or implicit value and type id of the extension at `index`.
///
/// Reads directly from `workspace` and `verified` so callers avoid staging a full
/// [`TransactionExtension`] on the stack.
#[inline]
pub fn extension_value_at<'bytes>(
    proof: &'bytes [u8],
    extension: &'bytes [u8],
    implicit: &'bytes [u8],
    workspace: &'bytes [u8],
    verified: &Verified,
    index: usize,
    part: ExtensionPart,
) -> Result<(TypeId, &'bytes [u8]), ProofError> {
    let storage = workspace
        .get(..bounds_bytes(verified.extension_count)?)
        .ok_or(ProofError::ProofMalformed)?;
    let (bounds, _) = storage.as_chunks::<EXTENSION_BOUNDS_BYTES>();
    extension_value_at_recorded(proof, extension, implicit, bounds, verified, index, part)
}

/// Returns the explicit or implicit value and type id of the extension at `index` from
/// pre-recorded `bounds`.
pub fn extension_value_at_recorded<'bytes>(
    proof: &'bytes [u8],
    extension: &'bytes [u8],
    implicit: &'bytes [u8],
    bounds: &[[u8; EXTENSION_BOUNDS_BYTES]],
    verified: &Verified,
    index: usize,
    part: ExtensionPart,
) -> Result<(TypeId, &'bytes [u8]), ProofError> {
    let extensions = verified.signed_extensions(proof)?;
    let bound = ExtensionBounds::from_wire(bounds.get(index).ok_or(ProofError::Malformed)?);
    let start = match index.checked_sub(1) {
        Some(previous) => {
            ExtensionBounds::from_wire(bounds.get(previous).ok_or(ProofError::Malformed)?)
        }
        None => ExtensionBounds::START,
    };
    let input = extensions
        .get(bound.metadata_offset..)
        .filter(|rest| !rest.is_empty())
        .ok_or(ProofError::Malformed)?;
    let (identifier, rest) = registry::wire::bytes(input).map_err(proof::malformed)?;
    let _ = registry::wire::utf8_bytes(identifier).map_err(proof::malformed)?;
    let (explicit_type_id, rest) =
        registry::reference::decode_type_id(rest, verified.synthetic_start)
            .map_err(proof::malformed)?;
    let (implicit_type_id, _) = registry::reference::decode_type_id(rest, verified.synthetic_start)
        .map_err(proof::malformed)?;
    match part {
        ExtensionPart::Implicit => {
            Ok((implicit_type_id, bounded(implicit, start.implicit_end, bound.implicit_end)?))
        }
        ExtensionPart::Explicit => {
            Ok((explicit_type_id, bounded(extension, start.explicit_end, bound.explicit_end)?))
        }
    }
}

/// Borrowed slices and metadata needed to decode one transaction extension from recorded bounds.
struct ExtensionSlice<'bytes> {
    /// Encoded signed extension metadata slice from the proof.
    extensions: &'bytes [u8],
    /// Concatenated explicit extension values.
    extension: &'bytes [u8],
    /// Concatenated implicit extension values.
    implicit: &'bytes [u8],
    /// Recorded per-extension bounds in the workspace.
    bounds: &'bytes [[u8; EXTENSION_BOUNDS_BYTES]],
    /// First synthetic type id.
    synthetic_start: u32,
}

/// Returns the extension at `index` from pre-recorded `bounds` without reconstructing [`Parts`]
/// or [`VerifiedView`].
#[inline]
pub fn extension_at_recorded<'bytes>(
    proof: &'bytes [u8],
    extension: &'bytes [u8],
    implicit: &'bytes [u8],
    bounds: &'bytes [[u8; EXTENSION_BOUNDS_BYTES]],
    verified: &Verified,
    index: usize,
) -> Result<TransactionExtension<'bytes>, ProofError> {
    let input = ExtensionSlice {
        extensions: verified.signed_extensions(proof)?,
        extension,
        implicit,
        bounds,
        synthetic_start: verified.synthetic_start,
    };
    extension_at_bounds(&input, index)
}

/// Reads the extension at `index` from pre-sliced `input`.
fn extension_at_bounds<'bytes>(
    input: &ExtensionSlice<'bytes>,
    index: usize,
) -> Result<TransactionExtension<'bytes>, ProofError> {
    let bound = ExtensionBounds::from_wire(input.bounds.get(index).ok_or(ProofError::Malformed)?);
    let start = match index.checked_sub(1) {
        Some(previous) => {
            ExtensionBounds::from_wire(input.bounds.get(previous).ok_or(ProofError::Malformed)?)
        }
        None => ExtensionBounds::START,
    };
    let encoded = input
        .extensions
        .get(bound.metadata_offset..)
        .filter(|rest| !rest.is_empty())
        .ok_or(ProofError::Malformed)?;
    let (identifier, rest) = registry::wire::bytes(encoded).map_err(proof::malformed)?;
    let identifier = registry::wire::utf8_bytes(identifier).map_err(proof::malformed)?;
    let (explicit_type_id, rest) = registry::reference::decode_type_id(rest, input.synthetic_start)
        .map_err(proof::malformed)?;
    let (implicit_type_id, _) = registry::reference::decode_type_id(rest, input.synthetic_start)
        .map_err(proof::malformed)?;
    Ok(TransactionExtension {
        identifier,
        explicit_type_id,
        implicit_type_id,
        explicit: bounded(input.extension, start.explicit_end, bound.explicit_end)?,
        implicit: bounded(input.implicit, start.implicit_end, bound.implicit_end)?,
    })
}

/// Returns the workspace bytes of the bounds of `count` extensions.
fn bounds_bytes(count: u32) -> Result<usize, ProofError> {
    let count = cast::widen_u32_to_usize(count);
    count.checked_mul(EXTENSION_BOUNDS_BYTES).ok_or(ProofError::TooLarge)
}

/// Splits the extension and implicit values by the proof's extensions, records their bounds and
/// checks the commitments.
fn decode_extensions(
    view: &LeafView<'_>,
    extensions: &SignedExtensions<'_>,
    digest: &[u8; wire::NODE_BYTES],
    spec_version: u32,
    extension: &[u8],
    implicit: &[u8],
    bounds: &mut [[u8; EXTENSION_BOUNDS_BYTES]],
) -> Result<(), ProofError> {
    let mut items = extensions.iter();
    let mut explicit_rest = extension;
    let mut implicit_rest = implicit;
    let mut index: usize = 0;
    let mut metadata_hash_bound = false;
    // Bound: consumes one extension from `items` per pass until `items` ends.
    loop {
        let metadata_offset = registry::wire::consumed(extensions.bytes(), items.bytes());
        let Some(item) = items.next() else { break };
        let Ok(item) = item else { return Err(ProofError::Malformed) };
        let explicit_type = view.type_id(item.included_in_extrinsic);
        let implicit_type = view.type_id(item.included_in_signed_data);
        let Ok(explicit_type) = explicit_type else { return Err(ProofError::Malformed) };
        let Ok(implicit_type) = implicit_type else { return Err(ProofError::Malformed) };
        let explicit_value;
        (explicit_value, explicit_rest) =
            walk::decode(view, explicit_type, explicit_rest).map_err(ProofError::walk)?;
        let implicit_value;
        (implicit_value, implicit_rest) =
            walk::decode(view, implicit_type, implicit_rest).map_err(ProofError::walk)?;
        let explicit_end = registry::wire::consumed(extension, explicit_rest);
        let implicit_end = registry::wire::consumed(implicit, implicit_rest);
        let bound = ExtensionBounds { explicit_end, implicit_end, metadata_offset };
        *bounds.get_mut(index).ok_or(ProofError::Malformed)? = bound.to_wire();
        if item.identifier == CHECK_METADATA_HASH {
            let explicit_typed = Typed { ty: explicit_type, value: explicit_value };
            let implicit_typed = Typed { ty: implicit_type, value: implicit_value };
            let _: &[u8; wire::NODE_BYTES] =
                check_metadata_hash(view, digest, &explicit_typed, &implicit_typed)?;
            metadata_hash_bound = true;
        } else if item.identifier == CHECK_SPEC_VERSION {
            let _: u32 = check_spec_version(spec_version, implicit_value)?;
        } else {
            // reason: the other extensions commit to nothing the proof holds.
        }
        index = index.checked_add(1).ok_or(ProofError::Malformed)?;
    }
    if index != bounds.len() || !explicit_rest.is_empty() || !implicit_rest.is_empty() {
        return Err(ProofError::Malformed);
    }
    if !metadata_hash_bound {
        return Err(ProofError::MetadataHashMismatch);
    }
    Ok(())
}

/// Returns the runtime version once `CheckSpecVersion`'s implicit value is the proof's.
fn check_spec_version(expected: u32, implicit: &[u8]) -> Result<u32, ProofError> {
    let Ok(version) = <[u8; SPEC_VERSION_BYTES]>::try_from(implicit) else {
        return Err(ProofError::SpecVersionMismatch);
    };
    let version = u32::from_le_bytes(version);
    if version != expected {
        return Err(ProofError::SpecVersionMismatch);
    }
    Ok(version)
}

/// Returns the digest once `CheckMetadataHash` is enabled and its implicit value is `Some` of the
/// proof's digest.
// reason: keeps 1 `CheckMetadataHash` check frame out of `decode_extensions` across `walk::decode`.
#[inline(never)]
fn check_metadata_hash<'digest>(
    view: &LeafView<'_>,
    expected_digest: &'digest [u8; wire::NODE_BYTES],
    explicit: &Typed<'_>,
    implicit: &Typed<'_>,
) -> Result<&'digest [u8; wire::NODE_BYTES], ProofError> {
    if explicit.value != [1] {
        return Err(ProofError::MetadataHashMismatch);
    }
    let TypeDef::Composite(fields) =
        view.resolve_type_def(explicit.ty).map_err(proof::incomplete)?
    else {
        return Err(ProofError::MetadataHashMismatch);
    };
    let mut rest = explicit.value;
    let mut enabled = false;
    let child_depth = Depth::ROOT.descend().map_err(|_deep| ProofError::NestingTooDeep)?;
    for field in fields.iter() {
        let field = field.map_err(proof::malformed)?;
        let (field_bytes, next_rest) =
            walk::decode(view, field.ty, rest).map_err(ProofError::walk)?;
        rest = next_rest;
        if field.name == Some(MODE) {
            if enabled {
                return Err(ProofError::MetadataHashMismatch);
            }
            let TypeDef::Variant(variants) =
                view.resolve_type_def(field.ty).map_err(proof::incomplete)?
            else {
                return Err(ProofError::MetadataHashMismatch);
            };
            let Some((&index, payload)) = field_bytes.split_first() else {
                return Err(ProofError::MetadataHashMismatch);
            };
            let Some(variant) = variants.by_index(index).map_err(proof::malformed)? else {
                return Err(ProofError::MetadataHashMismatch);
            };
            if variant.name != ENABLED {
                return Err(ProofError::MetadataHashMismatch);
            }
            if !variant.fields.is_empty() {
                let inner_depth =
                    child_depth.descend().map_err(|_deep| ProofError::NestingTooDeep)?;
                reject_nested_mode_in_fields(view, &variant.fields, payload, inner_depth)?;
            }
            enabled = true;
        } else if !matches!(
            view.resolve_type_def(field.ty).map_err(proof::incomplete)?,
            TypeDef::Primitive(_) | TypeDef::Compact(_) | TypeDef::BitSequence(_)
        ) {
            reject_nested_mode(view, field.ty, field_bytes, child_depth)?;
        } else {
            // reason: primitive, compact and bit-sequence fields have no named children.
        }
    }
    if !enabled || !rest.is_empty() {
        return Err(ProofError::MetadataHashMismatch);
    }
    let commitment = implicit.value.split_first();
    let committed = matches!(commitment, Some((1, digest)) if digest == expected_digest);
    if implicit.value.len() != DIGEST_COMMITMENT_BYTES || !committed {
        return Err(ProofError::MetadataHashMismatch);
    }
    let TypeDef::Variant(variants) =
        view.resolve_type_def(implicit.ty).map_err(proof::incomplete)?
    else {
        return Err(ProofError::MetadataHashMismatch);
    };
    let Some(variant) = variants.by_index(1).map_err(proof::malformed)? else {
        return Err(ProofError::MetadataHashMismatch);
    };
    if variant.name != SOME {
        return Err(ProofError::MetadataHashMismatch);
    }
    Ok(expected_digest)
}

/// Walks `fields` over `rest` at `depth` and rejects any field named `mode` (directly or nested).
// reason: cold path keeping the 556-byte `ValueCursor` stack frame out of the common 1-field path.
#[inline(never)]
fn reject_nested_mode_in_fields(
    view: &LeafView<'_>,
    fields: &registry::field::Fields<'_>,
    mut rest: &[u8],
    depth: Depth,
) -> Result<(), ProofError> {
    for field in fields.iter() {
        let field = field.map_err(proof::malformed)?;
        if field.name == Some(MODE) {
            return Err(ProofError::MetadataHashMismatch);
        }
        let (_, next_rest) =
            walk::contains_at_depth(view, field.ty, rest, None, depth).map_err(ProofError::walk)?;
        let consumed = rest.len().saturating_sub(next_rest.len());
        let field_bytes = rest.get(..consumed).ok_or(ProofError::Malformed)?;
        rest = next_rest;
        reject_nested_mode(view, field.ty, field_bytes, depth)?;
    }
    if !rest.is_empty() {
        return Err(ProofError::Malformed);
    }
    Ok(())
}

/// Walks `bytes` of type `ty` at `start_depth` iteratively and rejects any nested field named
/// `mode`.
// reason: cold path keeping the 556-byte `ValueCursor` stack frame out of the common 1-field path.
#[inline(never)]
fn reject_nested_mode(
    view: &LeafView<'_>,
    ty: TypeId,
    bytes: &[u8],
    start_depth: Depth,
) -> Result<(), ProofError> {
    let mut cursor = ValueCursor::new(view, ty, bytes);
    // Bound: each pass advances `cursor` by one node until `bytes` is consumed.
    while let Some(node) = cursor.next_node().map_err(cursor_error)? {
        let level =
            start_depth.level().checked_add(node.depth).ok_or(ProofError::NestingTooDeep)?;
        if level > depth::MAX_TYPE_NESTING
            || (node.child_count != 0 && level == depth::MAX_TYPE_NESTING)
        {
            return Err(ProofError::NestingTooDeep);
        }
        if node.field_name == Some(MODE) {
            return Err(ProofError::MetadataHashMismatch);
        }
        cursor.skip_repeated_children(&node).map_err(cursor_error)?;
    }
    Ok(())
}

/// Maps a cursor failure during the `mode` check to a proof error.
const fn cursor_error(failure: CursorError) -> ProofError {
    match failure {
        CursorError::Malformed | CursorError::InvalidField | CursorError::InvalidCursor => {
            ProofError::Malformed
        }
        CursorError::UnknownType => ProofError::IncompleteProof,
        CursorError::NestingTooDeep => ProofError::NestingTooDeep,
    }
}

/// Returns `bytes[start..end]`.
fn bounded(bytes: &[u8], start: usize, end: usize) -> Result<&[u8], ProofError> {
    bytes.get(start..end).ok_or(ProofError::Malformed)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use scale::compact;
    use vectors::metadata_proof;

    use super::*;

    /// Leaf count of the synthetic nested-mode proof fixture.
    const LEAF_COUNT: usize = 128;

    /// Appends `value` as a SCALE compact integer to `output`.
    fn push_compact(value: usize, output: &mut Vec<u8>) {
        let mut buffer = [0_u8; compact::MAX_ENCODED_BYTES];
        let len = compact::encode_into(u128::try_from(value).unwrap(), &mut buffer).unwrap();
        output.extend_from_slice(&buffer[..len]);
    }

    #[test]
    fn proof_extension_byte_bounds_reject_native_overflows_before_slicing() {
        let bytes = b"ab";
        assert_eq!(bounded(bytes, 1, 2), Ok(&b"b"[..]));
        let empty = bounded(bytes, 2, 2).unwrap();
        assert_eq!(empty.as_ptr().addr(), bytes.as_ptr().addr() + 2);
        assert_eq!(bounded(bytes, usize::MAX, usize::MAX), Err(ProofError::Malformed));
        assert_eq!(bounded(bytes, 2, 1), Err(ProofError::Malformed));
        assert_eq!(bounded(bytes, 1, usize::MAX), Err(ProofError::Malformed));
        let native = usize::try_from(u64::from(u32::MAX) + 1).unwrap();
        let bound =
            ExtensionBounds { explicit_end: native, implicit_end: native, metadata_offset: native };
        assert_eq!(ExtensionBounds::from_wire(&bound.to_wire()), bound);
        assert_eq!(bounded(bytes, 0, bound.explicit_end), Err(ProofError::Malformed));
    }

    #[test]
    fn direct_extension_at_and_leaf_view_match_reopened_parts() {
        let row = metadata_proof::TRANSACTION.rows().next().unwrap();
        let parse = |name: &str| {
            let cell = row.get(name).unwrap();
            let mut output = alloc::vec![0_u8; cell.byte_len()];
            cell.parse_bytes_into(&mut output).unwrap();
            output
        };
        let proof = parse("proof");
        let extension = parse("extension");
        let implicit = parse("implicit");
        let measurement = verify::measure(&proof).unwrap();
        let mut workspace = alloc::vec![0_u8; Parts::measured_workspace_len(&measurement).unwrap()];
        let verified = {
            let opened =
                Parts::open(&proof, &measurement, &extension, &implicit, &mut workspace).unwrap();
            opened.verified().unwrap()
        };
        let reopened = Parts::reopen(&proof, &extension, &implicit, &workspace, &verified).unwrap();
        let direct_leaf = leaf_view(&proof, &workspace, &verified).unwrap();
        assert_eq!(direct_leaf, reopened.view().leaf_view());
        for index in 0..reopened.extension_count() {
            assert_eq!(
                extension_at(&proof, &extension, &implicit, &workspace, &verified, index),
                reopened.extension_at(index)
            );
        }
        assert_eq!(
            extension_at(
                &proof,
                &extension,
                &implicit,
                &workspace,
                &verified,
                reopened.extension_count()
            ),
            Err(ProofError::Malformed)
        );
    }

    /// Builds a 128-leaf synthetic proof exercising depth-64 nesting and repeated primitives.
    fn build_nested_mode_proof() -> Vec<u8> {
        let mut proof = Vec::new();
        push_compact(LEAF_COUNT, &mut proof);

        // Leaf 0: empty composite; leaves 1..=64: 64 nested unnamed single-field composites.
        proof.extend_from_slice(&[0, 0, 0, 0]);
        for id in 1..=usize::from(depth::MAX_TYPE_NESTING) {
            proof.extend_from_slice(&[0, 0, 4, 0, 22]);
            push_compact(id - 1, &mut proof);
            proof.push(0);
            push_compact(id, &mut proof);
        }
        // Leaf 65: composite { mode: leaf 0 }; leaf 66: `[u8; 4]`.
        proof.extend_from_slice(&[0, 0, 4, 1, 16]);
        proof.extend_from_slice(b"mode");
        proof.extend_from_slice(&[22, 0, 0]);
        push_compact(65, &mut proof);
        proof.extend_from_slice(&[0, 3]);
        proof.extend_from_slice(&4_u32.to_le_bytes());
        proof.push(3);
        push_compact(66, &mut proof);
        // Leaf 67: { data: leaf 66, mode: leaf 0 }; leaf 68: { data: leaf 66, tag: u8 }.
        proof.extend_from_slice(&[0, 0, 8, 1, 16]);
        proof.extend_from_slice(b"data");
        proof.push(22);
        push_compact(66, &mut proof);
        proof.extend_from_slice(&[0, 1, 16]);
        proof.extend_from_slice(b"mode");
        proof.extend_from_slice(&[22, 0, 0]);
        push_compact(67, &mut proof);
        proof.extend_from_slice(&[0, 0, 8, 1, 16]);
        proof.extend_from_slice(b"data");
        proof.push(22);
        push_compact(66, &mut proof);
        proof.extend_from_slice(&[0, 1, 12]);
        proof.extend_from_slice(b"tag");
        proof.extend_from_slice(&[3, 0]);
        push_compact(68, &mut proof);
        // Leaf 69: `Sequence<u8>`; leaf 70: { data: leaf 69, mode: leaf 0 }.
        proof.extend_from_slice(&[0, 2, 3]);
        push_compact(69, &mut proof);
        proof.extend_from_slice(&[0, 0, 8, 1, 16]);
        proof.extend_from_slice(b"data");
        proof.push(22);
        push_compact(69, &mut proof);
        proof.extend_from_slice(&[0, 1, 16]);
        proof.extend_from_slice(b"mode");
        proof.extend_from_slice(&[22, 0, 0]);
        push_compact(70, &mut proof);
        // Padding leaves, leaf tree indexes 127..255, 0 sibling nodes, ExtrinsicMetadata & DigestFields.
        for id in 71..LEAF_COUNT {
            proof.extend_from_slice(&[0, 0, 0]);
            push_compact(id, &mut proof);
        }
        push_compact(LEAF_COUNT, &mut proof);
        for index in (LEAF_COUNT - 1)..(2 * LEAF_COUNT - 1) {
            proof.extend_from_slice(&u32::try_from(index).unwrap().to_le_bytes());
        }
        proof.push(0);
        proof.extend_from_slice(&[4, 22, 0, 22, 0, 22, 0, 0]);
        proof.extend_from_slice(&1_u32.to_le_bytes());
        proof.push(16);
        proof.extend_from_slice(b"test");
        proof.extend_from_slice(&42_u16.to_le_bytes());
        proof.push(9);
        proof.push(12);
        proof.extend_from_slice(b"TAO");
        proof
    }

    #[test]
    fn reject_nested_mode_handles_depth_64_and_repeated_primitives() {
        let proof = build_nested_mode_proof();
        let measurement = verify::measure(&proof).unwrap();
        let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
        let view = verify::verified_view(&measurement, &mut scratch).unwrap();
        let leaf = view.leaf_view();

        // Depth 64 from Depth::ROOT succeeds iteratively without recursion.
        assert_eq!(reject_nested_mode(&leaf, TypeId::new(64), &[], Depth::ROOT), Ok(()));
        // Starting at depth 1 pushes leaf 0 to depth 65 -> NestingTooDeep.
        assert_eq!(
            reject_nested_mode(&leaf, TypeId::new(64), &[], Depth::ROOT.descend().unwrap()),
            Err(ProofError::NestingTooDeep)
        );
        // Nested `mode` field is rejected.
        assert_eq!(
            reject_nested_mode(&leaf, TypeId::new(65), &[], Depth::ROOT),
            Err(ProofError::MetadataHashMismatch)
        );
        // Repeated primitive array `[u8; 4]` advances past all 4 bytes and reaches sibling `mode`.
        assert_eq!(
            reject_nested_mode(&leaf, TypeId::new(67), &[1, 2, 3, 4], Depth::ROOT),
            Err(ProofError::MetadataHashMismatch)
        );
        // Repeated primitive array `[u8; 4]` followed by `tag: u8` consumes all 5 bytes cleanly.
        assert_eq!(
            reject_nested_mode(&leaf, TypeId::new(68), &[1, 2, 3, 4, 5], Depth::ROOT),
            Ok(())
        );
        // Repeated primitive sequence `Sequence<u8>` advances past prefix+bytes and reaches `mode`.
        assert_eq!(
            reject_nested_mode(&leaf, TypeId::new(70), &[12, 9, 8, 7], Depth::ROOT),
            Err(ProofError::MetadataHashMismatch)
        );
    }
}
