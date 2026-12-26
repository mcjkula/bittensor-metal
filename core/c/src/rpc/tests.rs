//! Tests of the RPC C exports and known-answer vectors.

use core::mem::{self, offset_of};
use core::ptr::{self, NonNull};
use core::slice;

use crate::crypto::ecdsa::H256;
use crate::crypto::sr25519::Sr25519Signature;
use crate::evm::{H160, OptionalH160};
use crate::metadata::query::MetadataRuntimeApiMethod;
use crate::rpc::btauth::{self, BtauthRequest};
use crate::rpc::evm::{self, BlockNumberOrHash, BlockSelector, EvmCall};
use crate::rpc::hex;
use crate::rpc::request::*;
use crate::rpc::response::{self, Notification, Response, RpcError};
use crate::rpc::results::*;
use crate::rpc::sequences::*;
use crate::scale::U256;
use crate::slice::{ByteSequenceExtent, MutSlice, SizeMutSlice, Slice, SliceSlice};
use crate::status::Status;

/// A request export with its other arguments bound.
type RequestEncode = fn(MutSlice, Option<NonNull<usize>>) -> Status;

/// A key request export.
type KeysEncode = unsafe extern "C" fn(
    SliceSlice,
    Option<NonNull<H256>>,
    u64,
    MutSlice,
    Option<NonNull<usize>>,
) -> Status;

/// A Frontier call request export.
type CallEncode = unsafe extern "C" fn(
    Option<NonNull<EvmCall>>,
    Option<NonNull<BlockNumberOrHash>>,
    u64,
    MutSlice,
    Option<NonNull<usize>>,
) -> Status;

/// A variable-length hex result export.
type HexDecode = unsafe extern "C" fn(Slice, MutSlice, Option<NonNull<usize>>) -> Status;

/// Bytes aligned for any carrier, for out-parameters whose padding a test compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
struct Backing<const N: usize>([u8; N]);

impl<const N: usize> Backing<N> {
    /// Every byte the marker.
    const fn marked() -> Self {
        Self([MARKER; N])
    }

    /// The out-parameter of a `T` at the start.
    fn pointer<T>(&mut self) -> NonNull<T> {
        NonNull::from(&mut self.0).cast()
    }

    /// Writes `value` at byte `offset`, a multiple of its alignment.
    fn put<T>(&mut self, offset: usize, value: T) {
        assert!(offset.checked_add(size_of::<T>()).is_some_and(|end| end <= N), "inside");
        let at = self.pointer::<u8>().as_ptr().wrapping_byte_add(offset).cast::<T>();
        // SAFETY: the value lies inside the backing, aligned as the caller places it.
        unsafe { at.write(value) };
    }
}

/// The room `expect_required` lends.
const REQUIRED_ROOM: usize = 1024;

/// The byte the tests fill their buffers with, to see which bytes an export writes.
const MARKER: u8 = 0xA5;

/// The marker in every byte of a word.
const MARKER_WORD: usize = usize::from_le_bytes([MARKER; size_of::<usize>()]);

/// An SS58 address the tests sign as.
const SENDER: &[u8] = b"5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu";

/// The mutable slice of no bytes.
const NO_ROOM: MutSlice = MutSlice { ptr: ptr::null_mut(), len: 0 };

/// No length slots.
const NO_LENGTHS: SizeMutSlice = SizeMutSlice { ptr: ptr::null_mut(), len: 0 };

/// A header object with one digest log, `0x01`.
const HEADER_ONE_LOG: &[u8] = br#"{"parentHash":"0x1111111111111111111111111111111111111111111111111111111111111111","number":"0x2a","stateRoot":"0x2222222222222222222222222222222222222222222222222222222222222222","extrinsicsRoot":"0x3333333333333333333333333333333333333333333333333333333333333333","digest":{"logs":["0x01"]}}"#;

/// The hash of `0x11` bytes the requests name.
const HASH: H256 = H256 { bytes: [0x11; 32] };

/// The bytes of the keys the requests name.
const KEY_BYTES: [u8; 3] = [0xAA, 0xBB, 0xCC];

/// The keys a caller could ask for, at most, by a slice count.
const MAX_KEY_COUNT: usize = usize::MAX / size_of::<Slice>();

/// The offset of the second key's length in an array of keys.
const SECOND_LENGTH_OFFSET: usize = size_of::<Slice>() + size_of::<usize>();

/// Hex digits of an sr25519 signature.
const SIGNATURE_HEX: usize = 128;

/// A hex result of two bytes.
const HEX_JSON: &[u8] = br#""0x0102""#;

const _: () = assert!(size_of::<Backing<8>>() == 8);

