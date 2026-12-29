//! Universal laws for extrinsic signing schemes, Era mortality arithmetic, payload sizing,
//! extension sequences, and pure carrier accessors.

use bittensor_crypto::secp256k1::ecdsa;
use bittensor_crypto::{ed25519, sr25519};
use bittensor_runtime::encoding::SignedEncoding;
use bittensor_runtime::era::{self, Birth, BirthError, DecodeError, Era, MortalEra};
use bittensor_runtime::extensions::{IdentifiedExtension, IdentifiedExtensions};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::message::{self, Payload, SignedExtensions};
use bittensor_runtime::signed::in_place::Placed;
use bittensor_runtime::signed::{Address, AddressSigner, MultiSignature, Signer};

/// `SigningScheme` signature widths match the underlying crypto primitives and `MultiSignature`
/// adds one variant tag byte.
pub fn signing_scheme_signature_widths_match_primitives(scheme: SigningScheme) {
    let expected = match scheme {
        SigningScheme::Ed25519 => ed25519::SIGNATURE_BYTES,
        SigningScheme::Sr25519 => sr25519::SIGNATURE_BYTES,
        SigningScheme::Ecdsa => ecdsa::SIGNATURE_BYTES,
    };
    assert_eq!(scheme.signature_bytes(), expected);
    assert_eq!(scheme.multi_signature_bytes(), expected + 1);
}

/// `SignedEncoding::signature_tag` selects the tag matching each `SigningScheme`.
pub fn signed_encoding_signature_tag_selects_scheme_field(
    encoding: SignedEncoding,
    scheme: SigningScheme,
) {
    let expected = match scheme {
        SigningScheme::Ed25519 => encoding.ed25519,
        SigningScheme::Sr25519 => encoding.sr25519,
        SigningScheme::Ecdsa => encoding.ecdsa,
    };
    assert_eq!(encoding.signature_tag(scheme), expected);
}

/// `MortalEra::from_encoded` and `MortalEra::encoded` are exact bijections on `u16`, and
/// `Era::to_wire` encodes immortal as one zero byte and mortal as its two little-endian bytes.
pub fn era_encoded_bijection_and_wire_encoding(raw: u16, mortal: MortalEra, era: Era) {
    assert_eq!(MortalEra::from_encoded(raw).encoded(), raw);
    assert_eq!(MortalEra::from_encoded(mortal.encoded()), mortal);
    match era {
        Era::Immortal => assert_eq!(era.to_wire(), ([0, 0], 1)),
        Era::Mortal(inner) => assert_eq!(era.to_wire(), (inner.encoded().to_le_bytes(), 2)),
    }
}

/// `MortalEra::period`, `phase`, and `birth` agree with Substrate's bit layout and validity rule.
pub fn mortal_era_period_phase_and_birth_partition_all_words(mortal: MortalEra, current: u64) {
    let exponent = u32::from(mortal.encoded() & 0x0F) + 1;
    let expected_period = 1_u64 << exponent;
    let quantize_shift = exponent.saturating_sub(12);
    let expected_phase = u64::from(mortal.encoded() >> 4_u32) << quantize_shift;
    assert_eq!(mortal.period(), expected_period);
    assert_eq!(mortal.phase(), expected_phase);
    match mortal.birth(current) {
        Ok(anchored) => {
            assert!(expected_period >= 4);
            assert!(expected_phase < expected_period);
            assert_eq!(anchored.period, expected_period);
            assert_eq!(anchored.birth & (expected_period - 1), expected_phase);
            if current >= expected_phase {
                assert!(anchored.birth <= current);
                assert!(current - anchored.birth < expected_period);
            } else {
                assert_eq!(anchored.birth, expected_phase);
            }
        }
        Err(failure) => {
            assert_eq!(failure, BirthError::InvalidEra);
            assert!(expected_period < 4 || expected_phase >= expected_period);
        }
    }
}

/// `Era::birth` rejects immortal eras with `MissingPeriod` and delegates mortal eras to `MortalEra::birth`.
pub fn era_birth_delegates_mortal_and_rejects_immortal(era: Era, current: u64) {
    match era {
        Era::Immortal => assert_eq!(era.birth(current), Err(BirthError::MissingPeriod)),
        Era::Mortal(mortal) => assert_eq!(era.birth(current), mortal.birth(current)),
    }
}

/// `MortalEra::new`, `era::mortal_encode`, and `era::birth` always produce a valid mortal era
/// whose period clamps to `4..=65536` and round-trips through `era::decode`.
pub fn mortal_era_constructor_encode_birth_and_decode_agree(requested: u64, current: u64) {
    let mortal = MortalEra::new(requested, current);
    let period = mortal.period();
    let phase = mortal.phase();
    assert!((4..=65_536).contains(&period));
    assert!(period.is_power_of_two());
    assert!(phase < period);
    assert!(period >= requested.clamp(4, 65_536));
    let wire = era::mortal_encode(requested, current);
    assert_eq!(wire, mortal.encoded().to_le_bytes());
    assert_eq!(era::decode(&wire), Ok((Era::Mortal(mortal), 2)));
    let anchored: Birth = era::birth(requested, current);
    assert_eq!(mortal.birth(current), Ok(anchored));
    assert_eq!(anchored.period, period);
}

