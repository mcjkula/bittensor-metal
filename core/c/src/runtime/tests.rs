//! Tests of the runtime C exports: the captured signing vector through every writer, the cursor
//! over its parts and over a proof transaction's extrinsic, and deterministic admission order.

extern crate alloc;
extern crate std;

use alloc::vec::Vec;
use core::ptr::{self, NonNull};
use std::sync;

use crypto::sr25519::{self, Keypair};
use crypto::{ed25519, hash, secp256k1, ss58};
use metadata::decode::{census, open};
use metadata::proof::parts::Parts;
use metadata::registry::TypeId;
use metadata::value::walk;
use runtime::extrinsic::message::{self, Payload};
use runtime::extrinsic::signed::MultiSignature;
use runtime::extrinsic::{SigningScheme, era, sign};
use scale::compact;
use vectors::table::Row;
use vectors::{metadata_proof, regression};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::{self, EcdsaPrivateKey, EcdsaSignature, H256};
use crate::crypto::ed25519::{Ed25519Seed, Ed25519Signature};
use crate::crypto::sr25519::{Sr25519Keypair, Sr25519Signature, Sr25519SigningEntropy};
use crate::metadata::handle::{self, Metadata, ProofTransaction};
use crate::runtime::construction::{
    self, RuntimeTransactionExtension, RuntimeTransactionExtensionSlice,
};
use crate::runtime::mortality::{
    self, RuntimeEra, RuntimeEraBirth, RuntimeEraInput, RuntimeOptionalEra,
};
use crate::runtime::walk::{ExtrinsicCursor, ExtrinsicPart, ExtrinsicWalk};
use crate::runtime::{RuntimeTransaction, signers};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

/// The byte a test fills an output with, to see that a failed call leaves it.
const MARKER: u8 = 0xA5;

/// What a failed call leaves in a length it did not write.
const UNWRITTEN: usize = 0xA5;

/// The explicit values of the captured transaction.
const EXTENSION: [u8; 8] = [0x26, 0x00, 0xB6, 0xE0, 0x01, 0x00, 0x00, 0x00];

/// The call of the bare extrinsics the cursor tests walk: `System.remark` of three bytes.
const REMARK: [u8; 6] = [0, 0, 12, 1, 2, 3];

/// Bytes of the captured transaction's implicit values.
const IMPLICIT_BYTES: usize = 73;

/// The block of the pinned FINNEY signing checkpoint.
const CHECKPOINT: u64 = 7_546_498;

/// The era an era export leaves when it fails.
const UNTOUCHED_ERA: RuntimeOptionalEra = RuntimeOptionalEra {
    value: RuntimeEra { period: 7, phase: 7 },
    present: 7,
    tail: [7; align_of::<u64>() - 1],
};

/// The metadata of spec 432, opened once per process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static SPEC432: sync::OnceLock<Opened> = sync::OnceLock::new();

/// A metadata handle in a workspace the fixture owns.
struct Opened {
    /// The workspace, in words for the handle's alignment.
    workspace: Vec<u64>,
}

impl Opened {
    /// The metadata of spec 432, opened once per process and lent to every test that only reads
    /// it. The handle is bound to its address, and the static never moves.
    fn spec432() -> &'static Self {
        SPEC432.get_or_init(|| Self::of(vectors::metadata::SUBTENSOR_SPEC432))
    }

    /// Opens `bytes`, which outlive the handle.
    fn of(bytes: &'static [u8]) -> Self {
        let total = census::workspace_len(bytes)
            .unwrap()
            .checked_add(handle::METADATA_HANDLE_BYTES)
            .unwrap();
        let mut workspace = alloc::vec![0_u64; total.div_ceil(size_of::<u64>())];
        let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: total };
        let mut required = 0_usize;
        let mut handle = None;
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            crate::metadata::open::bittensor_metal_metadata_init(
                lent(bytes),
                room,
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!(status, Status::Ok);
        Self { workspace }
    }

    /// The handle.
    fn handle(&self) -> Option<NonNull<Metadata>> {
        NonNull::new(self.workspace.as_ptr().cast_mut().cast())
    }

    /// The metadata the handle reads.
    fn view(&self) -> open::Metadata<'_> {
        // SAFETY: init wrote the handle, and its workspace outlives the view.
        let bound = unsafe { handle::admit_metadata(self.handle()) }.unwrap();
        // SAFETY: as above.
        unsafe { bound.metadata() }.unwrap()
    }
}

/// A proof transaction handle in a workspace the fixture owns.
struct Bound {
    /// The proof, the call and the extension and implicit values.
    values: [Vec<u8>; 4],
    /// The workspace, in words for the handle's alignment.
    workspace: Vec<u64>,
}

impl Bound {
    /// The transaction of the proof transaction vector.
    fn vector() -> Self {
        let row = metadata_proof::TRANSACTION.rows().next().unwrap();
        Self::of(["proof", "call", "extension", "implicit"].map(|name| field(&row, name)))
    }

    /// The transaction of the proof, call, extension and implicit `values`.
    fn of(values: [Vec<u8>; 4]) -> Self {
        let parts = Parts::workspace_len(&values[0]).unwrap();
        let handle_and_owner = handle::PROOF_TRANSACTION_HANDLE_BYTES.checked_add(1).unwrap();
        let len = handle_and_owner.checked_add(parts).unwrap();
        let mut workspace = alloc::vec![0_u64; len.div_ceil(size_of::<u64>())];
        let [proof, call, extension, implicit] = &values;
        let (mut required, mut handle) = (0_usize, None);
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            crate::metadata::open::bittensor_metal_metadata_proof_transaction_init(
                lent(proof),
                lent(call),
                lent(extension),
                lent(implicit),
                MutSlice { ptr: workspace.as_mut_ptr().cast(), len },
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!(status, Status::Ok);
        Self { values, workspace }
    }

    /// The handle.
    fn handle(&self) -> Option<NonNull<ProofTransaction>> {
        NonNull::new(self.workspace.as_ptr().cast_mut().cast())
    }
}

/// The captured signing vector.
struct Vector {
    /// The signer.
    account: AccountId32,
    /// The call.
    call: Vec<u8>,
    /// The implicit values at spec 432.
    implicit: [u8; IMPLICIT_BYTES],
    /// The sr25519 signature.
    signature: Sr25519Signature,
    /// The signed extrinsic.
    signed_expected: Vec<u8>,
}

impl Vector {
    /// The vector's row.
    fn read() -> Self {
        let row = regression::SIGNING_PAYLOAD.rows().next().unwrap();
        let genesis = field(&row, "genesis_hash");
        let checkpoint = field(&row, "head_hash");
        let parts: [&[u8]; 5] =
            [&432_u32.to_le_bytes(), &1_u32.to_le_bytes(), &genesis, &checkpoint, &[0]];
        Self {
            account: AccountId32 { bytes: array(&field(&row, "account")) },
            call: field(&row, "call"),
            implicit: array(&parts.concat()),
            signature: Sr25519Signature { bytes: array(&field(&row, "signature")) },
            signed_expected: field(&row, "signed_expected"),
        }
    }