/// The slice that lends `bytes`.
const fn lend(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// The mutable slice that lends `bytes`.
const fn room(bytes: &mut [u8]) -> MutSlice {
    MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
}

/// The `len` bytes at `offset` of `output`, lent through the output's own pointer so that the
/// export receives the two as one C caller would.
const fn within(output: MutSlice, offset: usize, len: usize) -> Slice {
    Slice { ptr: output.ptr.cast_const().wrapping_add(offset), len }
}

/// The length slots of `values`.
const fn lengths(values: &mut [usize]) -> SizeMutSlice {
    SizeMutSlice { ptr: values.as_mut_ptr(), len: values.len() }
}

/// The bytes `lent` lends back from a test buffer.
fn text<'buffer>(lent: Slice) -> &'buffer [u8] {
    if lent.len == 0 {
        return &[];
    }
    // SAFETY: the exports lend parts of test buffers that outlive the assertion.
    unsafe { slice::from_raw_parts(lent.ptr, lent.len) }
}

/// The address `offset` bytes before the last, as a pointer that is never read.
fn near_end<T>(offset: usize) -> Option<NonNull<T>> {
    NonNull::new(ptr::without_provenance_mut(usize::MAX.wrapping_sub(offset)))
}

/// Copies `bytes` to the start of `target`.
fn fill(bytes: &[u8], target: &mut [u8]) {
    // reason: a test fills no more bytes than the target holds.
    for (slot, byte) in target.iter_mut().zip(bytes) {
        *slot = *byte;
    }
}

/// The pointer `bytes` past `at`, to a `U`.
fn shifted<T, U>(at: NonNull<T>, bytes: usize) -> Option<NonNull<U>> {
    NonNull::new(at.as_ptr().wrapping_byte_add(bytes).cast())
}

/// Calls `encode` with room one byte short of `required` and checks it reports the length and
/// leaves the room.
fn expect_required(encode: RequestEncode, required: usize) {
    let mut output = [MARKER; REQUIRED_ROOM];
    let mut written = MARKER_WORD;
    let short = MutSlice { ptr: output.as_mut_ptr(), len: required.saturating_sub(1) };
    assert_eq!(encode(short, Some(NonNull::from(&mut written))), Status::OutputTooSmall);
    assert_eq!((written, output), (required, [MARKER; REQUIRED_ROOM]));
}

/// Checks each request export against its exact JSON and its required length.
fn expect_requests(cases: &[(RequestEncode, &[u8])]) {
    let mut output = [0_u8; REQUIRED_ROOM];
    let mut written = 0_usize;
    for &(encode, expected) in cases {
        assert_eq!(encode(room(&mut output), Some(NonNull::from(&mut written))), Status::Ok);
        assert_eq!(output.get(..written), Some(expected));
        expect_required(encode, written);
    }
}

/// Checks `encode` rejects key arrays and lent keys that are not admissible, before writing.
fn expect_keys_admitted(encode: KeysEncode) {
    let mut status: Status;
    let backing = Backing::<40>::marked();
    let unaligned = SliceSlice { ptr: backing.0[1..].as_ptr().cast(), len: 2 };
    for capacity in [1, 256] {
        let mut output = [MARKER; 256];
        let mut written = MARKER_WORD;
        let lent = MutSlice { ptr: output.as_mut_ptr(), len: capacity };
        // SAFETY: every carrier lends a live test buffer or one the export rejects unread.
        status = unsafe { encode(unaligned, None, 1, lent, Some(NonNull::from(&mut written))) };
        assert_eq!(
            (status, output, written, backing),
            (Status::MisalignedBuffer, [MARKER; 256], MARKER_WORD, Backing::marked())
        );
    }
    let descriptors = [lend(b"a"), lend(b"b")];
    let mut output = [MARKER; 256];
    let mut written = MARKER_WORD;
    for invalid in [
        SliceSlice { ptr: ptr::null(), len: 1 },
        SliceSlice { ptr: descriptors.as_ptr(), len: usize::MAX },
        SliceSlice { ptr: descriptors.as_ptr(), len: MAX_KEY_COUNT },
    ] {
        // SAFETY: as above.
        status = unsafe {
            encode(invalid, None, 1, room(&mut output), Some(NonNull::from(&mut written)))
        };
        assert_eq!(
            (status, output, written),
            (Status::InvalidArgument, [MARKER; 256], MARKER_WORD)
        );
    }
    for invalid_child in
        [Slice { ptr: ptr::null(), len: 1 }, Slice { ptr: b"b".as_ptr(), len: usize::MAX }]
    {
        let children = [lend(b"a"), invalid_child];
        let keys = SliceSlice { ptr: children.as_ptr(), len: 2 };
        // SAFETY: as above.
        status =
            unsafe { encode(keys, None, 1, room(&mut output), Some(NonNull::from(&mut written))) };
        assert_eq!(
            (status, output, written),
            (Status::InvalidArgument, [MARKER; 256], MARKER_WORD)
        );
    }
    for empty in
        [SliceSlice { ptr: unaligned.ptr, len: 0 }, SliceSlice { ptr: ptr::null(), len: 0 }]
    {
        // SAFETY: as above.
        status =
            unsafe { encode(empty, None, 1, room(&mut output), Some(NonNull::from(&mut written))) };
        assert_eq!(status, Status::Ok);
    }
}

/// Checks `encode` writes key requests, reports their length, and rejects overlap.
fn expect_keys_separated(encode: KeysEncode) {
    let mut status: Status;
    let mut descriptors = [lend(b"a"), lend(b"b")];
    let aligned = SliceSlice { ptr: descriptors.as_ptr(), len: 2 };
    let mut output = [MARKER; 256];
    let mut written = MARKER_WORD;
    // SAFETY: every carrier lends a live test buffer.
    status =
        unsafe { encode(aligned, None, 1, room(&mut output), Some(NonNull::from(&mut written))) };
    assert_eq!(status, Status::Ok);
    let required = written;
    output = [MARKER; 256];
    // SAFETY: as above.
    status = unsafe {
        encode(aligned, None, 1, room(&mut output[..1]), Some(NonNull::from(&mut written)))
    };
    assert_eq!((status, output, written), (Status::OutputTooSmall, [MARKER; 256], required));
    let descriptors_at = NonNull::from(&mut descriptors);
    let lent_keys = SliceSlice { ptr: descriptors_at.as_ptr().cast(), len: 2 };
    let length_at = shifted(descriptors_at, SECOND_LENGTH_OFFSET);
    // SAFETY: as above.
    status = unsafe { encode(lent_keys, None, 1, room(&mut output), length_at) };
    assert_eq!(status, Status::OverlappingRanges);
    assert_eq!((text(descriptors[0]), text(descriptors[1])), (&b"a"[..], &b"b"[..]));
    fill(b"a", &mut output[128..]);
    let overlap_before = output;
    let whole = room(&mut output);
    let inside = [lend(b"a"), within(whole, 128, 1)];
    let keys = SliceSlice { ptr: inside.as_ptr(), len: 2 };
    written = MARKER_WORD;
    // SAFETY: as above.
    status = unsafe { encode(keys, None, 1, whole, Some(NonNull::from(&mut written))) };
    assert_eq!((status, output, written), (Status::OverlappingRanges, overlap_before, MARKER_WORD));
}

/// `chain_getBlockHash` at block 42.
fn block_hash_at_number(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    let number = 42_u64;
    // SAFETY: every carrier lends a live test buffer.
    unsafe {
        bittensor_metal_rpc_chain_get_block_hash_request_encode(
            Some(NonNull::from(&number)),
            1,
            output,
            out_written,
        )
    }
}

/// `chain_getBlockHash` at the best block.
fn block_hash_latest(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    // SAFETY: every carrier lends a live test buffer.
    unsafe { bittensor_metal_rpc_chain_get_block_hash_request_encode(None, 1, output, out_written) }
}

/// `chain_getFinalizedHead`.
fn finalized_head(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    // SAFETY: every carrier lends a live test buffer.
    unsafe { bittensor_metal_rpc_chain_get_finalized_head_request_encode(2, output, out_written) }
}

/// `chain_getHeader` at `HASH`.
fn header_at(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    // SAFETY: every carrier lends a live test buffer.
    unsafe {
        bittensor_metal_rpc_chain_get_header_request_encode(
            Some(NonNull::from(&HASH)),
            3,
            output,
            out_written,
        )
    }
}

/// `chain_getBlock` at the best block.
fn block_latest(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    // SAFETY: every carrier lends a live test buffer.
    unsafe { bittensor_metal_rpc_chain_get_block_request_encode(None, 4, output, out_written) }
}

/// `state_getKeysPaged` at `HASH`.
fn keys_paged_at(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    // SAFETY: every carrier lends a live test buffer.
    unsafe {
        bittensor_metal_rpc_state_get_keys_paged_request_encode(
            lend(&KEY_BYTES),
            2,
            None,
            Some(NonNull::from(&HASH)),
            8,
            output,
            out_written,
        )
    }
}

/// `state_queryStorageAt` of the two keys at `HASH`.
fn storage_at(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    let keys = [lend(&KEY_BYTES[..2]), lend(&KEY_BYTES[2..])];
    let sequence = SliceSlice { ptr: keys.as_ptr(), len: keys.len() };
    // SAFETY: every carrier lends a live test buffer.
    unsafe {
        bittensor_metal_rpc_state_query_storage_at_request_encode(
            sequence,
            Some(NonNull::from(&HASH)),
            9,
            output,
            out_written,
        )
    }
}

/// `state_getReadProof` of the two keys at the best block.
fn read_proof_latest(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    let keys = [lend(&KEY_BYTES[..2]), lend(&KEY_BYTES[2..])];
    let sequence = SliceSlice { ptr: keys.as_ptr(), len: keys.len() };
    // SAFETY: every carrier lends a live test buffer.
    unsafe {
        bittensor_metal_rpc_state_get_read_proof_request_encode(
            sequence,
            None,
            10,
            output,
            out_written,
        )
    }
}

/// `payment_queryInfo` at `HASH`.
fn query_info_at(output: MutSlice, out_written: Option<NonNull<usize>>) -> Status {
    // SAFETY: every carrier lends a live test buffer.
    unsafe {
        bittensor_metal_rpc_payment_query_info_request_encode(
            lend(&[1, 2]),
            Some(NonNull::from(&HASH)),
            10,
            output,
            out_written,
        )
    }
}

#[test]
fn hex_owns_optional_prefix_transport_encoding() {
    let mut status: Status;
    let value = [0x00, 0xFF];
    let mut encoded = [0_u8; 4];
    let mut written = 0_usize;
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        hex::bittensor_metal_rpc_hex_encode(
            lend(&value),
            room(&mut encoded),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, &encoded), (Status::Ok, b"00ff"));
    let mut decoded = [MARKER; 2];
    // SAFETY: as above.
    status = unsafe {
        hex::bittensor_metal_rpc_hex_decode(
            lend(b"0x00ff"),
            room(&mut decoded),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, decoded), (Status::Ok, value));
    let mut short = [MARKER; 3];
    written = MARKER_WORD;
    // SAFETY: as above.
    status = unsafe {
        hex::bittensor_metal_rpc_hex_encode(
            lend(&value),
            room(&mut short),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, written, short), (Status::OutputTooSmall, 4, [MARKER; 3]));
    // SAFETY: as above.
    status = unsafe {
        hex::bittensor_metal_rpc_hex_decode(
            lend(b"0x0"),
            room(&mut short),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, written), (Status::RpcResultMalformed, 4));
    // SAFETY: as above.
    status = unsafe {
        hex::bittensor_metal_rpc_hex_decode(
            lend(b"00gg00gg"),
            room(&mut short),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, written, short), (Status::OutputTooSmall, 4, [MARKER; 3]));
}

