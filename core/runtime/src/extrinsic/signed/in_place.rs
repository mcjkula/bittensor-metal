//! A signed extrinsic written over the bytes it is made of: the output may hold the call and the
//! extension values the extrinsic copies.
//!
//! Each part the output may hold is given as the bytes before the output, the range inside it and
//! the bytes after it. The call moves to the end of the extrinsic first, as a memory move; the
//! extension values move through a staging buffer when the extrinsic's bytes cover them.

use core::ops::Range;
use core::slice;

use scale::compact;

use crate::extrinsic;
use crate::extrinsic::signed::{self, AddressSigner, Lengths, Signer};

/// Bytes that may lie partly inside an output: those before it, the range of the output that
/// holds the middle, and those after it, in that order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed<'bytes> {
    /// The bytes that lie before the output.
    pub before: &'bytes [u8],
    /// The range of the output that holds the bytes after `before`.
    pub within: Range<usize>,
    /// The bytes that lie after the output.
    pub after: &'bytes [u8],
}

/// Reasons a signed extrinsic is not written in place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InPlaceError {
    /// The output is shorter than the extrinsic.
    OutputTooSmall {
        /// Bytes of the extrinsic.
        required: usize,
    },
    /// A part's range lies outside the output.
    OutsideOutput,
    /// The staging buffer is not as long as the extension values.
    StagingMismatch,
    /// The extrinsic's length overflows, or exceeds `u32::MAX`.
    TooLarge,
}

impl Placed<'_> {
    /// Bytes that lie wholly outside the output.
    #[must_use]
    pub const fn apart(bytes: &[u8]) -> Placed<'_> {
        Placed { before: bytes, within: 0..0, after: &[] }
    }

    /// Returns the number of bytes, or `None` when it overflows.
    fn byte_len(&self) -> Option<usize> {
        let inside = self.within.end.checked_sub(self.within.start)?;
        self.before.len().checked_add(inside)?.checked_add(self.after.len())
    }

    /// Copies the bytes to `output` from `start`, moving the part inside the output first, so
    /// that the result is the one of a single memory move.
    fn place(&self, start: usize, output: &mut [u8]) -> Result<(), InPlaceError> {
        let inside_start =
            start.checked_add(self.before.len()).ok_or(InPlaceError::OutsideOutput)?;
        move_within(self.within.clone(), inside_start, output)?;
        let inside = self.within.end.saturating_sub(self.within.start);
        let after_start = inside_start.checked_add(inside).ok_or(InPlaceError::OutsideOutput)?;
        copy_into(start, self.before, output)?;
        copy_into(after_start, self.after, output)
    }

    /// Copies the bytes to `staging`, which is as long as they are.
    fn gather(&self, output: &[u8], staging: &mut [u8]) -> Result<(), InPlaceError> {
        let inside = output.get(self.within.clone()).ok_or(InPlaceError::OutsideOutput)?;
        match extrinsic::concatenate(&[self.before, inside, self.after], staging) {
            Some(_) => Ok(()),
            None => Err(InPlaceError::StagingMismatch),
        }
    }

    /// Returns whether `within` lies inside an output of `output_len` bytes.
    const fn within_output(&self, output_len: usize) -> bool {
        self.within.start <= self.within.end && self.within.end <= output_len
    }

    /// Returns whether the bytes lie partly in the first `len` bytes of the output.
    const fn covered_by(&self, len: usize) -> bool {
        self.within.start < self.within.end && self.within.start < len
    }
}

/// Writes the signed extrinsic of `signer` with the extension values `extension` and the call
/// `call` to `output`, which may hold either of them, and returns its length.
///
/// When the extrinsic's bytes cover the extension values, they are first copied to `staging`,
/// which is as long as they are.
pub fn write_constructed(
    signer: &Signer<'_>,
    extension: &Placed<'_>,
    call: &Placed<'_>,
    staging: &mut [u8],
    output: &mut [u8],
) -> Result<usize, InPlaceError> {
    write_constructed_address(&signer.as_address_signer(), extension, call, staging, output)
}