    /// The call and values the vector lends.
    fn parts(&self) -> RuntimeTransaction {
        RuntimeTransaction {
            call: lent(&self.call),
            extension: lent(&EXTENSION),
            implicit: lent(&self.implicit),
        }
    }
}

/// The scheme a signed extrinsic export carries the vector's signature as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Carried {
    /// `MultiSignature::Sr25519`, as the vector signed it.
    Sr25519,
    /// `MultiSignature::Ed25519`, whose tag alone differs.
    Ed25519,
}

/// Bytes of the metadata workspace an aliasing output covers.
const RETAINED_BYTES: usize = 64;

/// Bytes of the output no alias may write.
const OUTPUT_BYTES: usize = 512;

/// An export: a signed extrinsic encoder or a signer, of one scheme.
#[derive(Debug, Clone, Copy)]
enum Operation {
    /// `bittensor_metal_runtime_signed_extrinsic_*_encode`.
    Encode(SigningScheme),
    /// `bittensor_metal_runtime_extrinsic_*_sign`.
    Sign(SigningScheme),
}

/// What an output aliases.
#[derive(Debug, Clone, Copy)]
enum Alias {
    /// The call.
    Call,
    /// The extension values.
    Extension,
    /// The start of the metadata workspace.
    Retained,
    /// The extension values, through the written length.
    Written,
}

/// The extension values at a word's alignment, so that a written length can alias them.
#[repr(C, align(8))]
struct AlignedExtension {
    /// The values.
    bytes: [u8; 8],
}

const _: () = assert!(size_of::<AlignedExtension>() == 8);

/// The secrets and the signatures the exports take.
struct Keys {
    /// The ed25519 seed.
    seed: Ed25519Seed,
    /// The sr25519 keypair.
    keypair: Sr25519Keypair,
    /// The sr25519 signing entropy.
    entropy: Sr25519SigningEntropy,
    /// The secp256k1 private key.
    private_key: EcdsaPrivateKey,
    /// An ed25519 signature.
    ed25519_signature: Ed25519Signature,
    /// An ECDSA signature.
    ecdsa_signature: EcdsaSignature,
}

impl Keys {
    /// Deterministic test keys and signatures.
    fn sample() -> Self {
        let mut keypair = Sr25519Keypair { bytes: [0; sr25519::KEYPAIR_BYTES] };
        Keypair::expand_into(&[0x42; 32], &mut keypair.bytes);
        Self {
            seed: Ed25519Seed { bytes: [0x42; 32] },
            keypair,
            entropy: Sr25519SigningEntropy { bytes: [0x24; 32] },
            private_key: EcdsaPrivateKey { bytes: [0x46; 32] },
            ed25519_signature: Ed25519Signature { bytes: [0x11; 64] },
            ecdsa_signature: EcdsaSignature { bytes: [0x22; 65] },
        }
    }
}

/// The bytes of the hex cell `name` of `row`.
fn field(row: &Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).unwrap();
    let mut output = alloc::vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// The array `bytes` holds.
fn array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    <[u8; N]>::try_from(bytes).unwrap()
}

/// The slice that lends `bytes`.
const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// The slice that lends `bytes` for writing.
const fn lent_mut(bytes: &mut [u8]) -> MutSlice {
    MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
}

/// A zeroed cursor storage.
const fn zero_cursor() -> ExtrinsicCursor {
    ExtrinsicCursor { storage: [ptr::null(); crate::runtime::walk::EXTRINSIC_CURSOR_WORDS] }
}

/// The bytes a part lends, inside an extrinsic or a handle the test keeps alive.
fn part_bytes<'bytes>(lent_part: Slice) -> &'bytes [u8] {
    // SAFETY: the tests keep every extrinsic and handle alive while they read its parts.
    unsafe { admission::input(lent_part) }.unwrap()
}

/// Bytes of the value of type `ty` at the start of `bytes`.
fn walked_len(view: &open::Metadata<'_>, ty: TypeId, bytes: &[u8]) -> usize {
    let (_, rest) = walk::decode(view, ty, bytes).unwrap();
    bytes.len().checked_sub(rest.len()).unwrap()
}

/// Bytes of the compact length at the start of `encoded`.
fn prefix_len(encoded: &[u8]) -> usize {
    let (_, rest) = compact::decode::<u32>(encoded).unwrap();
    encoded.len().checked_sub(rest.len()).unwrap()
}

/// Decodes `encoded` through the era export.
fn decoded_era(encoded: &[u8]) -> (Status, RuntimeOptionalEra, usize) {
    let mut era = UNTOUCHED_ERA;
    let mut consumed = UNWRITTEN;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        mortality::bittensor_metal_runtime_extrinsic_era_decode(
            lent(encoded),
            Some(NonNull::from(&mut era)),
            Some(NonNull::from(&mut consumed)),
        )
    };
    (status, era, consumed)
}

/// Derives the birth of `input_value` through the export.
fn derived(
    input_value: Option<NonNull<RuntimeEraInput>>,
    output: Option<NonNull<RuntimeEraBirth>>,
) -> Status {
    // SAFETY: the tests pass live buffers, or pointers the export refuses before any access.
    unsafe { mortality::bittensor_metal_runtime_extrinsic_era_derive(input_value, output) }
}

/// Encodes the mortal era of `input_value` through the export.
fn mortal(
    input_value: Option<NonNull<RuntimeEraInput>>,
    output: Option<NonNull<[u8; 2]>>,
) -> Status {
    // SAFETY: the tests pass live buffers, or pointers the export refuses before any access.
    unsafe { mortality::bittensor_metal_runtime_extrinsic_era_mortal_encode(input_value, output) }
}

/// Starts a cursor over `encoded` with the metadata `opened`.
fn started(opened: &Opened, encoded: &[u8], cursor: &mut ExtrinsicCursor) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        crate::runtime::walk::bittensor_metal_runtime_extrinsic_cursor_init(
            opened.handle(),
            lent(encoded),
            Some(NonNull::from(cursor)),
        )
    }
}

/// Starts a cursor over `encoded` with the proof transaction `bound`.
fn proof_started(bound: &Bound, encoded: &[u8], cursor: &mut ExtrinsicCursor) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        crate::runtime::walk::bittensor_metal_runtime_proof_extrinsic_cursor_init(
            bound.handle(),
            lent(encoded),
            Some(NonNull::from(cursor)),
        )
    }
}

/// Steps `cursor` and returns the status, the part and the flag.
fn step(cursor: &mut ExtrinsicCursor) -> (Status, ExtrinsicPart, u8) {
    let mut part = ExtrinsicPart::ZERO;
    let mut has_value = MARKER;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        crate::runtime::walk::bittensor_metal_runtime_extrinsic_cursor_next(
            Some(NonNull::from(cursor)),
            Some(NonNull::from(&mut part)),
            Some(NonNull::from(&mut has_value)),
        )
    };
    (status, part, has_value)
}