#[test]
fn full_request_id_domain_round_trips() {
    let mut status: Status;
    let mut request = [0_u8; 96];
    let mut written = 0_usize;
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_state_get_runtime_version_request_encode(
            None,
            u64::MAX,
            room(&mut request),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(
        request.get(..written),
        Some(&br#"{"jsonrpc":"2.0","id":18446744073709551615,"method":"state_getRuntimeVersion","params":[null]}"#[..])
    );
    let response = br#"{"jsonrpc":"2.0","id":18446744073709551615,"result":"0x00"}"#;
    let mut decoded = Response { json: lend(b""), kind: MARKER, error_code: 1 };
    // SAFETY: as above.
    status = unsafe {
        response::bittensor_metal_rpc_response_decode(
            lend(response),
            u64::MAX,
            Some(NonNull::from(&mut decoded)),
        )
    };
    assert_eq!((status, text(decoded.json)), (Status::Ok, &br#""0x00""#[..]));
    assert_eq!((decoded.kind, decoded.error_code), (response::RESPONSE_RESULT, 0));
}

#[test]
fn each_exact_high_frequency_request() {
    let mut status: Status;
    let mut output = [0_u8; 512];
    let mut written = 0_usize;
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_state_get_storage_request_encode(
            lend(&[0xAA, 0xBB]),
            None,
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(
        output.get(..written),
        Some(
            &br#"{"jsonrpc":"2.0","id":1,"method":"state_getStorage","params":["0xaabb",null]}"#[..]
        )
    );
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_author_submit_extrinsic_request_encode(
            lend(&[1, 2]),
            2,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(
        output.get(..written),
        Some(
            &br#"{"jsonrpc":"2.0","id":2,"method":"author_submitExtrinsic","params":["0x0102"]}"#[..]
        )
    );
}

#[test]
fn chain_block_request_variants() {
    expect_requests(&[
        (block_hash_at_number, br#"{"jsonrpc":"2.0","id":1,"method":"chain_getBlockHash","params":[42]}"#),
        (block_hash_latest, br#"{"jsonrpc":"2.0","id":1,"method":"chain_getBlockHash","params":[null]}"#),
        (finalized_head, br#"{"jsonrpc":"2.0","id":2,"method":"chain_getFinalizedHead","params":[]}"#),
        (
            header_at,
            br#"{"jsonrpc":"2.0","id":3,"method":"chain_getHeader","params":["0x1111111111111111111111111111111111111111111111111111111111111111"]}"#,
        ),
        (block_latest, br#"{"jsonrpc":"2.0","id":4,"method":"chain_getBlock","params":[null]}"#),
    ]);
}

#[test]
fn chain_state_request_variants() {
    expect_requests(&[
        (
            keys_paged_at,
            br#"{"jsonrpc":"2.0","id":8,"method":"state_getKeysPaged","params":["0xaabbcc",2,null,"0x1111111111111111111111111111111111111111111111111111111111111111"]}"#,
        ),
        (
            storage_at,
            br#"{"jsonrpc":"2.0","id":9,"method":"state_queryStorageAt","params":[["0xaabb","0xcc"],"0x1111111111111111111111111111111111111111111111111111111111111111"]}"#,
        ),
        (
            read_proof_latest,
            br#"{"jsonrpc":"2.0","id":10,"method":"state_getReadProof","params":[["0xaabb","0xcc"],null]}"#,
        ),
        (
            query_info_at,
            br#"{"jsonrpc":"2.0","id":10,"method":"payment_queryInfo","params":["0x0102","0x1111111111111111111111111111111111111111111111111111111111111111"]}"#,
        ),
    ]);
}

#[test]
fn method_carriers_reject_before_writing() {
    let mut status: Status;
    let mut output = [MARKER; 256];
    let mut written = MARKER_WORD;
    fill(&[0xAA], &mut output[224..]);
    let lent = room(&mut output);
    // SAFETY: every carrier lends a live test buffer or a pointer the export rejects unread.
    status = unsafe {
        bittensor_metal_rpc_system_account_next_index_request_encode(
            within(lent, 224, 1),
            1,
            lent,
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, written), (Status::OverlappingRanges, MARKER_WORD));
    fill(&[MARKER], &mut output[224..]);
    assert_eq!(output, [MARKER; 256]);

    let mut overlap = Backing::<64>([0; 64]);
    let whole = MutSlice { ptr: overlap.0.as_mut_ptr(), len: 64 };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_header_request_encode(
            Some(overlap.pointer()),
            1,
            whole,
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, overlap.0), (Status::OverlappingRanges, [0; 64]));

    let invalid_start = Slice { ptr: ptr::null(), len: 1 };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_get_keys_paged_request_encode(
            lend(b""),
            1,
            Some(NonNull::from(&invalid_start)),
            None,
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, output, written), (Status::InvalidArgument, [MARKER; 256], MARKER_WORD));
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_block_hash_request_encode(
            near_end(3),
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, output, written), (Status::InvalidArgument, [MARKER; 256], MARKER_WORD));
}

#[test]
fn shared_out_parameters_reject_before_writing() {
    let mut status: Status;
    let mut output = [MARKER; 256];
    let mut written = MARKER_WORD;
    let mut number = Backing::<8>::marked();
    number.put(0, 42_u64);
    let number_before = number;
    let number_bytes = MutSlice { ptr: number.0.as_mut_ptr(), len: 8 };
    // SAFETY: every carrier lends a live test buffer or a pointer the export rejects unread.
    status = unsafe {
        bittensor_metal_rpc_chain_get_block_hash_request_encode(
            Some(number.pointer()),
            1,
            number_bytes,
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, number, written), (Status::OverlappingRanges, number_before, MARKER_WORD));

    let mut shared = Backing::<32>::marked();
    let shared_at = shared.pointer::<u8>();
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_header_request_encode(
            Some(shared_at.cast()),
            1,
            room(&mut output),
            Some(shared_at.cast()),
        )
    };
    assert_eq!(
        (status, shared, output),
        (Status::OverlappingRanges, Backing::<32>::marked(), [MARKER; 256])
    );
}

#[test]
fn btauth_receiver_rejects_before_writing() {
    let mut status: Status;
    let mut output = [MARKER; 256];
    let mut written = MARKER_WORD;
    let bad_request = BtauthRequest {
        method: lend(b"post"),
        target: lend(b"/"),
        body: lend(b""),
        nonce_ns: 0,
        sender: lend(SENDER),
        receiver: near_end(7),
    };
    // SAFETY: every carrier lends a live test buffer or a pointer the export rejects unread.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_payload_sr25519_encode(
            Some(NonNull::from(&bad_request)),
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, output, written), (Status::InvalidArgument, [MARKER; 256], MARKER_WORD));
    let mut receiver = Backing::<16>::marked();
    receiver.put(0, lend(SENDER));
    let receiver_before = receiver;
    let receiver_at = receiver.pointer::<u8>();
    let overlap_request = BtauthRequest {
        method: lend(b"post"),
        target: lend(b"/"),
        body: lend(b""),
        nonce_ns: 0,
        sender: lend(SENDER),
        receiver: Some(receiver_at.cast()),
    };
    // SAFETY: as above.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_payload_sr25519_encode(
            Some(NonNull::from(&overlap_request)),
            room(&mut output),
            shifted(receiver_at, size_of::<usize>()),
        )
    };
    assert_eq!(
        (status, receiver, output),
        (Status::OverlappingRanges, receiver_before, [MARKER; 256])
    );
}

#[test]
fn request_failure_leaves_outputs() {
    let mut status: Status;
    let expected =
        br#"{"jsonrpc":"2.0","id":1,"method":"state_getRuntimeVersion","params":[null]}"#;
    let mut short = [MARKER; 74];
    let mut written = MARKER_WORD;
    // SAFETY: every carrier lends a live test buffer or a pointer the export rejects unread.
    status = unsafe {
        bittensor_metal_rpc_state_get_runtime_version_request_encode(
            None,
            1,
            room(&mut short),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, short, written), (Status::OutputTooSmall, [MARKER; 74], expected.len()));

    let mut output = [MARKER; 128];
    written = MARKER_WORD;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_call_request_encode(
            None,
            lend(b""),
            None,
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, output, written), (Status::InvalidArgument, [MARKER; 128], MARKER_WORD));
    let length = usize::MAX / 2 + 1;
    let payload = Slice { ptr: ptr::without_provenance(usize::MAX - length), len: length };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_author_submit_extrinsic_request_encode(
            payload,
            1,
            NO_ROOM,
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, written), (Status::InvalidArgument, MARKER_WORD));
}

