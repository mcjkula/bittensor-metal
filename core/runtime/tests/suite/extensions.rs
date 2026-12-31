//! Transaction extensions are encoded by metadata identifier, with the order and the values the
//! metadata names, and signing encodings demand the byte arrays the metadata authenticates.

use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::value::WalkError;
use bittensor_runtime::extensions::{
    self, EncodeError, Encoded, IdentifiedExtension, IdentifiedExtensions,
};
use bittensor_runtime::message::{self, Payload, PayloadError, SignedExtensionsError};

use crate::fixture;

const SPEC_VERSION_BYTES: [u8; 4] = [0xAC, 0x01, 0, 0];
const TRANSACTION_VERSION_BYTES: [u8; 4] = [1, 0, 0, 0];
const HASH: [u8; 32] = [0; 32];
const MORTALITY: [u8; 2] = [0x26, 0];
const NONCE: [u8; 4] = [0xB6, 0xE0, 0x01, 0];
const ZERO: [u8; 1] = [0];

/// The pinned metadata with its last `CheckNonce` transaction extension identifier renamed
/// to `UnknownExt`.
fn renamed() -> Vec<u8> {
    let last = (0..subtensor_metadata::METADATA.len())
        .rev()
        .find(|&start| subtensor_metadata::METADATA[start..].starts_with(b"CheckNonce"));
    fixture::replaced_at(subtensor_metadata::METADATA, last.unwrap(), b"CheckNonce", b"UnknownExt")
}

/// A value of the extension `identifier`.
const fn value(
    identifier: &'static [u8],
    extension: &'static [u8],
    implicit: &'static [u8],
) -> IdentifiedExtension<'static> {
    IdentifiedExtension { identifier, extension, implicit }
}

/// A value of each extension of the renamed metadata, out of its order.
fn values() -> [IdentifiedExtension<'static>; 14] {
    [
        value(b"CheckMetadataHash", &ZERO, &ZERO),
        value(b"CheckPqBinding", &[], &[]),
        value(b"DrandPriority", &[], &[]),
        value(b"SubtensorTransactionExtension", &[], &[]),
        value(b"CheckShieldedTxValidity", &[], &[]),
        value(b"SudoTransactionExtension", &[], &[]),
        value(b"ChargeTransactionPayment", &ZERO, &[]),
        value(b"CheckWeight", &[], &[]),
        value(b"UnknownExt", &NONCE, &[]),
        value(b"CheckMortality", &MORTALITY, &HASH),
        value(b"CheckGenesis", &[], &HASH),
        value(b"CheckTxVersion", &[], &TRANSACTION_VERSION_BYTES),
        value(b"CheckSpecVersion", &[], &SPEC_VERSION_BYTES),
        value(b"CheckNonZeroSender", &[], &[]),
    ]
}

#[test]
fn transaction_extensions_follow_the_metadata_not_their_names() {
    let encoded = renamed();
    let mut space = fixture::workspace(&encoded);
    let metadata = fixture::open(&encoded, &mut space);
    let values = values();
    let mut extension_output = [0xA5_u8; 8];
    let mut implicit_output = [0xA5_u8; 73];
    assert_eq!(
        extensions::encode(&metadata, &values[..], &mut extension_output, &mut implicit_output),
        Ok(Encoded { extension: 8, implicit: 73 })
    );
    assert_eq!(extension_output, [0x26, 0, 0xB6, 0xE0, 1, 0, 0, 0]);
    let expected_implicit: [&[u8]; 4] =
        [&SPEC_VERSION_BYTES, &TRANSACTION_VERSION_BYTES, &HASH, &[0; 33]];
    assert_eq!(implicit_output[..], expected_implicit.concat());

    rejected(&metadata, &values[..13], &EncodeError::UnknownTransactionExtension);
    let mut duplicate = values;
    duplicate[0].identifier = duplicate[1].identifier;
    rejected(&metadata, &duplicate, &EncodeError::UnknownTransactionExtension);
    let mut unknown = values;
    unknown[0].identifier = b"NotDeclared";
    rejected(&metadata, &unknown, &EncodeError::UnknownTransactionExtension);
    let mut malformed = values;
    malformed[7].extension = &[0xFF];
    rejected(&metadata, &malformed, &EncodeError::InvalidValue(WalkError::Malformed));

    let mut short_extension = [0xA5_u8; 7];
    let mut short_implicit = [0xA5_u8; 72];
    assert_eq!(
        extensions::encode(&metadata, &values[..], &mut short_extension, &mut short_implicit),
        Err(EncodeError::OutputTooSmall(Encoded { extension: 8, implicit: 73 }))
    );
    assert_eq!(short_extension, [0xA5; 7]);
    assert_eq!(short_implicit, [0xA5; 72]);
    let mut wide = [0xA5_u8; 100];
    assert_eq!(
        extensions::encode(&metadata, &values[..], &mut wide, &mut implicit_output),
        Ok(Encoded { extension: 8, implicit: 73 })
    );
    assert_eq!(wide[..8], extension_output);
    assert!(wide[8..].iter().all(|byte| *byte == 0xA5));
}