/// Rewrites the state at the start of `cursor` with `edit`.
fn forge(cursor: &mut ExtrinsicCursor, edit: impl FnOnce(&mut ExtrinsicWalk)) {
    let state = NonNull::from(cursor).cast::<ExtrinsicWalk>();
    // SAFETY: the storage holds the state at its start, aligned, and every field takes every
    // bit pattern.
    let mut forged = unsafe { state.read() };
    edit(&mut forged);
    // SAFETY: as above.
    unsafe { state.write(forged) };
}

/// Writes the signing payload of `parts` through the export.
fn payload(
    opened: &Opened,
    parts: &RuntimeTransaction,
    output: MutSlice,
    written: &mut usize,
) -> Status {
    // SAFETY: the tests pass live buffers, or buffers the export refuses before any access.
    unsafe {
        construction::bittensor_metal_runtime_signing_payload_encode(
            opened.handle(),
            parts.call,
            parts.extension,
            parts.implicit,
            output,
            Some(NonNull::from(written)),
        )
    }
}

/// Writes the transaction signing message of `parts` through the export.
fn transaction_message(
    opened: &Opened,
    parts: &RuntimeTransaction,
    output: MutSlice,
    written: &mut usize,
) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        construction::bittensor_metal_runtime_transaction_signing_message_encode(
            opened.handle(),
            parts.call,
            parts.extension,
            parts.implicit,
            output,
            Some(NonNull::from(written)),
        )
    }
}

/// Writes the signed extrinsic of the vector with its signature carried as `carried`.
fn signed_extrinsic(
    opened: &Opened,
    vector: &Vector,
    carried: Carried,
    output: &mut [u8],
) -> (Status, usize) {
    let parts = vector.parts();
    let account = Some(NonNull::from(&vector.account));
    let mut written = UNWRITTEN;
    let written_out = Some(NonNull::from(&mut written));
    let ed25519_signature = Ed25519Signature { bytes: vector.signature.bytes };
    let status = if carried == Carried::Ed25519 {
        // SAFETY: every buffer outlives the call.
        unsafe {
            construction::bittensor_metal_runtime_signed_extrinsic_ed25519_encode(
                opened.handle(),
                Some(NonNull::from(&parts)),
                account,
                Some(NonNull::from(&ed25519_signature)),
                lent_mut(output),
                written_out,
            )
        }
    } else {
        // SAFETY: every buffer outlives the call.
        unsafe {
            construction::bittensor_metal_runtime_signed_extrinsic_sr25519_encode(
                opened.handle(),
                Some(NonNull::from(&parts)),
                account,
                Some(NonNull::from(&vector.signature)),
                lent_mut(output),
                written_out,
            )
        }
    };
    (status, written)
}

/// Writes the bare extrinsic of `call` through the export.
fn bare(opened: &Opened, call: &[u8], output: MutSlice, written: Option<NonNull<usize>>) -> Status {
    // SAFETY: the tests pass live buffers, or buffers the export refuses before any access.
    unsafe {
        construction::bittensor_metal_runtime_bare_extrinsic_encode(
            opened.handle(),
            lent(call),
            output,
            written,
        )
    }
}

/// Writes the extension values `values` through the export.
fn extensions_written(
    opened: &Opened,
    values: RuntimeTransactionExtensionSlice,
    outputs: &[MutSlice; 2],
    lengths: &mut [usize; 2],
) -> Status {
    let [extension, implicit] = *outputs;
    let [extension_written, implicit_written] = lengths.each_mut().map(NonNull::from);
    // SAFETY: the tests pass live buffers, or buffers the export refuses before any access.
    unsafe {
        construction::bittensor_metal_runtime_transaction_extensions_encode(
            opened.handle(),
            values,
            extension,
            Some(extension_written),
            implicit,
            Some(implicit_written),
        )
    }
}

/// The captured transaction's extension values, each named by its identifier, in reverse of
/// the metadata's order.
fn reversed_values(view: &open::Metadata<'_>, implicit: &[u8]) -> Vec<RuntimeTransactionExtension> {
    let mut items = Vec::new();
    let mut extensions_cursor = view.transaction_extension_cursor().unwrap();
    let (mut explicit_at, mut implicit_at) = (0_usize, 0_usize);
    while let Some(item) = extensions_cursor.next(view).unwrap() {
        let explicit_len = walked_len(view, item.ty, &EXTENSION[explicit_at..]);
        let implicit_len = walked_len(view, item.implicit, &implicit[implicit_at..]);
        let explicit_end = explicit_at.checked_add(explicit_len).unwrap();
        let implicit_end = implicit_at.checked_add(implicit_len).unwrap();
        items.push(RuntimeTransactionExtension {
            identifier: lent(item.identifier),
            extension: lent(&EXTENSION[explicit_at..explicit_end]),
            implicit: lent(&implicit[implicit_at..implicit_end]),
        });
        (explicit_at, implicit_at) = (explicit_end, implicit_end);
    }
    items.reverse();
    items
}

/// Signs the vector's transaction with the scheme whose tag is `scheme`.
fn signed_by(
    opened: &Opened,
    parts: &RuntimeTransaction,
    scheme: u8,
    output: &mut [u8],
) -> (Status, usize) {
    let mut keypair = Sr25519Keypair { bytes: [0; sr25519::KEYPAIR_BYTES] };
    Keypair::expand_into(&[0x42; 32], &mut keypair.bytes);
    let entropy = Sr25519SigningEntropy { bytes: [0x24; 32] };
    let seed = Ed25519Seed { bytes: [0x42; 32] };
    let private_key = EcdsaPrivateKey { bytes: [0x42; 32] };
    let out_slice = lent_mut(output);
    let mut written = UNWRITTEN;
    let written_out = Some(NonNull::from(&mut written));
    let (call, extension, implicit) = (parts.call, parts.extension, parts.implicit);
    let status = match scheme {
        // SAFETY: every buffer outlives the call.
        0 => unsafe {
            signers::bittensor_metal_runtime_extrinsic_ed25519_sign(
                opened.handle(),
                call,
                extension,
                implicit,
                Some(NonNull::from(&seed)),
                out_slice,
                written_out,
            )
        },
        // SAFETY: every buffer outlives the call.
        1 => unsafe {
            signers::bittensor_metal_runtime_extrinsic_sr25519_sign(
                opened.handle(),
                Some(NonNull::from(parts)),
                Some(NonNull::from(&keypair)),
                Some(NonNull::from(&entropy)),
                out_slice,
                written_out,
            )
        },
        // SAFETY: every buffer outlives the call.
        _ => unsafe {
            signers::bittensor_metal_runtime_extrinsic_ecdsa_sign(
                opened.handle(),
                call,
                extension,
                implicit,
                Some(NonNull::from(&private_key)),
                out_slice,
                written_out,
            )
        },
    };
    (status, written)
}

/// The signer and signature a signed extrinsic of `scheme` carries.
fn signer_of(
    signed_bytes: &[u8],
    scheme: u8,
) -> ([u8; ss58::ACCOUNT_ID_BYTES], MultiSignature<'_>) {
    let account_start = prefix_len(signed_bytes).checked_add(2).unwrap();
    let tag_at = account_start.checked_add(ss58::ACCOUNT_ID_BYTES).unwrap();
    let account = array::<{ ss58::ACCOUNT_ID_BYTES }>(&signed_bytes[account_start..tag_at]);
    let (tag, signature) = signed_bytes[tag_at..].split_first().unwrap();
    assert_eq!(*tag, scheme);
    let multi = match scheme {
        0 => MultiSignature::Ed25519(signature.first_chunk().unwrap()),
        1 => MultiSignature::Sr25519(signature.first_chunk().unwrap()),
        _ => MultiSignature::Ecdsa(signature.first_chunk().unwrap()),
    };
    (account, multi)
}