#[test]
fn method_failure_leaves_outputs() {
    let mut status: Status;
    let mut written = MARKER_WORD;
    let mut method = Backing::<128>::marked();
    let names = MetadataRuntimeApiMethod {
        api_name: lend(b"AccountNonceApi"),
        method_name: lend(b"account_nonce"),
    };
    method.put(0, names);
    let method_before = method;
    let method_bytes = MutSlice { ptr: method.0.as_mut_ptr(), len: 128 };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_state_call_request_encode(
            Some(method.pointer()),
            lend(b""),
            None,
            1,
            method_bytes,
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, method, written), (Status::OverlappingRanges, method_before, MARKER_WORD));

    let mut output = [MARKER; 128];
    let invalid_utf8 = MetadataRuntimeApiMethod { api_name: lend(&[0xFF]), method_name: lend(b"") };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_call_request_encode(
            Some(NonNull::from(&invalid_utf8)),
            lend(b""),
            None,
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, output, written), (Status::InvalidArgument, [MARKER; 128], MARKER_WORD));

    fill(b"metal", &mut output[96..]);
    let overlapping_before = output;
    let whole = room(&mut output);
    let inside =
        MetadataRuntimeApiMethod { api_name: within(whole, 96, 5), method_name: lend(b"") };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_call_request_encode(
            Some(NonNull::from(&inside)),
            lend(b""),
            None,
            1,
            whole,
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(
        (status, output, written),
        (Status::OverlappingRanges, overlapping_before, MARKER_WORD)
    );
}

#[test]
fn key_arrays_admit_alignment_before_elements() {
    let encodes: [KeysEncode; 2] = [
        bittensor_metal_rpc_state_query_storage_at_request_encode,
        bittensor_metal_rpc_state_get_read_proof_request_encode,
    ];
    for encode in encodes {
        expect_keys_admitted(encode);
        expect_keys_separated(encode);
    }
}

#[test]
fn response_failure_leaves_outputs() {
    let mut status: Status;
    let mut response =
        Response { json: lend(b"sentinel"), kind: response::RESPONSE_ERROR, error_code: -0x1234 };
    let truncated = br#"{"jsonrpc":"2.0","id":1,"result":"0x00","late":"#;
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        response::bittensor_metal_rpc_response_decode(
            lend(truncated),
            1,
            Some(NonNull::from(&mut response)),
        )
    };
    assert_eq!(status, Status::RpcJsonMalformed);
    assert_eq!(
        (text(response.json), response.kind, response.error_code),
        (&b"sentinel"[..], response::RESPONSE_ERROR, -0x1234)
    );
    let valid = br#"{"jsonrpc":"2.0","id":1,"result":"0x0001"}"#;
    // SAFETY: as above.
    status = unsafe {
        response::bittensor_metal_rpc_response_decode(
            lend(valid),
            1,
            Some(NonNull::from(&mut response)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(
        (text(response.json), response.kind, response.error_code),
        (&br#""0x0001""#[..], response::RESPONSE_RESULT, 0)
    );
    let error = br#"{"jsonrpc":"2.0","id":1,"error":{"code":-1,"message":"metal"}}"#;
    // SAFETY: as above.
    status = unsafe {
        response::bittensor_metal_rpc_response_decode(
            lend(error),
            1,
            Some(NonNull::from(&mut response)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(
        (text(response.json), response.kind, response.error_code),
        (&br#"{"code":-1,"message":"metal"}"#[..], response::RESPONSE_ERROR, -1)
    );
}

#[test]
fn hex_result_failure_leaves_outputs() {
    let mut status: Status;
    let json = lend(br#""0x0001""#);
    let mut short = [MARKER];
    let mut written = MARKER_WORD;
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_state_call_result_decode(
            json,
            room(&mut short),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, written, short), (Status::OutputTooSmall, 2, [MARKER]));
    let mut storage = OptionalStorageValueExtent { byte_count: MARKER_WORD, present: MARKER };
    let found = OptionalStorageValueExtent { byte_count: 2, present: 1 };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_get_storage_result_decode(
            json,
            room(&mut short),
            Some(NonNull::from(&mut storage)),
        )
    };
    assert_eq!((status, short, storage), (Status::OutputTooSmall, [MARKER], found));

    let malformed = lend(br#""0x00gg""#);
    let mut decoded = [MARKER; 2];
    written = MARKER_WORD;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_call_result_decode(
            malformed,
            room(&mut decoded),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, decoded, written), (Status::RpcResultMalformed, [MARKER; 2], MARKER_WORD));
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_get_storage_result_decode(
            malformed,
            room(&mut decoded),
            Some(NonNull::from(&mut storage)),
        )
    };
    assert_eq!((status, decoded, storage), (Status::RpcResultMalformed, [MARKER; 2], found));
}

#[test]
fn error_result_borrows_the_exact_message() {
    let mut status: Status;
    let json = br#"{"code":-32601,"message":"method not found"}"#;
    let mut decoded = RpcError { code: 0x5A, message: Slice { ptr: ptr::null(), len: 0xA5 } };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        response::bittensor_metal_rpc_error_result_decode(
            lend(json),
            Some(NonNull::from(&mut decoded)),
        )
    };
    assert_eq!(
        (status, decoded.code, text(decoded.message)),
        (Status::Ok, -32601, &b"method not found"[..])
    );
    decoded = RpcError { code: 0x5A, message: Slice { ptr: ptr::null(), len: 0xA5 } };
    let incomplete = lend(br#"{"code":-32601}"#);
    // SAFETY: as above.
    status = unsafe {
        response::bittensor_metal_rpc_error_result_decode(
            incomplete,
            Some(NonNull::from(&mut decoded)),
        )
    };
    assert_eq!(
        (status, decoded.code, decoded.message.len),
        (Status::RpcResultMalformed, 0x5A, 0xA5)
    );
}

#[test]
fn storage_result_keeps_optional_presence() {
    let mut status: Status;
    let mut output = [MARKER; 2];
    let mut storage = OptionalStorageValueExtent { byte_count: MARKER_WORD, present: MARKER };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_state_get_storage_result_decode(
            lend(HEX_JSON),
            room(&mut output),
            Some(NonNull::from(&mut storage)),
        )
    };
    let found = OptionalStorageValueExtent { byte_count: 2, present: 1 };
    assert_eq!((status, output, storage), (Status::Ok, [1, 2], found));
    output = [MARKER; 2];
    storage = OptionalStorageValueExtent { byte_count: MARKER_WORD, present: MARKER };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_get_storage_result_decode(
            lend(b"null"),
            room(&mut output),
            Some(NonNull::from(&mut storage)),
        )
    };
    let absent = OptionalStorageValueExtent { byte_count: 0, present: 0 };
    assert_eq!((status, output, storage), (Status::Ok, [MARKER; 2], absent));
}

#[test]
fn hash_results_keep_exact_hashes() {
    let mut status: Status;
    let hash_json =
        lend(br#""0xabababababababababababababababababababababababababababababababab""#);
    let mut hash = H256 { bytes: [0; 32] };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_author_submit_extrinsic_result_decode(
            hash_json,
            Some(NonNull::from(&mut hash)),
        )
    };
    assert_eq!((status, hash.bytes), (Status::Ok, [0xAB; 32]));
    hash = H256 { bytes: [0; 32] };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_finalized_head_result_decode(
            hash_json,
            Some(NonNull::from(&mut hash)),
        )
    };
    assert_eq!((status, hash.bytes), (Status::Ok, [0xAB; 32]));
    let mut index = 0_u64;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_system_account_next_index_result_decode(
            lend(b"42"),
            Some(NonNull::from(&mut index)),
        )
    };
    assert_eq!((status, index), (Status::Ok, 42));
    let mut optional = OptionalH256 { value: H256 { bytes: [MARKER; 32] }, present: MARKER };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_block_hash_result_decode(
            lend(b"null"),
            Some(NonNull::from(&mut optional)),
        )
    };
    assert_eq!((status, optional.value.bytes, optional.present), (Status::Ok, [0; 32], 0));
    optional = OptionalH256 { value: H256 { bytes: [MARKER; 32] }, present: MARKER };
    let zero = lend(br#""0x0000000000000000000000000000000000000000000000000000000000000000""#);
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_block_hash_result_decode(
            zero,
            Some(NonNull::from(&mut optional)),
        )
    };
    assert_eq!((status, optional.value.bytes, optional.present), (Status::Ok, [0; 32], 1));
}

