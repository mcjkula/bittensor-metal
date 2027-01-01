//! The metadata exports: the address-bound metadata handle, its cursors, the value encoder and
//! the metadata proof.

pub mod cursor;
pub mod encoder;
pub mod generate;
pub mod handle;
pub mod node;
pub mod open;
pub mod path;
pub mod proof_transaction;
pub mod proof_value;
pub mod query;
pub mod storage;
pub mod trie;
pub mod value;
pub mod walk;

#[cfg(test)]
pub(crate) mod tests {
    //! The pinned metadata opened into a handle, and carriers of raw bytes, shared by the
    //! tests of the metadata exports.

    extern crate alloc;
    extern crate std;

    use alloc::vec::Vec;
    use core::ptr::{self, NonNull};
    use core::slice;
    use std::sync;

    use bittensor_crypto::hash::{self, sha2};
    use bittensor_metadata::decode::{census, open};
    use bittensor_metadata::proof::value;
    use bittensor_metadata::registry::TypeId;
    use vectors::metadata_proof::{self, ProofInput};
    use vectors::table::{Row, Table};

    use crate::metadata::handle::{self, Metadata};
    use crate::slice::{MutSlice, Slice};
    use crate::status::Status;

    /// The byte a test fills an output with, to see that a failed call leaves it.
    pub(crate) const MARKER: u8 = 0xA5;

    /// The decimals of the native token of the proof vectors.
    pub(crate) const DECIMALS: u8 = 9;

    /// The symbol of the native token of the proof vectors.
    pub(crate) const TOKEN_SYMBOL: &[u8] = b"TAO";

    /// The owner byte of a consumed proof.
    const CONSUMED_OWNER: u8 = 2;

    /// What a proof value's init leaves in the size output when it fails.
    pub(crate) const UNREPORTED: usize = 0xA5A5;