#[test]
fn era_decode_keeps_its_status_family() {
    assert_eq!(
        decoded_era(&[0x10, 0x00]),
        (Status::RuntimeDecodeMalformed, UNTOUCHED_ERA, UNWRITTEN)
    );
    assert_eq!(decoded_era(&[0x26]), (Status::ScaleEndOfInput, UNTOUCHED_ERA, UNWRITTEN));
    assert_eq!(decoded_era(&[]), (Status::ScaleEndOfInput, UNTOUCHED_ERA, UNWRITTEN));
}

#[test]
fn era_derive_reports_the_finney_signing_checkpoint_birth() {
    for (period, expected) in [(128, 128), (0, 4)] {
        let input_value = RuntimeEraInput { period, current: CHECKPOINT };
        let mut anchored = RuntimeEraBirth { birth: 0xA5, period: 0xA5 };
        let output = Some(NonNull::from(&mut anchored));
        assert_eq!(derived(Some(NonNull::from(&input_value)), output), Status::Ok);
        assert_eq!(anchored, RuntimeEraBirth { birth: CHECKPOINT, period: expected });
    }
}

#[test]
fn era_decode_represents_immortality_as_absence() {
    let absent = RuntimeOptionalEra {
        value: RuntimeEra { period: 0, phase: 0 },
        present: crate::runtime::FALSE,
        tail: [0; align_of::<u64>() - 1],
    };
    assert_eq!(decoded_era(&[0]), (Status::Ok, absent, 1));
    let mortal_era = RuntimeOptionalEra {
        value: RuntimeEra { period: 128, phase: 2 },
        present: crate::runtime::TRUE,
        tail: [0; align_of::<u64>() - 1],
    };
    assert_eq!(decoded_era(&[0x26, 0x00]), (Status::Ok, mortal_era, 2));
}

#[test]
fn era_decode_rejects_consumed_inside_input() {
    let mut storage = [usize::MAX];
    let mut era = UNTOUCHED_ERA;
    let consumed = NonNull::new(storage.as_mut_ptr());
    let encoded = Slice { ptr: storage.as_ptr().cast(), len: size_of::<usize>() };
    // SAFETY: the consumed length lies inside the input, which the export refuses.
    let status = unsafe {
        mortality::bittensor_metal_runtime_extrinsic_era_decode(
            encoded,
            Some(NonNull::from(&mut era)),
            consumed,
        )
    };
    assert_eq!((status, storage, era), (Status::OverlappingRanges, [usize::MAX], UNTOUCHED_ERA));
}

#[test]
fn era_exports_admit_their_pointers_in_order() {
    let input_value = RuntimeEraInput { period: 64, current: 100 };
    let mut output = [MARKER; 2];
    assert_eq!(mortal(None, Some(NonNull::from(&mut output))), Status::InvalidArgument);
    assert_eq!(mortal(Some(NonNull::from(&input_value)), None), Status::InvalidArgument);
    let both = (Some(NonNull::from(&input_value)), Some(NonNull::from(&mut output)));
    assert_eq!(mortal(both.0, both.1), Status::Ok);
    assert_eq!(output, era::mortal_encode(64, 100));

    let mut words = [0_u64; 3];
    let misaligned = words.as_mut_ptr().cast::<RuntimeEraInput>().wrapping_byte_add(1);
    assert_eq!(derived(NonNull::new(misaligned), None), Status::MisalignedBuffer);
    let mut shared_words = [0_u64; 2];
    let shared = NonNull::new(shared_words.as_mut_ptr());
    let overlapping = derived(shared.map(NonNull::cast), shared.map(NonNull::cast));
    assert_eq!((overlapping, shared_words), (Status::OverlappingRanges, [0, 0]));
}

#[test]
fn the_cursor_follows_version_boundaries_and_rejects_every_truncation() {
    let opened = Opened::spec432();
    for version in [4_u8, 5] {
        let encoded = [&[28, version][..], &REMARK].concat();
        let mut cursor = zero_cursor();
        assert_eq!(started(opened, &encoded, &mut cursor), Status::Ok);
        let (call_status, call, call_flag) = step(&mut cursor);
        assert_eq!(
            (call_status, call.kind, call_flag),
            (Status::Ok, crate::runtime::walk::EXTRINSIC_PART_CALL, crate::runtime::TRUE)
        );
        assert_eq!(part_bytes(call.encoded), REMARK);
        let (end_status, _, end_flag) = step(&mut cursor);
        assert_eq!((end_status, end_flag), (Status::Ok, crate::runtime::FALSE));
    }
    let refused: [(&[u8], Status); 4] = [
        (&[4, 0x85], Status::RuntimeUnsupportedExtrinsicVersion),
        (&[28, 6, 0, 0, 12, 1, 2, 3], Status::RuntimeUnsupportedExtrinsicVersion),
        (&[24, 5, 0, 0, 12, 1, 2, 3], Status::RuntimeDecodeMalformed),
        (&[28, 5, 0, 0, 12, 1, 2, 3, 0], Status::RuntimeDecodeMalformed),
    ];
    for (encoded, status) in refused {
        let mut cursor = zero_cursor();
        assert_eq!(started(opened, encoded, &mut cursor), status, "{encoded:02x?}");
        assert_eq!(cursor, zero_cursor());
    }
    for malformed in [&[24_u8, 5, 0, 0, 12, 1, 2][..], &[32, 5, 0, 0, 12, 1, 2, 3, 0]] {
        let mut cursor = zero_cursor();
        assert_eq!(started(opened, malformed, &mut cursor), Status::Ok);
        let before = cursor;
        let (status, part, flag) = step(&mut cursor);
        assert_eq!((status, part.kind, flag), (Status::RuntimeDecodeMalformed, 0, MARKER));
        assert_eq!(cursor, before);
    }
}

#[test]
fn a_tagged_cursor_in_a_state_no_walk_reaches_is_rejected() {
    let opened = Opened::spec432();
    let bare = [28_u8, 5, 0, 0, 12, 1, 2, 3];
    let signed_truncated = [4_u8, 0x84];
    let inputs: [&[u8]; 7] =
        [&bare, &bare, &bare, &bare, &signed_truncated, &signed_truncated, &bare];
    let edits: [fn(&mut ExtrinsicWalk); 7] = [
        |walk| walk.cursor.extension_count = 1,
        |walk| walk.cursor.extension_index = 1,
        |walk| walk.cursor.remaining = 9,
        |walk| walk.cursor.stage = 0xFF,
        |walk| walk.cursor.extension_count += 1,
        |walk| {
            walk.cursor.stage = 2;
            walk.cursor.extension_index = walk.cursor.extension_count + 1;
        },
        |walk| walk.cursor.stage = 4,
    ];
    // reason: one input per edit.
    for (encoded, edit) in inputs.into_iter().zip(edits) {
        let mut cursor = zero_cursor();
        assert_eq!(started(opened, encoded, &mut cursor), Status::Ok);
        forge(&mut cursor, edit);
        let before = cursor;
        let (status, part, flag) = step(&mut cursor);
        assert_eq!((status, part.kind, flag), (Status::InvalidArgument, 0, MARKER));
        assert_eq!(cursor, before);
    }
}

