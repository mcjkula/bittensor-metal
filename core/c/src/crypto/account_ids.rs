//! The FRAME account derivation exports and the mirrors of the header's account carriers.

use core::ptr::NonNull;

use crypto::account_ids::{
    self, EcdsaAccountError, Location, MultisigError, SafeAccountError, SafeMultisigError,
};
use crypto::{curve25519, ss58};

use crate::admission;
use crate::crypto::ecdsa::EcdsaPublicKey;
use crate::range::{Extent, Separated};
use crate::slice::{self, Slice};
use crate::status::Status;

/// A 32-byte account identifier (`BittensorMetalAccountId32`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct AccountId32 {
    /// The identifier.
    pub bytes: [u8; ss58::ACCOUNT_ID_BYTES],
}

const _: () = assert!(
    size_of::<AccountId32>() == ss58::ACCOUNT_ID_BYTES && align_of::<AccountId32>() == 1,
    "BittensorMetalAccountId32 layout"
);

/// Account identifiers a caller lends (`BittensorMetalAccountId32Slice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct AccountId32Slice {
    /// The first identifier; null when `len` is zero.
    pub ptr: *const AccountId32,
    /// The count of identifiers.
    pub len: usize,
}

/// Where a pure proxy was created (`BittensorMetalPureAccountLocation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PureAccountLocation {
    /// The block number.
    pub block_number: u32,
    /// The index of the extrinsic in the block.
    pub extrinsic_index: u32,
}

const _: () = assert!(
    size_of::<AccountId32Slice>() == 2 * size_of::<usize>()
        && align_of::<AccountId32Slice>() == align_of::<usize>(),
    "BittensorMetalAccountId32Slice layout"
);

const _: () = assert!(
    size_of::<PureAccountLocation>() == 2 * size_of::<u32>()
        && align_of::<PureAccountLocation>() == align_of::<u32>(),
    "BittensorMetalPureAccountLocation layout"
);

impl AccountId32Slice {
    /// The address interval of the identifiers.
    fn extent(self) -> Extent {
        Extent::elements(self.ptr, self.len)
    }

    /// The identifiers; every failure is an invalid argument.
    ///
    /// # Safety
    ///
    /// As [`Slice::bytes`] for the `len` identifiers at `ptr`.
    unsafe fn accounts<'call>(self) -> Result<&'call [[u8; ss58::ACCOUNT_ID_BYTES]], Status> {
        let len = self.len.checked_mul(ss58::ACCOUNT_ID_BYTES).ok_or(Status::InvalidArgument)?;
        // SAFETY: the caller of `accounts` upholds the contract for the same bytes.
        let bytes = unsafe { admission::input(Slice { ptr: self.ptr.cast::<u8>(), len }) }?;
        let (accounts, _) = bytes.as_chunks::<{ ss58::ACCOUNT_ID_BYTES }>();
        Ok(accounts)
    }
}

/// Writes to `out_account_id` the multisig account of strictly ascending `signatories` under
/// `threshold`.
///
/// # Safety
///
/// `signatories` describes readable caller memory; `out_account_id`, when not null, is valid for
/// a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_multi_account_id_derive(
    signatories: AccountId32Slice,
    threshold: u16,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { multi_account_id_derive(signatories, threshold, out_account_id) })
}

/// [`bittensor_metal_crypto_multi_account_id_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_multi_account_id_derive`].
unsafe fn multi_account_id_derive(
    signatories: AccountId32Slice,
    threshold: u16,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [signatories.extent()])?;
    // SAFETY: the caller guarantees `signatories` is valid for the call.
    let accounts = unsafe { signatories.accounts() }?;
    let mut bytes = [0_u8; ss58::ACCOUNT_ID_BYTES];
    account_ids::multi_account_id_into(accounts, threshold, &mut bytes).map_err(multisig_status)?;
    // SAFETY: the pointer is admitted, separated from the signatories, and the caller guarantees it
    // is valid for a write; the carrier needs no alignment.
    unsafe { admission::put(output, AccountId32 { bytes }) };
    Ok(())
}

/// The status for a multisig failure.
const fn multisig_status(failure: MultisigError) -> Status {
    match failure {
        MultisigError::TooManySignatories => Status::InvalidArgument,
        MultisigError::DuplicateSignatory => Status::CryptoDuplicateSignatory,
        MultisigError::SignatoriesOutOfOrder => Status::CryptoSignatoriesOutOfOrder,
    }
}

