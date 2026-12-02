//! Admission of every address-bound handle and caller-stored cursor: each header type's export is
//! given every other handle and cursor in its place, zeroed and marker bytes, a moved copy of its
//! handle, its handle with each layout word forged, and each cursor redirected to every handle of
//! another type.
//!
//! Each case asserts the C API contract checked by `metadata_proof_kat.c`: rejecting invalid,
//! foreign, moved, or forged handles and cursors with `InvalidArgument` (or the expected status).

use c::metadata::{encoder, open, path, proof_transaction, value};
use c::runtime::walk;
use c::shield::{cursor, view};
use c::status::Status;
use c::subtensor::{call_preimage, signing_transaction, versioned_order};

use crate::handles::world::World;

mod build;
mod world;

/// Bytes of an address.
const WORD: usize = size_of::<usize>();

/// Every carrier a world holds.
const CARRIERS: [Carrier; 27] = [
    Carrier::Metadata,
    Carrier::ProofTransaction,
    Carrier::RetainedProofTransaction,
    Carrier::ProofValue,
    Carrier::RetainedProofValue,
    Carrier::Signing,
    Carrier::Shield,
    Carrier::Encrypted,
    Carrier::Order,
    Carrier::MetadataValueCursor,
    Carrier::TransactionValueCursor,
    Carrier::ProofValueValueCursor,
    Carrier::Encoder,
    Carrier::MetadataPath,
    Carrier::TransactionPath,
    Carrier::ProofValuePath,
    Carrier::Extension,
    Carrier::Extrinsic,
    Carrier::PreimageCursor,
    Carrier::Relation,
    Carrier::PreimageValueCursor,
    Carrier::OrderValueCursor,
    Carrier::ShieldValueCursor,
    Carrier::PreimagePath,
    Carrier::ShieldPath,
    Carrier::Zeroed,
    Carrier::Marker,
];

/// The address-bound handles.
const HANDLES: [Carrier; 9] = [
    Carrier::Metadata,
    Carrier::ProofTransaction,
    Carrier::RetainedProofTransaction,
    Carrier::ProofValue,
    Carrier::RetainedProofValue,
    Carrier::Signing,
    Carrier::Shield,
    Carrier::Encrypted,
    Carrier::Order,
];

/// The handle types, each with the offset of every layout word its admission checks against
/// the handle's address: its own address, then the end of the handle or the workspace after it.
const LAYOUT: [(Carrier, &[usize]); 6] = [
    (Carrier::Metadata, &[0, WORD]),
    (Carrier::ProofTransaction, &[0, WORD]),
    (Carrier::ProofValue, &[0, WORD]),
    (Carrier::Order, &[0]),
    (Carrier::Signing, &[2 * WORD]),
    (Carrier::Shield, &[3 * WORD]),
];

/// The cursors, each with the handle it was started over.
const CURSORS: [(Carrier, Carrier); 16] = [
    (Carrier::MetadataValueCursor, Carrier::Metadata),
    (Carrier::TransactionValueCursor, Carrier::ProofTransaction),
    (Carrier::ProofValueValueCursor, Carrier::ProofValue),
    (Carrier::Encoder, Carrier::Metadata),
    (Carrier::MetadataPath, Carrier::Metadata),
    (Carrier::TransactionPath, Carrier::ProofTransaction),
    (Carrier::ProofValuePath, Carrier::ProofValue),
    (Carrier::Extension, Carrier::ProofTransaction),
    (Carrier::Extrinsic, Carrier::Metadata),
    (Carrier::PreimageCursor, Carrier::Signing),
    (Carrier::Relation, Carrier::Signing),
    (Carrier::PreimageValueCursor, Carrier::Signing),
    (Carrier::OrderValueCursor, Carrier::Order),
    (Carrier::ShieldValueCursor, Carrier::Shield),
    (Carrier::PreimagePath, Carrier::Signing),
    (Carrier::ShieldPath, Carrier::Shield),
];

