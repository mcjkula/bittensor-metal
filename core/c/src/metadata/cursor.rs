//! The cursors a caller stores: each header carrier and the state that lives in it.
//!
//! A state holds raw handle and buffer addresses alongside fixed-width progress integers, so one
//! progress layout fits the carrier on every target and any bytes a caller leaves in a carrier are
//! checked before being dereferenced.

use core::ptr::{self, NonNull};

use bittensor_metadata::cursor::progress::Progress;
use bittensor_metadata::encoder::cursor::progress;
use bittensor_metadata::registry::TypeId;

use crate::metadata::proof_transaction::TransactionPart;
use crate::slice::{MutSlice, Slice};

/// Bytes of `BtValueCursor`.
pub const VALUE_CURSOR_BYTES: usize = 608;

/// Bytes of `BtValueEncoderCursor`.
pub const VALUE_ENCODER_CURSOR_BYTES: usize = 872;

/// Bytes of `BtTypePathCursor`.
pub const TYPE_PATH_CURSOR_BYTES: usize = 24;

/// Bytes of `BtMetadataProofTransactionExtensionCursor`.
pub const PROOF_EXTENSION_CURSOR_BYTES: usize = 16;

/// Alignment of every cursor carrier.
const CURSOR_ALIGNMENT: usize = 8;

/// Bytes after a state's last field up to its alignment on a 64-bit target, kept zero so a store
/// writes no indeterminate byte to caller memory.
const TAIL: usize = if size_of::<usize>() == size_of::<u64>() { 4 } else { 0 };

/// Bytes between a proof transaction walk's source part and its addresses, kept zero.
const PART_GAP: usize = 3;

/// The tag of a value cursor over a metadata handle's value.
pub(crate) const METADATA_VALUE_TAG: u32 = 0x5641_4C43;

/// The tag of a type path walk over a metadata handle's type.
pub(crate) const METADATA_TYPE_PATH_TAG: u32 = 0x5459_5043;

/// The tag of a value encoder.
pub(crate) const VALUE_ENCODER_TAG: u32 = 0x5645_4E43;

/// The tag of a value cursor over a value of a proof transaction.
pub(crate) const PROOF_TRANSACTION_VALUE_TAG: u32 = 0x5056_4354;

/// The tag of a value cursor over a proof value handle.
pub(crate) const PROOF_VALUE_VALUE_TAG: u32 = 0x5056_5643;

/// The tag of a value cursor over a Subtensor versioned order.
pub(crate) const VERSIONED_ORDER_VALUE_TAG: u32 = 0x4F56_4354;

/// The tag of a value cursor over a Subtensor call preimage relation's call.
pub(crate) const CALL_PREIMAGE_VALUE_TAG: u32 = 0x4856_4354;

/// The tag of a value cursor over a Shield transaction.
pub(crate) const SHIELD_VALUE_TAG: u32 = 0x5356_4354;

/// The tag of a type path walk over a proof transaction's type.
pub(crate) const PROOF_TRANSACTION_TYPE_PATH_TAG: u32 = 0x5054_5043;

/// The tag of a type path walk over a proof value handle's type.
pub(crate) const PROOF_VALUE_TYPE_PATH_TAG: u32 = 0x5056_5443;

/// The tag of a type path walk over a Subtensor call preimage relation's call.
pub(crate) const CALL_PREIMAGE_TYPE_PATH_TAG: u32 = 0x4854_5043;

/// The tag of a type path walk over a Shield transaction's outer proof.
pub(crate) const SHIELD_TYPE_PATH_TAG: u32 = 0x5354_5043;

/// The tag of a walk of a proof transaction's extensions.
pub(crate) const PROOF_EXTENSION_TAG: u32 = 0x5058_4543;

/// Words of a value cursor carrier.
const VALUE_CURSOR_WORDS: usize = VALUE_CURSOR_BYTES / size_of::<*const ()>();

