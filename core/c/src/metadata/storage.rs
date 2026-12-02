//! The exports that read a storage key back into its parts and a value out of a storage proof,
//! and the header's carriers they take.

use core::ptr::NonNull;

use metadata::storage::{self, KeyDecodeError, KeyParts};
use metadata::trie::{self, Lookup, ProofNodes, TrieError, node, verify};

use crate::admission;
use crate::metadata::handle::Metadata;
use crate::metadata::query::{self, MetadataStorageEntry};
use crate::range::{Extent, Separated};
use crate::slice::{
    ByteSequenceExtent, MutSlice, SizeMutSlice, Slice, SliceSlice, UnalignedElements,
};
use crate::status::Status;

/// The proof nodes a caller lends, each read as the bytes its slice lends.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LentNodes<'call> {
    /// The slices.
    slices: &'call [Slice],
}

impl<'call> LentNodes<'call> {
    /// The nodes `slices` lend.
    pub(crate) const fn new(slices: &'call [Slice]) -> Self {
        Self { slices }
    }
}

impl<'call> ProofNodes<'call> for LentNodes<'call> {
    fn count(&self) -> usize {
        self.slices.len()
    }

    fn node(&self, index: usize) -> Result<&'call [u8], TrieError> {
        let Some(&lent) = self.slices.get(index) else {
            return Err(TrieError::InvalidProofNodeLengths);
        };
        // SAFETY: the export admitted every node's extent, and the caller lends its bytes.
        let Ok(bytes) = (unsafe { admission::input(lent) }) else {
            return Err(TrieError::InvalidProofNodeLengths);
        };
        Ok(bytes)
    }
}

impl<'call> Lookup<'call> for LentNodes<'call> {
    fn lookup(&self, expected: &[u8; node::HASH_BYTES]) -> Result<&'call [u8], TrieError> {
        trie::scan(self, expected)
    }
}

/// Reads the parts of `key`, a key of the storage entry `entry` names, into `out`, their lengths
/// into `out_lengths` and how many and how long they are into `out_parts`.
///
/// When `out` or `out_lengths` is too small, nothing is written to them, `out_parts` holds what
/// they need, and the status is `BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL`.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose bytes are unchanged; `entry`, when not null and aligned, is readable, and so are its
/// names and `key`; `out` and `out_lengths` lend their extents for writing; `out_parts`, when
/// not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_storage_key_decode(
    metadata: Option<NonNull<Metadata>>,
    entry: Option<NonNull<MetadataStorageEntry>>,
    key: Slice,
    output: MutSlice,
    out_lengths: SizeMutSlice,
    out_parts: Option<NonNull<ByteSequenceExtent>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { key_decode(metadata, entry, key, output, out_lengths, out_parts) })
}

/// Reads the value of `key` out of the storage proof `proof_nodes` against `state_root`, and
/// lends it, inside the proof's nodes, in `out_value`.
///
/// A proof that shows the key absent gives `BITTENSOR_METAL_STATUS_METADATA_STORAGE_ABSENT` and
/// leaves `out_value`.
///
/// # Safety
///
/// `state_root`, when not null, is readable; `key`, `proof_nodes` and every node lend readable
/// bytes; `out_value`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_storage_proof_verify(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    key: Slice,
    proof_nodes: SliceSlice,
    out_value: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { proof_verify(state_root, key, proof_nodes, out_value) })
}

