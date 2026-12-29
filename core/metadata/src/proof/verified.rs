//! A verified proof as integers, which memory the caller owns may hold between calls.

use crate::cast;
use crate::decode::encoding::ByteSliceRef;
use crate::proof::wire::DigestFields;
use crate::proof::{self, ProofError};
use crate::registry::{TypeId, wire};

/// Fixed bytes of [`Verified`] after its two `usize`-aligned slice references.
const FIXED_BYTES: usize = 88;

/// Where a byte string lies in a verified proof, as 32-bit offsets.
///
/// Every bit pattern is valid, so memory the caller owns may hold it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct ProofSpan {
    /// Offset of the first byte in the proof.
    pub offset: u32,
    /// Number of bytes.
    pub len: u32,
}

const _: () = assert!(
    size_of::<ProofSpan>() == 2 * size_of::<u32>() && align_of::<ProofSpan>() == align_of::<u32>(),
    "ProofSpan is two u32 words with no padding",
);

impl ProofSpan {
    /// No bytes.
    pub const EMPTY: Self = Self { offset: 0, len: 0 };

    /// Locates `source` inside `proof`.
    pub(crate) fn locate(proof: &[u8], source: &[u8]) -> Result<Self, ProofError> {
        let offset = wire::offset_in(proof, source).map_err(proof::malformed)?;
        let Ok(offset) = u32::try_from(offset) else { return Err(ProofError::ProofMalformed) };
        let Ok(len) = u32::try_from(source.len()) else { return Err(ProofError::ProofMalformed) };
        Ok(Self { offset, len })
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the bytes this span locates in `proof`.
    pub fn slice_of(self, proof: &[u8]) -> Result<&[u8], ProofError> {
        let start = cast::widen_u32_to_usize(self.offset);
        let end = start
            .checked_add(cast::widen_u32_to_usize(self.len))
            .ok_or(ProofError::ProofMalformed)?;
        proof.get(start..end).ok_or(ProofError::ProofMalformed)
    }
}

/// A verified proof as integers: what its verification computed, where its leaves, extrinsic
/// metadata and chain facts lie in its bytes, and the counts and types its verification read.
///
/// [`crate::proof::verify::VerifiedView::reopen`] and [`crate::proof::verify::LeafView::reopen`]
/// rebuild views from it over the same proof and records without parsing the proof again. Every
/// bit pattern is a value, so memory the caller owns may hold it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Verified {
    /// Where the encoded leaves are in the proof.
    pub leaves: ByteSliceRef,
    /// Where the encoded extrinsic metadata is in the proof.
    pub extrinsic: ByteSliceRef,
    /// Where the runtime name is in the proof.
    pub spec_name: ProofSpan,
    /// Where the token symbol is in the proof.
    pub token_symbol: ProofSpan,
    /// Where the encoded transaction extensions are in the proof.
    pub signed_extensions: ProofSpan,
    /// Number of leaves in the proof.
    pub leaf_count: u32,
    /// Number of transaction extensions.
    pub extension_count: u32,
    /// Runtime version.
    pub spec_version: u32,
    /// The resolved address type.
    pub address_ty: TypeId,
    /// The resolved call type.
    pub call_ty: TypeId,
    /// The resolved signature type.
    pub signature_ty: TypeId,
    /// First synthetic type id.
    pub synthetic_start: u32,
    /// SS58 address prefix.
    pub base58_prefix: u16,
    /// Decimals of the native token.
    pub decimals: u8,
    /// Extrinsic version.
    pub extrinsic_version: u8,
    /// The metadata digest the proof rebuilds.
    pub digest: [u8; proof::wire::NODE_BYTES],
}

const _: () = assert!(
    size_of::<Verified>() == 2 * size_of::<ByteSliceRef>() + FIXED_BYTES
        && align_of::<Verified>() == align_of::<usize>(),
    "Verified stays compact, padding-free, and aligned to usize",
);

impl Verified {
    /// Zeroed record for in-place population by [`crate::proof::verify::into`].
    pub const ZERO: Self = Self {
        leaves: ByteSliceRef::EMPTY,
        extrinsic: ByteSliceRef::EMPTY,
        spec_name: ProofSpan::EMPTY,
        token_symbol: ProofSpan::EMPTY,
        signed_extensions: ProofSpan::EMPTY,
        leaf_count: 0,
        extension_count: 0,
        spec_version: 0,
        address_ty: TypeId::new(0),
        call_ty: TypeId::new(0),
        signature_ty: TypeId::new(0),
        synthetic_start: 0,
        base58_prefix: 0,
        decimals: 0,
        extrinsic_version: 0,
        digest: [0; proof::wire::NODE_BYTES],
    };

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the runtime name in `proof`.
    pub fn spec_name<'bytes>(&self, proof: &'bytes [u8]) -> Result<&'bytes [u8], ProofError> {
        self.spec_name.slice_of(proof)
    }

    /// Returns the runtime version.
    #[must_use]
    pub const fn spec_version(&self) -> u32 {
        self.spec_version
    }

    /// Returns the SS58 address prefix.
    #[must_use]
    pub const fn base58_prefix(&self) -> u16 {
        self.base58_prefix
    }

    /// Returns the decimals of the native token.
    #[must_use]
    pub const fn decimals(&self) -> u8 {
        self.decimals
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the token symbol in `proof`.
    pub fn token_symbol<'bytes>(&self, proof: &'bytes [u8]) -> Result<&'bytes [u8], ProofError> {
        self.token_symbol.slice_of(proof)
    }

    /// Returns the extrinsic version.
    #[must_use]
    pub const fn extrinsic_version(&self) -> u8 {
        self.extrinsic_version
    }

    /// Returns the number of transaction extensions.
    #[must_use]
    pub const fn extension_count(&self) -> u32 {
        self.extension_count
    }

    /// Returns the resolved address type.
    #[must_use]
    pub const fn address_ty(&self) -> TypeId {
        self.address_ty
    }

    /// Returns the resolved call type.
    #[must_use]
    pub const fn call_ty(&self) -> TypeId {
        self.call_ty
    }

    /// Returns the resolved signature type.
    #[must_use]
    pub const fn signature_ty(&self) -> TypeId {
        self.signature_ty
    }

    /// Returns the first synthetic type id.
    #[must_use]
    pub const fn synthetic_start(&self) -> u32 {
        self.synthetic_start
    }

    /// Returns the number of leaves.
    #[must_use]
    pub const fn leaf_count(&self) -> u32 {
        self.leaf_count
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the encoded transaction extensions in `proof`.
    pub fn signed_extensions<'bytes>(
        &self,
        proof: &'bytes [u8],
    ) -> Result<&'bytes [u8], ProofError> {
        self.signed_extensions.slice_of(proof)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the chain facts the metadata digest commits to in `proof`.
    pub fn digest_fields<'bytes>(
        &self,
        proof: &'bytes [u8],
    ) -> Result<DigestFields<'bytes>, ProofError> {
        Ok(DigestFields {
            spec_version: self.spec_version,
            spec_name: self.spec_name(proof)?,
            base58_prefix: self.base58_prefix,
            decimals: self.decimals,
            token_symbol: self.token_symbol(proof)?,
        })
    }

    /// Returns the metadata digest.
    #[must_use]
    pub const fn digest(&self) -> &[u8; proof::wire::NODE_BYTES] {
        &self.digest
    }
}