/// Words of a value encoder cursor carrier.
const VALUE_ENCODER_CURSOR_WORDS: usize = VALUE_ENCODER_CURSOR_BYTES / size_of::<*const ()>();

/// Words of a type path cursor carrier.
const TYPE_PATH_CURSOR_WORDS: usize = TYPE_PATH_CURSOR_BYTES / size_of::<*const ()>();

/// Words of a proof extension cursor carrier.
const PROOF_EXTENSION_CURSOR_WORDS: usize = PROOF_EXTENSION_CURSOR_BYTES / size_of::<*const ()>();

/// The header's `BtValueCursor`: caller storage for one value cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct ValueCursor {
    /// The storage, in words that keep the provenance of the addresses they hold.
    storage: [*const (); VALUE_CURSOR_WORDS],
}

const _: () = assert!(
    size_of::<ValueCursor>() == VALUE_CURSOR_BYTES && align_of::<ValueCursor>() == CURSOR_ALIGNMENT,
    "BtValueCursor layout",
);

/// The header's `BtValueEncoderCursor`: caller storage for one value encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct ValueEncoderCursor {
    /// The storage, in words that keep the provenance of the addresses they hold.
    storage: [*const (); VALUE_ENCODER_CURSOR_WORDS],
}

const _: () = assert!(
    size_of::<ValueEncoderCursor>() == VALUE_ENCODER_CURSOR_BYTES
        && align_of::<ValueEncoderCursor>() == CURSOR_ALIGNMENT,
    "BtValueEncoderCursor layout",
);

/// The header's `BtTypePathCursor`: caller storage for one type path walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct TypePathCursor {
    /// The storage, in words that keep the provenance of the address they hold.
    storage: [*const (); TYPE_PATH_CURSOR_WORDS],
}

const _: () = assert!(
    size_of::<TypePathCursor>() == TYPE_PATH_CURSOR_BYTES
        && align_of::<TypePathCursor>() == CURSOR_ALIGNMENT,
    "BtTypePathCursor layout",
);

/// The header's `BtMetadataProofTransactionExtensionCursor`: caller storage for one
/// walk of a proof transaction's extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct ProofExtensionCursor {
    /// The storage, in words that keep the provenance of the address they hold.
    storage: [*const (); PROOF_EXTENSION_CURSOR_WORDS],
}

const _: () = assert!(
    size_of::<ProofExtensionCursor>() == PROOF_EXTENSION_CURSOR_BYTES
        && align_of::<ProofExtensionCursor>() == CURSOR_ALIGNMENT,
    "BtMetadataProofTransactionExtensionCursor layout",
);

/// The tag at the start of every value cursor, which names the state after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ValueCursorTag {
    /// The kind of state.
    value: u32,
    /// Zero.
    reserved: u32,
}

const _: () = assert!(
    size_of::<ValueCursorTag>() == 2 * size_of::<u32>()
        && align_of::<ValueCursorTag>() == align_of::<u32>(),
    "a value cursor tag is two u32 words",
);

/// A value cursor over a value of an address-bound metadata handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MetadataValueWalk {
    /// Names this state.
    tag: ValueCursorTag,
    /// The metadata handle.
    metadata: *const u8,
    /// The first byte of the value.
    source: *const u8,
    /// Bytes of the value.
    source_len: usize,
    /// Where the walk is.
    progress: Progress,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; TAIL],
}

const _: () = assert!(
    size_of::<MetadataValueWalk>()
        == size_of::<ValueCursorTag>() + 3 * size_of::<usize>() + size_of::<Progress>() + TAIL
        && size_of::<MetadataValueWalk>() <= VALUE_CURSOR_BYTES
        && align_of::<MetadataValueWalk>() <= align_of::<ValueCursor>(),
    "a metadata value cursor fits BtValueCursor",
);

