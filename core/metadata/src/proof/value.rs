//! A value with the RFC-0078 proof of its type: an envelope of a version byte, the root type and
//! the proof, and the value's encoding.

use crate::cursor::ValueCursor;
use crate::decode::QueryError;
use crate::proof::ProofError;
use crate::proof::verified::Verified;
use crate::proof::verify::{self, LeafView, Measurement, VerifiedView};
use crate::proof::wire::DigestFields;
use crate::registry::TypeId;
use crate::registry::path::Path;
use crate::registry::reference::{self, TypeRef};
use crate::value::walk;

/// Version byte of an envelope.
const ENVELOPE_VERSION: u8 = 1;

/// Fewest bytes of an envelope: the version, a type reference and one proof byte.
const ENVELOPE_MIN_BYTES: usize = 3;

/// A decoded envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope<'bytes> {
    /// The root type, as the proof names it.
    pub root_per_id: u32,
    /// The proof.
    pub proof: &'bytes [u8],
}

/// A verified value: its proof and its encoding, which is one value of the root type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofValueCursor<'bytes> {
    /// The envelope.
    envelope: &'bytes [u8],
    /// The encoded value.
    encoded: &'bytes [u8],
    /// The root type.
    root_type_id: TypeId,
    /// The verified proof.
    view: VerifiedView<'bytes>,
}

impl<'bytes> ProofValueCursor<'bytes> {
    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Returns the scratch bytes [`Self::open`] needs for `envelope`.
    pub fn scratch_len(envelope: &[u8]) -> Result<usize, ProofError> {
        Ok(verify::measure(decode_envelope(envelope)?.proof)?.scratch_size)
    }

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Verifies the envelope's proof and that `encoded` is one value of its root type.
    pub fn open(
        envelope: &'bytes [u8],
        encoded: &'bytes [u8],
        scratch: &'bytes mut [u8],
    ) -> Result<Self, ProofError> {
        let decoded = decode_envelope(envelope)?;
        let measurement = verify::measure(decoded.proof)?;
        Self::open_measured(envelope, decoded.root_per_id, &measurement, encoded, scratch)
    }

    // laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
    /// Verifies a previously measured envelope and `encoded` into `scratch`, returning the
    /// opened cursor without re-measuring the proof.
    pub fn open_measured(
        envelope: &'bytes [u8],
        root_per_id: u32,
        measurement: &Measurement<'bytes>,
        encoded: &'bytes [u8],
        scratch: &'bytes mut [u8],
    ) -> Result<Self, ProofError> {
        let view = verify::verified_view(measurement, scratch)?;
        let root = view.type_id(TypeRef::PerId(root_per_id)).map_err(failure)?;
        let resolved = view.resolve(root).map_err(failure)?;
        if resolved.path.is_empty() {
            return Err(ProofError::InvalidEnvelope);
        }
        walk::validate(&view, root, encoded).map_err(ProofError::walk)?;
        Ok(Self { envelope, encoded, root_type_id: root, view })
    }

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Rebuilds the value [`Self::open`] returned from the same `envelope` and `encoded` value,
    /// its root type, and the `scratch` it filled, with the proof's verification `verified`.
    pub fn reopen(
        envelope: &'bytes [u8],
        encoded: &'bytes [u8],
        root_type_id: TypeId,
        scratch: &'bytes [u8],
        verified: &Verified,
    ) -> Result<Self, ProofError> {
        let proof = decode_envelope(envelope)?.proof;
        let view = VerifiedView::reopen(proof, scratch, verified)?;
        Ok(Self { envelope, encoded, root_type_id, view })
    }

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Returns the chain facts of the proof of `envelope`, which `verified` records, without
    /// rebuilding the value.
    pub fn info_of(
        envelope: &'bytes [u8],
        verified: &Verified,
    ) -> Result<DigestFields<'bytes>, ProofError> {
        VerifiedView::info_of(decode_envelope(envelope)?.proof, verified)
    }

    // laws: unverified -- splits input byte slice prefix via core::slice::split_first
    /// Returns the value's proof as integers: its verification, for [`Self::reopen`].
    pub fn verified(&self) -> Result<Verified, ProofError> {
        self.view.verified(decode_envelope(self.envelope)?.proof)
    }

    /// Returns the envelope.
    pub const fn envelope(&self) -> &'bytes [u8] {
        self.envelope
    }

    /// Returns the encoded value.
    pub const fn encoded(&self) -> &'bytes [u8] {
        self.encoded
    }

    /// Returns the root type.
    pub const fn root_type_id(&self) -> TypeId {
        self.root_type_id
    }

    /// Returns the verified proof.
    pub const fn view(&self) -> &VerifiedView<'bytes> {
        &self.view
    }

    /// Returns a cursor over the value.
    pub const fn value_cursor(&self) -> ValueCursor<'_, VerifiedView<'_>> {
        ValueCursor::new(&self.view, self.root_type_id, self.encoded)
    }

    // laws: unverified -- searches sorted table via core::slice::binary_search_by
    /// Returns the path of `type_id`.
    pub fn path(&self, type_id: TypeId) -> Result<Path<'bytes>, ProofError> {
        self.view.path(type_id).map_err(failure)
    }
}

// laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
/// Verifies a previously measured proof value into `scratch`, writes its [`Verified`] record into
/// `output` without staging a [`VerifiedView`] or [`Verified`] return value, and returns its root
/// type.
#[inline]
pub fn verify_measured_into<'measured>(
    proof: &'measured [u8],
    root_per_id: u32,
    measurement: &Measurement<'measured>,
    encoded: &[u8],
    scratch: &'measured mut [u8],
    output: &mut Verified,
) -> Result<TypeId, ProofError> {
    let leaf = verify::into(proof, measurement, scratch, output)?;
    match validate_value_root(&leaf, root_per_id, encoded) {
        Ok(root) => Ok(root),
        Err(failure) => {
            *output = Verified::ZERO;
            Err(failure)
        }
    }
}

/// Resolves `root_per_id` in `leaf`, requires a non-empty path, and validates `encoded`.
fn validate_value_root(
    leaf: &LeafView<'_>,
    root_per_id: u32,
    encoded: &[u8],
) -> Result<TypeId, ProofError> {
    let root = leaf.type_id(TypeRef::PerId(root_per_id)).map_err(failure)?;
    let path = leaf.path(root).map_err(failure)?;
    if path.is_empty() {
        return Err(ProofError::InvalidEnvelope);
    }
    walk::validate(leaf, root, encoded).map_err(ProofError::walk)?;
    Ok(root)
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Rebuilds the compact [`LeafView`] of a verified proof value from `envelope`, `scratch` and
/// `verified`, without reconstructing [`ProofValueCursor`] or [`VerifiedView`].
pub fn leaf_view<'bytes>(
    envelope: &'bytes [u8],
    scratch: &'bytes [u8],
    verified: &Verified,
) -> Result<LeafView<'bytes>, ProofError> {
    LeafView::reopen(decode_envelope(envelope)?.proof, scratch, verified)
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes an envelope: the version byte, a reference to a type of the proof and the proof.
pub fn decode_envelope(envelope: &[u8]) -> Result<Envelope<'_>, ProofError> {
    let Some((&ENVELOPE_VERSION, rest)) = envelope.split_first() else {
        return Err(ProofError::InvalidEnvelope);
    };
    if envelope.len() < ENVELOPE_MIN_BYTES {
        return Err(ProofError::InvalidEnvelope);
    }
    let Ok((root, proof)) = reference::decode(rest) else {
        return Err(ProofError::InvalidEnvelope);
    };
    let TypeRef::PerId(root_per_id) = root else { return Err(ProofError::InvalidEnvelope) };
    if proof.is_empty() {
        return Err(ProofError::InvalidEnvelope);
    }
    Ok(Envelope { root_per_id, proof })
}

/// Maps a lookup of a value's type to the value's failure.
const fn failure(failure: QueryError) -> ProofError {
    match failure {
        QueryError::Malformed => ProofError::Malformed,
        QueryError::UnknownType => ProofError::IncompleteProof,
    }
}
