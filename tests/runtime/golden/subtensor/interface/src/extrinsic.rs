//! Bare and signed extrinsic encoders, zeroizing signers, and static-dispatch cursor.

use bittensor_crypto::ed25519;
use bittensor_crypto::hash::{self, blake2b::Blake2b};
use bittensor_crypto::secp256k1::{self, ecdsa};
use bittensor_crypto::sr25519;
use bittensor_crypto::ss58;
use bittensor_metadata::depth::Depth;
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::message;
use bittensor_runtime::sign;
use bittensor_runtime::signed::{self, Address, AddressSigner, MultiSignature};
use bittensor_scale::{compact, sequence};
use zeroize::Zeroizing;

use crate::codec::Sink;
use crate::error::{DecodeError, EncodeError, SignError};

const VERSION_MASK: u8 = 0x3F;
const KIND_MASK: u8 = 0xC0;
const BARE: u8 = 0x00;
const GENERAL: u8 = 0x40;
const SIGNED: u8 = 0x80;
const SIGNED_VERSION: u8 = 4;
const VERSION_5: u8 = 5;
const GENERAL_EXT_VERSION: u8 = 0;
const SUPPORTED_VERSIONS: &[u8] = &[0x04, 0x05];
const EXTENSION_COUNT: usize = 14;
const ADDRESS_TAG: u8 = 0;
const RAW_ADDRESS_TAG: u8 = 2;
const SIG_TAGS: [u8; 3] = [0, 1, 2];

/// Encodes a bare (unsigned) extrinsic carrying `call` into `out`.
pub fn encode_bare(
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let version = if SUPPORTED_VERSIONS.contains(&SIGNED_VERSION) {
        SIGNED_VERSION
    } else if SUPPORTED_VERSIONS.contains(&VERSION_5) {
        VERSION_5
    } else {
        return Err(EncodeError::InvalidValue);
    };
    let call_len = crate::codec::measure(|sink| {
        crate::codec::encode::encode_type_162(call, Depth::ROOT, sink)
    })?;
    let inner_len = 1_usize.checked_add(call_len).ok_or(EncodeError::LengthOverflow)?;
    let inner_u32 = u32::try_from(inner_len).map_err(|_| EncodeError::LengthOverflow)?;
    let required = compact::byte_len(u128::from(inner_u32))
        .checked_add(inner_len)
        .ok_or(EncodeError::LengthOverflow)?;
    let target = out.get_mut(..required).ok_or(EncodeError::OutputTooSmall { required })?;
    let mut sink = Sink::write(target);
    sink.write_compact(u128::from(inner_u32))?;
    sink.write_byte(version)?;
    crate::codec::encode::encode_type_162(call, Depth::ROOT, &mut sink)?;
    Ok(required)
}

fn write_signed_frame(
    signer: &AddressSigner<'_>,
    extensions: &crate::extensions::TransactionExtensions,
    ext_len: usize,
    call: &crate::calls::RuntimeCall<'_>,
    call_len: usize,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    if !SUPPORTED_VERSIONS.contains(&SIGNED_VERSION) {
        return Err(EncodeError::InvalidValue);
    }
    let addr_len = signer.address.encoded_len().ok_or(EncodeError::LengthOverflow)?;
    let sig_len =
        1_usize.checked_add(signer.signature.bytes().len()).ok_or(EncodeError::LengthOverflow)?;
    let inner_len = 1_usize
        .checked_add(addr_len)
        .and_then(|v| v.checked_add(sig_len))
        .and_then(|v| v.checked_add(ext_len))
        .and_then(|v| v.checked_add(call_len))
        .ok_or(EncodeError::LengthOverflow)?;
    let inner_u32 = u32::try_from(inner_len).map_err(|_| EncodeError::LengthOverflow)?;
    let required = compact::byte_len(u128::from(inner_u32))
        .checked_add(inner_len)
        .ok_or(EncodeError::LengthOverflow)?;
    let target = out.get_mut(..required).ok_or(EncodeError::OutputTooSmall { required })?;
    let mut sink = Sink::write(target);
    sink.write_compact(u128::from(inner_u32))?;
    sink.write_byte(SIGNED | SIGNED_VERSION)?;
    sink.write_byte(signer.address_tag)?;
    match signer.address {
        Address::Id(id) => sink.write_bytes(id)?,
        Address::Raw(raw) => {
            let raw_u32 = u32::try_from(raw.len()).map_err(|_| EncodeError::LengthOverflow)?;
            sink.write_compact(u128::from(raw_u32))?;
            sink.write_bytes(raw)?;
        }
    }
    sink.write_byte(signer.signature_tag)?;
    sink.write_bytes(signer.signature.bytes())?;
    extensions.encode_explicit_sink(&mut sink)?;
    crate::codec::encode::encode_type_162(call, Depth::ROOT, &mut sink)?;
    Ok(required)
}