/// A value cursor over a value of a proof transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ProofTransactionValueWalk {
    /// Names this state.
    tag: ValueCursorTag,
    /// The extension whose value it walks, for an extension source.
    extension_index: u32,
    /// Which part of the transaction it walks.
    source_part: u8,
    /// The bytes up to the alignment of the addresses, kept zero.
    gap: [u8; PART_GAP],
    /// The ownership byte of the transaction.
    ownership: *const u8,
    /// The proof transaction handle.
    transaction: *const u8,
    /// The first byte of the value.
    source: *const u8,
    /// Bytes of the value.
    source_len: usize,
    /// Where the walk is.
    progress: Progress,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; TAIL],
}

const _: () = assert!(
    size_of::<ProofTransactionValueWalk>()
        == size_of::<ValueCursorTag>()
            + size_of::<u32>()
            + size_of::<u8>()
            + PART_GAP
            + 4 * size_of::<usize>()
            + size_of::<Progress>()
            + TAIL
        && size_of::<ProofTransactionValueWalk>() <= VALUE_CURSOR_BYTES
        && align_of::<ProofTransactionValueWalk>() <= align_of::<ValueCursor>(),
    "a proof transaction value cursor fits BtValueCursor",
);

/// A value cursor over the value of a proof value handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ProofValueWalk {
    /// Names this state.
    tag: ValueCursorTag,
    /// The proof value handle.
    value: *const u8,
    /// The first byte of the value.
    source: *const u8,
    /// Bytes of the value.
    source_len: usize,
    /// Where the walk is.
    progress: Progress,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; TAIL],
}

const _: () = assert!(
    size_of::<ProofValueWalk>()
        == size_of::<ValueCursorTag>() + 3 * size_of::<usize>() + size_of::<Progress>() + TAIL
        && size_of::<ProofValueWalk>() <= VALUE_CURSOR_BYTES
        && align_of::<ProofValueWalk>() <= align_of::<ValueCursor>(),
    "a proof value cursor fits BtValueCursor",
);

/// A value encoder over a metadata handle and a caller output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ValueEncoding {
    /// Names this state.
    tag: u32,
    /// The bytes up to the alignment of the addresses, kept zero.
    gap: [u8; TAIL],
    /// The metadata handle.
    metadata: *const u8,
    /// The first byte of the output.
    output: *mut u8,
    /// Bytes of the output.
    output_len: usize,
    /// Where the encoding is.
    progress: progress::Progress,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; TAIL],
}

const _: () = assert!(
    size_of::<ValueEncoding>()
        == size_of::<u32>() + 2 * TAIL + 3 * size_of::<usize>() + size_of::<progress::Progress>()
        && size_of::<ValueEncoding>() <= VALUE_ENCODER_CURSOR_BYTES
        && align_of::<ValueEncoding>() <= align_of::<ValueEncoderCursor>(),
    "a value encoder fits BtValueEncoderCursor",
);

/// A walk of a type path stored inside a type-path cursor carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct TypePathWalk {
    /// The metadata, proof transaction, proof value, or Shield transaction handle.
    owner: *const u8,
    /// Names the owner.
    tag: u32,
    /// The type whose path it walks.
    type_id: u32,
    /// The next segment.
    index: u32,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; TAIL],
}

const _: () = assert!(
    size_of::<TypePathWalk>() == size_of::<usize>() + 3 * size_of::<u32>() + TAIL
        && size_of::<TypePathWalk>() <= TYPE_PATH_CURSOR_BYTES
        && align_of::<TypePathWalk>() <= align_of::<TypePathCursor>(),
    "a type path walk fits BtTypePathCursor",
);

/// A walk of a proof transaction's extensions stored inside an extension cursor carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ExtensionWalk {
    /// The proof transaction handle.
    transaction: *const u8,
    /// Names this state.
    tag: u32,
    /// The next extension.
    index: u32,
}

const _: () = assert!(
    size_of::<ExtensionWalk>() <= PROOF_EXTENSION_CURSOR_BYTES
        && align_of::<ExtensionWalk>() <= align_of::<ProofExtensionCursor>(),
    "an extension walk fits BtMetadataProofTransactionExtensionCursor",
);

