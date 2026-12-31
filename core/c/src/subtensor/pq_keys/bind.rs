//! Native & H160 `pallet-pq-keys` binding payload and EIP-191 message encoding exports.

use core::ptr::NonNull;

use bittensor_subtensor::pq_keys::{self, BufferError, KeyAlg, KeyCommitment, PqScheme};

use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::H256;
use crate::evm::H160;
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;
use crate::{admission, subtensor};

/// Writes the native account PQ binding payload `(genesis, account, domain)` into `output`.
///
/// # Safety
///
/// `genesis` and `account`, when not null, are readable; `output` describes writable bytes;
/// `output_written`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_bind_payload_encode(
    scheme: u8,
    genesis: Option<NonNull<H256>>,
    account: Option<NonNull<AccountId32>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { payload_encode(scheme, genesis, account, output, output_written) })
}

/// Writes the 74-byte H160 PQ binding payload `SCALE((genesis, address, H160_BIND_DOMAIN))`.
///
/// # Safety
///
/// `genesis` and `address`, when not null, are readable; `output_payload`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_h160_bind_pq_payload_encode(
    genesis: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    output_payload: Option<NonNull<[u8; pq_keys::H160_BIND_PQ_PAYLOAD_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { h160_bind_pq_payload_encode(genesis, address, output_payload) })
}

/// Writes the 243-byte EIP-191 `personal_sign` statement for H160 ML-DSA-65 binding.
///
/// # Safety
///
/// `genesis` and `address`, when not null, are readable; `public_key` lends readable bytes;
/// `output_message`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_h160_bind_message_encode(
    genesis: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    public_key: Slice,
    output_message: Option<NonNull<[u8; pq_keys::H160_BIND_MESSAGE_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        h160_bind_message_encode(genesis, address, public_key, output_message)
    })
}

/// Writes the EIP-191 `personal_sign` statement for H160 commitment binding into `output`.
///
/// # Safety
///
/// `genesis`, `address`, and `commitment`, when not null, are readable; `output` describes
/// writable bytes; `output_written`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_h160_commitment_bind_message_encode(
    genesis: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    commitment: Option<NonNull<subtensor::pq_keys::CKeyCommitment>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        h160_commitment_bind_message_encode(genesis, address, commitment, output, output_written)
    })
}

/// [`bt_subtensor_pq_keys_bind_payload_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_bind_payload_encode`].
unsafe fn payload_encode(
    scheme: u8,
    genesis: Option<NonNull<H256>>,
    account: Option<NonNull<AccountId32>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let scheme = PqScheme::parse_scale_index(scheme).ok_or(Status::InvalidArgument)?;
    let genesis = admission::admitted(genesis)?;
    let account = admission::admitted(account)?;
    let output_written = admission::admitted_struct(output_written)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [Extent::pointee(Some(genesis)), Extent::pointee(Some(account))],
    )?;
    // SAFETY: admitted and separated from outputs; alignment is 1.
    let H256 { bytes: genesis_bytes } = unsafe { genesis.as_ref() };
    // SAFETY: admitted and separated from outputs; alignment is 1.
    let AccountId32 { bytes: account_bytes } = unsafe { account.as_ref() };
    let mut staging = [0_u8; pq_keys::BIND_PQ_PAYLOAD_MAX_BYTES];
    let required = pq_keys::bind_pq_payload(scheme, genesis_bytes, account_bytes, &mut staging)
        .map_err(|failure| match failure {
            BufferError::BufferTooShort { required: _ } => Status::OutputTooSmall,
            BufferError::LengthOverflow => Status::InvalidArgument,
        })?;
    let Some(bytes) = staging.get(..required) else { return Err(Status::InvalidArgument) };
    // SAFETY: `output` and `output_written` are admitted and separated from every input.
    unsafe { subtensor::pq_keys::write_checked(output, output_written, bytes, separated) }
}