fn encode_signed_with_signer(
    signer: &AddressSigner<'_>,
    extensions: &crate::extensions::TransactionExtensions,
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let ext_len = extensions.explicit_len()?;
    let call_len = crate::codec::measure(|sink| {
        crate::codec::encode::encode_type_162(call, Depth::ROOT, sink)
    })?;
    write_signed_frame(signer, extensions, ext_len, call, call_len, out)
}

/// Encodes a signed extrinsic using a `ed25519` signature and `MultiAddress::Id`.
pub fn encode_signed_ed25519(
    extensions: &crate::extensions::TransactionExtensions,
    account: &[u8; 32],
    signature: &[u8; 64],
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let signer = AddressSigner {
        address_tag: ADDRESS_TAG,
        address: Address::Id(account),
        signature_tag: SIG_TAGS[0],
        signature: MultiSignature::Ed25519(signature),
    };
    encode_signed_with_signer(&signer, extensions, call, out)
}

/// Encodes a signed extrinsic using a `sr25519` signature and `MultiAddress::Id`.
pub fn encode_signed_sr25519(
    extensions: &crate::extensions::TransactionExtensions,
    account: &[u8; 32],
    signature: &[u8; 64],
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let signer = AddressSigner {
        address_tag: ADDRESS_TAG,
        address: Address::Id(account),
        signature_tag: SIG_TAGS[1],
        signature: MultiSignature::Sr25519(signature),
    };
    encode_signed_with_signer(&signer, extensions, call, out)
}

/// Encodes a signed extrinsic using a `ecdsa` signature and `MultiAddress::Id`.
pub fn encode_signed_ecdsa(
    extensions: &crate::extensions::TransactionExtensions,
    account: &[u8; 32],
    signature: &[u8; 65],
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let signer = AddressSigner {
        address_tag: ADDRESS_TAG,
        address: Address::Id(account),
        signature_tag: SIG_TAGS[2],
        signature: MultiSignature::Ecdsa(signature),
    };
    encode_signed_with_signer(&signer, extensions, call, out)
}

/// Encodes a signed extrinsic using a `ed25519` signature and `MultiAddress::Raw`.
pub fn encode_signed_raw_address_ed25519(
    extensions: &crate::extensions::TransactionExtensions,
    raw_address: &[u8],
    signature: &[u8; 64],
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let signer = AddressSigner {
        address_tag: RAW_ADDRESS_TAG,
        address: Address::Raw(raw_address),
        signature_tag: SIG_TAGS[0],
        signature: MultiSignature::Ed25519(signature),
    };
    encode_signed_with_signer(&signer, extensions, call, out)
}

/// Encodes a signed extrinsic using a `sr25519` signature and `MultiAddress::Raw`.
pub fn encode_signed_raw_address_sr25519(
    extensions: &crate::extensions::TransactionExtensions,
    raw_address: &[u8],
    signature: &[u8; 64],
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let signer = AddressSigner {
        address_tag: RAW_ADDRESS_TAG,
        address: Address::Raw(raw_address),
        signature_tag: SIG_TAGS[1],
        signature: MultiSignature::Sr25519(signature),
    };
    encode_signed_with_signer(&signer, extensions, call, out)
}

/// Encodes a signed extrinsic using a `ecdsa` signature and `MultiAddress::Raw`.
pub fn encode_signed_raw_address_ecdsa(
    extensions: &crate::extensions::TransactionExtensions,
    raw_address: &[u8],
    signature: &[u8; 65],
    call: &crate::calls::RuntimeCall<'_>,
    out: &mut [u8],
) -> Result<usize, EncodeError> {
    let signer = AddressSigner {
        address_tag: RAW_ADDRESS_TAG,
        address: Address::Raw(raw_address),
        signature_tag: SIG_TAGS[2],
        signature: MultiSignature::Ecdsa(signature),
    };
    encode_signed_with_signer(&signer, extensions, call, out)
}

