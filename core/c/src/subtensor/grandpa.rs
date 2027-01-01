//! Subtensor post-quantum GRANDPA (`subtensor_pq_consensus`) finality and warp-sync exports.
//!
//! Link-isolated from classical GRANDPA, signing transactions, and `pallet-pq-keys`.

use core::ptr::NonNull;

use bittensor_subtensor::grandpa::wire::{AuthorityFormat, PqAuthorities};
use bittensor_subtensor::grandpa::{self, PqGrandpaError, VerifyScratch};

use crate::crypto::ecdsa::H256;
use crate::range::Extent;
use crate::runtime::grandpa::{GrandpaTarget, GrandpaVerifiedJustification};
use crate::slice::{self, Scratch, Slice};
use crate::status::Status;
use crate::{admission, runtime};

/// Bytes of cryptographic scratch for Subtensor PQ GRANDPA verification (`9,216`).
pub const SCRATCH_BYTES: usize = grandpa::SCRATCH_BYTES;

/// Alignment of cryptographic scratch for Subtensor PQ GRANDPA verification (`4`).
pub const SCRATCH_ALIGNMENT: usize = grandpa::SCRATCH_ALIGNMENT;

/// Subtensor GRANDPA authority set (`BtSubtensorGrandpaAuthoritySet`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SubtensorGrandpaAuthoritySet {
    /// SCALE-encoded authority list (canonical `PqAuthorityId` or v498 raw 32-byte legacy).
    pub authorities_encoded: Slice,
    /// Monotonic GRANDPA authority set identifier.
    pub set_id: u64,
    /// `0` for canonical `PqAuthorityId` encoding, `1` for pre-PQ v498 legacy 32-byte encoding.
    pub legacy_format: u8,
}

/// Verified outcome of a Subtensor PQ GRANDPA warp-sync proof (`BtSubtensorGrandpaVerifiedWarpProof`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SubtensorGrandpaVerifiedWarpProof {
    /// Resulting authority set (borrows either `initial_set` or `warp_proof`).
    pub next_set: SubtensorGrandpaAuthoritySet,
    /// Final verified header bytes inside `warp_proof`.
    pub last_header_encoded: Slice,
    /// Number of fragments verified (`>= 1`).
    pub fragment_count: usize,
    /// `1` when the warp proof marked synchronization finished.
    pub is_finished: u8,
    /// `1` when `next_set` has post-quantum finality activated.
    pub pq_activated: u8,
}

const _: () = assert!(
    size_of::<SubtensorGrandpaAuthoritySet>()
        == (size_of::<Slice>() + size_of::<u64>() + 1).next_multiple_of(align_of::<u64>())
        && align_of::<SubtensorGrandpaAuthoritySet>() == align_of::<u64>()
        && size_of::<SubtensorGrandpaVerifiedWarpProof>()
            == (size_of::<SubtensorGrandpaAuthoritySet>()
                + size_of::<Slice>()
                + size_of::<usize>()
                + 2)
            .next_multiple_of(align_of::<u64>())
        && align_of::<SubtensorGrandpaVerifiedWarpProof>() == align_of::<u64>(),
    "Subtensor GRANDPA C ABI carriers keep their declared layouts",
);

/// Returns the cryptographic scratch size (in bytes) for Subtensor PQ GRANDPA verification (`9,216`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_subtensor_grandpa_scratch_len() -> usize {
    SCRATCH_BYTES
}

/// Returns the cryptographic scratch alignment (in bytes) for Subtensor PQ GRANDPA (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_subtensor_grandpa_scratch_align() -> usize {
    SCRATCH_ALIGNMENT
}

/// Writes the workspace bytes needed for `authority_count` authorities and `ancestry_count`
/// ancestry headers into `out_len`.
///
/// # Safety
///
/// `out_len`, when not null and aligned, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_grandpa_workspace_len(
    authority_count: usize,
    ancestry_count: usize,
    out_len: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        runtime::grandpa::workspace_len(authority_count, ancestry_count, out_len)
    })
}

/// Returns the required alignment (in bytes) of the Subtensor GRANDPA workspace (`1`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_subtensor_grandpa_workspace_align() -> usize {
    grandpa::WORKSPACE_ALIGNMENT
}