#[test]
fn header_reports_its_extent_when_short() {
    let mut header = Backing::<{ size_of::<OptionalHeader>() }>::marked();
    let mut expected = header;
    let one = ByteSequenceExtent { count: 1, byte_count: 1 };
    expected.put(offset_of!(OptionalHeader, value.digest), one);
    let mut digest = [MARKER];
    // SAFETY: every carrier lends a live test buffer.
    let status = unsafe {
        bittensor_metal_rpc_chain_get_header_result_decode(
            lend(HEADER_ONE_LOG),
            room(&mut digest),
            NO_LENGTHS,
            Some(header.pointer()),
        )
    };
    assert_eq!((status, digest, header), (Status::OutputTooSmall, [MARKER], expected));
}

#[test]
fn absent_header_and_block_zero_every_byte() {
    let mut status: Status;
    let mut header = Backing::<{ size_of::<OptionalHeader>() }>::marked();
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_chain_get_header_result_decode(
            lend(b"null"),
            NO_ROOM,
            NO_LENGTHS,
            Some(header.pointer()),
        )
    };
    assert_eq!((status, header), (Status::Ok, Backing([0; size_of::<OptionalHeader>()])));
    let mut block = Backing::<{ size_of::<OptionalBlock>() }>::marked();
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_block_result_decode(
            lend(b"null"),
            NO_ROOM,
            NO_LENGTHS,
            NO_ROOM,
            NO_LENGTHS,
            Some(block.pointer()),
        )
    };
    assert_eq!((status, block), (Status::Ok, Backing([0; size_of::<OptionalBlock>()])));
}

#[test]
fn block_reports_its_extents_when_short() {
    let json = br#"{"block":{"header":{"parentHash":"0x1111111111111111111111111111111111111111111111111111111111111111","number":"0x2a","stateRoot":"0x2222222222222222222222222222222222222222222222222222222222222222","extrinsicsRoot":"0x3333333333333333333333333333333333333333333333333333333333333333","digest":{"logs":["0x01"]}},"extrinsics":["0x02"]},"justifications":null}"#;
    let mut block = Backing::<{ size_of::<OptionalBlock>() }>::marked();
    let mut expected = block;
    let one = ByteSequenceExtent { count: 1, byte_count: 1 };
    expected.put(offset_of!(OptionalBlock, value.header.digest), one);
    expected.put(offset_of!(OptionalBlock, value.extrinsics), one);
    let mut digest = [MARKER];
    let mut digest_lengths = [MARKER_WORD];
    // SAFETY: every carrier lends a live test buffer.
    let status = unsafe {
        bittensor_metal_rpc_chain_get_block_result_decode(
            lend(json),
            room(&mut digest),
            lengths(&mut digest_lengths),
            NO_ROOM,
            NO_LENGTHS,
            Some(block.pointer()),
        )
    };
    assert_eq!(
        (status, digest, digest_lengths, block),
        (Status::OutputTooSmall, [MARKER], [MARKER_WORD], expected)
    );
}