impl ValueCursorTag {
    /// Returns the kind of state the tag names.
    pub(crate) const fn value(self) -> u32 {
        self.value
    }
}

impl MetadataValueWalk {
    /// Initializes the walk directly in `out` without staging a full walk on the stack.
    ///
    /// # Safety
    ///
    /// `out` is aligned, writable and separated from every other buffer of the call.
    pub(crate) unsafe fn write_start(
        output: NonNull<ValueCursor>,
        metadata: *const u8,
        source: Slice,
        type_id: TypeId,
    ) {
        let _: usize = metadata.expose_provenance();
        // SAFETY: the caller guarantees `out` is aligned and writable for the full carrier.
        unsafe { output.write_bytes(0, 1) };
        let mut walk_ptr = output.cast::<Self>();
        // SAFETY: every byte of `out` is initialized to zero, which is valid for every field,
        // and the walk fits `ValueCursor` at its alignment (asserted).
        let walk = unsafe { walk_ptr.as_mut() };
        walk.tag = ValueCursorTag { value: METADATA_VALUE_TAG, reserved: 0 };
        walk.metadata = metadata;
        walk.source = source.ptr;
        walk.source_len = source.len;
        walk.progress.write_root_zeroed(type_id);
    }

    /// Returns the address of the metadata handle. The caller stores it as an address, so it
    /// takes the provenance exposed there: a forged address reaches the handle checks.
    pub(crate) fn metadata(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.metadata.addr())
    }

    /// Returns the value the walk reads, as a caller slice.
    pub(crate) const fn source(&self) -> Slice {
        Slice { ptr: self.source, len: self.source_len }
    }

    /// The progress an in-place step mutates.
    pub(crate) const fn progress_mut(&mut self) -> &mut Progress {
        &mut self.progress
    }

    /// Zeros the reserved tail after a successful step.
    pub(crate) const fn clear_tail(&mut self) {
        self.tail = [0; TAIL];
    }
}

impl ValueEncoding {
    /// Initializes an encoder for `type_id` directly in `out` without staging a full progress on
    /// the stack.
    ///
    /// # Safety
    ///
    /// `out` is aligned, writable and separated from every other buffer of the call.
    // reason: stack-frame barrier keeping cursor zeroing and initialization out of `type_init`
    // while `path()` runs on Cortex-M33.
    #[inline(never)]
    pub(crate) unsafe fn write_type(
        cursor: NonNull<ValueEncoderCursor>,
        metadata: *const u8,
        output: MutSlice,
        type_id: TypeId,
    ) {
        let _: usize = metadata.expose_provenance();
        // SAFETY: the caller guarantees `cursor` is aligned and writable for the full carrier.
        unsafe { cursor.write_bytes(0, 1) };
        let mut state_ptr = cursor.cast::<Self>();
        // SAFETY: every byte of `cursor` is initialized to zero, which is valid for every field,
        // and the state fits `ValueEncoderCursor` at its alignment (asserted).
        let state = unsafe { state_ptr.as_mut() };
        state.tag = VALUE_ENCODER_TAG;
        state.metadata = metadata;
        state.output = output.ptr;
        state.output_len = output.len;
        state.progress.init_type_in_place(type_id);
    }

    /// Initializes an encoder from `prepared` directly in `cursor` without staging a full progress
    /// on the stack.
    ///
    /// # Safety
    ///
    /// `cursor` is aligned, writable and separated from every other buffer of the call.
    pub(crate) unsafe fn write_prepared(
        cursor: NonNull<ValueEncoderCursor>,
        metadata: *const u8,
        output: MutSlice,
        prepared: &progress::Prepared,
    ) {
        let _: usize = metadata.expose_provenance();
        // SAFETY: the caller guarantees `cursor` is aligned and writable for the full carrier.
        unsafe { cursor.write_bytes(0, 1) };
        let mut state_ptr = cursor.cast::<Self>();
        // SAFETY: every byte of `cursor` is initialized to zero, which is valid for every field,
        // and the state fits `ValueEncoderCursor` at its alignment (asserted).
        let state = unsafe { state_ptr.as_mut() };
        state.tag = VALUE_ENCODER_TAG;
        state.metadata = metadata;
        state.output = output.ptr;
        state.output_len = output.len;
        state.progress.apply_prepared(prepared);
    }