/// Verifies a Subtensor GRANDPA justification (canonical or v498 legacy wire format) against
/// `*authority_set` using `crypto_scratch` and `workspace`.
///
/// # Safety
///
/// `justification`, `authority_set`, and `authority_set->authorities_encoded` lend readable bytes;
/// `crypto_scratch`, `workspace`, and `out_verified` describe disjoint writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_grandpa_justification_verify(
    justification: Slice,
    authority_set: Option<NonNull<SubtensorGrandpaAuthoritySet>>,
    crypto_scratch: Scratch,
    workspace: Scratch,
    out_verified: Option<NonNull<GrandpaVerifiedJustification>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        justification_verify(justification, authority_set, crypto_scratch, workspace, out_verified)
    })
}

/// Verifies a Subtensor checkpoint-based `WarpSyncProof` (canonical or v498 legacy wire format)
/// starting at `*initial_set` using `crypto_scratch` and `workspace`.
///
/// # Safety
///
/// `warp_proof`, `initial_set`, and `initial_set->authorities_encoded` lend readable bytes;
/// `crypto_scratch`, `workspace`, and `out_verified` describe disjoint writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_grandpa_warp_proof_verify(
    warp_proof: Slice,
    initial_set: Option<NonNull<SubtensorGrandpaAuthoritySet>>,
    crypto_scratch: Scratch,
    workspace: Scratch,
    out_verified: Option<NonNull<SubtensorGrandpaVerifiedWarpProof>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        warp_proof_verify(warp_proof, initial_set, crypto_scratch, workspace, out_verified)
    })
}

/// Parses a `BtBool` `legacy_format` flag into [`AuthorityFormat`].
const fn parse_format(legacy_format: u8) -> Result<AuthorityFormat, Status> {
    match legacy_format {
        runtime::FALSE => Ok(AuthorityFormat::Canonical),
        runtime::TRUE => Ok(AuthorityFormat::Legacy),
        _ => Err(Status::InvalidArgument),
    }
}