#[test]
fn keys_report_their_extent_when_short() {
    let mut extent = ByteSequenceExtent { count: MARKER_WORD, byte_count: MARKER_WORD };
    let mut output = [MARKER];
    // SAFETY: every carrier lends a live test buffer.
    let status = unsafe {
        bittensor_metal_rpc_state_get_keys_paged_result_decode(
            lend(br#"["0x01"]"#),
            room(&mut output),
            NO_LENGTHS,
            Some(NonNull::from(&mut extent)),
        )
    };
    let one = ByteSequenceExtent { count: 1, byte_count: 1 };
    assert_eq!((status, output, extent), (Status::OutputTooSmall, [MARKER], one));
}

#[test]
fn runtime_version_failure_leaves_its_output() {
    let json = br#"{"specName":"node","implName":"impl","authoringVersion":1,"specVersion":2,"implVersion":3,"apis":[["0x0102030405060708",4]],"#;
    let mut version = Backing::<{ size_of::<RuntimeVersion>() }>::marked();
    // SAFETY: every carrier lends a live test buffer.
    let status = unsafe {
        bittensor_metal_rpc_state_get_runtime_version_result_decode(
            lend(json),
            Some(version.pointer()),
        )
    };
    assert_eq!((status, version), (Status::RpcResultMalformed, Backing::marked()));
}

#[test]
fn storage_changes_report_their_extent_when_short() {
    let json = br#"[{"block":"0x1111111111111111111111111111111111111111111111111111111111111111","changes":[["0x01","0x02"]]}]"#;
    let mut extent = StorageChangeExtent {
        block_count: MARKER_WORD,
        change_count: MARKER_WORD,
        byte_count: MARKER_WORD,
    };
    let mut blocks = [H256 { bytes: [MARKER; 32] }];
    let block_slots = H256MutSlice { ptr: blocks.as_mut_ptr(), len: 1 };
    let no_changes = StorageChangeMutSlice { ptr: ptr::null_mut(), len: 0 };
    // SAFETY: every carrier lends a live test buffer.
    let status = unsafe {
        bittensor_metal_rpc_state_query_storage_at_result_decode(
            lend(json),
            block_slots,
            no_changes,
            NO_ROOM,
            Some(NonNull::from(&mut extent)),
        )
    };
    let reported = StorageChangeExtent { block_count: 1, change_count: 1, byte_count: 2 };
    assert_eq!(
        (status, blocks, extent),
        (Status::OutputTooSmall, [H256 { bytes: [MARKER; 32] }], reported)
    );
}

#[test]
fn read_proof_reports_its_extent_when_short() {
    let json = br#"{"at":"0x2222222222222222222222222222222222222222222222222222222222222222","proof":["0x01"]}"#;
    let mut proof = Backing::<{ size_of::<ReadProof>() }>::marked();
    let mut expected = proof;
    expected.put(offset_of!(ReadProof, proof), ByteSequenceExtent { count: 1, byte_count: 1 });
    let mut output = [MARKER];
    // SAFETY: every carrier lends a live test buffer.
    let status = unsafe {
        bittensor_metal_rpc_state_get_read_proof_result_decode(
            lend(json),
            room(&mut output),
            NO_LENGTHS,
            Some(proof.pointer()),
        )
    };
    assert_eq!((status, output, proof), (Status::OutputTooSmall, [MARKER], expected));
}

#[test]
fn block_selector_alignment_rejects_atomically() {
    let mut status: Status;
    let mut block = Backing::<{ size_of::<BlockNumberOrHash>() + 8 }>::marked();
    let unaligned = shifted(block.pointer::<u8>(), 1);
    let address = H160 { bytes: [0x11; 20] };
    let mut output = [MARKER; 256];
    let mut written = MARKER_WORD;
    // SAFETY: every carrier lends a live test buffer or one the export rejects unread.
    status = unsafe {
        evm::bittensor_metal_rpc_eth_get_transaction_count_request_encode(
            Some(NonNull::from(&address)),
            unaligned,
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, output, written), (Status::MisalignedBuffer, [MARKER; 256], MARKER_WORD));
    let absent = OptionalH160 { value: H160 { bytes: [0; 20] }, present: 0 };
    let call = EvmCall {
        from: absent,
        to: absent,
        value_le: U256 { bytes: [0; 32] },
        data: Slice { ptr: ptr::null(), len: 0 },
        value_present: 0,
    };
    let encodes: [CallEncode; 2] = [
        evm::bittensor_metal_rpc_eth_call_request_encode,
        evm::bittensor_metal_rpc_eth_estimate_gas_request_encode,
    ];
    for encode in encodes {
        let call_at = Some(NonNull::from(&call));
        // SAFETY: as above.
        status = unsafe {
            encode(call_at, unaligned, 1, room(&mut output), Some(NonNull::from(&mut written)))
        };
        assert_eq!(
            (status, output, written),
            (Status::MisalignedBuffer, [MARKER; 256], MARKER_WORD)
        );
    }
    assert_eq!(block, Backing::marked());
    let latest = BlockNumberOrHash { kind: evm::BLOCK_LATEST, value: BlockSelector { number: 0 } };
    // SAFETY: as above.
    status = unsafe {
        evm::bittensor_metal_rpc_eth_call_request_encode(
            Some(NonNull::from(&call)),
            Some(NonNull::from(&latest)),
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(
        output.get(..written),
        Some(
            &br#"{"jsonrpc":"2.0","id":1,"method":"eth_call","params":[{"data":"0x"},"latest"]}"#[..]
        )
    );
}

#[test]
fn null_id_errors_keep_code_and_borrowed_json() {
    let mut status: Status;
    let input = br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}"#;
    let mut response =
        Response { json: lend(b"unchanged"), kind: response::RESPONSE_RESULT, error_code: 91 };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        response::bittensor_metal_rpc_response_decode(
            lend(input),
            42,
            Some(NonNull::from(&mut response)),
        )
    };
    assert_eq!(
        (status, response.kind, response.error_code),
        (Status::Ok, response::RESPONSE_ERROR, -32700)
    );
    assert_eq!(text(response.json), br#"{"code":-32700,"message":"Parse error"}"#);
    let borrowed_at = input.len().saturating_sub(response.json.len.saturating_add(1));
    assert_eq!(response.json.ptr, input[borrowed_at..].as_ptr());
    let kept = (response.json.ptr, response.json.len);
    let invalid = lend(br#"{"jsonrpc":"2.0","id":null,"result":null}"#);
    // SAFETY: as above.
    status = unsafe {
        response::bittensor_metal_rpc_response_decode(
            invalid,
            42,
            Some(NonNull::from(&mut response)),
        )
    };
    assert_eq!(
        (status, response.kind, response.error_code),
        (Status::RpcJsonMalformed, response::RESPONSE_ERROR, -32700)
    );
    assert_eq!((response.json.ptr, response.json.len), kept);
}

#[test]
fn late_malformed_hex_leaves_every_output() {
    let mut output = [MARKER; 2];
    let mut written = MARKER_WORD;
    // SAFETY: every carrier lends a live test buffer.
    let status = unsafe {
        hex::bittensor_metal_rpc_hex_decode(
            lend(b"00gg"),
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, output, written), (Status::RpcResultMalformed, [MARKER; 2], MARKER_WORD));
}

#[test]
fn codecs_reject_outputs_aliasing_inputs() {
    let mut status: Status;
    let mut arena = Backing::<512>::marked();
    let mut written = MARKER_WORD;
    fill(&[1, 2], &mut arena.0);
    let mut base = arena.0.as_mut_ptr();
    let mut before = arena;
    // SAFETY: every carrier lends the live arena.
    status = unsafe {
        hex::bittensor_metal_rpc_hex_encode(
            Slice { ptr: base, len: 2 },
            MutSlice { ptr: base, len: 512 },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, arena), (Status::OverlappingRanges, before));
    fill(b"0102", &mut arena.0);
    base = arena.0.as_mut_ptr();
    before = arena;
    // SAFETY: as above.
    status = unsafe {
        hex::bittensor_metal_rpc_hex_decode(
            Slice { ptr: base, len: 4 },
            MutSlice { ptr: base, len: 512 },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, arena), (Status::OverlappingRanges, before));
    fill(b"post", &mut arena.0);
    base = arena.0.as_mut_ptr();
    before = arena;
    let aliasing_request = BtauthRequest {
        method: Slice { ptr: base, len: 4 },
        target: lend(b"/"),
        body: lend(b""),
        nonce_ns: 0,
        sender: lend(SENDER),
        receiver: None,
    };
    // SAFETY: as above.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_payload_sr25519_encode(
            Some(NonNull::from(&aliasing_request)),
            MutSlice { ptr: base, len: 512 },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, arena), (Status::OverlappingRanges, before));
    // SAFETY: as above.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_headers_sr25519_encode(
            0,
            lend(SENDER),
            None,
            NonNull::new(base.cast::<Sr25519Signature>()),
            MutSlice { ptr: base, len: 512 },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, arena, written), (Status::OverlappingRanges, before, MARKER_WORD));
}

#[test]
fn byte_results_reject_outputs_aliasing_inputs() {
    let mut status: Status;
    let mut arena = Backing::<512>::marked();
    let mut written = MARKER_WORD;
    fill(HEX_JSON, &mut arena.0);
    let base = arena.0.as_mut_ptr();
    let before = arena;
    let json = Slice { ptr: base, len: HEX_JSON.len() };
    let whole = MutSlice { ptr: base, len: 512 };
    let decodes: [HexDecode; 3] = [
        bittensor_metal_rpc_state_call_result_decode,
        evm::bittensor_metal_rpc_eth_call_result_decode,
        bittensor_metal_rpc_metadata_at_version_result_decode,
    ];
    for decode in decodes {
        // SAFETY: every carrier lends the live arena.
        status = unsafe { decode(json, whole, Some(NonNull::from(&mut written))) };
        assert_eq!(status, Status::OverlappingRanges);
    }
    let mut storage = OptionalStorageValueExtent { byte_count: MARKER_WORD, present: MARKER };
    let storage_before = storage;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_get_storage_result_decode(
            json,
            whole,
            Some(NonNull::from(&mut storage)),
        )
    };
    assert_eq!((status, storage), (Status::OverlappingRanges, storage_before));
    let mut header = Backing::<{ size_of::<OptionalHeader>() }>::marked();
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_header_result_decode(
            json,
            whole,
            NO_LENGTHS,
            Some(header.pointer()),
        )
    };
    assert_eq!((status, header), (Status::OverlappingRanges, Backing::marked()));
    let mut block = Backing::<{ size_of::<OptionalBlock>() }>::marked();
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_get_block_result_decode(
            json,
            NO_ROOM,
            NO_LENGTHS,
            whole,
            NO_LENGTHS,
            Some(block.pointer()),
        )
    };
    assert_eq!((status, block), (Status::OverlappingRanges, Backing::marked()));
    assert_eq!((arena, written), (before, MARKER_WORD));
}

#[test]
fn sequence_results_reject_outputs_aliasing_inputs() {
    let mut status: Status;
    let mut arena = Backing::<512>::marked();
    fill(HEX_JSON, &mut arena.0);
    let base = arena.0.as_mut_ptr();
    let before = arena;
    let json = Slice { ptr: base, len: HEX_JSON.len() };
    let whole = MutSlice { ptr: base, len: 512 };
    let unwritten = ByteSequenceExtent { count: MARKER_WORD, byte_count: MARKER_WORD };
    let mut sequence = unwritten;
    // SAFETY: every carrier lends the live arena.
    status = unsafe {
        bittensor_metal_rpc_state_get_keys_paged_result_decode(
            json,
            whole,
            NO_LENGTHS,
            Some(NonNull::from(&mut sequence)),
        )
    };
    assert_eq!((status, sequence), (Status::OverlappingRanges, unwritten));
    let changes_before = StorageChangeExtent {
        block_count: MARKER_WORD,
        change_count: MARKER_WORD,
        byte_count: MARKER_WORD,
    };
    let mut changes = changes_before;
    let no_blocks = H256MutSlice { ptr: ptr::null_mut(), len: 0 };
    let no_changes = StorageChangeMutSlice { ptr: ptr::null_mut(), len: 0 };
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_query_storage_at_result_decode(
            json,
            no_blocks,
            no_changes,
            whole,
            Some(NonNull::from(&mut changes)),
        )
    };
    assert_eq!((status, changes), (Status::OverlappingRanges, changes_before));
    let mut proof = Backing::<{ size_of::<ReadProof>() }>::marked();
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_state_get_read_proof_result_decode(
            json,
            whole,
            NO_LENGTHS,
            Some(proof.pointer()),
        )
    };
    assert_eq!((status, proof, arena), (Status::OverlappingRanges, Backing::marked(), before));
}

