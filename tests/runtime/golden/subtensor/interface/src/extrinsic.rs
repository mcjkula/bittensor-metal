//! The extrinsic decoder and raw-address encoder of this runtime.

use metadata::registry::TypeId;
use runtime::extrinsic::SigningScheme;
use runtime::extrinsic::cursor::static_decoder::{Extension, StaticDecoder};
use runtime::extrinsic::signed::{self, Address, AddressSigner, MultiSignature, PartsError};
/// The explicit extension types in signed extrinsic order.
const EXTENSIONS: &[Extension] = &[
    Extension { identifier: b"check_non_zero_sender", type_id: TypeId::new(419) },
    Extension { identifier: b"check_spec_version", type_id: TypeId::new(420) },
    Extension { identifier: b"check_tx_version", type_id: TypeId::new(421) },
    Extension { identifier: b"check_genesis", type_id: TypeId::new(422) },
    Extension { identifier: b"check_mortality", type_id: TypeId::new(423) },
    Extension { identifier: b"check_nonce", type_id: TypeId::new(425) },
    Extension { identifier: b"check_weight", type_id: TypeId::new(426) },
    Extension { identifier: b"charge_transaction_payment", type_id: TypeId::new(429) },
    Extension { identifier: b"sudo_transaction_extension", type_id: TypeId::new(430) },
    Extension { identifier: b"check_shielded_tx_validity", type_id: TypeId::new(431) },
    Extension { identifier: b"subtensor_transaction_extension", type_id: TypeId::new(432) },
    Extension { identifier: b"drand_priority", type_id: TypeId::new(433) },
    Extension { identifier: b"check_metadata_hash", type_id: TypeId::new(434) },
];

/// The tag of `MultiAddress::Raw` for this runtime.
const RAW_TAG: u8 = 2;

/// The tag of `MultiSignature::Ed25519` for this runtime.
const ED25519_SIGNATURE_TAG: u8 = 0;

/// The tag of `MultiSignature::Sr25519` for this runtime.
const SR25519_SIGNATURE_TAG: u8 = 1;

/// The tag of `MultiSignature::Ecdsa` for this runtime.
const ECDSA_SIGNATURE_TAG: u8 = 2;

/// The tag of `MultiAddress::Raw`, when the runtime's address type declares it.
pub const RAW_ADDRESS_TAG: Option<u8> = Some(RAW_TAG);
/// The admitted type and version data of the extrinsic.
pub const DECODER: StaticDecoder = StaticDecoder {
    versions: &[4, 5],
    extensions: EXTENSIONS,
    address: TypeId::new(164),
    signature: TypeId::new(372),
    call: TypeId::new(149),
    registry: &crate::wire_registry::REGISTRY,
};
/// Returns the encoded bytes of a signed extrinsic with a `MultiAddress::Raw` address.
///
/// # Errors
///
/// `None` when `raw_len` or the inner extrinsic length exceeds `u32::MAX`, or any sum overflows.
#[must_use]
pub fn raw_address_encoded_len(
    raw_len: usize,
    scheme: SigningScheme,
    extension_len: usize,
    call_len: usize,
) -> Option<usize> {
    signed::encoded_len_with_raw_address(raw_len, scheme, extension_len, call_len)
}

/// Writes a signed extrinsic with a `MultiAddress::Raw` address into `output`.
pub fn encode_raw_address_into(
    raw_address: &[u8],
    signature: MultiSignature<'_>,
    extension: &[u8],
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, PartsError> {
    let signature_tag = match signature.scheme() {
        SigningScheme::Ed25519 => ED25519_SIGNATURE_TAG,
        SigningScheme::Sr25519 => SR25519_SIGNATURE_TAG,
        SigningScheme::Ecdsa => ECDSA_SIGNATURE_TAG,
    };
    let signer = AddressSigner {
        address_tag: RAW_TAG,
        address: Address::Raw(raw_address),
        signature_tag,
        signature,
    };
    signed::write_address_parts(&signer, extension, call, output)
}