    /// The pinned metadata, opened once per process.
    #[expect(
        clippy::disallowed_types,
        reason = "made once per test process and only read; its handles stay at its address"
    )]
    static PINNED: sync::OnceLock<Opened> = sync::OnceLock::new();

    /// Subtensor spec 452 V15 metadata, opened once per process.
    #[expect(
        clippy::disallowed_types,
        reason = "made once per test process and only read; its handles stay at its address"
    )]
    static SPEC452_V15: sync::OnceLock<Opened> = sync::OnceLock::new();

    /// Subtensor spec 452 V16 metadata, opened once per process.
    #[expect(
        clippy::disallowed_types,
        reason = "made once per test process and only read; its handles stay at its address"
    )]
    static SPEC452_V16: sync::OnceLock<Opened> = sync::OnceLock::new();

    /// The SHA-256 of the pinned metadata and of Subtensor spec 452 V15, each hashed once per
    /// process.
    #[expect(
        clippy::disallowed_types,
        reason = "hashed once per test process and only read afterwards"
    )]
    static BASE_SHA256: [sync::OnceLock<[u8; sha2::SHA256_DIGEST_BYTES]>; 2] =
        [sync::OnceLock::new(), sync::OnceLock::new()];

    /// A metadata handle in a workspace the fixture owns.
    #[derive(Debug)]
    pub(crate) struct Opened {
        /// The workspace, in words for the handle's alignment.
        workspace: Vec<u64>,
        /// The metadata bytes the handle reads.
        source: Source,
    }

    /// The metadata bytes of a handle: borrowed for the whole run, or owned by the fixture in a
    /// heap allocation that stays put when the fixture moves.
    #[derive(Debug)]
    enum Source {
        /// Bytes that outlive every handle.
        Borrowed(&'static [u8]),
        /// Bytes the fixture owns.
        Owned(Vec<u8>),
    }

    impl Opened {
        /// The pinned metadata, opened once per process and lent to every test that only reads
        /// it. The handle is bound to its address, and the static never moves.
        pub(crate) fn pinned() -> &'static Self {
            PINNED.get_or_init(|| Self::of(subtensor_metadata::METADATA))
        }

        /// Subtensor spec 452 V15 metadata, opened once per process and lent to every test that
        /// only reads it.
        pub(crate) fn spec452_v15() -> &'static Self {
            SPEC452_V15.get_or_init(|| Self::of(vectors::metadata::SUBTENSOR_SPEC452_V15))
        }

        /// Subtensor spec 452 V16 metadata, opened once per process and lent to every test that
        /// only reads it.
        pub(crate) fn spec452_v16() -> &'static Self {
            SPEC452_V16.get_or_init(|| Self::of(vectors::metadata::SUBTENSOR_SPEC452_V16))
        }

        /// Opens `bytes`, which outlive the handle.
        pub(crate) fn of(bytes: &'static [u8]) -> Self {
            Self { workspace: Self::opened(bytes), source: Source::Borrowed(bytes) }
        }

        /// Opens `source`, which the fixture keeps for the handle.
        pub(crate) fn owning(source: Vec<u8>) -> Self {
            let workspace = Self::opened(&source);
            Self { workspace, source: Source::Owned(source) }
        }

        /// The workspace bytes: the handle, then its tables.
        pub(crate) fn bytes(&self) -> &[u8] {
            // SAFETY: the words are initialized, and any u64 is eight bytes.
            unsafe {
                slice::from_raw_parts(
                    self.workspace.as_ptr().cast(),
                    self.workspace.len().checked_mul(size_of::<u64>()).unwrap(),
                )
            }
        }

        /// The metadata bytes the handle reads.
        pub(crate) fn source(&self) -> &[u8] {
            match &self.source {
                Source::Borrowed(bytes) => bytes,
                Source::Owned(bytes) => bytes,
            }
        }

        /// A pointer `offset` bytes into the workspace, for an output the call must refuse.
        pub(crate) fn at<T>(&self, offset: usize) -> Option<NonNull<T>> {
            NonNull::new(
                self.workspace.as_ptr().cast::<u8>().cast_mut().wrapping_add(offset).cast(),
            )
        }

        /// Bytes of the tables after the handle.
        pub(crate) fn table_bytes(&self) -> usize {
            self.metadata().opened().table_bytes().unwrap()
        }

        /// The handle.
        pub(crate) fn handle(&self) -> Option<NonNull<Metadata>> {
            NonNull::new(self.workspace.as_ptr().cast_mut().cast())
        }

        /// The address of the handle.
        pub(crate) fn address(&self) -> usize {
            self.workspace.as_ptr().addr()
        }

        /// The bytes of the handle.
        pub(crate) fn handle_bytes(&self) -> &[u8] {
            // SAFETY: the workspace holds at least the handle's bytes, and any u64 is eight bytes.
            unsafe {
                slice::from_raw_parts(self.workspace.as_ptr().cast(), handle::METADATA_HANDLE_BYTES)
            }
        }

        /// The metadata the handle reads.
        pub(crate) fn metadata(&self) -> open::Metadata<'_> {
            // SAFETY: init wrote the handle, and its workspace outlives the view.
            let bound = unsafe { handle::admit_metadata(self.handle()) }.unwrap();
            // SAFETY: as above.
            unsafe { bound.metadata() }.unwrap()
        }

        /// A workspace that holds the handle of `bytes`.
        fn opened(bytes: &[u8]) -> Vec<u64> {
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
                crate::metadata::open::bt_metadata_init(
                    lent(bytes),
                    room,
                    Some(NonNull::from(&mut required)),
                    Some(NonNull::from(&mut handle)),
                )
            };
            assert_eq!(status, Status::Ok);
            workspace
        }
    }

    /// A xorshift generator of test bytes from a seed written in the test.
    #[derive(Debug, Clone)]
    pub(crate) struct Draws {
        /// The state, never zero.
        state: u64,
    }

    impl Draws {
        /// The first shift of a step.
        const FIRST: u32 = 13;

        /// The second shift of a step.
        const SECOND: u32 = 7;

        /// The third shift of a step.
        const THIRD: u32 = 17;

        /// A generator from the nonzero `seed`.
        pub(crate) const fn new(seed: u64) -> Self {
            Self { state: seed }
        }

        /// The next byte.
        pub(crate) const fn byte(&mut self) -> u8 {
            self.state ^= self.state << Self::FIRST;
            self.state ^= self.state >> Self::SECOND;
            self.state ^= self.state << Self::THIRD;
            self.state.to_le_bytes()[0]
        }

        /// The next 32-bit word.
        pub(crate) const fn word(&mut self) -> u32 {
            u32::from_le_bytes([self.byte(), self.byte(), self.byte(), self.byte()])
        }
    }

    /// Caller memory of `len` bytes, aligned for every carrier, which a test reads and forges.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) struct Carrier {
        /// The bytes, in words for the alignment.
        words: Vec<u64>,
        /// Number of bytes.
        len: usize,
    }

    impl Carrier {
        /// A carrier of `len` bytes, each `byte`.
        pub(crate) fn filled(len: usize, byte: u8) -> Self {
            let mut carrier = Self { words: alloc::vec![0; len.div_ceil(size_of::<u64>())], len };
            carrier.bytes_mut().fill(byte);
            carrier
        }

        /// A carrier that holds a copy of `bytes`.
        pub(crate) fn copied(bytes: &[u8]) -> Self {
            let mut carrier = Self::filled(bytes.len(), 0);
            // reason: the carrier holds exactly `bytes.len()` bytes.
            for (target, source) in carrier.bytes_mut().iter_mut().zip(bytes) {
                *target = *source;
            }
            carrier
        }

        /// A carrier of a `T`, each byte `byte`.
        pub(crate) fn of<T>(byte: u8) -> Self {
            Self::filled(size_of::<T>(), byte)
        }

        /// The bytes, read through a shared borrow that leaves pointers already lent valid.
        pub(crate) fn bytes(&self) -> &[u8] {
            // SAFETY: the words hold at least `len` bytes, and any u64 is eight bytes.
            unsafe { slice::from_raw_parts(self.words.as_ptr().cast(), self.len) }
        }

        /// The `T` at `offset`, at any alignment.
        pub(crate) fn read<T: Copy>(&self, offset: usize) -> T {
            assert!(offset.checked_add(size_of::<T>()).is_some_and(|end| end <= self.len));
            let source = self.words.as_ptr().cast::<u8>().wrapping_add(offset).cast::<T>();
            // SAFETY: the carrier holds the bytes and its words are initialized;
            // `read_unaligned` needs no alignment, and the tests read only integers and header
            // structs, which take every bit pattern.
            unsafe { source.read_unaligned() }
        }

        /// The carrier as a pointer to a `T`, at `offset` bytes.
        pub(crate) fn at<T>(&mut self, offset: usize) -> Option<NonNull<T>> {
            NonNull::new(self.words.as_mut_ptr().cast::<u8>().wrapping_add(offset).cast())
        }

        /// The carrier as a pointer to a `T`.
        pub(crate) fn as_ptr<T>(&mut self) -> Option<NonNull<T>> {
            self.at(0)
        }

        /// The bytes, writable.
        pub(crate) fn bytes_mut(&mut self) -> &mut [u8] {
            // SAFETY: the words hold at least `len` bytes, any u64 is eight bytes, and the borrow
            // is unique.
            unsafe { slice::from_raw_parts_mut(self.words.as_mut_ptr().cast(), self.len) }
        }

        /// Writes `word` at `offset`, which is aligned for it.
        pub(crate) fn put<T>(&mut self, offset: usize, word: T) {
            assert!(offset.checked_add(size_of::<T>()).is_some_and(|end| end <= self.len));
            let target = self.at::<T>(offset).unwrap();
            // SAFETY: the carrier holds the bytes and the offset is aligned for `T`.
            unsafe { target.write(word) };
        }
    }

    /// A proof value handle in a workspace the fixture owns, with the bytes it verified.
    #[derive(Debug)]
    pub(crate) struct Proven {
        /// The envelope.
        envelope: Vec<u8>,
        /// The value's encoding.
        encoded: Vec<u8>,
        /// The workspace, in words for the handle's alignment.
        workspace: Vec<u64>,
        /// Bytes of the workspace the value took.
        len: usize,
    }

    impl Proven {
        /// Opens `envelope` with `encoded`, and returns the status, the size it reported and the
        /// fixture.
        pub(crate) fn open(envelope: Vec<u8>, encoded: Vec<u8>) -> (Status, usize, Self) {
            let scratch = value::ProofValueCursor::scratch_len(&envelope).unwrap();
            let len = handle::PROOF_VALUE_HANDLE_BYTES
                .checked_add(1)
                .and_then(|len| len.checked_add(scratch));
            let len = len.unwrap();
            Self::open_in(envelope, encoded, len)
        }

        /// Opens `envelope` with `encoded` in a workspace of `len` bytes, as [`Self::open`].
        pub(crate) fn open_in(
            envelope: Vec<u8>,
            encoded: Vec<u8>,
            len: usize,
        ) -> (Status, usize, Self) {
            let mut workspace = alloc::vec![0_u64; len.div_ceil(size_of::<u64>())];
            let (mut required, mut handle) = (UNREPORTED, None);
            // SAFETY: every buffer outlives the call.
            let status = unsafe {
                crate::metadata::open::bt_metadata_proof_value_init(
                    lent(&envelope),
                    lent(&encoded),
                    MutSlice { ptr: workspace.as_mut_ptr().cast(), len },
                    Some(NonNull::from(&mut required)),
                    Some(NonNull::from(&mut handle)),
                )
            };
            (status, required, Self { envelope, encoded, workspace, len })
        }

        /// The handle.
        pub(crate) fn handle(&self) -> Option<NonNull<handle::ProofValueHandle>> {
            NonNull::new(self.workspace.as_ptr().cast_mut().cast())
        }

        /// The address of the handle.
        pub(crate) fn address(&self) -> usize {
            self.workspace.as_ptr().addr()
        }

        /// The envelope.
        pub(crate) fn envelope(&self) -> &[u8] {
            &self.envelope
        }

        /// The value's encoding.
        pub(crate) fn encoded(&self) -> &[u8] {
            &self.encoded
        }

        /// The workspace bytes.
        pub(crate) fn workspace_bytes(&self) -> &[u8] {
            // SAFETY: the words hold at least `len` bytes, and any u64 is eight bytes.
            unsafe { slice::from_raw_parts(self.workspace.as_ptr().cast(), self.len) }
        }

        /// Marks the value consumed, as a later stage that takes it does.
        pub(crate) fn consume(&mut self) {
            let owner = self
                .workspace
                .as_mut_ptr()
                .cast::<u8>()
                .wrapping_add(handle::PROOF_VALUE_HANDLE_BYTES);
            // SAFETY: the owner byte lies inside the workspace, which the fixture owns.
            unsafe { owner.write(CONSUMED_OWNER) };
        }
    }

    /// The core's view of `bytes`: the shared handle's when they are the pinned metadata, and
    /// otherwise opened in `work`.
    pub(crate) fn core_view<'bytes>(
        bytes: &'bytes [u8],
        work: &'bytes mut Vec<u8>,
    ) -> open::Metadata<'bytes> {
        if ptr::eq(bytes, subtensor_metadata::METADATA) {
            return Opened::pinned().metadata();
        }
        if ptr::eq(bytes, vectors::metadata::SUBTENSOR_SPEC452_V16) {
            return Opened::spec452_v16().metadata();
        }
        work.resize(census::workspace_len(bytes).unwrap(), 0);
        open::Metadata::init(bytes, work).unwrap()
    }

    /// The raw pointer of `at`, null when absent.
    pub(crate) fn raw<T>(at: Option<NonNull<T>>) -> *mut T {
        match at {
            Some(present) => present.as_ptr(),
            None => ptr::null_mut(),
        }
    }

    /// The unsigned cell `name` of `row`.
    pub(crate) fn unsigned(row: &Row, name: &str) -> usize {
        usize::try_from(row.get(name).unwrap().parse_unsigned().unwrap()).unwrap()
    }

    /// The bit-sequence metadata set `index` of `sets`: its row and its base with the patches
    /// of `patches` for that set, each replacing the bytes it expects.
    pub(crate) fn bit_metadata(sets: Table, patches: Table, index: usize) -> (Row, Vec<u8>) {
        let row = sets.rows().nth(index).unwrap();
        let v15 = unsigned(&row, "version") == 15;
        let base = if v15 {
            vectors::metadata::SUBTENSOR_SPEC452_V15
        } else {
            vectors::metadata::SUBTENSOR_SPEC452_V16
        };
        let digest = BASE_SHA256[usize::from(v15)].get_or_init(|| {
            let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
            hash::sha2_256(base, &mut digest);
            digest
        });
        assert_eq!(Vec::from(digest), field(&row, "base_sha256"));
        let mut output = Vec::new();
        let mut cursor = 0_usize;
        for patch in patches.rows().filter(|patch| unsigned(patch, "row") == index) {
            let expected = field(&patch, "expected");
            let offset = unsigned(&patch, "offset");
            let end = offset.checked_add(expected.len()).unwrap();
            assert!(offset >= cursor);
            assert_eq!(&base[offset..end], expected.as_slice());
            output.extend_from_slice(&base[cursor..offset]);
            output.extend(field(&patch, "replacement"));
            cursor = end;
        }
        output.extend_from_slice(&base[cursor..]);
        (row, output)
    }

    /// The bytes of the hex cell `name` of `row`.
    pub(crate) fn field(row: &Row, name: &str) -> Vec<u8> {
        let cell = row.get(name).unwrap();
        let mut output = alloc::vec![0_u8; cell.byte_len()];
        cell.parse_bytes_into(&mut output).unwrap();
        output
    }

    /// The slice that lends `bytes`.
    pub(crate) const fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    /// The proof or proof value envelope the generator writes for `input`, and its metadata
    /// digest, as the recorded vectors hold them.
    pub(crate) fn recorded_proof(input: &ProofInput<'_>) -> (Vec<u8>, [u8; 32]) {
        let row = metadata_proof::recorded(input).unwrap();
        (field(&row, "proof"), row.get("digest").unwrap().parse_bytes().unwrap())
    }

    /// The envelope of the proof of `encoded`, a value of `root` of the metadata `opened`
    /// holds, with the proof vectors' token: the bytes the proof value encode export writes.
    pub(crate) fn envelope_of(opened: &Opened, root: TypeId, encoded: &[u8]) -> Vec<u8> {
        let (envelope, _) = recorded_proof(&value_input(opened.source(), root, encoded));
        envelope
    }

    /// The inputs of the proof of the call, extension and implicit values `parts` over
    /// `metadata`, with the token `token_symbol` of nine decimals.
    pub(crate) const fn transaction_input<'input>(
        metadata: &'input [u8],
        parts: &[&'input [u8]; 3],
        token_symbol: &'input [u8],
    ) -> ProofInput<'input> {
        let &[value, extension, implicit] = parts;
        ProofInput {
            metadata,
            root: None,
            value,
            extension,
            implicit,
            outer: None,
            decimals: DECIMALS,
            token_symbol,
        }
    }

    /// The inputs of the proof value of `encoded`, a value of `root` of `metadata`, with the
    /// proof vectors' token.
    pub(crate) const fn value_input<'input>(
        metadata: &'input [u8],
        root: TypeId,
        encoded: &'input [u8],
    ) -> ProofInput<'input> {
        ProofInput {
            metadata,
            root: Some(root.get()),
            value: encoded,
            extension: &[],
            implicit: &[],
            outer: None,
            decimals: DECIMALS,
            token_symbol: TOKEN_SYMBOL,
        }
    }
}