/// Reads a storage key back.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_storage_key_decode`].
unsafe fn key_decode(
    carrier: Option<NonNull<Metadata>>,
    entry: Option<NonNull<MetadataStorageEntry>>,
    key: Slice,
    output: MutSlice,
    out_lengths: SizeMutSlice,
    out_parts: Option<NonNull<ByteSequenceExtent>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a readable pair.
    let pair = unsafe { query::name_pair(entry.map(NonNull::cast)) }?;
    let writable = [output.extent(), out_lengths.extent(), Extent::pointee(out_parts)];
    let [pair_extent, pallet_extent, entry_extent] = pair.extents();
    let lent = [pair_extent, pallet_extent, entry_extent, key.extent()];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, separated) = unsafe { query::admitted_metadata(carrier, writable, lent) }?;
    // SAFETY: the caller guarantees the names are readable.
    let (pallet_name, entry_name) = unsafe { pair.names() }?;
    // SAFETY: the caller guarantees the key is readable.
    let key = unsafe { admission::input(key) }?;
    admission::admitted_elements(out_lengths.ptr.cast_const(), out_lengths.len)?;
    let parts = crate::slice::aligned(out_parts).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let mut measure = KeyParts { bytes: &mut [], lengths: &mut [] };
    let extent = storage::decode_key_in_view(&metadata, pallet_name, entry_name, key, &mut measure)
        .map_err(key_decode_status)?;
    let summary = ByteSequenceExtent { count: extent.count, byte_count: extent.bytes };
    if output.len < extent.bytes || out_lengths.len < extent.count {
        // SAFETY: `aligned` admitted the out-parameter, which is separated from every buffer.
        unsafe { parts.write(summary) };
        return Err(Status::OutputTooSmall);
    }
    if extent.count != 0 {
        // SAFETY: the output is separated from every buffer of the call.
        let bytes = unsafe { admission::output_zeroed(output, extent.bytes, separated) }?;
        // SAFETY: the slots are separated from every buffer of the call; zero is a valid `usize`.
        let lengths = unsafe {
            admission::zeroed_mut_slice(out_lengths.ptr, out_lengths.len, extent.count, separated)
        }?;
        let mut room = KeyParts { bytes, lengths };
        let _: storage::Extent =
            storage::decode_key_in_view(&metadata, pallet_name, entry_name, key, &mut room)
                .map_err(key_decode_status)?;
    }
    // SAFETY: `aligned` admitted the out-parameter, which is separated from every buffer.
    unsafe { parts.write(summary) };
    Ok(())
}

/// Verifies a storage proof.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_storage_proof_verify`].
unsafe fn proof_verify(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    key: Slice,
    proof_nodes: SliceSlice,
    out_value: Option<NonNull<Slice>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(out_value)];
    let lent = [Extent::pointee(state_root), key.extent(), proof_nodes.extent()];
    let separated = admission::validate_writable(&writable)?;
    let mut separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: the descriptor extent is admitted, and the caller lends its slices.
    let descriptors = unsafe { UnalignedElements::try_new(proof_nodes.ptr, proof_nodes.len) }
        .map_err(Status::extent)?;
    for node in descriptors {
        separated = admission::check_one_borrowed(&writable, node.extent(), separated)?;
    }
    let Separated { .. } = separated;
    let root = admission::admitted(state_root)?;
    let output = crate::slice::aligned(out_value).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees the slices are readable.
    let slices = unsafe { slices_of(proof_nodes) }?;
    // SAFETY: the caller guarantees the key is readable.
    let key = unsafe { admission::input(key) }?;
    // SAFETY: the root is admitted and readable; `[u8; 32]` has alignment 1.
    let root = unsafe { root.as_ref() };
    let nodes = LentNodes { slices };
    match verify::proof_nodes(root, key, &nodes) {
        Ok(Some(value)) => {
            let lent_value = Slice { ptr: value.as_ptr(), len: value.len() };
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(output, lent_value) };
            Ok(())
        }
        Ok(None) => Err(Status::MetadataStorageAbsent),
        Err(failure) => Err(trie_status(failure)),
    }
}

/// The slices `proof_nodes` lends, aligned for a slice.
///
/// # Safety
///
/// The slices, when there are any, are readable for the call.
pub(crate) unsafe fn slices_of<'call>(proof_nodes: SliceSlice) -> Result<&'call [Slice], Status> {
    // SAFETY: the caller guarantees the slices are readable for the call.
    unsafe { admission::admitted_slice(proof_nodes.ptr, proof_nodes.len) }
}

/// The status of a key that does not read back.
const fn key_decode_status(failure: KeyDecodeError) -> Status {
    match failure {
        KeyDecodeError::Malformed | KeyDecodeError::MalformedStorageKey => {
            Status::RuntimeDecodeMalformed
        }
        KeyDecodeError::UnknownType => Status::RuntimeUnknownType,
        KeyDecodeError::UnknownStorageEntry => Status::RuntimeUnknownStorageEntry,
        KeyDecodeError::OpaqueStorageKey => Status::RuntimeOpaqueStorageKey,
    }
}