/// Writes the signed extrinsic of `signer` to `output`, which may hold its extension or call,
/// and returns its length.
///
/// Supports both `MultiAddress::Id` and `MultiAddress::Raw`. When the extrinsic's bytes cover
/// the extension values, they are first copied to `staging`, which is as long as they are.
pub fn write_constructed_address(
    signer: &AddressSigner<'_>,
    extension: &Placed<'_>,
    call: &Placed<'_>,
    staging: &mut [u8],
    output: &mut [u8],
) -> Result<usize, InPlaceError> {
    let extension_len = extension.byte_len().ok_or(InPlaceError::TooLarge)?;
    if staging.len() != extension_len {
        return Err(InPlaceError::StagingMismatch);
    }
    let call_len = call.byte_len().ok_or(InPlaceError::TooLarge)?;
    let address_len = signer.address.encoded_len().ok_or(InPlaceError::TooLarge)?;
    let lengths = Lengths::signed_with_address(
        address_len,
        signer.signature.scheme(),
        extension_len,
        call_len,
    )
    .ok_or(InPlaceError::TooLarge)?;
    let total = lengths.output();
    if output.len() < total {
        return Err(InPlaceError::OutputTooSmall { required: total });
    }
    if !extension.within_output(output.len()) || !call.within_output(output.len()) {
        return Err(InPlaceError::OutsideOutput);
    }
    let mut compact_prefix = [0_u8; signed::MAX_COMPACT_U32_BYTES];
    let (address_prefix, address_bytes) =
        signed::address_parts(signer.address, &mut compact_prefix).ok_or(InPlaceError::TooLarge)?;
    let staged = extension.covered_by(total);
    if staged {
        extension.gather(output, staging)?;
    }
    let call_start = total.checked_sub(call_len).ok_or(InPlaceError::OutsideOutput)?;
    call.place(call_start, output)?;
    let Ok(prefix_len) = compact::encode_into(u128::from(lengths.inner()), output) else {
        return Err(InPlaceError::OutsideOutput);
    };
    let rest = output.get_mut(prefix_len..).ok_or(InPlaceError::OutsideOutput)?;
    let header = [
        slice::from_ref(&signed::SIGNED_VERSION_BYTE),
        slice::from_ref(&signer.address_tag),
        address_prefix,
        address_bytes,
        slice::from_ref(&signer.signature_tag),
        signer.signature.bytes(),
    ];
    let header_len = extrinsic::concatenate(&header, rest).ok_or(InPlaceError::OutsideOutput)?;
    let extension_start = prefix_len.checked_add(header_len).ok_or(InPlaceError::OutsideOutput)?;
    if staged {
        copy_into(extension_start, staging, output)?;
    } else {
        extension.place(extension_start, output)?;
    }
    Ok(total)
}

/// Moves the bytes of `source` in `output` to `start`, as a memory move: bytes of the source
/// that the destination does not cover keep their values.
fn move_within(source: Range<usize>, start: usize, output: &mut [u8]) -> Result<(), InPlaceError> {
    let count = source.end.checked_sub(source.start).ok_or(InPlaceError::OutsideOutput)?;
    let end = start.checked_add(count).ok_or(InPlaceError::OutsideOutput)?;
    if source.end > output.len() || end > output.len() {
        return Err(InPlaceError::OutsideOutput);
    }
    if count == 0 || start == source.start {
        return Ok(());
    }
    if end <= source.start {
        if let Some((left, right)) = output.split_at_mut_checked(source.start)
            && let (Some(destination), Some(source_bytes)) =
                (left.get_mut(start..end), right.get(..count))
        {
            // reason: `destination` and `source_bytes` are disjoint slices of exact length `count`.
            for (slot, &byte) in destination.iter_mut().zip(source_bytes) {
                *slot = byte;
            }
        }
        return Ok(());
    }
    if source.end <= start {
        if let Some((left, right)) = output.split_at_mut_checked(start)
            && let (Some(source_bytes), Some(destination)) =
                (left.get(source), right.get_mut(..count))
        {
            // reason: `destination` and `source_bytes` are disjoint slices of exact length `count`.
            for (slot, &byte) in destination.iter_mut().zip(source_bytes) {
                *slot = byte;
            }
        }
        return Ok(());
    }
    if start < source.start {
        for offset in 0..count {
            move_byte(source.start.wrapping_add(offset), start.wrapping_add(offset), output);
        }
    } else {
        for offset in (0..count).rev() {
            move_byte(source.start.wrapping_add(offset), start.wrapping_add(offset), output);
        }
    }
    Ok(())
}

/// Copies one byte within `output` from `from` to `to`.
fn move_byte(from: usize, to: usize, output: &mut [u8]) {
    let Some(&byte) = output.get(from) else { return };
    if let Some(slot) = output.get_mut(to) {
        *slot = byte;
    }
}