fn sign_with<
    const N: usize,
    F: FnOnce(&[u8], &mut [u8; ss58::ACCOUNT_ID_BYTES], &mut [u8; N]) -> Result<(), SignError>,
>(
    extensions: &crate::extensions::TransactionExtensions,
    call: &crate::calls::RuntimeCall<'_>,
    scheme: SigningScheme,
    sig_tag: u8,
    sign_msg: F,
    to_sig: for<'b> fn(&'b [u8; N]) -> MultiSignature<'b>,
    out: &mut [u8],
) -> Result<usize, SignError> {
    if !SUPPORTED_VERSIONS.contains(&SIGNED_VERSION) {
        return Err(SignError::Encode(EncodeError::InvalidValue));
    }
    let call_len = crate::codec::measure(|sink| {
        crate::codec::encode::encode_type_162(call, Depth::ROOT, sink)
    })?;
    let ext_len = extensions.explicit_len()?;
    let imp_len = extensions.implicit_len()?;
    let payload_len =
        message::payload_len(call_len, ext_len, imp_len).ok_or(EncodeError::LengthOverflow)?;
    let required =
        signed::encoded_len(scheme, ext_len, call_len).ok_or(EncodeError::LengthOverflow)?;
    if out.len() < required {
        return Err(SignError::Encode(EncodeError::OutputTooSmall { required }));
    }
    let mut direct = Zeroizing::new([0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES]);
    let mut digest = Zeroizing::new([0_u8; hash::BLAKE2_256_BYTES]);
    let signing_msg: &[u8] = if message::is_direct(payload_len) {
        let slot = direct.get_mut(..payload_len).ok_or(EncodeError::LengthOverflow)?;
        let mut sink = Sink::write(slot);
        crate::codec::encode::encode_type_162(call, Depth::ROOT, &mut sink)?;
        extensions.encode_explicit_sink(&mut sink)?;
        extensions.encode_implicit_sink(&mut sink)?;
        direct.get(..payload_len).ok_or(EncodeError::LengthOverflow)?
    } else {
        let mut sink = Sink::Blake2_256(Blake2b::EMPTY);
        crate::codec::encode::encode_type_162(call, Depth::ROOT, &mut sink)?;
        extensions.encode_explicit_sink(&mut sink)?;
        extensions.encode_implicit_sink(&mut sink)?;
        if let Sink::Blake2_256(mut hasher) = sink {
            hasher.finalize_public(&mut digest);
        }
        digest.as_slice()
    };
    let mut account = Zeroizing::new([0_u8; ss58::ACCOUNT_ID_BYTES]);
    let mut sig_bytes = Zeroizing::new([0_u8; N]);
    sign_msg(signing_msg, &mut account, &mut sig_bytes)?;
    let signer = AddressSigner {
        address_tag: ADDRESS_TAG,
        address: Address::Id(&account),
        signature_tag: sig_tag,
        signature: to_sig(&sig_bytes),
    };
    Ok(write_signed_frame(&signer, extensions, ext_len, call, call_len, out)?)
}

/// Signs and encodes a version-4 extrinsic with an Ed25519 seed.
pub fn sign_ed25519(
    extensions: &crate::extensions::TransactionExtensions,
    call: &crate::calls::RuntimeCall<'_>,
    seed: &ed25519::Seed,
    out: &mut [u8],
) -> Result<usize, SignError> {
    sign_with::<64, _>(
        extensions,
        call,
        SigningScheme::Ed25519,
        SIG_TAGS[0],
        |msg, account, sig| Ok(sign::ed25519_message(seed, msg, account, sig)?),
        |b| MultiSignature::Ed25519(b),
        out,
    )
}

/// Signs and encodes a version-4 extrinsic with an sr25519 keypair and fresh entropy.
pub fn sign_sr25519(
    extensions: &crate::extensions::TransactionExtensions,
    call: &crate::calls::RuntimeCall<'_>,
    keypair: &sr25519::Keypair,
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    out: &mut [u8],
) -> Result<usize, SignError> {
    sign_with::<64, _>(
        extensions,
        call,
        SigningScheme::Sr25519,
        SIG_TAGS[1],
        |msg, account, sig| Ok(sign::sr25519_message(keypair, entropy, msg, account, sig)?),
        |b| MultiSignature::Sr25519(b),
        out,
    )
}