/// One export per header type, with the outputs in the arena's reserved slots.
const CALLS: [(Carrier, Call); 18] = [
    (Carrier::Metadata, |world, carrier| {
        // SAFETY: the carrier and the outputs lie in the arena.
        unsafe {
            open::bittensor_metal_metadata_spec_version(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::ProofTransaction, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            open::bittensor_metal_metadata_proof_transaction_digest(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::ProofValue, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            open::bittensor_metal_metadata_proof_value_digest(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::Signing, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            signing_transaction::bittensor_metal_subtensor_signing_transaction_account(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::Shield, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            view::bittensor_metal_shield_transaction_inner_account(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::Order, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            versioned_order::bittensor_metal_subtensor_versioned_order_value_cursor_init(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::MetadataValueCursor, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_skip(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::Encoder, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            encoder::bittensor_metal_metadata_value_encode(
                world::at(carrier),
                world::at(world.output(0)),
                world::at(world.output(1)),
            )
        }
    }),
    (Carrier::MetadataPath, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            path::bittensor_metal_metadata_type_path_cursor_next(
                world::at(carrier),
                world::at(world.output(0)),
                world::at(world.output(1)),
            )
        }
    }),
    (Carrier::Extension, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extension_cursor_next(
                world::at(carrier),
                world::at(world.output(0)),
                world::at(world.output(1)),
            )
        }
    }),
    (Carrier::Extrinsic, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            walk::bittensor_metal_runtime_extrinsic_cursor_next(
                world::at(carrier),
                world::at(world.output(0)),
                world::at(world.output(1)),
            )
        }
    }),
    (Carrier::PreimageCursor, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_cursor_next(
                world::at(carrier),
                world::at(world.output(0)),
                world::at(world.output(1)),
            )
        }
    }),
    (Carrier::Relation, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_relation_view(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::PreimageValueCursor, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_value_cursor_skip(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::OrderValueCursor, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            versioned_order::bittensor_metal_subtensor_versioned_order_value_cursor_skip(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::ShieldValueCursor, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            cursor::bittensor_metal_shield_transaction_value_cursor_skip(
                world::at(carrier),
                world::at(world.output(0)),
            )
        }
    }),
    (Carrier::PreimagePath, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_type_path_cursor_next(
                world::at(carrier),
                world::at(world.output(0)),
                world::at(world.output(1)),
            )
        }
    }),
    (Carrier::ShieldPath, |world, carrier| {
        // SAFETY: as above.
        unsafe {
            cursor::bittensor_metal_shield_transaction_type_path_cursor_next(
                world::at(carrier),
                world::at(world.output(0)),
                world::at(world.output(1)),
            )
        }
    }),
];

/// What an export finds where it admits a handle or a cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Carrier {
    /// A metadata handle.
    Metadata,
    /// An available proof transaction handle.
    ProofTransaction,
    /// The proof transaction handle a signing transaction holds.
    RetainedProofTransaction,
    /// An available proof value handle.
    ProofValue,
    /// The proof value handle an order holds.
    RetainedProofValue,
    /// A signing transaction with one call preimage.
    Signing,
    /// A Shield transaction.
    Shield,
    /// An encrypted Shield transaction.
    Encrypted,
    /// A versioned order.
    Order,
    /// A value cursor over a metadata.
    MetadataValueCursor,
    /// A value cursor over a proof transaction's call.
    TransactionValueCursor,
    /// A value cursor over a proof value.
    ProofValueValueCursor,
    /// A value encoder cursor.
    Encoder,
    /// A type path cursor over a metadata.
    MetadataPath,
    /// A type path cursor over a proof transaction.
    TransactionPath,
    /// A type path cursor over a proof value.
    ProofValuePath,
    /// A proof transaction's extension cursor.
    Extension,
    /// An extrinsic cursor.
    Extrinsic,
    /// A signing transaction's call preimage cursor.
    PreimageCursor,
    /// A call preimage relation.
    Relation,
    /// A value cursor over a relation's containing call.
    PreimageValueCursor,
    /// A value cursor over an order.
    OrderValueCursor,
    /// A value cursor over a Shield transaction's outer extension.
    ShieldValueCursor,
    /// A type path cursor over a relation's containing call.
    PreimagePath,
    /// A type path cursor over a Shield transaction's outer proof.
    ShieldPath,
    /// A block of zeros.
    Zeroed,
    /// A block of marker bytes.
    Marker,
}

/// One export that admits a carrier, called with the carrier at the address it is given.
type Call = fn(&World, *mut u8) -> Status;