/// Admits a Subtensor GRANDPA cryptographic scratch buffer (`9,216` B, align `4`).
fn admit_crypto_scratch(scratch: Scratch) -> Result<NonNull<VerifyScratch>, Status> {
    let bytes = scratch.admit::<SCRATCH_BYTES>(SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Maps a [`PqGrandpaError`] to a C API [`Status`].
const fn pq_grandpa_status(failure: PqGrandpaError) -> Status {
    match failure {
        PqGrandpaError::InsufficientWorkspace { required: _ } => Status::InsufficientWorkspace,
        PqGrandpaError::InvalidAuthoritySet => Status::InvalidArgument,
        PqGrandpaError::Malformed
        | PqGrandpaError::EmptyCommit
        | PqGrandpaError::NonZeroDelay
        | PqGrandpaError::MissingAuthoritySetChange
        | PqGrandpaError::SetIdOverflow => Status::RuntimeDecodeMalformed,
        PqGrandpaError::UnknownVoter
        | PqGrandpaError::DuplicateVoter
        | PqGrandpaError::InvalidSignature
        | PqGrandpaError::InvalidAncestry
        | PqGrandpaError::UnusedAncestryHeader
        | PqGrandpaError::InsufficientWeight
        | PqGrandpaError::TargetMismatch
        | PqGrandpaError::HeaderJustificationMismatch
        | PqGrandpaError::UnauthenticatedForcedChange
        | PqGrandpaError::AuthoritySetDowngrade => Status::CryptoVerificationFailed,
    }
}

/// [`bt_subtensor_grandpa_justification_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_grandpa_justification_verify`].
unsafe fn justification_verify(
    justification: Slice,
    authority_set: Option<NonNull<SubtensorGrandpaAuthoritySet>>,
    crypto_scratch: Scratch,
    workspace: Scratch,
    out_verified: Option<NonNull<GrandpaVerifiedJustification>>,
) -> Result<(), Status> {
    let auth_ptr = slice::aligned(authority_set).map_err(Status::pointer)?;
    let out_ptr = slice::aligned(out_verified).map_err(Status::pointer)?;
    let mut working = admit_crypto_scratch(crypto_scratch)?;
    // SAFETY: `auth_ptr` is admitted and aligned; reading individual fields avoids trailing padding.
    let auth_slice = unsafe { (*auth_ptr.as_ptr()).authorities_encoded };
    // SAFETY: as above.
    let set_id = unsafe { (*auth_ptr.as_ptr()).set_id };
    // SAFETY: as above.
    let legacy_format = unsafe { (*auth_ptr.as_ptr()).legacy_format };
    let separated = admission::separate(
        [crypto_scratch.extent(), workspace.extent(), Extent::pointee(Some(out_ptr))],
        [justification.extent(), Extent::pointee(Some(auth_ptr)), auth_slice.extent()],
    )?;
    let format = parse_format(legacy_format)?;
    // SAFETY: caller lends readable justification bytes.
    let just_bytes = unsafe { admission::input(justification) }?;
    // SAFETY: caller lends readable authority-list bytes.
    let auth_bytes = unsafe { admission::input(auth_slice) }?;
    let authorities = PqAuthorities::decode(auth_bytes, format).map_err(pq_grandpa_status)?;
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `workspace` is separated from all other buffers.
    let ws = unsafe { admission::output_zeroed(workspace.bytes(), workspace.len, separated) }?;
    let verified = grandpa::verify_justification(just_bytes, set_id, &authorities, working, ws)
        .map_err(pq_grandpa_status)?;
    let output = GrandpaVerifiedJustification {
        round: verified.round,
        precommit_count: verified.precommit_count,
        target: GrandpaTarget {
            hash: H256 { bytes: verified.target.hash },
            number: verified.target.number,
        },
    };
    // SAFETY: `out_ptr` is admitted, aligned, and separated.
    unsafe { admission::put(out_ptr, output) };
    Ok(())
}

/// [`bt_subtensor_grandpa_warp_proof_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_grandpa_warp_proof_verify`].
unsafe fn warp_proof_verify(
    warp_proof: Slice,
    initial_set: Option<NonNull<SubtensorGrandpaAuthoritySet>>,
    crypto_scratch: Scratch,
    workspace: Scratch,
    out_verified: Option<NonNull<SubtensorGrandpaVerifiedWarpProof>>,
) -> Result<(), Status> {
    let init_ptr = slice::aligned(initial_set).map_err(Status::pointer)?;
    let out_ptr = slice::aligned(out_verified).map_err(Status::pointer)?;
    let mut working = admit_crypto_scratch(crypto_scratch)?;
    // SAFETY: `init_ptr` is admitted and aligned; reading individual fields avoids trailing padding.
    let auth_slice = unsafe { (*init_ptr.as_ptr()).authorities_encoded };
    // SAFETY: as above.
    let initial_set_id = unsafe { (*init_ptr.as_ptr()).set_id };
    // SAFETY: as above.
    let legacy_format = unsafe { (*init_ptr.as_ptr()).legacy_format };
    let separated = admission::separate(
        [crypto_scratch.extent(), workspace.extent(), Extent::pointee(Some(out_ptr))],
        [warp_proof.extent(), Extent::pointee(Some(init_ptr)), auth_slice.extent()],
    )?;
    let format = parse_format(legacy_format)?;
    // SAFETY: caller lends readable warp-proof bytes.
    let warp_bytes = unsafe { admission::input(warp_proof) }?;
    // SAFETY: caller lends readable authority-list bytes.
    let auth_bytes = unsafe { admission::input(auth_slice) }?;
    let authorities = PqAuthorities::decode(auth_bytes, format).map_err(pq_grandpa_status)?;
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `workspace` is separated from all other buffers.
    let ws = unsafe { admission::output_zeroed(workspace.bytes(), workspace.len, separated) }?;
    let verified =
        grandpa::verify_warp_proof(warp_bytes, initial_set_id, &authorities, working, ws)
            .map_err(pq_grandpa_status)?;
    let next_legacy = match verified.authorities.format() {
        AuthorityFormat::Canonical => runtime::FALSE,
        AuthorityFormat::Legacy => runtime::TRUE,
    };
    let output = SubtensorGrandpaVerifiedWarpProof {
        next_set: SubtensorGrandpaAuthoritySet {
            authorities_encoded: runtime::lent_bytes(verified.authorities.encoded()),
            set_id: verified.set_id,
            legacy_format: next_legacy,
        },
        last_header_encoded: runtime::lent_bytes(verified.last_header.encoded()),
        fragment_count: verified.fragment_count,
        is_finished: if verified.is_finished { runtime::TRUE } else { runtime::FALSE },
        pq_activated: if verified.authorities.is_pq_activated() {
            runtime::TRUE
        } else {
            runtime::FALSE
        },
    };
    // SAFETY: `out_ptr` is admitted, aligned, and separated.
    unsafe { admission::put(out_ptr, output) };
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::mem::{self, offset_of};

    use bittensor_crypto::ed25519;
    use bittensor_runtime::header::Header;

    use super::*;

    fn encode_compact(value: usize, output: &mut Vec<u8>) {
        let mut buffer = [0_u8; 5];
        let len = bittensor_scale::compact::encode_into(
            u128::from(u32::try_from(value).expect("u32")),
            &mut buffer,
        )
        .expect("compact");
        output.extend_from_slice(&buffer[..len]);
    }

    fn encode_legacy_authorities(pks: &[([u8; 32], u64)]) -> Vec<u8> {
        let mut encoded = Vec::new();
        encode_compact(pks.len(), &mut encoded);
        for &(pk, weight) in pks {
            encoded.extend_from_slice(&pk);
            encoded.extend_from_slice(&weight.to_le_bytes());
        }
        encoded
    }

    fn encode_legacy_header(parent: [u8; 32], number: u32, payload: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.extend_from_slice(&parent);
        encode_compact(usize::try_from(number).expect("u32"), &mut encoded);
        encoded.extend_from_slice(&[0x33; 32]);
        encoded.extend_from_slice(&[0x44; 32]);
        encoded.push(1 << 2);
        encoded.push(4);
        encoded.extend_from_slice(b"FRNK");
        encode_compact(payload.len(), &mut encoded);
        encoded.extend_from_slice(payload);
        encoded
    }

    fn sign_legacy_just(
        seed: &ed25519::Seed,
        pk: [u8; 32],
        round: u64,
        set_id: u64,
        target_hash: [u8; 32],
        target_number: u32,
    ) -> Vec<u8> {
        let mut message = Vec::new();
        message.push(1);
        message.extend_from_slice(&target_hash);
        message.extend_from_slice(&target_number.to_le_bytes());
        message.extend_from_slice(&round.to_le_bytes());
        message.extend_from_slice(&set_id.to_le_bytes());
        let sig = seed.sign(&message).unwrap().bytes;

        let mut encoded = Vec::new();
        encoded.extend_from_slice(&round.to_le_bytes());
        encoded.extend_from_slice(&target_hash);
        encoded.extend_from_slice(&target_number.to_le_bytes());
        encoded.push(1 << 2);
        encoded.extend_from_slice(&target_hash);
        encoded.extend_from_slice(&target_number.to_le_bytes());
        encoded.extend_from_slice(&sig);
        encoded.extend_from_slice(&pk);
        encoded.push(0);
        encoded
    }

    #[test]
    #[expect(
        clippy::disallowed_types,
        reason = "tests uninitialized C caller buffers and padding under Miri"
    )]
    fn subtensor_grandpa_accepts_uninit_padding_and_verifies_warp_proof() {
        assert_eq!(bt_subtensor_grandpa_scratch_len(), 9_216);
        assert_eq!(bt_subtensor_grandpa_scratch_align(), 4);
        assert_eq!(bt_subtensor_grandpa_workspace_align(), 1);

        let mut seed0 = ed25519::Seed::ZERO;
        seed0.fill(&[0x51_u8; 32]);
        let mut seed1 = ed25519::Seed::ZERO;
        seed1.fill(&[0x62_u8; 32]);
        let pk0 = seed0.public_key().bytes;
        let pk1 = seed1.public_key().bytes;

        let auth0 = encode_legacy_authorities(&[(pk0, 1)]);
        let auth1 = encode_legacy_authorities(&[(pk1, 1)]);
        let mut change = Vec::new();
        change.push(1);
        change.extend_from_slice(&auth1);
        change.extend_from_slice(&0_u32.to_le_bytes());
        let header = encode_legacy_header([0xBB; 32], 12, &change);
        let header_hash = Header::decode(&header).unwrap().hash();
        let just = sign_legacy_just(&seed0, pk0, 4, 0, header_hash, 12);

        // Leave trailing padding bytes of `SubtensorGrandpaAuthoritySet` uninitialized for Miri.
        let mut init_set_uninit = mem::MaybeUninit::<SubtensorGrandpaAuthoritySet>::uninit();
        let auth_slice = Slice { ptr: auth0.as_ptr(), len: auth0.len() };
        let set_id = 0_u64;
        // SAFETY: each field offset is within `init_set_uninit`.
        unsafe {
            admission::tests::write_field(
                init_set_uninit.as_mut_ptr(),
                offset_of!(SubtensorGrandpaAuthoritySet, authorities_encoded),
                &auth_slice,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                init_set_uninit.as_mut_ptr(),
                offset_of!(SubtensorGrandpaAuthoritySet, set_id),
                &set_id,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                init_set_uninit.as_mut_ptr(),
                offset_of!(SubtensorGrandpaAuthoritySet, legacy_format),
                &runtime::TRUE,
            );
        }

        let mut ws_len = 0_usize;
        // SAFETY: valid aligned pointer.
        let len_status =
            unsafe { bt_subtensor_grandpa_workspace_len(1, 0, Some(NonNull::from(&mut ws_len))) };
        assert_eq!(len_status, Status::Ok);
        let mut ws = alloc::vec![mem::MaybeUninit::<u8>::uninit(); ws_len];
        let mut crypto_scratch = alloc::vec![mem::MaybeUninit::<u32>::uninit(); SCRATCH_BYTES / 4];

        let mut out_just = mem::MaybeUninit::<GrandpaVerifiedJustification>::uninit();
        // SAFETY: all buffers disjoint; `init_set_uninit` has every named field initialized.
        let just_status = unsafe {
            bt_subtensor_grandpa_justification_verify(
                Slice { ptr: just.as_ptr(), len: just.len() },
                NonNull::new(init_set_uninit.as_mut_ptr()),
                Scratch { ptr: crypto_scratch.as_mut_ptr().cast(), len: SCRATCH_BYTES },
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                NonNull::new(out_just.as_mut_ptr()),
            )
        };
        assert_eq!(just_status, Status::Ok);
        // SAFETY: initialized on Ok.
        let verified_just = unsafe { out_just.assume_init() };
        assert_eq!(verified_just.target.hash.bytes, header_hash);

        let mut warp = Vec::new();
        warp.push(1 << 2);
        warp.extend_from_slice(&header);
        warp.extend_from_slice(&just);
        warp.push(1);
        let mut out_warp = mem::MaybeUninit::<SubtensorGrandpaVerifiedWarpProof>::uninit();
        // SAFETY: all buffers disjoint.
        let warp_status = unsafe {
            bt_subtensor_grandpa_warp_proof_verify(
                Slice { ptr: warp.as_ptr(), len: warp.len() },
                NonNull::new(init_set_uninit.as_mut_ptr()),
                Scratch { ptr: crypto_scratch.as_mut_ptr().cast(), len: SCRATCH_BYTES },
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                NonNull::new(out_warp.as_mut_ptr()),
            )
        };
        assert_eq!(warp_status, Status::Ok);
        // SAFETY: initialized on Ok.
        let verified = unsafe { out_warp.assume_init() };
        assert_eq!(verified.next_set.set_id, 1);
        assert_eq!(verified.next_set.legacy_format, runtime::TRUE);
        assert_eq!(verified.last_header_encoded.len, header.len());
        assert_eq!(verified.pq_activated, runtime::FALSE);
        assert_eq!(verified.is_finished, runtime::TRUE);

        let empty_warp = [0x00_u8, 0x01];
        // SAFETY: disjoint buffers; empty warp proof must be rejected.
        let empty_status = unsafe {
            bt_subtensor_grandpa_warp_proof_verify(
                Slice { ptr: empty_warp.as_ptr(), len: empty_warp.len() },
                NonNull::new(init_set_uninit.as_mut_ptr()),
                Scratch { ptr: crypto_scratch.as_mut_ptr().cast(), len: SCRATCH_BYTES },
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                NonNull::new(out_warp.as_mut_ptr()),
            )
        };
        assert_eq!(empty_status, Status::RuntimeDecodeMalformed);
    }
}