    /// Returns the address of the metadata handle, as [`MetadataValueWalk::metadata`].
    pub(crate) fn metadata(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.metadata.addr())
    }

    /// Returns the output the encoder writes, as a caller slice.
    pub(crate) const fn output(&self) -> MutSlice {
        MutSlice { ptr: self.output, len: self.output_len }
    }

    /// Returns where the encoder is.
    pub(crate) const fn progress(&self) -> &progress::Progress {
        &self.progress
    }

    /// Returns mutable access to where the encoder is, for in-place pushes.
    pub(crate) const fn progress_mut(&mut self) -> &mut progress::Progress {
        &mut self.progress
    }

    /// Zeros the reserved padding after a successful in-place push.
    pub(crate) const fn clear_padding(&mut self) {
        self.gap = [0; TAIL];
        self.tail = [0; TAIL];
    }
}

impl TypePathWalk {
    /// Byte offset of the `tag` field, shared by every walk laid out inside `TypePathCursor`.
    pub(crate) const TAG_OFFSET: usize = core::mem::offset_of!(Self, tag);

    /// The walk of the path of `type_id` of the handle at `owner` that `tag` names, at its
    /// first segment.
    pub(crate) fn new(owner: *const u8, tag: u32, type_id: TypeId) -> Self {
        let _: usize = owner.expose_provenance();
        Self { owner, tag, type_id: type_id.get(), index: 0, tail: [0; TAIL] }
    }

    /// Returns the address of the handle whose type it walks, as
    /// [`MetadataValueWalk::metadata`].
    pub(crate) fn owner(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.owner.addr())
    }

    /// Returns the tag that names the owner.
    pub(crate) const fn tag(&self) -> u32 {
        self.tag
    }

    /// Returns the type whose path it walks.
    pub(crate) const fn type_id(&self) -> TypeId {
        TypeId::new(self.type_id)
    }

    /// Returns the index of the next segment.
    pub(crate) const fn index(&self) -> u32 {
        self.index
    }

    /// Moves the walk to the segment `index`.
    pub(crate) const fn advance(&mut self, index: u32) {
        self.index = index;
        self.tail = [0; TAIL];
    }
}

impl ProofTransactionValueWalk {
    /// Initializes the walk directly in `out` without staging a full walk on the stack.
    ///
    /// # Safety
    ///
    /// `out` is aligned, writable and separated from every other buffer of the call.
    pub(crate) unsafe fn write_start(
        output: NonNull<ValueCursor>,
        transaction: *const u8,
        ownership: *const u8,
        part: &TransactionPart,
        source: &[u8],
        type_id: TypeId,
    ) {
        let _: usize = transaction.expose_provenance();
        // SAFETY: the caller guarantees `out` is aligned and writable for the full carrier.
        unsafe { output.write_bytes(0, 1) };
        let mut walk_ptr = output.cast::<Self>();
        // SAFETY: every byte of `out` is initialized to zero, which is valid for every field,
        // and the walk fits `ValueCursor` at its alignment (asserted).
        let walk = unsafe { walk_ptr.as_mut() };
        walk.tag = ValueCursorTag { value: PROOF_TRANSACTION_VALUE_TAG, reserved: 0 };
        walk.extension_index = part.extension_index();
        walk.source_part = part.source_byte();
        walk.ownership = ownership;
        walk.transaction = transaction;
        walk.source = source.as_ptr();
        walk.source_len = source.len();
        walk.progress.write_root_zeroed(type_id);
    }