/// Writes to `out_account_id` the derivative account of `who` at `index`.
///
/// # Safety
///
/// `who`, when not null, is valid for a read; `out_account_id`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_derivative_account_id_derive(
    who: Option<NonNull<AccountId32>>,
    index: u16,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derivative_account_id_derive(who, index, out_account_id) })
}

/// [`bittensor_metal_crypto_derivative_account_id_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_derivative_account_id_derive`].
unsafe fn derivative_account_id_derive(
    who: Option<NonNull<AccountId32>>,
    index: u16,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let who = admission::admitted(who)?;
    let output = admission::admitted(out_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(who))])?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a read;
    // `AccountId32` has alignment 1.
    let who = unsafe { who.as_ref() };
    let bytes = account_ids::derivative_account_id(&who.bytes, index);
    // SAFETY: the pointer is admitted, separated from `who`, and the caller guarantees it is valid
    // for a write.
    unsafe { admission::put(output, AccountId32 { bytes }) };
    Ok(())
}

/// Writes to `out_account_id` the pure proxy account `who` created at `*location` with the
/// SCALE-encoded `proxy_type` and `index`.
///
/// # Safety
///
/// `who` and `location`, when not null, are valid for a read; `proxy_type` describes readable
/// caller memory; `out_account_id`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_pure_account_id_derive(
    who: Option<NonNull<AccountId32>>,
    location: Option<NonNull<PureAccountLocation>>,
    proxy_type: Slice,
    index: u16,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        pure_account_id_derive(who, location, proxy_type, index, out_account_id)
    })
}

/// [`bittensor_metal_crypto_pure_account_id_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_pure_account_id_derive`].
unsafe fn pure_account_id_derive(
    who: Option<NonNull<AccountId32>>,
    location: Option<NonNull<PureAccountLocation>>,
    proxy_type: Slice,
    index: u16,
    out_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let location = slice::aligned(location).map_err(Status::pointer)?;
    let who = admission::admitted(who)?;
    let output = admission::admitted(out_account_id)?;
    // SAFETY: the caller guarantees `proxy_type` is valid for the call.
    let encoded_proxy_type = unsafe { admission::input(proxy_type) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(who)), Extent::pointee(Some(location)), proxy_type.extent()],
    )?;
    // SAFETY: the pointer is admitted and aligned, and the caller guarantees it is valid for a read.
    let PureAccountLocation { block_number, extrinsic_index } = unsafe { location.read() };
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a read;
    // `AccountId32` has alignment 1.
    let who = unsafe { who.as_ref() };
    let bytes = account_ids::pure_account_id(
        &who.bytes,
        Location { block_number, extrinsic_index },
        encoded_proxy_type,
        index,
    );
    // SAFETY: the pointer is admitted, separated from every input, and the caller guarantees it is
    // valid for a write.
    unsafe { admission::put(output, AccountId32 { bytes }) };
    Ok(())
}

/// Writes to `output_rejected` whether `*account_id` is rejected by both legacy Curve25519
/// public-key decoders (ZIP-215 Edwards25519 and canonical ristretto255).
///
/// # Safety
///
/// `account_id`, when not null, is valid for a read; `output_rejected`, when not null, for a
/// write of one byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_curve25519_rejects_legacy_public_keys(
    account_id: Option<NonNull<AccountId32>>,
    output_rejected: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { rejects_legacy_public_keys(account_id, output_rejected) })
}

/// [`bittensor_metal_crypto_curve25519_rejects_legacy_public_keys`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_curve25519_rejects_legacy_public_keys`].
unsafe fn rejects_legacy_public_keys(
    account_id: Option<NonNull<AccountId32>>,
    output_rejected: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let account = admission::admitted(account_id)?;
    let output = admission::admitted(output_rejected)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(account))])?;
    // SAFETY: `account` is admitted and separated from `output`; alignment is 1.
    let AccountId32 { bytes } = unsafe { account.as_ref() };
    let rejected = u8::from(curve25519::rejects_legacy_public_keys(bytes));
    // SAFETY: `output` is admitted and separated from `account`.
    unsafe { admission::put(output, rejected) };
    Ok(())
}