#[test]
fn btauth_short_output_reports_its_extent_atomically() {
    let mut status: Status;
    let signature = Sr25519Signature { bytes: [0x5A; 64] };
    let mut payload = [MARKER; 10];
    let mut required = MARKER_WORD;
    let short_request = BtauthRequest {
        method: lend(b"post"),
        target: lend(b"/"),
        body: Slice { ptr: ptr::null(), len: 0 },
        nonce_ns: 0,
        sender: lend(SENDER),
        receiver: None,
    };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_payload_sr25519_encode(
            Some(NonNull::from(&short_request)),
            room(&mut payload),
            Some(NonNull::from(&mut required)),
        )
    };
    assert_eq!((status, payload), (Status::OutputTooSmall, [MARKER; 10]));
    assert!(required > payload.len() && required != MARKER_WORD, "the extent is reported");
    let mut headers = [MARKER; 10];
    required = MARKER_WORD;
    // SAFETY: as above.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_headers_sr25519_encode(
            0,
            lend(SENDER),
            None,
            Some(NonNull::from(&signature)),
            room(&mut headers),
            Some(NonNull::from(&mut required)),
        )
    };
    assert_eq!((status, headers), (Status::OutputTooSmall, [MARKER; 10]));
    assert!(required > headers.len() && required != MARKER_WORD, "the extent is reported");
}