    /// Returns the address of the proof transaction handle, as [`MetadataValueWalk::metadata`].
    pub(crate) fn transaction(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.transaction.addr())
    }

    /// Returns the address of the owner byte the walk was started with.
    pub(crate) fn ownership(&self) -> usize {
        self.ownership.addr()
    }

    /// Returns the part of the transaction the walk reads, or `None` for a source byte no start
    /// writes.
    pub(crate) const fn part(&self) -> Option<TransactionPart> {
        TransactionPart::try_from_bytes(self.source_part, self.extension_index)
    }

    /// Returns the value the walk reads, as a caller slice.
    pub(crate) const fn source(&self) -> Slice {
        Slice { ptr: self.source, len: self.source_len }
    }

    /// The progress an in-place step mutates.
    pub(crate) const fn progress_mut(&mut self) -> &mut Progress {
        &mut self.progress
    }

    /// Zeros the reserved tail after a successful step.
    pub(crate) const fn clear_tail(&mut self) {
        self.tail = [0; TAIL];
    }
}

impl ProofValueWalk {
    /// Initializes the walk directly in `out` without staging a full walk on the stack.
    ///
    /// # Safety
    ///
    /// `out` is aligned, writable and separated from every other buffer of the call.
    pub(crate) unsafe fn write_start(
        output: NonNull<ValueCursor>,
        value: *const u8,
        source: &[u8],
        type_id: TypeId,
    ) {
        let _: usize = value.expose_provenance();
        // SAFETY: the caller guarantees `out` is aligned and writable for the full carrier.
        unsafe { output.write_bytes(0, 1) };
        let mut walk_ptr = output.cast::<Self>();
        // SAFETY: every byte of `out` is initialized to zero, which is valid for every field,
        // and the walk fits `ValueCursor` at its alignment (asserted).
        let walk = unsafe { walk_ptr.as_mut() };
        walk.tag = ValueCursorTag { value: PROOF_VALUE_VALUE_TAG, reserved: 0 };
        walk.value = value;
        walk.source = source.as_ptr();
        walk.source_len = source.len();
        walk.progress.write_root_zeroed(type_id);
    }

    /// Returns the address of the proof value handle, as [`MetadataValueWalk::metadata`].
    pub(crate) fn value(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.value.addr())
    }

    /// Returns the value the walk reads, as a caller slice.
    pub(crate) const fn source(&self) -> Slice {
        Slice { ptr: self.source, len: self.source_len }
    }

    /// The progress an in-place step mutates.
    pub(crate) const fn progress_mut(&mut self) -> &mut Progress {
        &mut self.progress
    }

    /// Zeros the reserved tail after a successful step.
    pub(crate) const fn clear_tail(&mut self) {
        self.tail = [0; TAIL];
    }
}

impl ExtensionWalk {
    /// The walk of the extensions of the proof transaction handle at `transaction`, at the
    /// first.
    pub(crate) fn new(transaction: *const u8) -> Self {
        let _: usize = transaction.expose_provenance();
        Self { transaction, tag: PROOF_EXTENSION_TAG, index: 0 }
    }

    /// Returns the address of the proof transaction handle, as [`MetadataValueWalk::metadata`].
    pub(crate) fn transaction(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.transaction.addr())
    }

    /// Returns the tag that names the walk.
    pub(crate) const fn tag(self) -> u32 {
        self.tag
    }

    /// Returns the index of the next extension.
    pub(crate) const fn index(self) -> u32 {
        self.index
    }

    /// Returns the walk at the extension `index`.
    pub(crate) const fn at(self, index: u32) -> Self {
        Self { transaction: self.transaction, tag: self.tag, index }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A value cursor carrier filled with `word`, for testing initialization and error paths.
    pub(crate) const fn filled_value(word: *const ()) -> ValueCursor {
        ValueCursor { storage: [word; VALUE_CURSOR_WORDS] }
    }

    /// A type path cursor carrier filled with `word`, for testing initialization and error paths.
    pub(crate) const fn filled_type_path(word: *const ()) -> TypePathCursor {
        TypePathCursor { storage: [word; TYPE_PATH_CURSOR_WORDS] }
    }
}
