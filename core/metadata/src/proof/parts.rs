//! The transaction extensions a verified proof covers: their values, decoded against the proof,
//! and the commitments to the proof's digest and runtime version they must make.

use crate::cast;
use crate::cursor::ValueCursor;
use crate::decode::FixedSizeError;
use crate::depth::Depth;
use crate::proof::verified::Verified;
use crate::proof::verify::{self, LeafView, Measurement, VerifiedView};
use crate::proof::wire::{self, SignedExtensions};
use crate::proof::{self, ProofError};
use crate::registry::path::Path;
use crate::registry::{self, TypeDef, TypeId};
use crate::value::{Resolver as _, walk};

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
        let (&[first, second, third], _) = wire.as_chunks::<WORD_BYTES>() else {
            return Self::START;
        };
        Self {
            explicit_end: usize::from_le_bytes(first),
            implicit_end: usize::from_le_bytes(second),
            metadata_offset: usize::from_le_bytes(third),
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
    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Returns the workspace bytes [`Self::open`] needs for `proof`.
    pub fn workspace_len(proof: &[u8]) -> Result<usize, ProofError> {
        Self::measured_workspace_len(&verify::measure(proof)?)
    }

    /// Returns the workspace bytes [`Self::open`] needs for a measured proof.
    pub fn measured_workspace_len(measurement: &Measurement<'_>) -> Result<usize, ProofError> {
        let count = measurement.proof.extrinsic.extension_count;
        bounds_bytes(count)?.checked_add(measurement.scratch_size).ok_or(ProofError::TooLarge)
    }

    // laws: unverified -- splits mutable byte slice via core::slice::split_at_mut_checked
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

    // laws: unverified -- splits mutable byte slice via core::slice::split_at_mut_checked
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
        if let Err(failure) = decode_extensions(
            &leaf,
            &measurement.proof.extrinsic.signed_extensions(),
            output.digest(),
            output.spec_version(),
            extension,
            implicit,
            bounds,
        ) {
            *output = Verified::ZERO;
            return Err(failure);
        }
        Ok(leaf)
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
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

    // laws: unverified -- computes byte offset inside slice via slice::as_ptr
    /// Returns these parts as integers: the proof's verification, for [`Self::reopen`].
    pub fn verified(&self) -> Result<Verified, ProofError> {
        self.view.verified(self.proof)
    }

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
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

    // laws: unverified -- dispatches dynamically through Resolver trait object during value walk
    /// Returns `call` once it is one value of the proof's call type.
    pub fn validate_call<'call>(&self, call: &'call [u8]) -> Result<&'call [u8], ProofError> {
        walk::validate(&self.view, self.view.call_ty(), call).map_err(ProofError::walk)?;
        Ok(call)
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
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

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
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

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Returns a cursor over the explicit value of the extension at `index`.
    pub fn extension_value_cursor(
        &self,
        index: usize,
    ) -> Result<ValueCursor<'_, VerifiedView<'_>>, ProofError> {
        let extension = self.extension_at(index)?;
        Ok(ValueCursor::new(&self.view, extension.explicit_type_id, extension.explicit))
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Returns a cursor over the implicit value of the extension at `index`.
    pub fn implicit_value_cursor(
        &self,
        index: usize,
    ) -> Result<ValueCursor<'_, VerifiedView<'_>>, ProofError> {
        let extension = self.extension_at(index)?;
        Ok(ValueCursor::new(&self.view, extension.implicit_type_id, extension.implicit))
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the path of `type_id`.
    pub fn path(&self, type_id: TypeId) -> Result<Path<'bytes>, ProofError> {
        self.view.path(type_id).map_err(proof::incomplete)
    }
}

// laws: unverified -- splits byte slice via core::slice::split_at_checked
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

// laws: unverified -- indexes slice subrange via core::slice::get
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExtensionPart {
    /// The explicit value carried in the extrinsic.
    Explicit,
    /// The implicit value carried only in the signing payload.
    Implicit,
}

// laws: unverified -- indexes slice subrange via core::slice::get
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

// laws: unverified -- indexes slice subrange via core::slice::get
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

// laws: unverified -- indexes slice subrange via core::slice::get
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
            verify_enabled_mode(view, field.ty, field_bytes, child_depth)?;
            enabled = true;
        } else {
            if !field_bytes.is_empty() {
                return Err(ProofError::MetadataHashMismatch);
            }
            reject_zero_mode(view, field.ty, child_depth)?;
        }
    }
    if !enabled || !rest.is_empty() {
        return Err(ProofError::MetadataHashMismatch);
    }
    verify_digest_commitment(view, expected_digest, implicit)
}

