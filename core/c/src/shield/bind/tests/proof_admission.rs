//! Null and overlapping inputs and outputs on a valid Shield proof request.

use core::ptr::{self, NonNull};

use vectors::signing;

use crate::metadata::handle::Metadata;
use crate::metadata::tests::{Carrier, Opened};
use crate::shield::bind::tests::{OuterValues, Vec};
use crate::shield::seal::{self, ShieldProofInput};
use crate::slice::{MutSlice, Scratch, Slice};
use crate::status::Status;
use crate::subtensor::signing_transaction;

/// Bytes in the disjoint scratch and output slices.
///
/// The proof must report its sizes when this much scratch is insufficient.
const ROOM: usize = 64;
/// One metadata pointer, six borrowed slices and five output destinations.
const POINTERS: usize = 12;
/// The first writable argument.
const FIRST_OUTPUT: usize = 7;

/// A Shield proof request with its inputs and outputs placed in caller memory.
struct Request<'input> {
    /// Length of the separate slots in the arena.
    stride: usize,
    /// The six nonempty slices the proof request borrows.
    input: [&'input [u8]; 6],
    /// Opened metadata, which is address-bound.
    metadata: NonNull<Metadata>,
    /// Value and output storage.
    arena: Carrier,
}

impl<'input> Request<'input> {
    /// Copies all six values into disjoint slots.
    fn new(metadata: NonNull<Metadata>, input: &[&'input [u8]; 6]) -> Self {
        let sizes = input.map(<[u8]>::len);
        let stride = sizes.into_iter().max().unwrap().max(ROOM).next_multiple_of(align_of::<u64>());
        let mut arena = Carrier::filled(
            POINTERS.saturating_sub(1).saturating_mul(stride),
            signing_transaction::tests::MARKER,
        );
        for (index, value) in input.iter().enumerate() {
            assert_ne!(*value, &[]);
            let offset = index.saturating_mul(stride);
            let end = offset.saturating_add(value.len());
            for (destination, &source) in arena.bytes_mut()[offset..end].iter_mut().zip(*value) {
                *destination = source;
            }
        }
        Self { stride, input: *input, metadata, arena }
    }

    /// Builds an input slice for the slot at `index`.
    fn input_slice(&self, values: &[Option<NonNull<u8>>; 6], index: usize) -> Slice {
        let len = self.input.get(index).unwrap().len();
        let ptr = match values.get(index) {
            Some(Some(pointer)) => pointer.as_ptr().cast_const(),
            _ => ptr::null(),
        };
        Slice { ptr, len }
    }

    /// Calls the proof export with one pointer set to null or placed over another.
    fn call(&mut self, moved: usize, peer: Option<usize>) -> Status {
        let mut pointers = [None; POINTERS];
        let [metadata_slot, slots @ ..] = &mut pointers;
        *metadata_slot = Some(self.metadata.cast::<u8>());
        for (index, slot) in slots.iter_mut().enumerate() {
            *slot = self.arena.at::<u8>(index.saturating_mul(self.stride));
        }
        if let Some(argument) = pointers.get_mut(moved) {
            *argument = peer.and_then(|index| {
                if index == 0 {
                    Some(self.metadata.cast())
                } else {
                    self.arena.at(index.saturating_sub(1).saturating_mul(self.stride))
                }
            });
        }
        let [
            metadata,
            call,
            explicit,
            implicit,
            outer,
            outer_implicit,
            symbol,
            scratch,
            required,
            output,
            written,
            hash,
        ] = pointers;
        let values = [call, explicit, implicit, outer, outer_implicit, symbol];
        let [
            call_slice,
            explicit_slice,
            implicit_slice,
            outer_slice,
            outer_implicit_slice,
            symbol_slice,
        ] = core::array::from_fn(|index| self.input_slice(&values, index));
        let scratch =
            Scratch { ptr: scratch.map(NonNull::as_ptr).unwrap_or(ptr::null_mut()), len: ROOM };
        let output =
            MutSlice { ptr: output.map(NonNull::as_ptr).unwrap_or(ptr::null_mut()), len: ROOM };
        let proof_input = ShieldProofInput {
            call: call_slice,
            extension: explicit_slice,
            implicit: implicit_slice,
            outer_extension: outer_slice,
            outer_implicit: outer_implicit_slice,
            decimals: signing_transaction::tests::DECIMALS,
            token_symbol: symbol_slice,
        };
        // SAFETY: the metadata owner is live, all present buffers fit in their slots, and every
        // extent placed over another argument is rejected before any write.
        unsafe {
            seal::bittensor_metal_shield_proof_encode(
                metadata.map(NonNull::cast),
                Some(NonNull::from(&proof_input)),
                scratch,
                required.map(NonNull::cast),
                output,
                written.map(NonNull::cast),
                hash.map(NonNull::cast),
            )
        }
    }
}

/// Every nullable pointer and every ordered output/peer overlap reaches its check.
#[test]
fn shield_proof_null_and_overlap_checks_reach_the_selected_argument() {
    let metadata = Opened::pinned().handle().unwrap();
    let row = signing::TRANSACTION.rows().next().unwrap();
    let call = signing_transaction::tests::current_call();
    let explicit = signing_transaction::tests::field(&row, "extension");
    let implicit = signing_transaction::tests::field(&row, "implicit");
    let outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
    let [outer_explicit, outer_implicit] = outer.values();
    let input: [&[u8]; 6] = [&call, &explicit, &implicit, &outer_explicit, &outer_implicit, b"TAO"];
    let mut request = Request::new(metadata, &input);
    let before = Vec::from(request.arena.bytes());
    for argument in 0..POINTERS {
        assert_eq!(request.call(argument, None), Status::InvalidArgument, "null {argument}");
        assert_eq!(request.arena.bytes(), before);
    }
    for output in FIRST_OUTPUT..POINTERS {
        for peer in 0..POINTERS {
            if output != peer {
                assert_eq!(
                    request.call(output, Some(peer)),
                    Status::OverlappingRanges,
                    "{output} over {peer}"
                );
                assert_eq!(request.arena.bytes(), before);
            }
        }
    }
    assert_eq!(request.call(POINTERS, None), Status::InsufficientScratch);
}
