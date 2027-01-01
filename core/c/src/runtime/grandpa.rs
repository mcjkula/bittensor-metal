//! Classical Substrate GRANDPA finality and warp-sync verification exports.
//!
//! Link-isolated from extrinsic construction, signing, and Subtensor post-quantum GRANDPA.

use core::ptr::NonNull;

use bittensor_runtime::grandpa::{self, Authorities, GrandpaError};

use crate::crypto::ecdsa::H256;
use crate::range::Extent;
use crate::slice::{self, Scratch, Slice};
use crate::status::Status;
use crate::{admission, runtime};

/// Classical GRANDPA authority set (`BtGrandpaAuthoritySet`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct GrandpaAuthoritySet {
    /// SCALE-encoded classical authority list `Vec<([u8; 32], u64)>`.
    pub authorities_encoded: Slice,
    /// Monotonic GRANDPA authority set identifier.
    pub set_id: u64,
}

/// Finalized block target proved by a GRANDPA justification (`BtGrandpaTarget`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GrandpaTarget {
    /// BLAKE2b-256 block hash.
    pub hash: H256,
    /// Block number.
    pub number: u32,
}

/// Verified outcome of a GRANDPA justification (`BtGrandpaVerifiedJustification`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GrandpaVerifiedJustification {
    /// GRANDPA round number.
    pub round: u64,
    /// Number of verified precommits in the commit.
    pub precommit_count: usize,
    /// Verified finalized block hash and number.
    pub target: GrandpaTarget,
}

/// Verified outcome of a classical GRANDPA warp-sync proof (`BtGrandpaVerifiedWarpProof`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct GrandpaVerifiedWarpProof {
    /// Resulting authority set (borrows either `initial_set` or `warp_proof`).
    pub next_set: GrandpaAuthoritySet,
    /// Final verified header bytes inside `warp_proof`.
    pub last_header_encoded: Slice,
    /// Number of fragments verified (`>= 1`).
    pub fragment_count: usize,
    /// `1` when the warp proof marked synchronization finished.
    pub is_finished: u8,
}

const _: () = assert!(
    size_of::<GrandpaAuthoritySet>() == size_of::<Slice>() + size_of::<u64>()
        && align_of::<GrandpaAuthoritySet>() == align_of::<u64>()
        && size_of::<GrandpaTarget>() == size_of::<H256>() + size_of::<u32>()
        && align_of::<GrandpaTarget>() == align_of::<u32>()
        && size_of::<GrandpaVerifiedJustification>()
            == (size_of::<u64>() + size_of::<usize>() + size_of::<GrandpaTarget>())
                .next_multiple_of(align_of::<u64>())
        && align_of::<GrandpaVerifiedJustification>() == align_of::<u64>()
        && size_of::<GrandpaVerifiedWarpProof>()
            == (size_of::<GrandpaAuthoritySet>() + size_of::<Slice>() + size_of::<usize>() + 1)
                .next_multiple_of(align_of::<u64>())
        && align_of::<GrandpaVerifiedWarpProof>() == align_of::<u64>(),
    "classical GRANDPA C ABI carriers keep their declared layouts",
);

/// Writes the workspace bytes needed for `authority_count` authorities and `ancestry_count`
/// ancestry headers into `out_len`.
///
/// # Safety
///
/// `out_len`, when not null and aligned, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_grandpa_workspace_len(
    authority_count: usize,
    ancestry_count: usize,
    out_len: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { workspace_len(authority_count, ancestry_count, out_len) })
}

/// Returns the required alignment (in bytes) of the classical GRANDPA workspace (`1`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_runtime_grandpa_workspace_align() -> usize {
    grandpa::WORKSPACE_ALIGNMENT
}

/// Verifies a classical Ed25519 `GrandpaJustification` against `*authority_set` using `workspace`.
///
/// # Safety
///
/// `justification`, `authority_set`, and `authority_set->authorities_encoded` lend readable bytes;
/// `workspace` and `out_verified` describe disjoint writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_grandpa_justification_verify(
    justification: Slice,
    authority_set: Option<NonNull<GrandpaAuthoritySet>>,
    workspace: Scratch,
    out_verified: Option<NonNull<GrandpaVerifiedJustification>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        justification_verify(justification, authority_set, workspace, out_verified)
    })
}

/// Verifies a classical checkpoint-based `WarpSyncProof` starting at `*initial_set` using
/// `workspace`.
///
/// # Safety
///
/// `warp_proof`, `initial_set`, and `initial_set->authorities_encoded` lend readable bytes;
/// `workspace` and `out_verified` describe disjoint writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_grandpa_warp_proof_verify(
    warp_proof: Slice,
    initial_set: Option<NonNull<GrandpaAuthoritySet>>,
    workspace: Scratch,
    out_verified: Option<NonNull<GrandpaVerifiedWarpProof>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        warp_proof_verify(warp_proof, initial_set, workspace, out_verified)
    })
}