/// Writes to `output_account_id` the Substrate account id of compressed SEC1 public key
/// `*compressed_public_key`: `blake2_256(compressed_public_key)`.
///
/// # Safety
///
/// `compressed_public_key`, when not null, is valid for a read; `output_account_id`, when not
/// null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ecdsa_account_id(
    compressed_public_key: Option<NonNull<EcdsaPublicKey>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { ecdsa_account_id(compressed_public_key, output_account_id) })
}

/// [`bittensor_metal_crypto_ecdsa_account_id`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ecdsa_account_id`].
unsafe fn ecdsa_account_id(
    compressed_public_key: Option<NonNull<EcdsaPublicKey>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(compressed_public_key)?;
    let output = admission::admitted(output_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(public_key))])?;
    // SAFETY: `public_key` is admitted and separated from `output`; alignment is 1.
    let EcdsaPublicKey { bytes: key_bytes } = unsafe { public_key.as_ref() };
    let account = account_ids::ecdsa_account_id(key_bytes)
        .map_err(|EcdsaAccountError::InvalidPrefix| Status::CryptoMalformed)?;
    // SAFETY: `output` is admitted and separated from `public_key`.
    unsafe { admission::put(output, AccountId32 { bytes: account }) };
    Ok(())
}

/// Writes to `output_account_id` the off-curve safe multisig account of strictly ascending
/// `signatories` (`2..=100`) under `threshold` (`1..=signatories.len`).
///
/// # Safety
///
/// `signatories` describes readable caller memory; `output_account_id`, when not null, is valid
/// for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_safe_multi_account_id(
    signatories: AccountId32Slice,
    threshold: u16,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { safe_multi_account_id(signatories, threshold, output_account_id) })
}

/// [`bittensor_metal_crypto_safe_multi_account_id`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_safe_multi_account_id`].
unsafe fn safe_multi_account_id(
    signatories: AccountId32Slice,
    threshold: u16,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let output = admission::admitted(output_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [signatories.extent()])?;
    // SAFETY: the caller lends `signatories` readable for the call.
    let accounts = unsafe { signatories.accounts() }?;
    let mut bytes = [0_u8; ss58::ACCOUNT_ID_BYTES];
    account_ids::safe_multi_account_id_into(accounts, threshold, &mut bytes)
        .map_err(safe_multisig_status)?;
    // SAFETY: `output` is admitted and separated from `signatories`.
    unsafe { admission::put(output, AccountId32 { bytes }) };
    Ok(())
}

/// Maps safe multisig errors to C API statuses.
const fn safe_multisig_status(failure: SafeMultisigError) -> Status {
    match failure {
        SafeMultisigError::DerivationExhausted => Status::CryptoMalformed,
        SafeMultisigError::DuplicateSignatory => Status::CryptoDuplicateSignatory,
        SafeMultisigError::SignatoriesOutOfOrder => Status::CryptoSignatoriesOutOfOrder,
        SafeMultisigError::ThresholdTooHigh
        | SafeMultisigError::TooFewSignatories
        | SafeMultisigError::TooManySignatories
        | SafeMultisigError::ZeroThreshold => Status::InvalidArgument,
    }
}

/// Writes to `output_account_id` the off-curve safe derivative account of `*who` at `index`.
///
/// # Safety
///
/// `who`, when not null, is valid for a read; `output_account_id`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_safe_derivative_account_id(
    who: Option<NonNull<AccountId32>>,
    index: u16,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { safe_derivative_account_id(who, index, output_account_id) })
}

/// [`bittensor_metal_crypto_safe_derivative_account_id`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_safe_derivative_account_id`].
unsafe fn safe_derivative_account_id(
    who: Option<NonNull<AccountId32>>,
    index: u16,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let who = admission::admitted(who)?;
    let output = admission::admitted(output_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(who))])?;
    // SAFETY: `who` is admitted and separated from `output`; alignment is 1.
    let AccountId32 { bytes: owner } = unsafe { who.as_ref() };
    let bytes = account_ids::safe_derivative_account_id(owner, index)
        .map_err(|SafeAccountError::DerivationExhausted| Status::CryptoMalformed)?;
    // SAFETY: `output` is admitted and separated from `who`.
    unsafe { admission::put(output, AccountId32 { bytes }) };
    Ok(())
}

/// Writes to `output_account_id` the off-curve safe pure proxy account `*who` created at
/// `*location` with SCALE-encoded `proxy_type` and `index`.
///
/// # Safety
///
/// `who` and `location`, when not null, are valid for a read; `proxy_type` describes readable
/// caller memory; `output_account_id`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_safe_pure_account_id(
    who: Option<NonNull<AccountId32>>,
    location: Option<NonNull<PureAccountLocation>>,
    proxy_type: Slice,
    index: u16,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        safe_pure_account_id(who, location, proxy_type, index, output_account_id)
    })
}