#[test]
fn btauth_frames_cross_the_boundary() {
    let mut status: Status;
    let receiver = lend(b"5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty");
    let mut output = [0_u8; REQUIRED_ROOM];
    let mut written = 0_usize;
    let request = BtauthRequest {
        method: lend(b"post"),
        target: lend(b"/generate?stream=false"),
        body: lend(br#"{"prompt": "hello"}"#),
        nonce_ns: 1_752_076_800_000_000_000,
        sender: lend(SENDER),
        receiver: Some(NonNull::from(&receiver)),
    };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_payload_ed25519_encode(
            Some(NonNull::from(&request)),
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    let expected: &[u8] = b"btauth/1\ned25519\nPOST\n/generate?stream=false\n341c57448e531310fbbe83f44cea2a5e838bd9e8a6b82b269f01d0dbbc23c3cc\n1752076800000000000\n5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu\n5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty";
    assert_eq!(output.get(..written), Some(expected));
    let signature = Sr25519Signature { bytes: [0x5A; 64] };
    // SAFETY: as above.
    status = unsafe {
        btauth::bittensor_metal_rpc_btauth_headers_sr25519_encode(
            7,
            lend(SENDER),
            None,
            Some(NonNull::from(&signature)),
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    let signed = written.checked_sub(SIGNATURE_HEX).and_then(|start| output.get(start..written));
    assert!(
        signed.is_some_and(|hex| hex.as_chunks::<2>().0.iter().all(|pair| pair == b"5a")),
        "signed"
    );
}

#[test]
fn frontier_results_cross_the_boundary() {
    let mut status: Status;
    let mut quantity = U256 { bytes: [MARKER; 32] };
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        evm::bittensor_metal_rpc_eth_get_transaction_count_result_decode(
            lend(br#""0x2a""#),
            Some(NonNull::from(&mut quantity)),
        )
    };
    assert_eq!((status, quantity.bytes[0], quantity.bytes[1]), (Status::Ok, 42, 0));
    // SAFETY: as above.
    status = unsafe {
        evm::bittensor_metal_rpc_eth_gas_price_result_decode(
            lend(br#""0x3b9aca00""#),
            Some(NonNull::from(&mut quantity)),
        )
    };
    assert_eq!(
        (status, quantity.bytes.first_chunk::<4>()),
        (Status::Ok, Some(&1_000_000_000_u32.to_le_bytes()))
    );
    // SAFETY: as above.
    status = unsafe {
        evm::bittensor_metal_rpc_eth_estimate_gas_result_decode(
            lend(br#""0x5208""#),
            Some(NonNull::from(&mut quantity)),
        )
    };
    assert_eq!(
        (status, quantity.bytes.first_chunk::<2>()),
        (Status::Ok, Some(&21_000_u16.to_le_bytes()))
    );
    let mut call_result = [MARKER; 2];
    let mut written = MARKER_WORD;
    // SAFETY: as above.
    status = unsafe {
        evm::bittensor_metal_rpc_eth_call_result_decode(
            lend(br#""0xbeef""#),
            room(&mut call_result),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((status, call_result, written), (Status::Ok, [0xBE, 0xEF], 2));
    let mut hash = H256 { bytes: [MARKER; 32] };
    let json = br#""0x3333333333333333333333333333333333333333333333333333333333333333""#;
    // SAFETY: as above.
    status = unsafe {
        evm::bittensor_metal_rpc_eth_send_raw_transaction_result_decode(
            lend(json),
            Some(NonNull::from(&mut hash)),
        )
    };
    assert_eq!((status, hash.bytes), (Status::Ok, [0x33; 32]));
}

#[test]
fn subscriptions_cross_the_boundary() {
    let mut status: Status;
    let mut subscription = lend(b"sentinel");
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_author_submit_and_watch_extrinsic_result_decode(
            lend(br#""7""#),
            Some(NonNull::from(&mut subscription)),
        )
    };
    assert_eq!((status, text(subscription)), (Status::Ok, &b"7"[..]));
    let mut removed = MARKER;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_author_unwatch_extrinsic_result_decode(
            lend(b"true"),
            Some(NonNull::from(&mut removed)),
        )
    };
    assert_eq!((status, removed), (Status::Ok, 1));
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_unsubscribe_finalized_heads_result_decode(
            lend(b"false"),
            Some(NonNull::from(&mut removed)),
        )
    };
    assert_eq!((status, removed), (Status::Ok, 0));
    let json = br#"{"jsonrpc":"2.0","method":"chain_newHead","params":{"subscription":"7","result":{"number":"0x1"}}}"#;
    let empty = lend(b"");
    let mut notification =
        Notification { method_json: empty, subscription: empty, result_json: empty };
    // SAFETY: as above.
    status = unsafe {
        response::bittensor_metal_rpc_notification_decode(
            lend(json),
            Some(NonNull::from(&mut notification)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(text(notification.method_json), br#""chain_newHead""#);
    assert_eq!(
        (text(notification.subscription), text(notification.result_json)),
        (&b"7"[..], &br#"{"number":"0x1"}"#[..])
    );
    subscription = lend(b"sentinel");
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_chain_subscribe_finalized_heads_result_decode(
            lend(br#""\u0037""#),
            Some(NonNull::from(&mut subscription)),
        )
    };
    assert_eq!((status, text(subscription)), (Status::RpcResultMalformed, &b"sentinel"[..]));
    removed = MARKER;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_author_unwatch_extrinsic_result_decode(
            lend(br#""true""#),
            Some(NonNull::from(&mut removed)),
        )
    };
    assert_eq!((status, removed), (Status::RpcResultMalformed, MARKER));
}

#[test]
fn system_properties_cross_the_boundary() {
    let mut status: Status;
    let mut properties = SystemProperties {
        token_symbol_escaped: lend(b""),
        token_decimals: 0,
        ss58_format: 0,
        ss58_format_present: 0,
    };
    let escaped = br#"{"ss58Format":42,"tokenDecimals":9,"tokenSymbol":"T\u0041O"}"#;
    // SAFETY: every carrier lends a live test buffer.
    status = unsafe {
        bittensor_metal_rpc_system_properties_result_decode(
            lend(escaped),
            Some(NonNull::from(&mut properties)),
        )
    };
    assert_eq!(
        (status, properties.ss58_format, properties.ss58_format_present, properties.token_decimals),
        (Status::Ok, 42, 1, 9)
    );
    assert_eq!(text(properties.token_symbol_escaped), br"T\u0041O");
    let absent = br#"{"tokenDecimals":9,"tokenSymbol":"TAO"}"#;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_system_properties_result_decode(
            lend(absent),
            Some(NonNull::from(&mut properties)),
        )
    };
    assert_eq!(
        (status, properties.ss58_format, properties.ss58_format_present),
        (Status::Ok, 0, 0)
    );
    let wrapped = br#"{"ss58Format":[42],"tokenDecimals":[9],"tokenSymbol":["TAO"]}"#;
    // SAFETY: as above.
    status = unsafe {
        bittensor_metal_rpc_system_properties_result_decode(
            lend(wrapped),
            Some(NonNull::from(&mut properties)),
        )
    };
    assert_eq!(
        (status, properties.ss58_format, properties.ss58_format_present),
        (Status::Ok, 42, 1)
    );
    let malformed: [&[u8]; 3] = [
        br#"{"ss58Format":42,"ss58Format":42,"tokenDecimals":9,"tokenSymbol":"TAO"}"#,
        br#"{"ss58Format":65536,"tokenDecimals":9,"tokenSymbol":"TAO"}"#,
        br#"{"ss58Format":"42","tokenDecimals":9,"tokenSymbol":"TAO"}"#,
    ];
    for json in malformed {
        let mut sentinel = Backing::<{ size_of::<SystemProperties>() }>::marked();
        // SAFETY: as above.
        status = unsafe {
            bittensor_metal_rpc_system_properties_result_decode(
                lend(json),
                Some(sentinel.pointer()),
            )
        };
        assert_eq!((status, sentinel), (Status::RpcResultMalformed, Backing::marked()));
    }
}

#[test]
fn misaligned_call_keys_paged_and_btauth_receiver_return_misaligned_buffer() {
    let mut output = [MARKER; 256];
    let mut written = MARKER_WORD;
    let mut backing = [0_u64; 32];
    let base = backing.as_mut_ptr().wrapping_byte_add(1);

    let misaligned_call = NonNull::new(base.cast::<EvmCall>());
    for export in [
        evm::bittensor_metal_rpc_eth_call_request_encode,
        evm::bittensor_metal_rpc_eth_estimate_gas_request_encode,
    ] {
        // SAFETY: misaligned carrier is rejected before any read or write.
        let status = unsafe {
            export(misaligned_call, None, 1, room(&mut output), Some(NonNull::from(&mut written)))
        };
        assert_eq!(
            (status, output, written),
            (Status::MisalignedBuffer, [MARKER; 256], MARKER_WORD)
        );
    }

    let misaligned_start = NonNull::new(base.cast::<Slice>());
    // SAFETY: misaligned `start_key` is rejected before any read or write.
    let paged = unsafe {
        bittensor_metal_rpc_state_get_keys_paged_request_encode(
            lend(b""),
            1,
            misaligned_start,
            None,
            1,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((paged, output, written), (Status::MisalignedBuffer, [MARKER; 256], MARKER_WORD));

    let misaligned_receiver = NonNull::new(base.cast::<Slice>());
    let request = BtauthRequest {
        method: lend(b"POST"),
        target: lend(b"/"),
        body: lend(b""),
        nonce_ns: 1,
        sender: lend(b"sender"),
        receiver: misaligned_receiver,
    };
    // SAFETY: misaligned `receiver` is rejected before any read or write.
    let payload = unsafe {
        btauth::bittensor_metal_rpc_btauth_payload_sr25519_encode(
            Some(NonNull::from(&request)),
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((payload, output, written), (Status::MisalignedBuffer, [MARKER; 256], MARKER_WORD));
    let signature = Sr25519Signature { bytes: [0; 64] };
    // SAFETY: as above.
    let headers = unsafe {
        btauth::bittensor_metal_rpc_btauth_headers_sr25519_encode(
            1,
            lend(b"sender"),
            misaligned_receiver,
            Some(NonNull::from(&signature)),
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((headers, output, written), (Status::MisalignedBuffer, [MARKER; 256], MARKER_WORD));
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn uninit_outputs_and_storage_changes_succeed() {
    let mut raw_request = [mem::MaybeUninit::<u8>::uninit(); 128];
    let mut written = 0_usize;
    let output = MutSlice { ptr: raw_request.as_mut_ptr().cast(), len: raw_request.len() };
    // SAFETY: `raw_request` holds 128 writable bytes separated from inputs.
    let req_status = unsafe {
        bittensor_metal_rpc_author_submit_extrinsic_request_encode(
            lend(&[1, 2]),
            7,
            output,
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(req_status, Status::Ok);
    // SAFETY: `written` bytes were initialized by the encode export.
    let req_bytes = unsafe { slice::from_raw_parts(raw_request.as_ptr().cast::<u8>(), written) };
    assert_eq!(
        req_bytes,
        br#"{"jsonrpc":"2.0","id":7,"method":"author_submitExtrinsic","params":["0x0102"]}"#
    );

    let json = br#"[{"block":"0x1111111111111111111111111111111111111111111111111111111111111111","changes":[["0xaa","0xbb"],["0xcc",null]]}]"#;
    let mut raw_blocks = [mem::MaybeUninit::<H256>::uninit(); 1];
    let mut raw_changes = [mem::MaybeUninit::<StorageChange>::uninit(); 2];
    let mut raw_bytes = [mem::MaybeUninit::<u8>::uninit(); 16];
    let mut extent = mem::MaybeUninit::<StorageChangeExtent>::uninit();
    let blocks_slice = H256MutSlice { ptr: raw_blocks.as_mut_ptr().cast(), len: raw_blocks.len() };
    let changes_slice =
        StorageChangeMutSlice { ptr: raw_changes.as_mut_ptr().cast(), len: raw_changes.len() };
    let bytes_slice = MutSlice { ptr: raw_bytes.as_mut_ptr().cast(), len: raw_bytes.len() };
    // SAFETY: all uninitialized output buffers are separated from `json` and hold enough capacity.
    let decode_status = unsafe {
        bittensor_metal_rpc_state_query_storage_at_result_decode(
            lend(json),
            blocks_slice,
            changes_slice,
            bytes_slice,
            NonNull::new(extent.as_mut_ptr()),
        )
    };
    assert_eq!(decode_status, Status::Ok);
    // SAFETY: `extent`, `raw_blocks[0]`, and `raw_changes[0..2]` were initialized on `Ok`.
    let extent = unsafe { extent.assume_init() };
    assert_eq!((extent.block_count, extent.change_count, extent.byte_count), (1, 2, 3));
    // SAFETY: as above.
    let block = unsafe { raw_blocks[0].assume_init() };
    assert_eq!(block.bytes, [0x11; 32]);
    // SAFETY: as above.
    let first = unsafe { raw_changes[0].assume_init() };
    // SAFETY: as above.
    let second = unsafe { raw_changes[1].assume_init() };
    assert_eq!((first.key_size, first.value_size, first.value_present), (1, 1, 1));
    assert_eq!((second.key_size, second.value_size, second.value_present), (1, 0, 0));
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C union tail bytes under Miri")]
fn eth_get_transaction_count_accepts_uninit_inactive_block_selector_union() {
    let address = H160 { bytes: [0x11; 20] };
    let mut raw_selector = mem::MaybeUninit::<BlockNumberOrHash>::uninit();
    // SAFETY: initialize only `kind = BLOCK_LATEST`, leaving padding and inactive union bytes
    // uninitialized.
    unsafe {
        crate::admission::tests::write_field(
            raw_selector.as_mut_ptr(),
            mem::offset_of!(BlockNumberOrHash, kind),
            &evm::BLOCK_LATEST,
        );
    }
    let mut output = [0_u8; 256];
    let mut written = 0_usize;
    // SAFETY: `raw_selector` has its active discriminant initialized; buffers are distinct.
    let status = unsafe {
        evm::bittensor_metal_rpc_eth_get_transaction_count_request_encode(
            Some(NonNull::from(&address)),
            NonNull::new(raw_selector.as_mut_ptr()),
            9,
            room(&mut output),
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    assert!(written > 0);
}