#[test]
fn zero_and_forged_extrinsic_cursors_are_rejected() {
    let mut zero = zero_cursor();
    let (zero_status, _, zero_flag) = step(&mut zero);
    assert_eq!((zero_status, zero_flag), (Status::InvalidArgument, MARKER));

    let opened = Opened::spec432();
    let vector = Vector::read();
    let mut valid = zero_cursor();
    assert_eq!(started(opened, &vector.signed_expected, &mut valid), Status::Ok);
    if crate::runtime::walk::WALK_BYTES < crate::runtime::walk::EXTRINSIC_CURSOR_BYTES {
        let mut tailed = valid;
        if let Some(last) = tailed.storage.last_mut() {
            *last = ptr::without_provenance(1);
        }
        assert_eq!(step(&mut tailed).0, Status::InvalidArgument);
    }
    let forgeries: [fn(&mut ExtrinsicWalk); 4] = [
        |walk| walk.owner_kind = 3,
        |walk| walk.cursor.stage = 9,
        |walk| walk.tag ^= 1,
        |walk| walk.encoded.len = 0,
    ];
    for edit in forgeries {
        let mut forged = valid;
        forge(&mut forged, edit);
        let before = forged;
        assert_eq!(step(&mut forged).0, Status::InvalidArgument);
        assert_eq!(forged, before);
    }
    let moved = Opened::of(vectors::metadata::SUBTENSOR_SPEC432);
    let moved_handle = moved.workspace.as_ptr().cast::<u8>().wrapping_add(8);
    let mut moved_cursor = valid;
    forge(&mut moved_cursor, |walk| walk.owner = moved_handle);
    assert_eq!(step(&mut moved_cursor).0, Status::InvalidArgument);
    let mut untouched = valid;
    assert_eq!(step(&mut untouched).0, Status::Ok);
}

#[test]
fn the_signed_vector_walks_through_the_cursor() {
    let opened = Opened::spec432();
    let vector = Vector::read();
    let mut cursor = zero_cursor();
    assert_eq!(started(opened, &vector.signed_expected, &mut cursor), Status::Ok);
    let (address_status, address, address_flag) = step(&mut cursor);
    assert_eq!(
        (address_status, address.kind, address_flag),
        (Status::Ok, crate::runtime::walk::EXTRINSIC_PART_ADDRESS, crate::runtime::TRUE)
    );
    assert_eq!(part_bytes(address.encoded), [&[0][..], &vector.account.bytes].concat());
    let (signature_status, signature, _) = step(&mut cursor);
    assert_eq!(
        (signature_status, signature.kind),
        (Status::Ok, crate::runtime::walk::EXTRINSIC_PART_SIGNATURE)
    );
    assert_eq!(part_bytes(signature.encoded), [&[1][..], &vector.signature.bytes].concat());
    let mut values = Vec::new();
    let mut identifiers = 0_usize;
    let call = loop {
        let (part_status, part, part_flag) = step(&mut cursor);
        assert_eq!((part_status, part_flag), (Status::Ok, crate::runtime::TRUE));
        if part.kind != crate::runtime::walk::EXTRINSIC_PART_EXTENSION {
            break part;
        }
        assert_ne!(part_bytes(part.extension_identifier).len(), 0);
        identifiers = identifiers.checked_add(1).unwrap();
        values.extend_from_slice(part_bytes(part.encoded));
    };
    assert_eq!((identifiers, values.as_slice()), (13, EXTENSION.as_slice()));
    assert_eq!(call.kind, crate::runtime::walk::EXTRINSIC_PART_CALL);
    assert_eq!(part_bytes(call.encoded), vector.call.as_slice());
    assert_eq!(part_bytes(call.extension_identifier).len(), 0);
    let (end_status, end, end_flag) = step(&mut cursor);
    assert_eq!(
        (end_status, end.kind, end.encoded.len, end_flag),
        (Status::Ok, 0, 0, crate::runtime::FALSE)
    );
}

#[test]
fn the_signing_payload_and_messages_match_the_vector() {
    let opened = Opened::spec432();
    let vector = Vector::read();
    let parts = vector.parts();
    let payload_len = vector.call.len().checked_add(EXTENSION.len() + IMPLICIT_BYTES).unwrap();
    let mut required = UNWRITTEN;
    let empty = MutSlice { ptr: ptr::null_mut(), len: 0 };
    assert_eq!(payload(opened, &parts, empty, &mut required), Status::OutputTooSmall);
    assert_eq!(required, payload_len);
    let mut payload_bytes = alloc::vec![MARKER; payload_len];
    let mut written = UNWRITTEN;
    let output = lent_mut(&mut payload_bytes);
    assert_eq!((payload(opened, &parts, output, &mut written), written), (Status::Ok, payload_len));
    assert_eq!(payload_bytes, [vector.call.as_slice(), &EXTENSION, &vector.implicit].concat());

    let mut message_bytes = [MARKER; 32];
    let mut message_written = UNWRITTEN;
    // SAFETY: every buffer outlives the call.
    let message_status = unsafe {
        construction::bittensor_metal_runtime_signing_message_encode(
            lent(&payload_bytes),
            lent_mut(&mut message_bytes),
            Some(NonNull::from(&mut message_written)),
        )
    };
    assert_eq!((message_status, message_written), (Status::Ok, 32));
    let mut expected_message = [0_u8; 32];
    hash::blake2_256(&payload_bytes, &mut expected_message);
    assert_eq!(message_bytes, expected_message);
    let mut transaction_bytes = [MARKER; 32];
    let mut transaction_written = UNWRITTEN;
    let transaction_out = lent_mut(&mut transaction_bytes);
    let transaction_status =
        transaction_message(opened, &parts, transaction_out, &mut transaction_written);
    assert_eq!((transaction_status, transaction_bytes), (Status::Ok, expected_message));
}

#[test]
fn the_signed_vector_is_written_with_each_signature_scheme() {
    let opened = Opened::spec432();
    let vector = Vector::read();
    let required = vector.signed_expected.len();
    let mut sr25519_output = alloc::vec![MARKER; required];
    let sr25519_written = signed_extrinsic(opened, &vector, Carried::Sr25519, &mut sr25519_output);
    assert_eq!(sr25519_written, (Status::Ok, required));
    assert_eq!(sr25519_output, vector.signed_expected);
    let mut ed25519_output = alloc::vec![MARKER; required];
    let ed25519_written = signed_extrinsic(opened, &vector, Carried::Ed25519, &mut ed25519_output);
    assert_eq!(ed25519_written, (Status::Ok, required));
    // reason: both outputs are `required` bytes long.
    let differing =
        ed25519_output.iter().zip(&sr25519_output).filter(|(ours, theirs)| ours != theirs);
    assert_eq!(differing.count(), 1);
    let mut short = alloc::vec![MARKER; required.checked_sub(1).unwrap()];
    assert_eq!(
        signed_extrinsic(opened, &vector, Carried::Sr25519, &mut short),
        (Status::OutputTooSmall, required)
    );
    assert!(short.iter().all(|byte| *byte == MARKER));
}