/// Signs and encodes a version-4 extrinsic with a secp256k1 private key.
pub fn sign_ecdsa(
    extensions: &crate::extensions::TransactionExtensions,
    call: &crate::calls::RuntimeCall<'_>,
    private_key: &secp256k1::PrivateKey,
    out: &mut [u8],
) -> Result<usize, SignError> {
    sign_with::<{ ecdsa::SIGNATURE_BYTES }, _>(
        extensions,
        call,
        SigningScheme::Ecdsa,
        SIG_TAGS[2],
        |msg, account, sig| Ok(sign::ecdsa_message(private_key, msg, account, sig)?),
        |b| MultiSignature::Ecdsa(b),
        out,
    )
}

/// One decoded part yielded by [`ExtrinsicCursor`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtrinsicPart<'a> {
    /// Encoded sender address bytes (`MultiAddress`).
    Address(&'a [u8]),
    /// Encoded signature bytes (`MultiSignature`).
    Signature(&'a [u8]),
    /// One explicit transaction extension identifier and its encoded bytes.
    Extension {
        /// Metadata identifier of this transaction extension.
        identifier: &'static str,
        /// Encoded explicit extension bytes.
        encoded: &'a [u8],
    },
    /// Encoded call bytes (`RuntimeCall`).
    Call(&'a [u8]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Address,
    Signature,
    Extension(usize),
    Call,
    Done,
}

/// Static-dispatch iterator over the parts of an encoded Substrate extrinsic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtrinsicCursor<'a> {
    rest: &'a [u8],
    version: u8,
    kind: u8,
    stage: Stage,
}

impl ExtrinsicCursor<'_> {
    /// Returns the extrinsic format version (e.g. `4` or `5`).
    #[must_use]
    pub const fn version(&self) -> u8 {
        self.version
    }

    /// Returns whether this extrinsic carries a legacy version-4 signature.
    #[must_use]
    pub const fn is_signed(&self) -> bool {
        self.kind == SIGNED
    }

    /// Returns whether this extrinsic is bare (no signature and no extensions).
    #[must_use]
    pub const fn is_bare(&self) -> bool {
        self.kind == BARE
    }
}

/// Opens a static-dispatch [`ExtrinsicCursor`] over `encoded`.
pub fn decode<'a>(encoded: &'a [u8]) -> Result<ExtrinsicCursor<'a>, DecodeError> {
    let (inner_len, input) =
        sequence::decode_length(encoded).map_err(|_| DecodeError::Malformed)?;
    if input.len() != inner_len {
        return Err(DecodeError::Malformed);
    }
    let [version_byte, rest @ ..] = input else { return Err(DecodeError::Malformed) };
    let version = version_byte & VERSION_MASK;
    let kind = version_byte & KIND_MASK;
    if !SUPPORTED_VERSIONS.contains(&version) {
        return Err(DecodeError::UnsupportedExtrinsicVersion);
    }
    let (body, stage) = match kind {
        BARE if version == SIGNED_VERSION || version == VERSION_5 => (rest, Stage::Call),
        GENERAL if version == VERSION_5 => {
            let [ext_ver, after @ ..] = rest else { return Err(DecodeError::Malformed) };
            if *ext_ver != GENERAL_EXT_VERSION {
                return Err(DecodeError::UnsupportedExtrinsicVersion);
            }
            (after, Stage::Extension(0))
        }
        SIGNED if version == SIGNED_VERSION => (rest, Stage::Address),
        _ => return Err(DecodeError::UnsupportedExtrinsicVersion),
    };
    Ok(ExtrinsicCursor { rest: body, version, kind, stage })
}