/// Verifies that the `mode` field decodes the `Enabled` variant with an empty payload and no
/// nested `mode` field.
fn verify_enabled_mode(
    view: &LeafView<'_>,
    ty: TypeId,
    field_bytes: &[u8],
    child_depth: Depth,
) -> Result<(), ProofError> {
    let TypeDef::Variant(variants) = view.resolve_type_def(ty).map_err(proof::incomplete)? else {
        return Err(ProofError::MetadataHashMismatch);
    };
    let Some((&index, payload)) = field_bytes.split_first() else {
        return Err(ProofError::MetadataHashMismatch);
    };
    if !payload.is_empty() {
        return Err(ProofError::MetadataHashMismatch);
    }
    let Some(variant) = variants.by_index(index).map_err(proof::malformed)? else {
        return Err(ProofError::MetadataHashMismatch);
    };
    if variant.name != ENABLED {
        return Err(ProofError::MetadataHashMismatch);
    }
    if !variant.fields.is_empty() {
        let inner_depth = child_depth.descend().map_err(|_deep| ProofError::NestingTooDeep)?;
        for variant_field in variant.fields.iter() {
            let variant_field = variant_field.map_err(proof::malformed)?;
            if variant_field.name == Some(MODE) {
                return Err(ProofError::MetadataHashMismatch);
            }
            reject_zero_mode(view, variant_field.ty, inner_depth)?;
        }
    }
    Ok(())
}

/// Verifies that `implicit` is `Some(expected_digest)`.
fn verify_digest_commitment<'digest>(
    view: &LeafView<'_>,
    expected_digest: &'digest [u8; wire::NODE_BYTES],
    implicit: &Typed<'_>,
) -> Result<&'digest [u8; wire::NODE_BYTES], ProofError> {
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

/// Rejects a zero-sized field type if it exceeds `depth`, is not zero-sized, or contains a
/// nested `mode` field.
fn reject_zero_mode(view: &LeafView<'_>, ty: TypeId, depth: Depth) -> Result<(), ProofError> {
    let zero = view.zero_sized(ty, depth).map_err(fixed_size_error)?;
    if !zero {
        return Err(ProofError::MetadataHashMismatch);
    }
    if view.zero_has_mode(ty).map_err(proof::incomplete)? {
        return Err(ProofError::MetadataHashMismatch);
    }
    Ok(())
}