/// [`bt_runtime_grandpa_workspace_len`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_grandpa_workspace_len`].
pub(crate) unsafe fn workspace_len(
    authority_count: usize,
    ancestry_count: usize,
    out_len: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output = slice::aligned(out_len).map_err(Status::pointer)?;
    let required =
        grandpa::workspace_len(authority_count, ancestry_count).ok_or(Status::InvalidArgument)?;
    // SAFETY: `output` is admitted and aligned.
    unsafe { admission::put(output, required) };
    Ok(())
}

/// Maps a classical [`GrandpaError`] to a C API [`Status`].
const fn status(failure: GrandpaError) -> Status {
    match failure {
        GrandpaError::InsufficientWorkspace { required: _ } => Status::InsufficientWorkspace,
        GrandpaError::InvalidAuthoritySet => Status::InvalidArgument,
        GrandpaError::Malformed
        | GrandpaError::EmptyCommit
        | GrandpaError::NonZeroDelay
        | GrandpaError::MissingAuthoritySetChange
        | GrandpaError::SetIdOverflow => Status::RuntimeDecodeMalformed,
        GrandpaError::UnknownVoter
        | GrandpaError::DuplicateVoter
        | GrandpaError::InvalidSignature
        | GrandpaError::InvalidAncestry
        | GrandpaError::UnusedAncestryHeader
        | GrandpaError::InsufficientWeight
        | GrandpaError::TargetMismatch
        | GrandpaError::HeaderJustificationMismatch
        | GrandpaError::UnauthenticatedForcedChange => Status::CryptoVerificationFailed,
    }
}

