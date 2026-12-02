//! The SS58 address exports.

use core::ptr::NonNull;

use crypto::ss58::{self, EncodeError};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

/// Writes the SS58 address of `*account_id` under `prefix` to the start of `out` and its length
/// to `out_written`; on a short `out` only `out_written` changes, to the length of the address.
///
/// # Safety
///
/// `account_id`, when not null, is valid for a read; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ss58_encode(
    account_id: Option<NonNull<AccountId32>>,
    prefix: u16,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode(account_id, prefix, output, out_written) })
}

/// [`bittensor_metal_crypto_ss58_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ss58_encode`].
unsafe fn encode(
    account_id: Option<NonNull<AccountId32>>,
    prefix: u16,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let account_id = admission::admitted(account_id)?;
    let written = admission::admitted(out_written)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(written))],
        [Extent::pointee(Some(account_id))],
    )?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a read;
    // `AccountId32` has alignment 1.
    let account = unsafe { account_id.as_ref() };
    let required = match ss58::encode(&account.bytes, prefix, &mut []) {
        Ok(len) => len,
        Err(EncodeError::InvalidPrefix) => return Err(Status::InvalidArgument),
        Err(EncodeError::OutputTooSmall { required }) => required,
    };
    if output.len < required {
        // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
        // guarantees it is valid for a write.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the caller guarantees `out` is valid and exclusively lent for the call, and holds
    // `required` bytes.
    let address = unsafe { admission::output_zeroed(output, required, separated) }?;
    let len =
        ss58::encode(&account.bytes, prefix, address).map_err(|_failure| Status::OutputTooSmall)?;
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

/// Decodes the SS58 `address` to its account identifier in `out_account_id` and, when
/// `out_prefix` is not null, its network prefix in `out_prefix`.
///
/// # Safety
///
/// `address` describes readable caller memory; `out_account_id` and `out_prefix`, when not null,
/// are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ss58_decode(
    address: Slice,
    out_account_id: Option<NonNull<AccountId32>>,
    out_prefix: Option<NonNull<u16>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode(address, out_account_id, out_prefix) })
}