/// Maps a zero-size check failure during `CheckMetadataHash` validation to a proof error.
const fn fixed_size_error(failure: FixedSizeError) -> ProofError {
    match failure {
        FixedSizeError::Malformed => ProofError::ProofMalformed,
        FixedSizeError::UnknownType => ProofError::IncompleteProof,
        FixedSizeError::NestingTooDeep => ProofError::NestingTooDeep,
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

    use bittensor_scale::compact;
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

    /// Builds a 128-leaf synthetic proof containing:
    /// - leaves 0..=61: 62-level doubling Tuple DAG rooted at empty composite (leaf 0),
    /// - leaf 62: composite `{ mode: Void }`,
    /// - leaves 63..=123: 61-level doubling Tuple DAG rooted at leaf 62 (`zero_has_mode = true`),
    /// - leaf 124: `Mode` enum variant 1 `Enabled` (unit),
    /// - leaf 125: `Option` enum variant 1 `Some` (`[u8; 32]` unused here; `u8` for test),
    /// - leaf 126: `CheckMetadataHash` `{ extra: leaf 61, mode: leaf 124 }` (clean 62-level DAG),
    /// - leaf 127: `CheckMetadataHash` `{ extra: leaf 123, mode: leaf 124 }` (62-level DAG with `mode`).
    fn build_doubling_dag_mode_proof() -> Vec<u8> {
        let mut proof = Vec::new();
        push_compact(LEAF_COUNT, &mut proof);

        // Leaf 0: empty composite (zero_depth = 1, has_mode = false).
        proof.extend_from_slice(&[0, 0, 0, 0]);
        // Leaves 1..=61: doubling Tuple(id - 1, id - 1) -> leaf 61 has zero_depth = 62.
        for id in 1..=61_usize {
            proof.extend_from_slice(&[0, 4, 8, 22]);
            push_compact(id - 1, &mut proof);
            proof.push(22);
            push_compact(id - 1, &mut proof);
            push_compact(id, &mut proof);
        }
        // Leaf 62: composite { mode: Void } (zero_depth = 2, has_mode = true).
        proof.extend_from_slice(&[0, 0, 4, 1, 16]);
        proof.extend_from_slice(b"mode");
        proof.extend_from_slice(&[21, 0]);
        push_compact(62, &mut proof);
        // Leaves 63..=123: doubling Tuple(id - 1, id - 1) -> leaf 123 has zero_depth = 63, has_mode = true.
        for id in 63..=123_usize {
            proof.extend_from_slice(&[0, 4, 8, 22]);
            push_compact(id - 1, &mut proof);
            proof.push(22);
            push_compact(id - 1, &mut proof);
            push_compact(id, &mut proof);
        }
        // Leaf 124: Enum variant 1 "Enabled" with 0 fields.
        proof.extend_from_slice(&[0, 1, 28]);
        proof.extend_from_slice(b"Enabled");
        proof.extend_from_slice(&[0, 4]);
        push_compact(124, &mut proof);
        // Leaf 125: Enum variant 1 "Some" with 0 fields (implicit value checked by bytes + variant name).
        proof.extend_from_slice(&[0, 1, 16]);
        proof.extend_from_slice(b"Some");
        proof.extend_from_slice(&[0, 4]);
        push_compact(125, &mut proof);
        // Leaf 126: Composite { extra: leaf 61, mode: leaf 124 }.
        proof.extend_from_slice(&[0, 0, 8, 1, 20]);
        proof.extend_from_slice(b"extra");
        proof.push(22);
        push_compact(61, &mut proof);
        proof.extend_from_slice(&[0, 1, 16]);
        proof.extend_from_slice(b"mode");
        proof.push(22);
        push_compact(124, &mut proof);
        proof.push(0);
        push_compact(126, &mut proof);
        // Leaf 127: Composite { extra: leaf 123, mode: leaf 124 }.
        proof.extend_from_slice(&[0, 0, 8, 1, 20]);
        proof.extend_from_slice(b"extra");
        proof.push(22);
        push_compact(123, &mut proof);
        proof.extend_from_slice(&[0, 1, 16]);
        proof.extend_from_slice(b"mode");
        proof.push(22);
        push_compact(124, &mut proof);
        proof.push(0);
        push_compact(127, &mut proof);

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
    fn check_metadata_hash_handles_62_level_doubling_tuple_dag_in_linear_time() {
        let proof = build_doubling_dag_mode_proof();
        let measurement = verify::measure(&proof).unwrap();
        let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
        let view = verify::verified_view(&measurement, &mut scratch).unwrap();
        let leaf = view.leaf_view();

        let digest = *view.digest();
        let mut implicit_bytes = [0_u8; DIGEST_COMMITMENT_BYTES];
        implicit_bytes[0] = 1;
        *implicit_bytes[1..].first_chunk_mut::<32>().unwrap() = digest;
        let implicit = Typed { ty: TypeId::new(125), value: &implicit_bytes };

        // Clean 62-level doubling Tuple DAG completes in O(1) without exponential traversal.
        assert_eq!(leaf.zero_has_mode(TypeId::new(61)), Ok(false));
        let clean = Typed { ty: TypeId::new(126), value: &[1] };
        assert_eq!(check_metadata_hash(&leaf, &digest, &clean, &implicit), Ok(&digest));

        // 62-level doubling Tuple DAG hiding a `mode` field at the bottom is rejected in O(1).
        assert_eq!(leaf.zero_has_mode(TypeId::new(123)), Ok(true));
        let poisoned = Typed { ty: TypeId::new(127), value: &[1] };
        assert_eq!(
            check_metadata_hash(&leaf, &digest, &poisoned, &implicit),
            Err(ProofError::MetadataHashMismatch)
        );

        // Depth-65 check still returns NestingTooDeep when starting too deep.
        assert_eq!(
            reject_zero_mode(&leaf, TypeId::new(61), Depth::try_from_level(4).unwrap()),
            Err(ProofError::NestingTooDeep)
        );

        // Non-empty `Enabled` payload is rejected immediately.
        assert_eq!(
            verify_enabled_mode(&leaf, TypeId::new(124), &[1, 0], Depth::ROOT.descend().unwrap()),
            Err(ProofError::MetadataHashMismatch)
        );
    }
}