/// [`bt_subtensor_pq_keys_h160_bind_pq_payload_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_h160_bind_pq_payload_encode`].
unsafe fn h160_bind_pq_payload_encode(
    genesis: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    output_payload: Option<NonNull<[u8; pq_keys::H160_BIND_PQ_PAYLOAD_BYTES]>>,
) -> Result<(), Status> {
    let genesis = admission::admitted(genesis)?;
    let address = admission::admitted(address)?;
    let output_payload = admission::admitted(output_payload)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_payload))],
        [Extent::pointee(Some(genesis)), Extent::pointee(Some(address))],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let H256 { bytes: genesis_bytes } = unsafe { genesis.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let H160 { bytes: address_bytes } = unsafe { address.as_ref() };
    let encoded = pq_keys::h160_bind_pq_payload(genesis_bytes, address_bytes);
    // SAFETY: `output_payload` is admitted and separated from inputs.
    unsafe { admission::put(output_payload, encoded) };
    Ok(())
}

/// [`bt_subtensor_pq_keys_h160_bind_message_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_h160_bind_message_encode`].
unsafe fn h160_bind_message_encode(
    genesis: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    public_key: Slice,
    output_message: Option<NonNull<[u8; pq_keys::H160_BIND_MESSAGE_BYTES]>>,
) -> Result<(), Status> {
    let genesis = admission::admitted(genesis)?;
    let address = admission::admitted(address)?;
    let output_message = admission::admitted(output_message)?;
    // SAFETY: the caller lends `public_key` readable for the call.
    let public_bytes = unsafe { admission::input(public_key) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_message))],
        [Extent::pointee(Some(genesis)), Extent::pointee(Some(address)), public_key.extent()],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let H256 { bytes: genesis_bytes } = unsafe { genesis.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let H160 { bytes: address_bytes } = unsafe { address.as_ref() };
    let mut encoded = [0_u8; pq_keys::H160_BIND_MESSAGE_BYTES];
    pq_keys::h160_bind_message(genesis_bytes, address_bytes, public_bytes, &mut encoded);
    // SAFETY: `output_message` is admitted and separated from inputs.
    unsafe { admission::put(output_message, encoded) };
    Ok(())
}

/// [`bt_subtensor_pq_keys_h160_commitment_bind_message_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_h160_commitment_bind_message_encode`].
unsafe fn h160_commitment_bind_message_encode(
    genesis: Option<NonNull<H256>>,
    address: Option<NonNull<H160>>,
    commitment: Option<NonNull<subtensor::pq_keys::CKeyCommitment>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let genesis = admission::admitted(genesis)?;
    let address = admission::admitted(address)?;
    let commitment = admission::admitted(commitment)?;
    let output_written = admission::admitted_struct(output_written)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(genesis)),
            Extent::pointee(Some(address)),
            Extent::pointee(Some(commitment)),
        ],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let H256 { bytes: genesis_bytes } = unsafe { genesis.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let H160 { bytes: address_bytes } = unsafe { address.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let raw_commitment = unsafe { commitment.as_ref() };
    let alg = KeyAlg::parse_scale_index(raw_commitment.alg).ok_or(Status::InvalidArgument)?;
    let parsed = KeyCommitment { alg, hash: raw_commitment.hash.bytes };
    let mut staging = [0_u8; pq_keys::H160_COMMITMENT_BIND_MAX_BYTES];
    let required =
        pq_keys::h160_commitment_bind_message(genesis_bytes, address_bytes, &parsed, &mut staging)
            .map_err(|failure| match failure {
                BufferError::BufferTooShort { required: _ } => Status::OutputTooSmall,
                BufferError::LengthOverflow => Status::InvalidArgument,
            })?;
    let Some(bytes) = staging.get(..required) else { return Err(Status::InvalidArgument) };
    // SAFETY: `output` and `output_written` are admitted and separated from every input.
    unsafe { subtensor::pq_keys::write_checked(output, output_written, bytes, separated) }
}