/// Asserts that `values` fail with `expected` and leave both outputs untouched.
fn rejected(metadata: &Metadata<'_>, values: &[IdentifiedExtension<'_>], expected: &EncodeError) {
    let mut extension_output = [0xA5_u8; 8];
    let mut implicit_output = [0xA5_u8; 73];
    assert_eq!(
        extensions::encode(metadata, values, &mut extension_output, &mut implicit_output),
        Err(*expected)
    );
    assert_eq!(extension_output, [0xA5; 8]);
    assert_eq!(implicit_output, [0xA5; 73]);
}

#[test]
fn signed_data_reports_its_exact_version_mismatch() {
    let mut space = fixture::workspace(subtensor_metadata::METADATA);
    let metadata = fixture::open(subtensor_metadata::METADATA, &mut space);
    let call = [0, 0, 12, 1, 2, 3];
    let extension = [0x26, 0x00, 0xB6, 0xE0, 0x01, 0, 0, 0];
    let versions: [&[u8]; 3] = [
        &subtensor_metadata::SPEC_VERSION.to_le_bytes(),
        &subtensor_metadata::TRANSACTION_VERSION.to_le_bytes(),
        &[0; 65],
    ];
    let mut implicit = <[u8; 73]>::try_from(versions.concat()).unwrap();
    let mut output = [0xA5_u8; 128];
    let payload = Payload { call: &call, extension: &extension, implicit: &implicit };
    assert_eq!(message::write_payload(&metadata, &payload, &mut output), Ok(87));
    for (offset, expected) in [
        (0, SignedExtensionsError::SpecVersionMismatch),
        (4, SignedExtensionsError::TransactionVersionMismatch),
    ] {
        implicit[offset] ^= 1;
        output = [0xA5; 128];
        let changed = Payload { call: &call, extension: &extension, implicit: &implicit };
        assert_eq!(
            message::write_payload(&metadata, &changed, &mut output),
            Err(PayloadError::InvalidSignedExtensions(expected))
        );
        assert_eq!(output, [0xA5; 128]);
        implicit[offset] ^= 1;
    }
}

/// Custom `IdentifiedExtensions` that keeps returning `Some` past its reported `count()`.
struct UnboundedAt<'bytes> {
    items: &'bytes [IdentifiedExtension<'bytes>],
    reported_count: usize,
}

impl<'bytes> IdentifiedExtensions<'bytes> for UnboundedAt<'bytes> {
    fn count(&self) -> usize {
        self.reported_count
    }

    fn at(&self, index: usize) -> Option<IdentifiedExtension<'bytes>> {
        match self.items.get(index) {
            Some(item) => Some(*item),
            None => self.items.last().copied(),
        }
    }
}

#[test]
fn identified_extensions_stop_at_count_even_when_at_returns_some_past_count() {
    let encoded = renamed();
    let mut space = fixture::workspace(&encoded);
    let metadata = fixture::open(&encoded, &mut space);
    let all = values();

    let mut extension_output = [0xA5_u8; 8];
    let mut implicit_output = [0xA5_u8; 73];
    let exact = UnboundedAt { items: &all, reported_count: all.len() };
    assert_eq!(
        extensions::encode(&metadata, &exact, &mut extension_output, &mut implicit_output),
        Ok(Encoded { extension: 8, implicit: 73 })
    );
    assert_eq!(extension_output, [0x26, 0, 0xB6, 0xE0, 1, 0, 0, 0]);

    let truncated = UnboundedAt { items: &all, reported_count: all.len() - 1 };
    let mut untouched_ext = [0xA5_u8; 8];
    let mut untouched_imp = [0xA5_u8; 73];
    assert_eq!(
        extensions::encode(&metadata, &truncated, &mut untouched_ext, &mut untouched_imp),
        Err(EncodeError::UnknownTransactionExtension)
    );
    assert_eq!(untouched_ext, [0xA5; 8]);
    assert_eq!(untouched_imp, [0xA5; 73]);
}