#[test]
fn writers_refuse_overlap_and_leave_their_outputs() {
    let opened = Opened::spec432();
    let mut vector = Vector::read();
    let call_before = vector.call.clone();
    let parts = vector.parts();
    let mut written = UNWRITTEN;
    let aliased = lent_mut(&mut vector.call);
    assert_eq!(payload(opened, &parts, aliased, &mut written), Status::OverlappingRanges);
    assert_eq!((vector.call.as_slice(), written), (call_before.as_slice(), UNWRITTEN));

    let mut retained = Opened::of(vectors::metadata::SUBTENSOR_SPEC432);
    let handle_before = retained.workspace.clone();
    let handle_output = MutSlice { ptr: retained.workspace.as_mut_ptr().cast(), len: 8 };
    let written_out = Some(NonNull::from(&mut written));
    assert_eq!(
        bare(&retained, &call_before, handle_output, written_out),
        Status::OverlappingRanges
    );
    assert_eq!((retained.workspace.as_slice(), written), (handle_before.as_slice(), UNWRITTEN));

    let mut output = [MARKER; 16];
    assert_eq!(bare(opened, &call_before, lent_mut(&mut output), None), Status::InvalidArgument);
    assert_eq!(output, [MARKER; 16]);
}

#[test]
fn transaction_extensions_report_both_lengths_and_refuse_overlap() {
    let opened = Opened::spec432();
    let vector = Vector::read();
    let items = reversed_values(&opened.view(), &vector.implicit);
    let carrier = RuntimeTransactionExtensionSlice { ptr: items.as_ptr(), len: items.len() };
    let mut short_extension = [MARKER; 7];
    let mut implicit_output = [MARKER; IMPLICIT_BYTES];
    let mut lengths = [UNWRITTEN; 2];
    let short = [lent_mut(&mut short_extension), lent_mut(&mut implicit_output)];
    assert_eq!(extensions_written(opened, carrier, &short, &mut lengths), Status::OutputTooSmall);
    assert_eq!(lengths, [EXTENSION.len(), IMPLICIT_BYTES]);
    assert_eq!((short_extension, implicit_output), ([MARKER; 7], [MARKER; IMPLICIT_BYTES]));
    let mut extension_output = [MARKER; 8];
    let full = [lent_mut(&mut extension_output), lent_mut(&mut implicit_output)];
    assert_eq!(extensions_written(opened, carrier, &full, &mut lengths), Status::Ok);
    assert_eq!((extension_output, implicit_output), (EXTENSION, vector.implicit));

    let mut overlap = [MARKER; 81];
    lengths = [UNWRITTEN; 2];
    let base = overlap.as_mut_ptr();
    let overlapping =
        [MutSlice { ptr: base, len: 8 }, MutSlice { ptr: base.wrapping_add(4), len: 73 }];
    let overlap_status = extensions_written(opened, carrier, &overlapping, &mut lengths);
    assert_eq!(overlap_status, Status::OverlappingRanges);
    assert_eq!((overlap, lengths), ([MARKER; 81], [UNWRITTEN; 2]));

    let mut words = [0_u64; 8];
    let misaligned = RuntimeTransactionExtensionSlice {
        ptr: words.as_mut_ptr().cast::<RuntimeTransactionExtension>().wrapping_byte_add(1),
        len: 1,
    };
    let outputs = [lent_mut(&mut extension_output), lent_mut(&mut implicit_output)];
    let misaligned_status = extensions_written(opened, misaligned, &outputs, &mut lengths);
    assert_eq!(misaligned_status, Status::MisalignedBuffer);
}

/// Signs the vector's transaction with `scheme`'s composite export and returns the extrinsic.
fn composite(opened: &Opened, parts: &RuntimeTransaction, scheme: u8) -> Vec<u8> {
    let mut output = alloc::vec![MARKER; OUTPUT_BYTES];
    let (status, written) = signed_by(opened, parts, scheme, &mut output);
    assert_eq!(status, Status::Ok);
    output.truncate(written);
    output
}