/// Returns the type an export's parameter names for `carrier`: a retained proof is a proof, an
/// encrypted Shield transaction a Shield transaction, and every value or type path cursor over a
/// metadata, a proof transaction or a proof value is one value or type path cursor.
const fn header_type(carrier: Carrier) -> Carrier {
    match carrier {
        Carrier::RetainedProofTransaction => Carrier::ProofTransaction,
        Carrier::RetainedProofValue => Carrier::ProofValue,
        Carrier::Encrypted => Carrier::Shield,
        Carrier::TransactionValueCursor | Carrier::ProofValueValueCursor => {
            Carrier::MetadataValueCursor
        }
        Carrier::TransactionPath | Carrier::ProofValuePath => Carrier::MetadataPath,
        Carrier::Metadata
        | Carrier::ProofTransaction
        | Carrier::ProofValue
        | Carrier::Signing
        | Carrier::Shield
        | Carrier::Order
        | Carrier::MetadataValueCursor
        | Carrier::Encoder
        | Carrier::MetadataPath
        | Carrier::Extension
        | Carrier::Extrinsic
        | Carrier::PreimageCursor
        | Carrier::Relation
        | Carrier::PreimageValueCursor
        | Carrier::OrderValueCursor
        | Carrier::ShieldValueCursor
        | Carrier::PreimagePath
        | Carrier::ShieldPath
        | Carrier::Zeroed
        | Carrier::Marker => carrier,
    }
}

/// Returns the export that admits the header type of `carrier`.
fn call_for(carrier: Carrier) -> Call {
    CALLS.iter().find(|(kind, _)| *kind == header_type(carrier)).unwrap().1
}

/// Calls `call` with `address` and asserts that it returns an invalid argument and writes
/// nothing.
fn rejects(world: &World, call: Call, address: *mut u8, case: &str) {
    let before = world.snapshot();
    assert_eq!(call(world, address), Status::InvalidArgument, "{case}");
    assert!(world.equals(&before), "{case} writes nothing");
}

/// Every header type's export, given every carrier of another header type and zeroed and
/// marker bytes: an invalid argument, and nothing written. Its own carriers pass admission.
#[test]
fn every_export_rejects_every_other_carrier() {
    let world = build::world();
    for (kind, call) in CALLS {
        for carrier in CARRIERS {
            let address = world.carrier(carrier);
            if header_type(carrier) == kind {
                let advances = CURSORS.iter().any(|(entry, _)| *entry == carrier);
                let before = if advances { Some(world.copy(carrier)) } else { None };
                let status = call(&world, address);
                assert_ne!(status, Status::InvalidArgument, "{kind:?} admits {carrier:?}");
                world.mark_outputs();
                if let Some(before) = before {
                    // SAFETY: the saved cursor and the original have distinct SLOT-byte reservations.
                    unsafe { core::ptr::copy_nonoverlapping(before, address, world::SLOT) };
                }
            } else {
                rejects(&world, call, address, &format!("{kind:?} given {carrier:?}"));
            }
        }
    }
}

/// Every handle moved, and every handle with each layout word its admission checks forged: an
/// invalid argument, and nothing written.
#[test]
fn every_handle_rejects_a_moved_or_forged_layout() {
    let world = build::world();
    for handle in HANDLES {
        let call = call_for(handle);
        let moved = world.copy(handle);
        rejects(&world, call, moved, &format!("a moved {handle:?}"));
        let words = LAYOUT.iter().find(|(kind, _)| *kind == header_type(handle)).unwrap().1;
        for &offset in words {
            let address = world.carrier(handle);
            let word = address.wrapping_add(offset);
            let original = world.pointer(word);
            world.store(word, original.map_addr(|raw| raw.wrapping_add(1)));
            rejects(&world, call, address, &format!("{handle:?} with word {offset} forged"));
            world.store(word, original);
        }
    }
}

/// Every cursor whose words address its handle's workspace, moved onto every handle of another
/// header type: an invalid argument, and nothing written.
#[test]
fn every_cursor_rejects_every_other_handle() {
    let world = build::world();
    for (entry, owner) in CURSORS {
        let call = call_for(entry);
        for target in HANDLES {
            if header_type(target) != header_type(owner) {
                let moved = world.redirect(entry, owner, target);
                rejects(&world, call, moved, &format!("{entry:?} over {target:?}"));
            }
        }
    }
}
