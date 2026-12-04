//! The call `SubtensorModule::release_own_coldkey_swap_destination_reservation`.

use scale::output::EncodeError;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::release_own_coldkey_swap_destination_reservation` in
/// its pallet.
pub const CALL_INDEX: u8 = 154;

/// The bytes of the encoded call: the pallet index and the call index.
pub const ENCODED_BYTES: usize = 2;

/// Writes the encoded call, which takes no argument, to the front of `output`, and returns the
/// rest of `output`.
pub fn encode_into(output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
    let (prefix_wire, rest) = output.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
    *prefix_wire = [PALLET_INDEX, CALL_INDEX];
    Ok(rest)
}