/// `era::decode` partitions empty/truncated inputs, immortal `0x00`, valid mortal words, and
/// invalid mortal words.
pub fn era_decode_partitions_all_prefixes(low: u8, high: u8) {
    assert_eq!(era::decode(&[]), Err(DecodeError::UnexpectedEnd));
    if low == 0 {
        assert_eq!(era::decode(&[low]), Ok((Era::Immortal, 1)));
        assert_eq!(era::decode(&[low, high]), Ok((Era::Immortal, 1)));
    } else {
        assert_eq!(era::decode(&[low]), Err(DecodeError::UnexpectedEnd));
        let candidate = MortalEra::from_encoded(u16::from_le_bytes([low, high]));
        match era::decode(&[low, high]) {
            Ok((era, consumed)) => {
                assert_eq!(era, Era::Mortal(candidate));
                assert_eq!(consumed, 2);
                assert!(candidate.period() >= 4 && candidate.phase() < candidate.period());
            }
            Err(failure) => {
                assert_eq!(failure, DecodeError::InvalidEra);
                assert!(candidate.period() < 4 || candidate.phase() >= candidate.period());
            }
        }
    }
}

/// `message::payload_len`, `message::is_direct`, `Payload::byte_len`, and
/// `Payload::unshortened_byte_len` enforce exact checked addition and payload bounds.
pub fn payload_sizing_and_direct_threshold_hold(
    call_len: usize,
    extension_len: usize,
    implicit_len: usize,
    payload: &Payload<'_>,
) {
    let expected_sum =
        call_len.checked_add(extension_len).and_then(|head| head.checked_add(implicit_len));
    assert_eq!(message::payload_len(call_len, extension_len, implicit_len), expected_sum);
    assert_eq!(message::is_direct(call_len), call_len <= extrinsic::MAX_SIGNING_MESSAGE_BYTES);
    let expected_payload =
        message::payload_len(payload.call.len(), payload.extension.len(), payload.implicit.len());
    assert_eq!(payload.byte_len(), expected_payload);
    match payload.unshortened_byte_len() {
        Some(total) => {
            assert_eq!(expected_payload, Some(total));
            assert!(total <= extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES);
        }
        None => {
            assert!(
                expected_payload
                    .is_none_or(|total| total > extrinsic::MAX_UNSHORTENED_PAYLOAD_BYTES)
            );
        }
    }
}

/// `SignedExtensions` accessors expose the validated extension and implicit slices and assemble
/// matching `Payload`s.
pub fn signed_extensions_accessors_preserve_slices<'bytes>(
    signed_extensions: &SignedExtensions<'bytes>,
    call: &'bytes [u8],
) {
    let assembled = signed_extensions.payload(call);
    assert_eq!(assembled.call.len(), call.len());
    assert_eq!(assembled.extension.len(), signed_extensions.extension().len());
    assert_eq!(assembled.implicit.len(), signed_extensions.implicit().len());
}

/// Slice `IdentifiedExtensions` reports exact length and bounds-checked indexed access.
pub fn slice_identified_extensions_bounds_access(items: &[IdentifiedExtension<'_>], index: usize) {
    assert_eq!(IdentifiedExtensions::count(items), items.len());
    match IdentifiedExtensions::at(items, index) {
        Some(item) => {
            assert!(index < items.len());
            assert_eq!(
                items.get(index).map(|entry| entry.identifier.len()),
                Some(item.identifier.len())
            );
        }
        None => assert!(index >= items.len()),
    }
}

/// `MultiSignature`, `Signer::as_address_signer`, and `Placed::apart` preserve bytes, schemes,
/// tags, and empty in-buffer ranges.
pub fn multi_signature_signer_and_placed_apart_preserve_fields(
    signature: MultiSignature<'_>,
    signer: &Signer<'_>,
    bytes: &[u8],
) {
    assert_eq!(signature.bytes().len(), signature.scheme().signature_bytes());
    let address_signer: AddressSigner<'_> = signer.as_address_signer();
    assert_eq!(address_signer.address_tag, signer.address_tag);
    assert_eq!(address_signer.signature_tag, signer.signature_tag);
    assert_eq!(address_signer.signature.scheme(), signer.signature.scheme());
    assert!(
        matches!(address_signer.address, Address::Id(account) if account[0] == signer.account_id[0])
    );
    let placed = Placed::apart(bytes);
    assert_eq!(placed.before.len(), bytes.len());
    assert_eq!(placed.within, 0..0);
    assert!(placed.after.is_empty());
}