/// The status of a proof that does not verify.
pub(crate) const fn trie_status(failure: TrieError) -> Status {
    match failure {
        TrieError::InvalidProofNodeLengths => Status::InvalidArgument,
        TrieError::Malformed | TrieError::Overflow | TrieError::ProofNodeMissing => {
            Status::MetadataMalformed
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::{ptr, slice, str};

    use vectors::table::{Cell, Row};
    use vectors::{regression, state_proof};

    use super::*;
    use crate::metadata::cursor::ValueCursor;
    use crate::metadata::node::CursorNode;
    use crate::metadata::tests::{self, Carrier, Opened};
    use crate::metadata::{handle, value};

    /// Bytes of a size output.
    const WORD: usize = size_of::<usize>();

    /// A size output no call wrote.
    const UNTOUCHED: usize = usize::from_le_bytes([tests::MARKER; WORD]);

    /// The value slice an output holds before a call: it lends a static marker byte.
    static SENTINEL: [u8; 1] = [tests::MARKER];

    /// Bytes of an account id, the one part of a `System.Account` key.
    const ACCOUNT_BYTES: usize = 32;

    /// The `System.Account` entry.
    const ACCOUNT: MetadataStorageEntry = MetadataStorageEntry {
        pallet_name: Slice::lent(b"System"),
        entry_name: Slice::lent(b"Account"),
    };

    /// A storage read proof: its root, its key and its nodes.
    #[derive(Debug, Clone)]
    struct ReadProof {
        /// The state root.
        root: Carrier,
        /// The storage key.
        key: Carrier,
        /// The nodes.
        nodes: Vec<Vec<u8>>,
    }

    /// Where a key decode writes: the parts, their lengths and the summary.
    #[derive(Debug)]
    struct Decoded {
        /// The status.
        status: Status,
        /// The parts.
        parts: Carrier,
        /// Their lengths.
        lengths: Carrier,
        /// How many and how long they are.
        summary: Carrier,
    }

    /// A key decode call refused before any write, and its status.
    struct Refusal {
        /// The entry.
        entry: *mut MetadataStorageEntry,
        /// The lengths output.
        out_lengths: SizeMutSlice,
        /// The summary output.
        out_parts: Option<NonNull<ByteSequenceExtent>>,
        /// The status the call returns.
        expected: Status,
    }

    impl ReadProof {
        /// The proof of `row`, with its root in `root` and its key in `key`.
        fn of(row: &Row, root: &str, key: &str, nodes: &str) -> Self {
            Self {
                root: Carrier::copied(&tests::field(row, root)),
                key: Carrier::copied(&tests::field(row, key)),
                nodes: nodes_of(row, nodes),
            }
        }

        /// The slices of the nodes.
        fn slices(&self) -> Vec<Slice> {
            self.nodes.iter().map(|node| tests::lent(node)).collect()
        }
    }

    impl Decoded {
        /// The summary.
        fn summary(&mut self) -> (usize, usize) {
            // SAFETY: the carrier holds a summary, and any bit pattern is one.
            let summary = unsafe { self.summary.as_ptr::<ByteSequenceExtent>().unwrap().read() };
            (summary.count, summary.byte_count)
        }

        /// The length of part `index`.
        fn length(&self, index: usize) -> usize {
            let at = index.checked_mul(WORD).unwrap();
            self.lengths.read(at)
        }
    }

    impl Refusal {
        /// A refusal of `entry`, `out_lengths` and `out_parts` with `expected`.
        const fn of(
            entry: *mut MetadataStorageEntry,
            out_lengths: SizeMutSlice,
            out_parts: Option<NonNull<ByteSequenceExtent>>,
            expected: Status,
        ) -> Self {
            Self { entry, out_lengths, out_parts, expected }
        }
    }

    /// The slice an output holds before a call.
    fn sentinel() -> Slice {
        tests::lent(&SENTINEL)
    }

    /// Returns `left + right`.
    fn sum(left: usize, right: usize) -> usize {
        left.checked_add(right).unwrap()
    }

    /// The nodes of the list cell `name` of `row`.
    fn nodes_of(row: &Row, name: &str) -> Vec<Vec<u8>> {
        row.get(name).unwrap().items().map(node_of).collect()
    }

    /// The node bytes of `cell`.
    fn node_of(cell: Cell) -> Vec<u8> {
        let mut node = alloc::vec![0_u8; cell.byte_len()];
        cell.parse_bytes_into(&mut node).unwrap();
        node
    }

    /// Verifies `key` against `root` with `nodes` and lends the value in `out`.
    fn verify(
        root: &mut Carrier,
        key: Slice,
        nodes: SliceSlice,
        output: Option<NonNull<Slice>>,
    ) -> Status {
        // SAFETY: every input outlives the call and the output is null or lies in memory the test
        // owns.
        unsafe { bittensor_metal_metadata_storage_proof_verify(root.as_ptr(), key, nodes, output) }
    }

    /// Verifies `proof` and returns the status and the value output, which starts as the
    /// sentinel.
    fn verified(proof: &mut ReadProof) -> (Status, Slice) {
        let slices = proof.slices();
        let mut output = sentinel();
        let key = tests::lent(proof.key.bytes());
        let nodes = SliceSlice { ptr: slices.as_ptr(), len: slices.len() };
        let status = verify(&mut proof.root, key, nodes, Some(NonNull::from(&mut output)));
        (status, output)
    }

    /// The bytes `lent` lends.
    fn bytes_of(lent: Slice) -> &'static [u8] {
        if lent.len == 0 {
            return &[];
        }
        // SAFETY: the value slices a verification lends point into nodes the test keeps for its
        // whole run.
        unsafe { slice::from_raw_parts(lent.ptr, lent.len) }
    }

    /// Whether `value` lends the sentinel.
    fn is_sentinel(value: Slice) -> bool {
        value.ptr == SENTINEL.as_ptr() && value.len == SENTINEL.len()
    }

    /// Checks that a verification failed with `expected` and left the value output alone.
    fn expect_refused(verification: &(Status, Slice), expected: Status) {
        assert_eq!(verification.0, expected);
        assert!(is_sentinel(verification.1));
    }

    #[test]
    fn layout_v1_storage_proof_returns_the_authenticated_borrowed_value() {
        let row = state_proof::READ_PROOF.rows().next().unwrap();
        let mut proof = ReadProof::of(&row, "state_root", "storage_key", "proof_nodes");
        let (status, value) = verified(&mut proof);
        assert_eq!(status, Status::Ok);
        assert_eq!(bytes_of(value), tests::field(&row, "expected_value").as_slice());
        let inside = proof.nodes.iter().any(|node| node.as_ptr_range().contains(&value.ptr));
        assert!(inside);
        let slices = proof.slices();
        let nodes = SliceSlice { ptr: slices.as_ptr(), len: slices.len() };
        let before = proof.clone();
        let key = tests::lent(proof.key.bytes());
        let in_root = proof.root.as_ptr();
        assert_eq!(verify(&mut proof.root, key, nodes, in_root), Status::OverlappingRanges);
        let in_key = proof.key.as_ptr();
        assert_eq!(verify(&mut proof.root, key, nodes, in_key), Status::OverlappingRanges);
        assert_eq!((proof.root.clone(), proof.key.clone()), (before.root, before.key));
        let mut absent = proof.clone();
        absent.key = Carrier::copied(&tests::field(&row, "absent_key"));
        expect_refused(&verified(&mut absent), Status::MetadataStorageAbsent);
        for tampering in state_proof::TAMPERED.rows() {
            let mut tampered = proof.clone();
            let byte = &mut tampered.nodes[tests::unsigned(&tampering, "node_index")]
                [tests::unsigned(&tampering, "byte_index")];
            *byte ^= u8::try_from(tests::unsigned(&tampering, "xor")).unwrap();
            expect_refused(&verified(&mut tampered), Status::MetadataMalformed);
        }
    }

    #[test]
    fn sp_trie_layout_v1_vectors_cover_inline_hashed_absent_and_malformed_proofs() {
        for row in state_proof::LAYOUT_V1.rows() {
            let mut proof = ReadProof::of(&row, "state_root", "key", "proof_nodes");
            let verification = verified(&mut proof);
            if row.get("value").unwrap().is_null() {
                expect_refused(&verification, Status::MetadataStorageAbsent);
            } else {
                assert_eq!(verification.0, Status::Ok);
                assert_eq!(bytes_of(verification.1), tests::field(&row, "value").as_slice());
            }
        }
        let found = state_proof::LAYOUT_V1.rows().next().unwrap();
        let mut truncated = ReadProof::of(&found, "state_root", "key", "proof_nodes");
        truncated.nodes.truncate(1);
        expect_refused(&verified(&mut truncated), Status::MetadataMalformed);
        let mut root = [0_u8; node::HASH_BYTES];
        let malformed_root = "e5cf22d88b04bb4e7f7bfb032a008206b563d64d7782a739f8d7a4962d247ca4";
        let (pairs, _) = malformed_root.as_bytes().as_chunks::<2>();
        for (index, pair) in pairs.iter().enumerate() {
            let digits = str::from_utf8(pair).unwrap();
            root[index] = u8::from_str_radix(digits, 16).unwrap();
        }
        let mut odd_padding = ReadProof {
            root: Carrier::copied(&root),
            key: Carrier::copied(&[0x00]),
            nodes: alloc::vec![alloc::vec![0x41, 0x10, 0x00]],
        };
        expect_refused(&verified(&mut odd_padding), Status::MetadataMalformed);
    }

    #[test]
    fn nonempty_proof_node_carriers_require_pointers() {
        let mut root = Carrier::filled(node::HASH_BYTES, 0);
        let carriers = [Slice { ptr: ptr::null(), len: 1 }];
        let mut output = sentinel();
        let nodes = SliceSlice { ptr: carriers.as_ptr(), len: carriers.len() };
        let status = verify(&mut root, tests::lent(&[]), nodes, Some(NonNull::from(&mut output)));
        assert_eq!(status, Status::InvalidArgument);
        assert!(is_sentinel(output));
    }

    #[test]
    fn proof_node_ranges_protect_descriptor_backing_and_encoded_bytes() {
        let mut root = Carrier::filled(node::HASH_BYTES, 0);
        let mut encoded = Carrier::filled(size_of::<Slice>(), 0);
        let mut descriptors = Carrier::of::<Slice>(0);
        descriptors.put(0, tests::lent(&encoded.bytes()[..1]));
        let nodes =
            SliceSlice { ptr: tests::raw(descriptors.as_ptr::<Slice>()).cast_const(), len: 1 };
        let before = (descriptors.clone(), encoded.clone());
        for output in [descriptors.as_ptr(), encoded.as_ptr()] {
            assert_eq!(
                verify(&mut root, tests::lent(&[]), nodes, output),
                Status::OverlappingRanges
            );
            assert_eq!((descriptors.clone(), encoded.clone()), before);
        }
        let mut value = sentinel();
        for listed in
            [nodes, SliceSlice { ptr: ptr::null(), len: 0 }, SliceSlice { ptr: nodes.ptr, len: 0 }]
        {
            let status =
                verify(&mut root, tests::lent(&[]), listed, Some(NonNull::from(&mut value)));
            assert_eq!((status, is_sentinel(value)), (Status::MetadataMalformed, true));
        }
    }

    #[test]
    fn storage_proof_verification_admits_its_buffers_in_order() {
        let row = state_proof::READ_PROOF.rows().next().unwrap();
        let mut proof = ReadProof::of(&row, "state_root", "storage_key", "proof_nodes");
        let slices = proof.slices();
        let nodes = SliceSlice { ptr: slices.as_ptr(), len: slices.len() };
        let key = tests::lent(proof.key.bytes());
        let mut output = Carrier::filled(sum(size_of::<Slice>(), 1), tests::MARKER);
        let misaligned = output.at::<Slice>(1);
        assert_eq!(verify(&mut proof.root, key, nodes, misaligned), Status::MisalignedBuffer);
        assert_eq!(verify(&mut proof.root, key, nodes, None), Status::InvalidArgument);
        let aligned = output.as_ptr();
        // SAFETY: the inputs outlive the call; a null root is refused before any write.
        let status =
            unsafe { bittensor_metal_metadata_storage_proof_verify(None, key, nodes, aligned) };
        assert_eq!(status, Status::InvalidArgument);
        let mut shifted =
            Carrier::filled(sum(slices.len().checked_mul(size_of::<Slice>()).unwrap(), 1), 0);
        for (index, slice) in slices.iter().enumerate() {
            let at = sum(1, index.checked_mul(size_of::<Slice>()).unwrap());
            let target = shifted.at::<Slice>(at).unwrap();
            // SAFETY: the carrier holds the slice's bytes at `at`; `write_unaligned` needs no
            // alignment.
            unsafe { target.write_unaligned(*slice) };
        }
        let unaligned =
            SliceSlice { ptr: tests::raw(shifted.at::<Slice>(1)).cast_const(), len: slices.len() };
        assert_eq!(verify(&mut proof.root, key, unaligned, aligned), Status::MisalignedBuffer);
        let missing = SliceSlice { ptr: ptr::null(), len: 1 };
        assert_eq!(verify(&mut proof.root, key, missing, aligned), Status::InvalidArgument);
        assert!(output.bytes().iter().all(|&byte| byte == tests::MARKER));
    }

    /// The `System.Account` key of the zero account.
    fn account_key() -> Carrier {
        let row = regression::STORAGE_KEY
            .rows()
            .find(|row| row.get("id").unwrap().as_str() == "system.account.zero");
        Carrier::copied(&tests::field(&row.unwrap(), "expected"))
    }

    /// Decodes `key` of the `entry` into outputs of `parts` and `lengths` bytes, each filled with
    /// the marker.
    fn decoded(
        opened: &Opened,
        entry: &MetadataStorageEntry,
        key: &[u8],
        parts: usize,
        lengths: usize,
    ) -> Decoded {
        let mut decoded = Decoded {
            status: Status::Ok,
            parts: Carrier::filled(parts, tests::MARKER),
            lengths: Carrier::filled(lengths.checked_mul(WORD).unwrap(), tests::MARKER),
            summary: Carrier::of::<ByteSequenceExtent>(tests::MARKER),
        };
        let output = MutSlice { ptr: tests::raw(decoded.parts.at::<u8>(0)), len: parts };
        let out_lengths =
            SizeMutSlice { ptr: tests::raw(decoded.lengths.at::<usize>(0)), len: lengths };
        let summary = decoded.summary.as_ptr();
        decoded.status = decode(opened, entry, key, output, out_lengths, summary);
        decoded
    }

    /// Decodes `key` of `entry` into the given outputs.
    fn decode(
        opened: &Opened,
        entry: &MetadataStorageEntry,
        key: &[u8],
        output: MutSlice,
        out_lengths: SizeMutSlice,
        out_parts: Option<NonNull<ByteSequenceExtent>>,
    ) -> Status {
        // SAFETY: the handle is one init wrote, the inputs outlive the call, and every output is
        // null or lies in memory the test owns.
        unsafe {
            bittensor_metal_metadata_storage_key_decode(
                opened.handle(),
                Some(NonNull::from(entry)),
                tests::lent(key),
                output,
                out_lengths,
                out_parts,
            )
        }
    }

    #[test]
    fn storage_key_decode_reports_its_parts_and_their_sizes() {
        let opened = Opened::pinned();
        let key = account_key();
        let mut probe = decoded(opened, &ACCOUNT, key.bytes(), 0, 0);
        assert_eq!((probe.status, probe.summary()), (Status::OutputTooSmall, (1, ACCOUNT_BYTES)));
        let mut short = decoded(opened, &ACCOUNT, key.bytes(), ACCOUNT_BYTES, 0);
        assert_eq!((short.status, short.summary()), (Status::OutputTooSmall, (1, ACCOUNT_BYTES)));
        assert!(short.parts.bytes().iter().all(|&byte| byte == tests::MARKER));
        let mut decoded_key = decoded(opened, &ACCOUNT, key.bytes(), ACCOUNT_BYTES, 1);
        assert_eq!((decoded_key.status, decoded_key.summary()), (Status::Ok, (1, ACCOUNT_BYTES)));
        assert_eq!(decoded_key.parts.bytes(), &[0_u8; ACCOUNT_BYTES]);
        assert_eq!(decoded_key.length(0), ACCOUNT_BYTES);
        let mut truncated = decoded(opened, &ACCOUNT, &key.bytes()[..48], ACCOUNT_BYTES, 1);
        assert_eq!(truncated.status, Status::RuntimeDecodeMalformed);
        assert_eq!(truncated.summary(), (UNTOUCHED, UNTOUCHED));
        assert_eq!(truncated.length(0), UNTOUCHED);
        let unknown = MetadataStorageEntry {
            pallet_name: Slice::lent(b"System"),
            entry_name: Slice::lent(b"Nothing"),
        };
        let refused = decoded(opened, &unknown, key.bytes(), ACCOUNT_BYTES, 1);
        assert_eq!(refused.status, Status::RuntimeUnknownStorageEntry);
        let value = [42_u8, 0, 0, 0];
        let number = MetadataStorageEntry {
            pallet_name: Slice::lent(b"System"),
            entry_name: Slice::lent(b"Number"),
        };
        let mut cursor = Carrier::of::<ValueCursor>(0);
        // SAFETY: the handle is one init wrote, the entry and the value outlive the cursor's use,
        // and the cursor is valid for a write.
        let status = unsafe {
            value::bittensor_metal_metadata_value_cursor_storage_init(
                opened.handle(),
                Some(NonNull::from(&number)),
                tests::lent(&value),
                cursor.as_ptr(),
            )
        };
        assert_eq!(status, Status::Ok);
        let mut node = Carrier::of::<CursorNode>(tests::MARKER);
        let mut present = 0_u8;
        // SAFETY: the cursor is one init wrote; the outputs are valid for writes.
        let stepped = unsafe {
            value::bittensor_metal_metadata_value_cursor_next(
                cursor.as_ptr(),
                node.as_ptr(),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!((stepped, present), (Status::Ok, 1));
    }

    /// The first, middle and last offsets of `len` bytes.
    fn samples(len: usize) -> [usize; 3] {
        [0, len.checked_div(2).unwrap(), len.checked_sub(1).unwrap()]
    }

    /// The regions `opened` retains: its handle, its metadata bytes and its tables.
    fn retained(opened: &Opened) -> [(*mut u8, usize); 3] {
        let handle = tests::raw(opened.at::<u8>(0));
        let source = opened.source();
        [
            (handle, handle::METADATA_HANDLE_BYTES),
            (source.as_ptr().cast_mut(), source.len()),
            (handle.wrapping_add(handle::METADATA_HANDLE_BYTES), opened.table_bytes()),
        ]
    }

    /// The first, middle and last bytes of each region `opened` retains.
    fn retained_bytes(opened: &Opened) -> Vec<*mut u8> {
        let mut bytes = Vec::new();
        for (start, len) in retained(opened) {
            bytes.extend(samples(len).map(|offset| start.wrapping_add(offset)));
        }
        bytes
    }

    /// Aligned words inside the first, middle and last parts of each region `opened` retains.
    fn retained_words(opened: &Opened) -> Vec<*mut usize> {
        let mut words = Vec::new();
        for start in [0, handle::METADATA_HANDLE_BYTES] {
            let len = if start == 0 { handle::METADATA_HANDLE_BYTES } else { opened.table_bytes() };
            for offset in samples(len) {
                let aligned = sum(start, offset).checked_div(WORD).unwrap().checked_mul(WORD);
                words.push(tests::raw(opened.at::<usize>(aligned.unwrap())));
            }
        }
        // SAFETY: every bit pattern is a usize, and only the addresses of the words are taken.
        let (_, source, _) = unsafe { opened.source().align_to::<usize>() };
        let base = source.as_ptr().cast_mut();
        words.extend(samples(source.len()).map(|index| base.wrapping_add(index)));
        words
    }

    #[test]
    fn key_decode_outputs_inside_the_key_or_what_a_handle_retains_are_refused_before_writes() {
        let opened = Opened::pinned();
        let mut key = account_key();
        let before_key = key.clone();
        let before = Vec::from(opened.bytes());
        let lengths_in_key = SizeMutSlice { ptr: tests::raw(key.at::<usize>(0)), len: 1 };
        let mut parts = Carrier::filled(ACCOUNT_BYTES, tests::MARKER);
        let mut summary = Carrier::of::<ByteSequenceExtent>(tests::MARKER);
        let output = MutSlice { ptr: tests::raw(parts.at::<u8>(0)), len: ACCOUNT_BYTES };
        let status =
            decode(opened, &ACCOUNT, key.bytes(), output, lengths_in_key, summary.as_ptr());
        assert_eq!(status, Status::OverlappingRanges);
        assert_eq!(key, before_key);
        let mut lengths = Carrier::filled(WORD, tests::MARKER);
        let room = SizeMutSlice { ptr: tests::raw(lengths.at::<usize>(0)), len: 1 };
        let mut cases = Vec::new();
        for at in retained_bytes(opened) {
            cases.push((MutSlice { ptr: at, len: 1 }, room, summary.as_ptr()));
        }
        for word in retained_words(opened) {
            cases.push((output, SizeMutSlice { ptr: word, len: 1 }, summary.as_ptr()));
            cases.push((output, room, NonNull::new(word.cast())));
        }
        for (refused, out_lengths, out_parts) in cases {
            let overlapped =
                decode(opened, &ACCOUNT, before_key.bytes(), refused, out_lengths, out_parts);
            assert_eq!(overlapped, Status::OverlappingRanges);
            assert_eq!(opened.bytes(), before.as_slice());
            let written = parts.bytes().iter().chain(lengths.bytes()).chain(summary.bytes());
            assert!(written.copied().all(|byte| byte == tests::MARKER));
        }
    }

    #[test]
    fn key_decode_admits_its_entry_and_outputs_in_order() {
        let opened = Opened::pinned();
        let key = account_key();
        let mut shifted_entry = Carrier::filled(sum(size_of::<MetadataStorageEntry>(), 1), 0);
        let target = shifted_entry.at::<MetadataStorageEntry>(1).unwrap();
        // SAFETY: the carrier holds the entry's bytes one byte in; `write_unaligned` needs no
        // alignment.
        unsafe { target.write_unaligned(ACCOUNT) };
        let mut parts = Carrier::filled(sum(ACCOUNT_BYTES, WORD), tests::MARKER);
        let mut summary = Carrier::filled(sum(size_of::<ByteSequenceExtent>(), 1), tests::MARKER);
        let output = MutSlice { ptr: tests::raw(parts.at::<u8>(0)), len: ACCOUNT_BYTES };
        let mut lengths = Carrier::filled(sum(WORD, 1), tests::MARKER);
        let aligned = SizeMutSlice { ptr: tests::raw(lengths.at::<usize>(0)), len: 1 };
        let misaligned = SizeMutSlice { ptr: tests::raw(lengths.at::<usize>(1)), len: 1 };
        let missing = SizeMutSlice { ptr: ptr::null_mut(), len: 1 };
        let mut account = ACCOUNT;
        let named = ptr::from_mut(&mut account);
        let summary_at = summary.as_ptr();
        let shifted = summary.at::<ByteSequenceExtent>(1);
        for Refusal { entry, out_lengths, out_parts, expected } in [
            Refusal::of(target.as_ptr(), aligned, summary_at, Status::MisalignedBuffer),
            Refusal::of(ptr::null_mut(), aligned, summary_at, Status::InvalidArgument),
            Refusal::of(named, misaligned, summary_at, Status::MisalignedBuffer),
            Refusal::of(named, missing, summary_at, Status::InvalidArgument),
            Refusal::of(named, aligned, shifted, Status::MisalignedBuffer),
            Refusal::of(named, aligned, None, Status::InvalidArgument),
        ] {
            // SAFETY: the handle is one init wrote, the inputs outlive the call, and every
            // output is null or lies in memory the test owns; each call is refused before a
            // write.
            let status = unsafe {
                bittensor_metal_metadata_storage_key_decode(
                    opened.handle(),
                    NonNull::new(entry),
                    tests::lent(key.bytes()),
                    output,
                    out_lengths,
                    out_parts,
                )
            };
            assert_eq!(status, expected);
            let written = parts.bytes().iter().chain(lengths.bytes()).chain(summary.bytes());
            assert!(written.copied().all(|byte| byte == tests::MARKER));
        }
    }
}