fn skip_extension<'a>(
    index: usize,
    input: &'a [u8],
) -> Result<(&'static str, &'a [u8]), DecodeError> {
    let _ = input;
    match index {
        0 => Ok(("CheckNonZeroSender", crate::codec::skip::skip_type_451(input, Depth::ROOT)?)),
        1 => Ok(("CheckSpecVersion", crate::codec::skip::skip_type_452(input, Depth::ROOT)?)),
        2 => Ok(("CheckTxVersion", crate::codec::skip::skip_type_453(input, Depth::ROOT)?)),
        3 => Ok(("CheckGenesis", crate::codec::skip::skip_type_454(input, Depth::ROOT)?)),
        4 => Ok(("CheckMortality", crate::codec::skip::skip_type_455(input, Depth::ROOT)?)),
        5 => Ok(("CheckNonce", crate::codec::skip::skip_type_457(input, Depth::ROOT)?)),
        6 => Ok(("CheckWeight", crate::codec::skip::skip_type_458(input, Depth::ROOT)?)),
        7 => {
            Ok(("ChargeTransactionPayment", crate::codec::skip::skip_type_461(input, Depth::ROOT)?))
        }
        8 => {
            Ok(("SudoTransactionExtension", crate::codec::skip::skip_type_462(input, Depth::ROOT)?))
        }
        9 => {
            Ok(("CheckShieldedTxValidity", crate::codec::skip::skip_type_463(input, Depth::ROOT)?))
        }
        10 => Ok((
            "SubtensorTransactionExtension",
            crate::codec::skip::skip_type_464(input, Depth::ROOT)?,
        )),
        11 => Ok(("DrandPriority", crate::codec::skip::skip_type_465(input, Depth::ROOT)?)),
        12 => Ok(("CheckPqBinding", crate::codec::skip::skip_type_466(input, Depth::ROOT)?)),
        13 => Ok(("CheckMetadataHash", crate::codec::skip::skip_type_467(input, Depth::ROOT)?)),
        _ => Err(DecodeError::Malformed),
    }
}

impl<'a> Iterator for ExtrinsicCursor<'a> {
    type Item = Result<ExtrinsicPart<'a>, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.stage {
                Stage::Address => {
                    let after = match crate::codec::skip::skip_type_180(self.rest, Depth::ROOT) {
                        Ok(after) => after,
                        Err(err) => {
                            self.stage = Stage::Done;
                            return Some(Err(err));
                        }
                    };
                    let consumed = self.rest.len().saturating_sub(after.len());
                    let Some(slice) = self.rest.get(..consumed) else {
                        self.stage = Stage::Done;
                        return Some(Err(DecodeError::Malformed));
                    };
                    self.rest = after;
                    self.stage = Stage::Signature;
                    return Some(Ok(ExtrinsicPart::Address(slice)));
                }
                Stage::Signature => {
                    let after = match crate::codec::skip::skip_type_398(self.rest, Depth::ROOT) {
                        Ok(after) => after,
                        Err(err) => {
                            self.stage = Stage::Done;
                            return Some(Err(err));
                        }
                    };
                    let consumed = self.rest.len().saturating_sub(after.len());
                    let Some(slice) = self.rest.get(..consumed) else {
                        self.stage = Stage::Done;
                        return Some(Err(DecodeError::Malformed));
                    };
                    self.rest = after;
                    self.stage = Stage::Extension(0);
                    return Some(Ok(ExtrinsicPart::Signature(slice)));
                }
                Stage::Extension(index) => {
                    if index >= EXTENSION_COUNT {
                        self.stage = Stage::Call;
                        continue;
                    }
                    let (identifier, after) = match skip_extension(index, self.rest) {
                        Ok(pair) => pair,
                        Err(err) => {
                            self.stage = Stage::Done;
                            return Some(Err(err));
                        }
                    };
                    let consumed = self.rest.len().saturating_sub(after.len());
                    let Some(encoded) = self.rest.get(..consumed) else {
                        self.stage = Stage::Done;
                        return Some(Err(DecodeError::Malformed));
                    };
                    self.rest = after;
                    self.stage = Stage::Extension(index.saturating_add(1));
                    return Some(Ok(ExtrinsicPart::Extension { identifier, encoded }));
                }
                Stage::Call => {
                    self.stage = Stage::Done;
                    let after = match crate::codec::skip::skip_type_162(self.rest, Depth::ROOT) {
                        Ok(after) => after,
                        Err(err) => return Some(Err(err)),
                    };
                    if !after.is_empty() {
                        return Some(Err(DecodeError::TrailingBytes));
                    }
                    let call_bytes = self.rest;
                    self.rest = &[];
                    return Some(Ok(ExtrinsicPart::Call(call_bytes)));
                }
                Stage::Done => return None,
            }
        }
    }
}