/// [`bittensor_metal_crypto_ss58_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ss58_decode`].
unsafe fn decode(
    address: Slice,
    out_account_id: Option<NonNull<AccountId32>>,
    out_prefix: Option<NonNull<u16>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_account_id)?;
    let prefix_slot = out_prefix.map(|pointer| admission::admitted(Some(pointer))).transpose()?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output)), Extent::pointee(prefix_slot)],
        [address.extent()],
    )?;
    // SAFETY: the caller guarantees `address` is valid for the call.
    let text = unsafe { admission::input(address) }?;
    let decoded = ss58::decode(text).map_err(|_invalid| Status::InvalidArgument)?;
    // SAFETY: the pointer is admitted, separated from the address, and the caller guarantees it is
    // valid for a write.
    unsafe { admission::put(output, AccountId32 { bytes: decoded.account_id }) };
    if let Some(slot) = prefix_slot {
        // SAFETY: as above.
        unsafe { admission::put(slot, decoded.prefix) };
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::num::NonZero;

    use super::*;

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;

    const ALICE: [u8; 32] = [
        0xD4, 0x35, 0x93, 0xC7, 0x15, 0xFD, 0xD3, 0x1C, 0x61, 0x14, 0x1A, 0xBD, 0x04, 0xA9, 0x9F,
        0xD6, 0x82, 0x2C, 0x85, 0x58, 0x85, 0x4C, 0xCD, 0xE3, 0x9A, 0x56, 0x84, 0xE7, 0xA5, 0x6D,
        0xA2, 0x7D,
    ];

    const ALICE_ADDRESS: &[u8] = b"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY";

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    fn lent_mut(bytes: &mut [u8]) -> MutSlice {
        MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
    }

    fn encode_into(
        account: &AccountId32,
        prefix: u16,
        address: &mut [u8],
        written: &mut usize,
    ) -> Status {
        // SAFETY: every argument is valid, and the buffers are distinct.
        unsafe {
            bittensor_metal_crypto_ss58_encode(
                Some(NonNull::from(account)),
                prefix,
                lent_mut(address),
                Some(NonNull::from(written)),
            )
        }
    }

    fn decode_from(
        address: &[u8],
        account: &mut AccountId32,
        prefix: Option<NonNull<u16>>,
    ) -> Status {
        // SAFETY: every argument is valid or null, and the buffers are distinct.
        unsafe {
            bittensor_metal_crypto_ss58_decode(lent(address), Some(NonNull::from(account)), prefix)
        }
    }

    /// Alice's address under `prefix`, and its length.
    fn alice_under(prefix: u16) -> ([u8; ss58::MAX_ADDRESS_BYTES], usize) {
        let mut address = [MARKER; ss58::MAX_ADDRESS_BYTES];
        let mut written = 0_usize;
        let alice = AccountId32 { bytes: ALICE };
        assert_eq!(encode_into(&alice, prefix, &mut address, &mut written), Status::Ok);
        (address, written)
    }

    #[test]
    fn alice_round_trips() {
        let (address, written) = alice_under(42);
        let text = address.get(..written).unwrap();
        assert_eq!(text, ALICE_ADDRESS);
        let mut decoded = AccountId32 { bytes: [MARKER; 32] };
        let mut prefix = 0xA5A5_u16;
        assert_eq!(decode_from(text, &mut decoded, Some(NonNull::from(&mut prefix))), Status::Ok);
        assert_eq!((decoded.bytes, prefix), (ALICE, 42));

        let (wide, wide_len) = alice_under(16_016);
        let wide_text = wide.get(..wide_len).unwrap();
        assert_eq!(
            decode_from(wide_text, &mut decoded, Some(NonNull::from(&mut prefix))),
            Status::Ok
        );
        assert_eq!((decoded.bytes, prefix), (ALICE, 16_016));
    }

    #[test]
    fn the_prefix_slot_is_unaligned_and_optional() {
        let (address, written) = alice_under(42);
        let text = address.get(..written).unwrap();
        let mut decoded = AccountId32 { bytes: [MARKER; 32] };
        let mut unaligned = [MARKER; 3];
        let [_, prefix_bytes @ ..] = &mut unaligned;
        let slot = NonNull::from(prefix_bytes).cast::<u16>();
        assert_eq!(decode_from(text, &mut decoded, Some(slot)), Status::Ok);
        // SAFETY: the slot holds two bytes of `unaligned`, written by the export.
        assert_eq!(unsafe { slot.read_unaligned() }, 42);

        decoded.bytes = [MARKER; 32];
        assert_eq!(decode_from(text, &mut decoded, None), Status::Ok);
        assert_eq!(decoded.bytes, ALICE);

        decoded.bytes = [MARKER; 32];
        let past_the_end = NonNull::without_provenance(NonZero::<usize>::MAX);
        assert_eq!(decode_from(text, &mut decoded, Some(past_the_end)), Status::InvalidArgument);
        assert_eq!(decoded.bytes, [MARKER; 32]);
    }

    #[test]
    fn failures_keep_the_outputs() {
        let (mut address, written) = alice_under(42);
        let last = address.get_mut(written.saturating_sub(1)).unwrap();
        *last = if *last == b'1' { b'2' } else { b'1' };
        let mut decoded = AccountId32 { bytes: [MARKER; 32] };
        let mut prefix = 0xA5A5_u16;
        let text = address.get(..written).unwrap();
        assert_eq!(
            decode_from(text, &mut decoded, Some(NonNull::from(&mut prefix))),
            Status::InvalidArgument
        );
        assert_eq!((decoded.bytes, prefix), ([MARKER; 32], 0xA5A5));

        let alice = AccountId32 { bytes: ALICE };
        let mut short = [MARKER; 8];
        let mut required = 0;
        assert_eq!(encode_into(&alice, 42, &mut short, &mut required), Status::OutputTooSmall);
        assert_eq!((required, short), (48, [MARKER; 8]));

        let mut untouched = 7;
        assert_eq!(encode_into(&alice, 46, &mut address, &mut untouched), Status::InvalidArgument);
        assert_eq!(untouched, 7);
    }

    #[test]
    fn encode_rejects_overlap_and_keeps_the_outputs() {
        let mut storage = [MARKER; ss58::MAX_ADDRESS_BYTES];
        let [account_bytes @ .., _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _] =
            &mut storage;
        *account_bytes = ALICE;
        let before = storage;
        let whole = lent_mut(&mut storage);
        let account = NonNull::new(whole.ptr.cast::<AccountId32>());
        let mut written = usize::from(MARKER);
        // SAFETY: the account lies inside the address; the overlap is rejected before writes.
        let status_1 = unsafe {
            bittensor_metal_crypto_ss58_encode(
                account,
                42,
                whole,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(status_1, Status::OverlappingRanges);
        assert_eq!((storage, written), (before, usize::from(MARKER)));

        let alice = AccountId32 { bytes: ALICE };
        let mut address = [MARKER; ss58::MAX_ADDRESS_BYTES];
        let inside =
            NonNull::from(&mut address).cast::<u8>().map_addr(|addr| addr.saturating_add(1));
        // SAFETY: the length slot lies inside the address; the overlap is rejected before writes.
        let status_2 = unsafe {
            bittensor_metal_crypto_ss58_encode(
                Some(NonNull::from(&alice)),
                42,
                lent_mut(&mut address),
                Some(inside.cast()),
            )
        };
        assert_eq!(status_2, Status::OverlappingRanges);
        assert_eq!(address, [MARKER; ss58::MAX_ADDRESS_BYTES]);

        let mut lent_account = AccountId32 { bytes: ALICE };
        let in_account =
            NonNull::from(&mut lent_account).cast::<u8>().map_addr(|addr| addr.saturating_add(3));
        // SAFETY: the length slot lies inside the account; the overlap is rejected before writes.
        let status_3 = unsafe {
            bittensor_metal_crypto_ss58_encode(
                Some(NonNull::from(&lent_account)),
                42,
                lent_mut(&mut address),
                Some(in_account.cast()),
            )
        };
        assert_eq!(status_3, Status::OverlappingRanges);
        assert_eq!((lent_account.bytes, address), (ALICE, [MARKER; ss58::MAX_ADDRESS_BYTES]));
    }

    #[test]
    fn decode_rejects_overlap_and_keeps_the_outputs() {
        let mut account = AccountId32 { bytes: [MARKER; 32] };
        let prefix_in_account = NonNull::from(&mut account).cast::<u16>();
        // SAFETY: the prefix lies inside the account; the overlap is rejected before writes.
        let status_1 = unsafe {
            bittensor_metal_crypto_ss58_decode(
                lent(ALICE_ADDRESS),
                Some(NonNull::from(&mut account)),
                Some(prefix_in_account),
            )
        };
        assert_eq!(status_1, Status::OverlappingRanges);
        assert_eq!(account.bytes, [MARKER; 32]);

        let mut encoded = [MARKER; ss58::MAX_ADDRESS_BYTES];
        // reason: the 48 bytes of the address fit the 50 of the buffer.
        for (slot, byte) in encoded.iter_mut().zip(ALICE_ADDRESS) {
            *slot = *byte;
        }
        let before = encoded;
        let account_in_text = NonNull::from(&mut encoded).cast::<AccountId32>();
        let text =
            Slice { ptr: account_in_text.as_ptr().cast_const().cast(), len: ALICE_ADDRESS.len() };
        let mut prefix = 0xA5A5_u16;
        // SAFETY: the account lies inside the address; the overlap is rejected before writes.
        let status_2 = unsafe {
            bittensor_metal_crypto_ss58_decode(
                text,
                Some(account_in_text),
                Some(NonNull::from(&mut prefix)),
            )
        };
        assert_eq!(status_2, Status::OverlappingRanges);
        assert_eq!((encoded, prefix), (before, 0xA5A5));

        let prefix_in_text = account_in_text.cast::<u8>().map_addr(|addr| addr.saturating_add(2));
        // SAFETY: the prefix lies inside the address; the overlap is rejected before writes.
        let status_3 = unsafe {
            bittensor_metal_crypto_ss58_decode(
                text,
                Some(NonNull::from(&mut account)),
                Some(prefix_in_text.cast()),
            )
        };
        assert_eq!(status_3, Status::OverlappingRanges);
        assert_eq!((encoded, account.bytes), (before, [MARKER; 32]));
    }
}