/// [`bittensor_metal_crypto_safe_pure_account_id`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_safe_pure_account_id`].
unsafe fn safe_pure_account_id(
    who: Option<NonNull<AccountId32>>,
    location: Option<NonNull<PureAccountLocation>>,
    proxy_type: Slice,
    index: u16,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let location = slice::aligned(location).map_err(Status::pointer)?;
    let who = admission::admitted(who)?;
    let output = admission::admitted(output_account_id)?;
    // SAFETY: the caller lends `proxy_type` readable for the call.
    let encoded_proxy_type = unsafe { admission::input(proxy_type) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(who)), Extent::pointee(Some(location)), proxy_type.extent()],
    )?;
    // SAFETY: `location` is admitted aligned and separated from `output`.
    let PureAccountLocation { block_number, extrinsic_index } = unsafe { location.read() };
    // SAFETY: `who` is admitted and separated from `output`; alignment is 1.
    let AccountId32 { bytes: owner } = unsafe { who.as_ref() };
    let bytes = account_ids::safe_pure_account_id(
        owner,
        Location { block_number, extrinsic_index },
        encoded_proxy_type,
        index,
    )
    .map_err(|SafeAccountError::DerivationExhausted| Status::CryptoMalformed)?;
    // SAFETY: `output` is admitted and separated from every input.
    unsafe { admission::put(output, AccountId32 { bytes }) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::{ptr, str};

    use super::*;

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;

    const SIGNATORIES: [AccountId32; 3] = [
        AccountId32 { bytes: [0x11; 32] },
        AccountId32 { bytes: [0x22; 32] },
        AccountId32 { bytes: [0x33; 32] },
    ];

    fn hex32(text: &str) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        // reason: the hex text holds the 32 pairs of the account.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    fn signatories(accounts: &[AccountId32]) -> AccountId32Slice {
        AccountId32Slice { ptr: accounts.as_ptr(), len: accounts.len() }
    }

    fn multi(accounts: AccountId32Slice, threshold: u16, output: &mut AccountId32) -> Status {
        // SAFETY: the accounts are readable and `out` is valid for a write.
        unsafe {
            bittensor_metal_crypto_multi_account_id_derive(
                accounts,
                threshold,
                Some(NonNull::from(output)),
            )
        }
    }

    #[test]
    fn multisig_accounts_match_frame_and_keep_the_output_on_failure() {
        let mut account = AccountId32 { bytes: [MARKER; 32] };
        assert_eq!(multi(signatories(&SIGNATORIES), 2, &mut account), Status::Ok);
        assert_eq!(
            account.bytes,
            hex32("2406ece07636b132f3091e772b0408c7aa0d1543f5df80881a69fd518a4b0034")
        );
        assert_eq!(multi(signatories(&SIGNATORIES[..2]), 1, &mut account), Status::Ok);
        assert_eq!(
            account.bytes,
            hex32("48c8706e7653b7cf80932ed38f61a9c6ad318dc9eb88389f85739c3851aa117e")
        );
        let empty = AccountId32Slice { ptr: ptr::null(), len: 0 };
        assert_eq!(multi(empty, 1, &mut account), Status::Ok);
        assert_eq!(
            account.bytes,
            hex32("761e53777a7280c9d57e4f61e229050eb2a207cad38fde58ec1a0e06fbdf2ca1")
        );

        account.bytes = [MARKER; 32];
        let [first, second, _] = SIGNATORIES;
        assert_eq!(
            multi(signatories(&[second, first]), 2, &mut account),
            Status::CryptoSignatoriesOutOfOrder
        );
        assert_eq!(
            multi(signatories(&[first, first]), 2, &mut account),
            Status::CryptoDuplicateSignatory
        );
        let missing = AccountId32Slice { ptr: ptr::null(), len: 1 };
        assert_eq!(multi(missing, 2, &mut account), Status::InvalidArgument);
        let overflowing = AccountId32Slice { ptr: SIGNATORIES.as_ptr(), len: usize::MAX / 16 };
        assert_eq!(multi(overflowing, 2, &mut account), Status::InvalidArgument);
        assert_eq!(account.bytes, [MARKER; 32]);
        // SAFETY: a null output is rejected before any access.
        let status = unsafe {
            bittensor_metal_crypto_multi_account_id_derive(signatories(&SIGNATORIES), 2, None)
        };
        assert_eq!(status, Status::InvalidArgument);
    }

    #[test]
    fn many_ascending_signatories_are_accepted() {
        let mut accounts = [AccountId32 { bytes: [0; 32] }; 101];
        // reason: the index range is unbounded, so every account gets one.
        for (account, index) in accounts.iter_mut().zip(0_u32..) {
            if let Some(head) = account.bytes.first_chunk_mut() {
                *head = index.to_be_bytes();
            }
        }
        let mut account = AccountId32 { bytes: [MARKER; 32] };
        assert_eq!(multi(signatories(&accounts), 2, &mut account), Status::Ok);
    }

    #[test]
    fn derived_accounts_reject_overlap_and_keep_the_storage() {
        let mut storage = [MARKER; 96];
        let base = NonNull::from(&mut storage).cast::<AccountId32>();
        let overlapping = AccountId32Slice { ptr: base.as_ptr().cast_const(), len: 2 };
        // SAFETY: the output lies inside the signatories; the overlap is rejected before writes.
        let status_1 =
            unsafe { bittensor_metal_crypto_multi_account_id_derive(overlapping, 2, Some(base)) };
        assert_eq!(status_1, Status::OverlappingRanges);
        // SAFETY: `who` and the output are the same bytes; the overlap is rejected before writes.
        let status_2 = unsafe {
            bittensor_metal_crypto_derivative_account_id_derive(Some(base), 0, Some(base))
        };
        assert_eq!(status_2, Status::OverlappingRanges);
        assert_eq!(storage, [MARKER; 96]);
    }

    #[test]
    fn derivative_account_matches_frame() {
        let who = AccountId32 { bytes: [0xAA; 32] };
        let mut account = AccountId32 { bytes: [MARKER; 32] };
        // SAFETY: `who` is readable and `account` is valid for a write; they are distinct.
        let status = unsafe {
            bittensor_metal_crypto_derivative_account_id_derive(
                Some(NonNull::from(&who)),
                42,
                Some(NonNull::from(&mut account)),
            )
        };
        assert_eq!(status, Status::Ok);
        assert_eq!(
            account.bytes,
            hex32("76042edcb632f292aac80ae83ee7e67b98f17f1ab0a99d1b63ef45e4d47be2ac")
        );
    }

    fn pure(
        who: &AccountId32,
        location: Option<NonNull<PureAccountLocation>>,
        proxy_type: Slice,
        output: &mut AccountId32,
    ) -> Status {
        // SAFETY: the inputs are readable and `out` is valid for a write; they are distinct.
        unsafe {
            bittensor_metal_crypto_pure_account_id_derive(
                Some(NonNull::from(who)),
                location,
                proxy_type,
                7,
                Some(NonNull::from(output)),
            )
        }
    }

    #[test]
    fn pure_account_matches_pallet_proxy_and_admits_its_location() {
        let who = AccountId32 { bytes: [0x11; 32] };
        let location = PureAccountLocation { block_number: 123, extrinsic_index: 4 };
        let proxy_type = [2_u8];
        let encoded = Slice { ptr: proxy_type.as_ptr(), len: 1 };
        let mut account = AccountId32 { bytes: [MARKER; 32] };
        assert_eq!(pure(&who, Some(NonNull::from(&location)), encoded, &mut account), Status::Ok);
        assert_eq!(
            account.bytes,
            hex32("5efb3c1277690092dcb455264e603868962856da4031139c4c86873bc143fb2a")
        );

        account.bytes = [MARKER; 32];
        let storage = [0_u32; 3];
        let misaligned =
            NonNull::from(&storage).cast::<u8>().map_addr(|addr| addr.saturating_add(1));
        assert_eq!(
            pure(&who, Some(misaligned.cast()), encoded, &mut account),
            Status::MisalignedBuffer
        );
        assert_eq!(pure(&who, None, encoded, &mut account), Status::InvalidArgument);
        let missing = Slice { ptr: ptr::null(), len: 1 };
        assert_eq!(
            pure(&who, Some(NonNull::from(&location)), missing, &mut account),
            Status::InvalidArgument
        );
        assert_eq!(account.bytes, [MARKER; 32]);
    }
}