/// [`bt_runtime_grandpa_justification_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_grandpa_justification_verify`].
unsafe fn justification_verify(
    justification: Slice,
    authority_set: Option<NonNull<GrandpaAuthoritySet>>,
    workspace: Scratch,
    out_verified: Option<NonNull<GrandpaVerifiedJustification>>,
) -> Result<(), Status> {
    let auth_ptr = slice::aligned(authority_set).map_err(Status::pointer)?;
    let out_ptr = slice::aligned(out_verified).map_err(Status::pointer)?;
    // SAFETY: `auth_ptr` is admitted and aligned; reading named fields avoids any padding read.
    let auth_slice = unsafe { (*auth_ptr.as_ptr()).authorities_encoded };
    // SAFETY: as above.
    let set_id = unsafe { (*auth_ptr.as_ptr()).set_id };
    let separated = admission::separate(
        [workspace.extent(), Extent::pointee(Some(out_ptr))],
        [justification.extent(), Extent::pointee(Some(auth_ptr)), auth_slice.extent()],
    )?;
    // SAFETY: caller lends readable justification bytes.
    let just_bytes = unsafe { admission::input(justification) }?;
    // SAFETY: caller lends readable authority-list bytes.
    let auth_bytes = unsafe { admission::input(auth_slice) }?;
    let authorities = Authorities::decode(auth_bytes).map_err(status)?;
    // SAFETY: `workspace` is separated from all other buffers.
    let ws = unsafe { admission::output_zeroed(workspace.bytes(), workspace.len, separated) }?;
    let verified =
        grandpa::verify_justification(just_bytes, set_id, &authorities, ws).map_err(status)?;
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

/// [`bt_runtime_grandpa_warp_proof_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_grandpa_warp_proof_verify`].
unsafe fn warp_proof_verify(
    warp_proof: Slice,
    initial_set: Option<NonNull<GrandpaAuthoritySet>>,
    workspace: Scratch,
    out_verified: Option<NonNull<GrandpaVerifiedWarpProof>>,
) -> Result<(), Status> {
    let init_ptr = slice::aligned(initial_set).map_err(Status::pointer)?;
    let out_ptr = slice::aligned(out_verified).map_err(Status::pointer)?;
    // SAFETY: `init_ptr` is admitted and aligned; reading named fields avoids any padding read.
    let auth_slice = unsafe { (*init_ptr.as_ptr()).authorities_encoded };
    // SAFETY: as above.
    let initial_set_id = unsafe { (*init_ptr.as_ptr()).set_id };
    let separated = admission::separate(
        [workspace.extent(), Extent::pointee(Some(out_ptr))],
        [warp_proof.extent(), Extent::pointee(Some(init_ptr)), auth_slice.extent()],
    )?;
    // SAFETY: caller lends readable warp-proof bytes.
    let warp_bytes = unsafe { admission::input(warp_proof) }?;
    // SAFETY: caller lends readable authority-list bytes.
    let auth_bytes = unsafe { admission::input(auth_slice) }?;
    let authorities = Authorities::decode(auth_bytes).map_err(status)?;
    // SAFETY: `workspace` is separated from all other buffers.
    let ws = unsafe { admission::output_zeroed(workspace.bytes(), workspace.len, separated) }?;
    let verified =
        grandpa::verify_warp_proof(warp_bytes, initial_set_id, &authorities, ws).map_err(status)?;
    let output = GrandpaVerifiedWarpProof {
        next_set: GrandpaAuthoritySet {
            authorities_encoded: runtime::lent_bytes(verified.authorities.encoded()),
            set_id: verified.set_id,
        },
        last_header_encoded: runtime::lent_bytes(verified.last_header.encoded()),
        fragment_count: verified.fragment_count,
        is_finished: if verified.is_finished { runtime::TRUE } else { runtime::FALSE },
    };
    // SAFETY: `out_ptr` is admitted, aligned, and separated.
    unsafe { admission::put(out_ptr, output) };
    Ok(())
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::mem;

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

    fn encode_header(parent: [u8; 32], number: u32, consensus_payload: Option<&[u8]>) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.extend_from_slice(&parent);
        encode_compact(usize::try_from(number).expect("u32"), &mut encoded);
        encoded.extend_from_slice(&[0x11; 32]);
        encoded.extend_from_slice(&[0x22; 32]);
        match consensus_payload {
            Some(payload) => {
                encoded.push(1 << 2);
                encoded.push(4);
                encoded.extend_from_slice(b"FRNK");
                encode_compact(payload.len(), &mut encoded);
                encoded.extend_from_slice(payload);
            }
            None => encoded.push(0),
        }
        encoded
    }

    fn encode_authorities(pks: &[([u8; 32], u64)]) -> Vec<u8> {
        let mut encoded = Vec::new();
        encode_compact(pks.len(), &mut encoded);
        for &(pk, weight) in pks {
            encoded.extend_from_slice(&pk);
            encoded.extend_from_slice(&weight.to_le_bytes());
        }
        encoded
    }

    fn sign_justification(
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
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn classical_grandpa_justification_and_warp_proof_verify() {
        assert_eq!(bt_runtime_grandpa_workspace_align(), 1);
        let mut seed0 = ed25519::Seed::ZERO;
        seed0.fill(&[0x11_u8; 32]);
        let mut seed1 = ed25519::Seed::ZERO;
        seed1.fill(&[0x22_u8; 32]);
        let pk0 = seed0.public_key().bytes;
        let pk1 = seed1.public_key().bytes;

        let auth0 = encode_authorities(&[(pk0, 1)]);
        let auth1 = encode_authorities(&[(pk1, 1)]);
        let mut change = Vec::new();
        change.push(1);
        change.extend_from_slice(&auth1);
        change.extend_from_slice(&0_u32.to_le_bytes());
        let header = encode_header([0xAA; 32], 5, Some(&change));
        let header_hash = Header::decode(&header).unwrap().hash();
        let just = sign_justification(&seed0, pk0, 2, 0, header_hash, 5);

        let mut ws_len = 0_usize;
        // SAFETY: valid aligned pointer.
        let len_status =
            unsafe { bt_runtime_grandpa_workspace_len(1, 0, Some(NonNull::from(&mut ws_len))) };
        assert_eq!(len_status, Status::Ok);
        let mut ws = alloc::vec![mem::MaybeUninit::<u8>::uninit(); ws_len];
        let set0 = GrandpaAuthoritySet {
            authorities_encoded: Slice { ptr: auth0.as_ptr(), len: auth0.len() },
            set_id: 0,
        };
        let mut out_just = mem::MaybeUninit::<GrandpaVerifiedJustification>::uninit();
        // SAFETY: disjoint buffers.
        let just_status = unsafe {
            bt_runtime_grandpa_justification_verify(
                Slice { ptr: just.as_ptr(), len: just.len() },
                Some(NonNull::from(&set0)),
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                NonNull::new(out_just.as_mut_ptr()),
            )
        };
        assert_eq!(just_status, Status::Ok);
        // SAFETY: initialized on Ok.
        let verified = unsafe { out_just.assume_init() };
        assert_eq!(verified.round, 2);
        assert_eq!(verified.target.hash.bytes, header_hash);
        assert_eq!(verified.target.number, 5);

        let mut warp = Vec::new();
        warp.push(1 << 2);
        warp.extend_from_slice(&header);
        warp.extend_from_slice(&just);
        warp.push(1);
        let mut out_warp = mem::MaybeUninit::<GrandpaVerifiedWarpProof>::uninit();
        // SAFETY: disjoint buffers.
        let warp_status = unsafe {
            bt_runtime_grandpa_warp_proof_verify(
                Slice { ptr: warp.as_ptr(), len: warp.len() },
                Some(NonNull::from(&set0)),
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                NonNull::new(out_warp.as_mut_ptr()),
            )
        };
        assert_eq!(warp_status, Status::Ok);
        // SAFETY: initialized on Ok.
        let verified_warp = unsafe { out_warp.assume_init() };
        assert_eq!(verified_warp.next_set.set_id, 1);
        assert_eq!(verified_warp.fragment_count, 1);
        assert_eq!(verified_warp.last_header_encoded.len, header.len());
        assert_eq!(verified_warp.is_finished, runtime::TRUE);

        let empty_warp = [0x00_u8, 0x01];
        // SAFETY: disjoint buffers; empty warp proof must be rejected.
        let empty_status = unsafe {
            bt_runtime_grandpa_warp_proof_verify(
                Slice { ptr: empty_warp.as_ptr(), len: empty_warp.len() },
                Some(NonNull::from(&set0)),
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                NonNull::new(out_warp.as_mut_ptr()),
            )
        };
        assert_eq!(empty_status, Status::RuntimeDecodeMalformed);
    }
}