#[test]
fn ed25519_and_ecdsa_composites_match_explicit_construction() {
    let opened = Opened::spec432();
    let vector = Vector::read();
    let parts = vector.parts();
    let transaction =
        Payload { call: &vector.call, extension: &EXTENSION, implicit: &vector.implicit };
    let mut message_bytes = [0_u8; 256];
    let message_len =
        message::write_validated_transaction(&opened.view(), &transaction, &mut message_bytes)
            .unwrap();
    let signed_message = &message_bytes[..message_len];

    let seed = Ed25519Seed { bytes: [0x42; 32] };
    let mut ed25519_signature = Ed25519Signature { bytes: [0; 64] };
    // SAFETY: every buffer outlives the call.
    let ed25519_signed = unsafe {
        crate::crypto::ed25519::bittensor_metal_crypto_ed25519_sign(
            Some(NonNull::from(&seed)),
            lent(signed_message),
            Some(NonNull::from(&mut ed25519_signature)),
        )
    };
    assert_eq!(ed25519_signed, Status::Ok);
    let mut ed25519_key = ed25519::Seed::ZERO;
    ed25519_key.fill(&seed.bytes);
    let ed25519_account = AccountId32 { bytes: ed25519_key.public_key().bytes };
    let mut ed25519_explicit = alloc::vec![MARKER; OUTPUT_BYTES];
    let mut written = UNWRITTEN;
    // SAFETY: every buffer outlives the call.
    let ed25519_encoded = unsafe {
        construction::bittensor_metal_runtime_signed_extrinsic_ed25519_encode(
            opened.handle(),
            Some(NonNull::from(&parts)),
            Some(NonNull::from(&ed25519_account)),
            Some(NonNull::from(&ed25519_signature)),
            lent_mut(&mut ed25519_explicit),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(ed25519_encoded, Status::Ok);
    assert_eq!(composite(opened, &parts, 0), &ed25519_explicit[..written]);

    let private_key = EcdsaPrivateKey { bytes: [0x42; 32] };
    let mut message_hash = H256 { bytes: [0; 32] };
    hash::blake2_256(signed_message, &mut message_hash.bytes);
    let mut ecdsa_signature = EcdsaSignature { bytes: [0; 65] };
    // SAFETY: every buffer outlives the call.
    let ecdsa_signed = unsafe {
        ecdsa::bittensor_metal_crypto_ecdsa_sign(
            Some(NonNull::from(&private_key)),
            Some(NonNull::from(&message_hash)),
            Some(NonNull::from(&mut ecdsa_signature)),
        )
    };
    assert_eq!(ecdsa_signed, Status::Ok);
    let mut secp256k1_key = secp256k1::PrivateKey::ZERO;
    secp256k1_key.fill(&private_key.bytes);
    let mut ecdsa_account = AccountId32 { bytes: [0; 32] };
    hash::blake2_256(&secp256k1::public_key(&secp256k1_key).unwrap(), &mut ecdsa_account.bytes);
    let mut ecdsa_explicit = alloc::vec![MARKER; OUTPUT_BYTES];
    // SAFETY: every buffer outlives the call.
    let ecdsa_encoded = unsafe {
        construction::bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(
            opened.handle(),
            Some(NonNull::from(&parts)),
            Some(NonNull::from(&ecdsa_account)),
            Some(NonNull::from(&ecdsa_signature)),
            lent_mut(&mut ecdsa_explicit),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(ecdsa_encoded, Status::Ok);
    assert_eq!(composite(opened, &parts, 2), &ecdsa_explicit[..written]);
}

#[test]
fn every_signing_export_signs_a_verifiable_transaction() {
    let opened = Opened::spec432();
    let vector = Vector::read();
    let view = opened.view();
    let transaction =
        Payload { call: &vector.call, extension: &EXTENSION, implicit: &vector.implicit };
    let mut message_bytes = [0_u8; 256];
    let message_len =
        message::write_validated_transaction(&view, &transaction, &mut message_bytes).unwrap();
    let signed_message = &message_bytes[..message_len];
    let parts = vector.parts();
    for scheme in 0..3_u8 {
        let mut output = alloc::vec![MARKER; 512];
        let (status, written) = signed_by(opened, &parts, scheme, &mut output);
        assert_eq!(status, Status::Ok);
        let (signed_bytes, rest) = output.split_at_checked(written).unwrap();
        let (account, multi) = signer_of(signed_bytes, scheme);
        assert_eq!(sign::verify_constructed_signature(&account, multi, signed_message), Ok(true));
        assert!(signed_bytes.ends_with(&vector.call));
        assert!(rest.iter().all(|byte| *byte == MARKER));
    }
    let zero_key = EcdsaPrivateKey { bytes: [0; 32] };
    let mut output = alloc::vec![MARKER; 512];
    let mut written = UNWRITTEN;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        signers::bittensor_metal_runtime_extrinsic_ecdsa_sign(
            opened.handle(),
            parts.call,
            parts.extension,
            parts.implicit,
            Some(NonNull::from(&zero_key)),
            lent_mut(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, written), (Status::CryptoMalformed, UNWRITTEN));
    assert!(output.iter().all(|byte| *byte == MARKER));
}

#[test]
fn a_proof_transaction_extrinsic_walks_through_the_cursor() {
    let bound = Bound::vector();
    let [_, call, _, _] = &bound.values;
    let inner = [&[0x04][..], call].concat();
    let length_prefix = {
        let mut prefix = [0_u8; compact::MAX_ENCODED_BYTES];
        let length = compact::encode_into(u128::try_from(inner.len()).unwrap(), &mut prefix);
        Vec::from(&prefix[..length.unwrap()])
    };
    let encoded = [length_prefix.as_slice(), &inner].concat();
    let mut cursor = zero_cursor();
    assert_eq!(proof_started(&bound, &encoded, &mut cursor), Status::Ok);
    let (call_status, call_part, call_flag) = step(&mut cursor);
    assert_eq!(
        (call_status, call_part.kind, call_flag),
        (Status::Ok, crate::runtime::walk::EXTRINSIC_PART_CALL, crate::runtime::TRUE)
    );
    assert_eq!(part_bytes(call_part.encoded), call.as_slice());
    let (end_status, _, end_flag) = step(&mut cursor);
    assert_eq!((end_status, end_flag), (Status::Ok, crate::runtime::FALSE));

    let mut changed = encoded.clone();
    if let Some(last) = changed.last_mut() {
        *last ^= 1;
    }
    let mut rejected = zero_cursor();
    assert_eq!(proof_started(&bound, &changed, &mut rejected), Status::RuntimeDecodeMalformed);
    assert_eq!(rejected, zero_cursor());
}

/// The little-endian `u32` at `at` of `bytes`, as a length.
fn le_word(bytes: &[u8], at: usize) -> usize {
    let word = bytes[at..].first_chunk::<4>().unwrap();
    usize::try_from(u32::from_le_bytes(*word)).unwrap()
}

#[test]
fn the_polkadot_api_proof_binds_its_message_and_walks_its_signed_extrinsic() {
    let captured = metadata_proof::POLKADOT_API_SUBTENSOR;
    let message_start = 44 + le_word(captured, 0);
    let extrinsic_start = message_start + le_word(captured, 4);
    let extrinsic_end = extrinsic_start + le_word(captured, 8);
    let row = metadata_proof::TRANSACTION.rows().next().unwrap();
    assert_eq!(&captured[44..message_start], field(&row, "proof").as_slice());
    assert_eq!(&captured[12..44], field(&row, "digest").as_slice());
    let [call, extension, implicit] =
        ["call", "extension", "implicit"].map(|name| field(&row, name));
    let payload = Payload { call: &call, extension: &extension, implicit: &implicit };
    let mut message = [0_u8; 256];
    let message_len = message::write_transaction(&payload, &mut message).unwrap();
    assert_eq!(&message[..message_len], &captured[message_start..extrinsic_start]);

    let mut extrinsic = Vec::from(&captured[extrinsic_start..extrinsic_end]);
    let unsigned = Bound::vector();
    let mut cursor = zero_cursor();
    assert_eq!(proof_started(&unsigned, &extrinsic, &mut cursor), Status::RuntimeUnknownType);
    assert_eq!(cursor, zero_cursor());
    let signed = Bound::of([Vec::from(&captured[extrinsic_end..]), call, extension, implicit]);
    if let Some(last) = extrinsic.last_mut() {
        *last ^= 1;
    }
    assert_eq!(proof_started(&signed, &extrinsic, &mut cursor), Status::RuntimeDecodeMalformed);
    assert_eq!(cursor, zero_cursor());
    if let Some(last) = extrinsic.last_mut() {
        *last ^= 1;
    }
    assert_eq!(proof_started(&signed, &extrinsic, &mut cursor), Status::Ok);
    let mut parts = 0_usize;
    loop {
        let (status, _, flag) = step(&mut cursor);
        assert_eq!(status, Status::Ok);
        if flag == crate::runtime::FALSE {
            break;
        }
        parts += 1;
    }
    assert!(parts > 3);
}

/// Runs `operation` over `parts` for the vector's account and signature, writing to `out` and
/// the length to `out_written`.
fn run(
    operation: Operation,
    context: &(&Opened, &Vector, &Keys),
    parts: &RuntimeTransaction,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    let &(opened, vector, keys) = context;
    match operation {
        Operation::Encode(scheme) => {
            encode(scheme, opened, vector, keys, parts, output, out_written)
        }
        Operation::Sign(scheme) => sign(scheme, opened, keys, parts, output, out_written),
    }
}

/// Encodes the signed extrinsic of `parts` with the `scheme` signature of `keys` or `vector`,
/// writing to `out` and the length to `out_written`.
fn encode(
    scheme: SigningScheme,
    opened: &Opened,
    vector: &Vector,
    keys: &Keys,
    parts: &RuntimeTransaction,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    let (metadata, account) = (opened.handle(), Some(NonNull::from(&vector.account)));
    match scheme {
        // SAFETY: the buffers outlive the call; the export refuses the aliasing output before
        // writing.
        SigningScheme::Ed25519 => unsafe {
            construction::bittensor_metal_runtime_signed_extrinsic_ed25519_encode(
                metadata,
                Some(NonNull::from(parts)),
                account,
                Some(NonNull::from(&keys.ed25519_signature)),
                output,
                out_written,
            )
        },
        // SAFETY: as above.
        SigningScheme::Sr25519 => unsafe {
            construction::bittensor_metal_runtime_signed_extrinsic_sr25519_encode(
                metadata,
                Some(NonNull::from(parts)),
                account,
                Some(NonNull::from(&vector.signature)),
                output,
                out_written,
            )
        },
        // SAFETY: as above.
        SigningScheme::Ecdsa => unsafe {
            construction::bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(
                metadata,
                Some(NonNull::from(parts)),
                account,
                Some(NonNull::from(&keys.ecdsa_signature)),
                output,
                out_written,
            )
        },
    }
}

/// Signs `parts` with the `scheme` secret of `keys`, writing to `out` and the length to
/// `out_written`.
fn sign(
    scheme: SigningScheme,
    opened: &Opened,
    keys: &Keys,
    parts: &RuntimeTransaction,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    let RuntimeTransaction { call, extension, implicit } = *parts;
    let metadata = opened.handle();
    match scheme {
        // SAFETY: the buffers outlive the call; the export refuses the aliasing output before
        // writing.
        SigningScheme::Ed25519 => unsafe {
            signers::bittensor_metal_runtime_extrinsic_ed25519_sign(
                metadata,
                call,
                extension,
                implicit,
                Some(NonNull::from(&keys.seed)),
                output,
                out_written,
            )
        },
        // SAFETY: as above.
        SigningScheme::Sr25519 => unsafe {
            signers::bittensor_metal_runtime_extrinsic_sr25519_sign(
                metadata,
                Some(NonNull::from(parts)),
                Some(NonNull::from(&keys.keypair)),
                Some(NonNull::from(&keys.entropy)),
                output,
                out_written,
            )
        },
        // SAFETY: as above.
        SigningScheme::Ecdsa => unsafe {
            signers::bittensor_metal_runtime_extrinsic_ecdsa_sign(
                metadata,
                call,
                extension,
                implicit,
                Some(NonNull::from(&keys.private_key)),
                output,
                out_written,
            )
        },
    }
}

#[test]
fn c_extrinsic_signing_rejects_every_output_alias_of_the_retained_inputs() {
    let mut opened = Opened::of(vectors::metadata::SUBTENSOR_SPEC432);
    let vector = Vector::read();
    let keys = Keys::sample();
    let mut call = vector.call.clone();
    let mut extension = AlignedExtension { bytes: EXTENSION };
    let retained_words = RETAINED_BYTES / size_of::<u64>();
    let retained_before = Vec::from(&opened.workspace[..retained_words]);
    let mut output = [MARKER; OUTPUT_BYTES];
    let schemes = [SigningScheme::Ed25519, SigningScheme::Sr25519, SigningScheme::Ecdsa];
    let operations = [schemes.map(Operation::Encode), schemes.map(Operation::Sign)];
    for operation in operations.into_iter().flatten() {
        for alias in [Alias::Call, Alias::Extension, Alias::Retained, Alias::Written] {
            let call_at = call.as_mut_ptr();
            let aligned_at = &raw mut extension;
            let extension_at = aligned_at.cast::<u8>();
            let mut written = UNWRITTEN;
            let written_at = &raw mut written;
            let (output_slice, out_written) = match alias {
                Alias::Call => (MutSlice { ptr: call_at, len: call.len() }, written_at),
                Alias::Extension => {
                    (MutSlice { ptr: extension_at, len: EXTENSION.len() }, written_at)
                }
                Alias::Retained => {
                    let retained = opened.workspace.as_mut_ptr().cast();
                    (MutSlice { ptr: retained, len: RETAINED_BYTES }, written_at)
                }
                Alias::Written => {
                    let whole = MutSlice { ptr: output.as_mut_ptr(), len: OUTPUT_BYTES };
                    (whole, aligned_at.cast::<usize>())
                }
            };
            let parts = RuntimeTransaction {
                call: Slice { ptr: call_at, len: call.len() },
                extension: Slice { ptr: extension_at, len: EXTENSION.len() },
                implicit: lent(&vector.implicit),
            };
            let context = (&opened, &vector, &keys);
            let status = run(operation, &context, &parts, output_slice, NonNull::new(out_written));
            assert_eq!(status, Status::OverlappingRanges, "{operation:?} into {alias:?}");
            assert_eq!(written, UNWRITTEN);
            assert_eq!(call, vector.call);
            assert_eq!(extension.bytes, EXTENSION);
            assert_eq!(opened.workspace[..retained_words], retained_before);
            assert_eq!(output, [MARKER; OUTPUT_BYTES]);
        }
    }
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn runtime_extrinsic_sign_accepts_uninit_output_and_preserves_output_on_failure() {
    let opened = Opened::of(vectors::metadata::SUBTENSOR_SPEC432);
    let vector = Vector::read();
    let keys = Keys::sample();
    let parts = RuntimeTransaction {
        call: lent(&vector.call),
        extension: lent(&EXTENSION),
        implicit: lent(&vector.implicit),
    };
    for scheme in [SigningScheme::Ed25519, SigningScheme::Sr25519, SigningScheme::Ecdsa] {
        let mut raw_out = [core::mem::MaybeUninit::<u8>::uninit(); OUTPUT_BYTES];
        let mut written = 0_usize;
        let output = MutSlice { ptr: raw_out.as_mut_ptr().cast(), len: raw_out.len() };
        let status =
            sign(scheme, &opened, &keys, &parts, output, Some(NonNull::from(&mut written)));
        assert_eq!(status, Status::Ok, "{scheme:?}");
        assert!(written > 0);
        // SAFETY: `written` bytes were initialized by the sign export.
        let encoded =
            unsafe { core::slice::from_raw_parts(raw_out.as_ptr().cast::<u8>(), written) };
        assert_ne!(encoded, []);
    }
    let bad_ecdsa = Keys { private_key: EcdsaPrivateKey { bytes: [0; 32] }, ..keys };
    let mut sentinel = [MARKER; OUTPUT_BYTES];
    let mut written = UNWRITTEN;
    let failed = sign(
        SigningScheme::Ecdsa,
        &opened,
        &bad_ecdsa,
        &parts,
        MutSlice { ptr: sentinel.as_mut_ptr(), len: sentinel.len() },
        Some(NonNull::from(&mut written)),
    );
    assert_eq!(failed, Status::CryptoMalformed);
    assert_eq!((written, sentinel), (UNWRITTEN, [MARKER; OUTPUT_BYTES]));
}