/// Copies `bytes` to `output` from `start`.
fn copy_into(start: usize, bytes: &[u8], output: &mut [u8]) -> Result<(), InPlaceError> {
    let rest = output.get_mut(start..).ok_or(InPlaceError::OutsideOutput)?;
    match extrinsic::concatenate(&[bytes], rest) {
        Some(_) => Ok(()),
        None => Err(InPlaceError::OutsideOutput),
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use crypto::ss58;

    use super::*;
    use crate::extrinsic::signed::{self, MultiSignature};

    /// Bytes of the example extension values.
    const EXTENSION: [u8; 5] = [0xE1, 0xE2, 0xE3, 0xE4, 0xE5];

    /// Bytes of the example call.
    const CALL: [u8; 6] = [0xC1, 0xC2, 0xC3, 0xC4, 0xC5, 0xC6];

    /// The example signer.
    fn signer<'bytes>(
        account: &'bytes [u8; ss58::ACCOUNT_ID_BYTES],
        signature: &'bytes [u8; 64],
    ) -> Signer<'bytes> {
        Signer {
            address_tag: 0,
            account_id: account,
            signature_tag: 1,
            signature: MultiSignature::Sr25519(signature),
        }
    }

    /// The extrinsic written from separate parts.
    fn expected(signer: &Signer<'_>) -> Vec<u8> {
        let mut output = alloc::vec![0_u8; 256];
        let written = signed::write_parts(signer, &EXTENSION, &CALL, &mut output).unwrap();
        output.truncate(written);
        output
    }

    /// The pieces of `bytes` written at `offset` into an output of `len` bytes, which starts at
    /// `output_offset` of one buffer: before, inside and after the output.
    fn pieces(bytes: &[u8], offset: isize, len: usize) -> (Vec<u8>, Range<usize>, Vec<u8>) {
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut first = None;
        let mut last = 0;
        for (index, &byte) in bytes.iter().enumerate() {
            let position = offset.checked_add(isize::try_from(index).unwrap()).unwrap();
            if position < 0 {
                before.push(byte);
            } else if usize::try_from(position).unwrap() >= len {
                after.push(byte);
            } else {
                let at = usize::try_from(position).unwrap();
                let _: &mut usize = first.get_or_insert(at);
                last = at.checked_add(1).unwrap();
            }
        }
        (before, first.unwrap_or(0)..last.max(first.unwrap_or(0)), after)
    }

    #[test]
    fn separate_parts_write_the_extrinsic_of_write_parts() {
        let account = [7_u8; ss58::ACCOUNT_ID_BYTES];
        let signature = [9_u8; 64];
        let signer = signer(&account, &signature);
        let want = expected(&signer);
        let mut output = alloc::vec![0xA5_u8; want.len() + 3];
        let mut staging = [0_u8; EXTENSION.len()];
        let written = write_constructed(
            &signer,
            &Placed::apart(&EXTENSION),
            &Placed::apart(&CALL),
            &mut staging,
            &mut output,
        )
        .unwrap();
        assert_eq!(&output[..written], &want[..]);
        assert_eq!(&output[written..], &[0xA5; 3]);
        assert_eq!(staging, [0; EXTENSION.len()], "parts outside the output are not staged");
    }

    #[test]
    fn a_call_or_extension_at_every_shift_writes_the_same_extrinsic() {
        let account = [7_u8; ss58::ACCOUNT_ID_BYTES];
        let signature = [9_u8; 64];
        let signer = signer(&account, &signature);
        let want = expected(&signer);
        let len = want.len();
        let span = isize::try_from(len).unwrap();
        for shift in -span..=span {
            for moved_call in [true, false] {
                let mut output = alloc::vec![0xA5_u8; len];
                let (before, within, after) =
                    pieces(if moved_call { &CALL } else { &EXTENSION }, shift, len);
                let source = if moved_call { &CALL[..] } else { &EXTENSION[..] };
                let inside = &source[before.len()..][..within.len()];
                // reason: `inside` is cut to the length of `within`.
                for (slot, &byte) in output[within.clone()].iter_mut().zip(inside) {
                    *slot = byte;
                }
                let placed = Placed { before: &before, within: within.clone(), after: &after };
                let mut staging = [0_u8; EXTENSION.len()];
                let (extension, call) = if moved_call {
                    (Placed::apart(&EXTENSION), placed)
                } else {
                    (placed, Placed::apart(&CALL))
                };
                let written =
                    write_constructed(&signer, &extension, &call, &mut staging, &mut output);
                assert_eq!(written, Ok(len), "shift {shift}");
                assert_eq!(output, want, "shift {shift}, call {moved_call}");
                let staged = !moved_call && within.start < within.end;
                assert_eq!(staging == EXTENSION, staged, "shift {shift}");
            }
        }
    }

    #[test]
    fn a_short_output_reports_the_length_and_keeps_every_byte() {
        let account = [7_u8; ss58::ACCOUNT_ID_BYTES];
        let signature = [9_u8; 64];
        let signer = signer(&account, &signature);
        let want = expected(&signer);
        let mut output = alloc::vec![0xA5_u8; want.len() - 1];
        let mut staging = [0_u8; EXTENSION.len()];
        let found = write_constructed(
            &signer,
            &Placed::apart(&EXTENSION),
            &Placed::apart(&CALL),
            &mut staging,
            &mut output,
        );
        assert_eq!(found, Err(InPlaceError::OutputTooSmall { required: want.len() }));
        assert!(output.iter().all(|&byte| byte == 0xA5));
    }

    #[test]
    fn a_staging_buffer_of_another_length_is_refused() {
        let account = [7_u8; ss58::ACCOUNT_ID_BYTES];
        let signature = [9_u8; 64];
        let signer = signer(&account, &signature);
        let mut output = [0xA5_u8; 160];
        let mut staging = [0_u8; EXTENSION.len() + 1];
        let found = write_constructed(
            &signer,
            &Placed::apart(&EXTENSION),
            &Placed::apart(&CALL),
            &mut staging,
            &mut output,
        );
        assert_eq!(found, Err(InPlaceError::StagingMismatch));
        assert_eq!(output, [0xA5; 160]);
    }

    #[test]
    fn a_range_outside_the_output_is_refused() {
        let account = [7_u8; ss58::ACCOUNT_ID_BYTES];
        let signature = [9_u8; 64];
        let signer = signer(&account, &signature);
        let mut output = [0xA5_u8; 160];
        let mut staging = [0_u8; EXTENSION.len()];
        let call = Placed { before: &[], within: 158..164, after: &[] };
        let found = write_constructed(
            &signer,
            &Placed::apart(&EXTENSION),
            &call,
            &mut staging,
            &mut output,
        );
        assert_eq!(found, Err(InPlaceError::OutsideOutput));
    }

    #[test]
    fn an_empty_part_inside_the_output_is_never_staged() {
        let account = [7_u8; ss58::ACCOUNT_ID_BYTES];
        let signature = [9_u8; 64];
        let signer = signer(&account, &signature);
        let mut output = [0xA5_u8; 160];
        let extension = Placed { before: &[], within: 3..3, after: &[] };
        let found =
            write_constructed(&signer, &extension, &Placed::apart(&CALL), &mut [], &mut output);
        let mut want = [0_u8; 160];
        let len = signed::write_parts(&signer, &[], &CALL, &mut want).unwrap();
        assert_eq!(found, Ok(len));
        assert_eq!(output[..len], want[..len]);
    }

    #[test]
    fn outside_output_failures_leave_output_and_staging_untouched() {
        let account = [7_u8; ss58::ACCOUNT_ID_BYTES];
        let signature = [9_u8; 64];
        let signer = signer(&account, &signature);

        // Case 1: extension is covered (would be staged) while call lies outside output.
        let mut output = [0xA5_u8; 160];
        let mut staging = [0x5A_u8; EXTENSION.len()];
        let covered_extension = Placed { before: &[], within: 0..EXTENSION.len(), after: &[] };
        let bad_call = Placed { before: &[], within: 158..164, after: &[] };
        assert_eq!(
            write_constructed(&signer, &covered_extension, &bad_call, &mut staging, &mut output),
            Err(InPlaceError::OutsideOutput)
        );
        assert_eq!(output, [0xA5; 160]);
        assert_eq!(staging, [0x5A; EXTENSION.len()]);

        // Case 2: extension is uncovered and lies outside output while call is valid.
        let mut second_output = [0xA5_u8; 160];
        let mut second_staging = [0x5A_u8; EXTENSION.len()];
        let bad_extension = Placed { before: &[], within: 158..163, after: &[] };
        let valid_call = Placed { before: &[], within: 0..CALL.len(), after: &[] };
        assert_eq!(
            write_constructed(
                &signer,
                &bad_extension,
                &valid_call,
                &mut second_staging,
                &mut second_output,
            ),
            Err(InPlaceError::OutsideOutput)
        );
        assert_eq!(second_output, [0xA5; 160]);
        assert_eq!(second_staging, [0x5A; EXTENSION.len()]);
    }
}
