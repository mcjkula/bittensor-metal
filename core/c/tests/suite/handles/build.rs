//! Every handle and cursor of a world, built through the exports from the vectors.

use core::ptr;

use c::crypto::account_ids::AccountId32;
use c::crypto::ed25519;
use c::metadata::query::{self, MetadataCall};
use c::metadata::{encoder, open, path, proof_transaction, proof_value, value};
use c::runtime::walk;
use c::shield::{ShieldOuterTransactionInput, bind, cursor, seal, view};
use c::slice::{MutSlice, Scratch, Slice, SliceSlice};
use c::status::Status;
use c::subtensor::signing_transaction::{self, CallPreimageInput, CallPreimageInputSlice};
use c::subtensor::{call_preimage, versioned_order};
use vectors::metadata_proof::{self, OuterCall, ProofInput};
use vectors::table::Row;
use vectors::{shield, signing};

use crate::handles::Carrier;
use crate::handles::world::{self, World};
use crate::support::fixture;

/// The `VersionedOrder` type of the pinned metadata.
const VERSIONED_ORDER: u32 = 379;

/// The readable signing form of a versioned order.
const ORDER_FORM: u8 = 2;

/// The seed of the Shield transaction's signer.
const SIGNER_SEED: [u8; 32] = [0x42; 32];

/// The encryption seed of the Shield transaction.
const ENCRYPT_SEED: [u8; 56] = [0x31; 56];

/// The account of the signing transaction with a call preimage.
const PREIMAGE_SIGNER: [u8; 32] = [7; 32];

/// Bytes of the Shield transaction's scratch.
const SHIELD_SCRATCH: usize = 3200;

/// Bytes of a signing message and of an order workspace.
const MESSAGE: usize = 1 << 12;

/// Decimals of the token.
const DECIMALS: u8 = 9;

/// The pallet and call indices of `MevShield::submit_encrypted` in the pinned metadata.
const SUBMIT_ENCRYPTED: [u8; 2] = [30, 1];

/// A workspace that measures.
const NONE: MutSlice = MutSlice { ptr: ptr::null_mut(), len: 0 };

/// The vectors every world opens.
#[derive(Debug)]
struct Inputs {
    /// The call of the preimage relation's root.
    preimage_root: Vec<u8>,
    /// The preimage's call.
    preimage_call: Vec<u8>,
    /// The call of the current metadata proof vector.
    current_call: Vec<u8>,
    /// The extension values of the header vector.
    extension: Vec<u8>,
    /// The implicit values of the header vector.
    implicit: Vec<u8>,
    /// The header of the header vector.
    header: Vec<u8>,
    /// The proof nodes of `System::LastRuntimeUpgrade`.
    header_nodes: Vec<Vec<u8>>,
    /// The Shield vector's outer extension values.
    outer_extension: Vec<u8>,
    /// The Shield vector's outer implicit values.
    outer_implicit: Vec<u8>,
    /// The Shield vector's state proof nodes.
    state_nodes: Vec<Vec<u8>>,
    /// The first versioned order vector.
    order: Vec<u8>,
    /// Its signer.
    order_signer: Vec<u8>,
}

/// The metadata every step borrows.
#[derive(Debug, Clone, Copy)]
struct Opened {
    /// The metadata handle.
    metadata: *mut u8,
}

/// The call types the cursors start from.
#[derive(Debug, Clone, Copy)]
struct CallTypes {
    /// `RuntimeCall` in the metadata.
    metadata: u32,
    /// The call of the proof the signing transaction holds.
    held: u32,
    /// The call of the available proof transaction.
    available: u32,
}

/// The proof of a call with the header vector's values, and the call and values a proof
/// transaction borrows.
#[derive(Debug, Clone, Copy)]
struct Proof {
    /// The proof.
    proof: Slice,
    /// The call.
    call: Slice,
    /// The extension values.
    extension: Slice,
    /// The implicit values.
    implicit: Slice,
}

/// Builds every carrier but the zeroed and marker blocks through the exports.
pub(crate) fn world() -> World {
    let inputs = inputs();
    let len = subtensor_metadata::METADATA
        .len()
        .checked_mul(6)
        .and_then(|bytes| bytes.checked_add(4 << 20))
        .unwrap();
    let mut world = World::new(len);
    let opened = open_metadata(&mut world);
    let call_types = proofs(&mut world, &opened, &inputs);
    let seed = world.hold(SIGNER_SEED);
    let public = world.output(3);
    // SAFETY: the seed and the output lie in the arena.
    let derived = unsafe {
        ed25519::bittensor_metal_crypto_ed25519_public_key_derive(
            world::at(seed),
            world::at(public),
        )
    };
    assert_eq!(derived, Status::Ok, "the signer derives");
    let signer = <[u8; 32]>::try_from(world.bytes(public, 32)).unwrap();
    let (initial, _) = shield_transaction(&mut world, &inputs, &signer);
    world.add(Carrier::Shield, initial);
    let (sealed, scratch) = shield_transaction(&mut world, &inputs, &signer);
    let encrypted = encrypt(&mut world, sealed, scratch);
    world.add(Carrier::Encrypted, encrypted);
    metadata_cursors(&mut world, &inputs, call_types);
    subtensor_cursors(&mut world, call_types);
    let zeroed = world.zeroed(world::SLOT);
    world.add(Carrier::Zeroed, zeroed);
    let marker = world.place(world::SLOT);
    world.add(Carrier::Marker, marker);
    world.mark_outputs();
    world
}

/// Reads the vectors.
fn inputs() -> Inputs {
    let header = signing::TRANSACTION.rows().next().unwrap();
    let outer = shield::TRANSACTION.rows().next().unwrap();
    let current = metadata_proof::CURRENT.rows().next().unwrap();
    let preimage = vectors::call_preimage::PREIMAGE.rows().next().unwrap();
    let root = vectors::call_preimage::ROOTS.rows().next().unwrap();
    let order = vectors::versioned_order::ORDERS.rows().next().unwrap();
    Inputs {
        preimage_root: fixture::field(&root, "call"),
        preimage_call: fixture::field(&preimage, "preimage"),
        current_call: fixture::field(&current, "call"),
        extension: fixture::field(&header, "extension"),
        implicit: fixture::field(&header, "implicit"),
        header: fixture::field(&header, "encoded_header"),
        header_nodes: items(&header, "last_runtime_upgrade_proof_nodes"),
        outer_extension: fixture::field(&outer, "outer_extension"),
        outer_implicit: fixture::field(&outer, "outer_implicit"),
        state_nodes: items(&outer, "state_proof_nodes"),
        order: fixture::field(&order, "encoded"),
        order_signer: fixture::field(&order, "signer"),
    }
}

/// Returns the cell `name` of `row`, a list of hex items.
fn items(row: &Row, name: &str) -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    for item in row.get(name).unwrap().items() {
        let mut bytes = vec![0_u8; item.byte_len()];
        item.parse_bytes_into(&mut bytes).unwrap();
        all.push(bytes);
    }
    all
}

/// Returns a copy of `bytes` in the arena.
fn put(world: &mut World, bytes: &[u8]) -> Slice {
    let address = world.place(bytes.len());
    // SAFETY: the reservation holds the bytes.
    unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), address, bytes.len()) };
    Slice { ptr: address.cast_const(), len: bytes.len() }
}

/// Returns `len` writable bytes of the arena.
fn room(world: &mut World, len: usize) -> MutSlice {
    MutSlice { ptr: world.place(len), len }
}

/// The length a measuring call wrote to output slot `slot`, as writable bytes of the arena.
fn measured(world: &mut World, slot: usize) -> MutSlice {
    let len = world.word(world.output(slot));
    room(world, len)
}

/// Returns the address an init wrote to output slot `slot`.
fn written(world: &World, slot: usize) -> *mut u8 {
    world.pointer(world.output(slot))
}

/// Opens the pinned metadata.
fn open_metadata(world: &mut World) -> Opened {
    let bytes = put(world, vectors::metadata::SUBTENSOR_SPEC452_V16);
    let (required, handle) = (world.output(0), world.output(1));
    // SAFETY: a measuring call writes only the size to the arena.
    let _: Status = unsafe {
        open::bittensor_metal_metadata_init(bytes, NONE, world::at(required), world::at(handle))
    };
    let workspace = measured(world, 0);
    // SAFETY: the workspace lies in the arena.
    let status = unsafe {
        open::bittensor_metal_metadata_init(
            bytes,
            workspace,
            world::at(required),
            world::at(handle),
        )
    };
    assert_eq!(status, Status::Ok, "the metadata opens");
    let metadata = written(world, 1);
    world.add(Carrier::Metadata, metadata);
    Opened { metadata }
}

/// Returns the proof of `call` with the header vector's values, and with the Shield vector's
/// outer values when `outer` holds them, as the recorded vectors hold it.
fn proof(world: &mut World, inputs: &Inputs, call: &[u8], outer: Option<&OuterCall<'_>>) -> Proof {
    let input = ProofInput {
        metadata: vectors::metadata::SUBTENSOR_SPEC452_V16,
        root: None,
        value: call,
        extension: &inputs.extension,
        implicit: &inputs.implicit,
        outer: outer.copied(),
        decimals: DECIMALS,
        token_symbol: b"TAO",
    };
    let recorded = fixture::recorded_proof(&input);
    let proof = put(world, &recorded);
    let call = put(world, call);
    let extension = put(world, &inputs.extension);
    let implicit = put(world, &inputs.implicit);
    Proof { proof, call, extension, implicit }
}

/// Opens the proof transaction of `proved`.
fn transaction(world: &mut World, proved: &Proof) -> *mut u8 {
    let Proof { proof, call, extension, implicit } = *proved;
    let (required, handle) = (world.output(0), world.output(1));
    // SAFETY: a measuring call writes only the size to the arena.
    let _: Status = unsafe {
        open::bittensor_metal_metadata_proof_transaction_init(
            proof,
            call,
            extension,
            implicit,
            NONE,
            world::at(required),
            world::at(handle),
        )
    };
    let workspace = measured(world, 0);
    // SAFETY: the workspace lies in the arena.
    let status = unsafe {
        open::bittensor_metal_metadata_proof_transaction_init(
            proof,
            call,
            extension,
            implicit,
            workspace,
            world::at(required),
            world::at(handle),
        )
    };
    assert_eq!(status, Status::Ok, "the proof transaction opens");
    written(world, 1)
}

/// Returns the envelope of `encoded` as a value of `type_id`, as the recorded vectors hold
/// it, and the encoding it borrows.
fn envelope(world: &mut World, type_id: u32, encoded: &[u8]) -> [Slice; 2] {
    let input = ProofInput {
        metadata: vectors::metadata::SUBTENSOR_SPEC452_V16,
        root: Some(type_id),
        value: encoded,
        extension: &[],
        implicit: &[],
        outer: None,
        decimals: DECIMALS,
        token_symbol: b"TAO",
    };
    let recorded = fixture::recorded_proof(&input);
    [put(world, &recorded), put(world, encoded)]
}

/// Opens the proof value of `enveloped`.
fn proof_value_handle(world: &mut World, enveloped: &[Slice; 2]) -> *mut u8 {
    let [lent, encoded] = *enveloped;
    let (required, handle) = (world.output(0), world.output(1));
    // SAFETY: a measuring call writes only the size to the arena.
    let _: Status = unsafe {
        open::bittensor_metal_metadata_proof_value_init(
            lent,
            encoded,
            NONE,
            world::at(required),
            world::at(handle),
        )
    };
    let workspace = measured(world, 0);
    // SAFETY: the workspace lies in the arena.
    let status = unsafe {
        open::bittensor_metal_metadata_proof_value_init(
            lent,
            encoded,
            workspace,
            world::at(required),
            world::at(handle),
        )
    };
    assert_eq!(status, Status::Ok, "the proof value opens");
    written(world, 1)
}

/// Returns the slices of `nodes`, held in the arena.
fn nodes(world: &mut World, nodes: &[Vec<u8>]) -> SliceSlice {
    let slices: Vec<Slice> = nodes.iter().map(|node| put(world, node)).collect();
    let array = world.place(slices.len().checked_mul(size_of::<Slice>()).unwrap());
    for (index, slice) in slices.into_iter().enumerate() {
        world.store(array.wrapping_add(index.checked_mul(size_of::<Slice>()).unwrap()), slice);
    }
    SliceSlice { ptr: array.cast_const().cast(), len: nodes.len() }
}

/// Opens the signing transaction of `transaction` for `account` over the header vector.
fn signing_handle(
    world: &mut World,
    inputs: &Inputs,
    transaction: *mut u8,
    account: &[u8; 32],
    preimages: CallPreimageInputSlice,
) -> *mut u8 {
    let encoded_header = put(world, &inputs.header);
    let last_runtime_upgrade_proof_nodes = nodes(world, &inputs.header_nodes);
    let input = world.hold(signing_transaction::SigningTransactionInput {
        account: AccountId32 { bytes: *account },
        encoded_header,
        last_runtime_upgrade_proof_nodes,
        preimage_calls: preimages,
    });
    let (measurement, handle) = (world.output(0), world.output(1));
    let empty = Scratch { ptr: ptr::null_mut(), len: 0 };
    // SAFETY: a measuring call writes only the measurement to the arena.
    let _: Status = unsafe {
        signing_transaction::bittensor_metal_subtensor_signing_transaction_init(
            world::at(transaction),
            world::at(input),
            empty,
            NONE,
            world::at(measurement),
            None,
        )
    };
    let scratch_len = world.word(measurement.wrapping_add(size_of::<usize>()));
    let workspace = measured(world, 0);
    let scratch = room(world, scratch_len);
    // SAFETY: every buffer lies in the arena.
    let status = unsafe {
        signing_transaction::bittensor_metal_subtensor_signing_transaction_init(
            world::at(transaction),
            world::at(input),
            Scratch { ptr: scratch.ptr, len: scratch.len },
            workspace,
            world::at(measurement),
            world::at(handle),
        )
    };
    assert_eq!(status, Status::Ok, "the signing transaction opens");
    written(world, 1)
}

/// Opens a Shield transaction over a new signing transaction of the current call for `signer`,
/// and returns it with its scratch.
fn shield_transaction(world: &mut World, inputs: &Inputs, signer: &[u8; 32]) -> (*mut u8, Scratch) {
    let shield_call = OuterCall {
        call: SUBMIT_ENCRYPTED,
        extension: &inputs.outer_extension,
        implicit: &inputs.outer_implicit,
    };
    let proved = proof(world, inputs, &inputs.current_call, Some(&shield_call));
    let held = transaction(world, &proved);
    let no_preimages = CallPreimageInputSlice { ptr: ptr::null(), len: 0 };
    let inner = signing_handle(world, inputs, held, signer, no_preimages);
    let outer = ShieldOuterTransactionInput {
        extension: put(world, &inputs.outer_extension),
        implicit: put(world, &inputs.outer_implicit),
        encoded_header: put(world, &inputs.header),
        state_proof_nodes: nodes(world, &inputs.state_nodes),
        account: AccountId32 { bytes: *signer },
    };
    let carrier = world.hold(outer);
    let lent = room(world, SHIELD_SCRATCH);
    let scratch = Scratch { ptr: lent.ptr, len: lent.len };
    let (measurement, handle) = (world.output(0), world.output(1));
    // SAFETY: a measuring call writes only the measurement to the arena.
    let _: Status = unsafe {
        bind::bittensor_metal_shield_transaction_init(
            world::at(inner),
            world::at(carrier),
            scratch,
            NONE,
            world::at(measurement),
            None,
        )
    };
    let workspace = measured(world, 0);
    // SAFETY: every buffer lies in the arena.
    let status = unsafe {
        bind::bittensor_metal_shield_transaction_init(
            world::at(inner),
            world::at(carrier),
            scratch,
            workspace,
            world::at(measurement),
            world::at(handle),
        )
    };
    assert_eq!(status, Status::Ok, "the Shield transaction opens");
    (written(world, 1), scratch)
}

/// Encrypts the Shield transaction at `sealed` with its inner signature.
fn encrypt(world: &mut World, sealed: *mut u8, scratch: Scratch) -> *mut u8 {
    let message = room(world, MESSAGE);
    let (len, signature) = (world.output(0), world.output(1));
    // SAFETY: every buffer lies in the arena.
    let encoded = unsafe {
        view::bittensor_metal_shield_transaction_inner_signing_message_encode(
            world::at(sealed),
            message,
            world::at(len),
        )
    };
    assert_eq!(encoded, Status::Ok, "the inner message encodes");
    let seed = world.hold(SIGNER_SEED);
    let signed = Slice { ptr: message.ptr.cast_const(), len: world.word(len) };
    // SAFETY: as above.
    let signs = unsafe {
        ed25519::bittensor_metal_crypto_ed25519_sign(world::at(seed), signed, world::at(signature))
    };
    assert_eq!(signs, Status::Ok, "the inner message is signed");
    let encrypt_seed = world.hold(ENCRYPT_SEED);
    let output = world.output(2);
    // SAFETY: as above.
    let status = unsafe {
        seal::bittensor_metal_shield_transaction_ed25519_encrypt(
            world::at(sealed),
            world::at(signature),
            world::at(encrypt_seed),
            scratch,
            world::at(output),
        )
    };
    assert_eq!(status, Status::Ok, "the Shield transaction encrypts");
    written(world, 2)
}

/// Opens the signing transaction with a call preimage and the proof transaction it holds, an
/// available proof transaction and proof value, and an order that holds another proof value.
fn proofs(world: &mut World, opened: &Opened, inputs: &Inputs) -> CallTypes {
    let named =
        MetadataCall { pallet_name: put(world, b"System"), call_name: put(world, b"remark") };
    let carrier = world.hold(named);
    let output = world.output(3);
    // SAFETY: the handle is one init wrote; the carrier and the output lie in the arena.
    let found = unsafe {
        query::bittensor_metal_metadata_call_type_id(
            world::at(opened.metadata),
            world::at(carrier),
            world::at(output),
        )
    };
    assert_eq!(found, Status::Ok, "System::remark has a type");
    let call_type = world.id(output);
    let held_proof = proof(world, inputs, &inputs.preimage_root, None);
    let held = transaction(world, &held_proof);
    let [preimage, encoded] = envelope(world, call_type, &inputs.preimage_call);
    let input = world.hold(CallPreimageInput { envelope: preimage, call: encoded });
    let preimages = CallPreimageInputSlice { ptr: input.cast_const().cast(), len: 1 };
    let signing_carrier = signing_handle(world, inputs, held, &PREIMAGE_SIGNER, preimages);
    world.add(Carrier::RetainedProofTransaction, held);
    world.add(Carrier::Signing, signing_carrier);
    let available_proof = proof(world, inputs, &inputs.current_call, None);
    let available = transaction(world, &available_proof);
    world.add(Carrier::ProofTransaction, available);
    let proof_value = proof_value_handle(world, &[preimage, encoded]);
    world.add(Carrier::ProofValue, proof_value);
    let order_envelope = envelope(world, VERSIONED_ORDER, &inputs.order);
    let held_value = proof_value_handle(world, &order_envelope);
    let order_signer = put(world, &inputs.order_signer).ptr.cast_mut();
    let order_workspace = room(world, MESSAGE);
    let order = world.output(3);
    // SAFETY: every buffer lies in the arena.
    let status = unsafe {
        versioned_order::bittensor_metal_subtensor_versioned_order_init(
            world::at(held_value),
            world::at(order_signer),
            ORDER_FORM,
            order_workspace,
            world::at(order),
        )
    };
    assert_eq!(status, Status::Ok, "the order opens");
    world.add(Carrier::RetainedProofValue, held_value);
    world.add(Carrier::Order, written(world, 3));
    CallTypes {
        metadata: call_type,
        held: local_call_type(world, held),
        available: local_call_type(world, available),
    }
}

/// Returns the call type of the proof transaction at `handle`.
fn local_call_type(world: &World, handle: *mut u8) -> u32 {
    let output = world.output(3);
    // SAFETY: the handle is one init wrote; the output lies in the arena.
    let status = unsafe {
        proof_transaction::bittensor_metal_metadata_proof_transaction_extrinsic_metadata(
            world::at(handle),
            world::at(output),
        )
    };
    assert_eq!(status, Status::Ok, "the proof has an extrinsic");
    world.id(output.wrapping_add(size_of::<u32>()))
}

/// Starts the cursor `carrier` in a block of its own with `init`.
fn start(world: &mut World, carrier: Carrier, init: &dyn Fn(*mut u8) -> Status) {
    let block = world.place(world::SLOT);
    assert_eq!(init(block), Status::Ok, "{carrier:?} starts");
    world.add(carrier, block);
}

/// Starts the cursors over the metadata and the proofs.
fn metadata_cursors(world: &mut World, inputs: &Inputs, call_types: CallTypes) {
    let metadata = world.carrier(Carrier::Metadata);
    let available = world.carrier(Carrier::ProofTransaction);
    let held_value = world.carrier(Carrier::ProofValue);
    let encoded = put(world, &inputs.preimage_call);
    let output = room(world, MESSAGE);
    let prefix =
        inputs.current_call.len().checked_add(1).and_then(|len| len.checked_mul(4)).unwrap();
    let mut bare = vec![u8::try_from(prefix).unwrap(), 0x04];
    bare.extend_from_slice(&inputs.current_call);
    let extrinsic = put(world, &bare);
    start(world, Carrier::MetadataValueCursor, &|slot| {
        // SAFETY: the handle is one init wrote; the value and the cursor lie in the arena.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_type_init(
                world::at(metadata),
                call_types.metadata,
                encoded,
                world::at(slot),
            )
        }
    });
    start(world, Carrier::TransactionValueCursor, &|slot| {
        // SAFETY: as above.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_value_cursor_call_init(
                world::at(available),
                world::at(slot),
            )
        }
    });
    start(world, Carrier::ProofValueValueCursor, &|slot| {
        // SAFETY: as above.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_cursor_init(
                world::at(held_value),
                world::at(slot),
            )
        }
    });
    start(world, Carrier::Encoder, &|slot| {
        // SAFETY: as above.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_type_init(
                world::at(metadata),
                call_types.metadata,
                output,
                world::at(slot),
            )
        }
    });
    path_cursors(world, call_types, extrinsic);
}

/// Starts the type path cursors over the metadata and the proofs, the extension cursor, and the
/// extrinsic cursor over `extrinsic`.
fn path_cursors(world: &mut World, call_types: CallTypes, extrinsic: Slice) {
    let metadata = world.carrier(Carrier::Metadata);
    let available = world.carrier(Carrier::ProofTransaction);
    let held_value = world.carrier(Carrier::ProofValue);
    start(world, Carrier::MetadataPath, &|output| {
        // SAFETY: as above.
        unsafe {
            path::bittensor_metal_metadata_type_path_cursor_type_init(
                world::at(metadata),
                call_types.metadata,
                world::at(output),
            )
        }
    });
    start(world, Carrier::TransactionPath, &|output| {
        // SAFETY: as above.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init(
                world::at(available),
                call_types.available,
                world::at(output),
            )
        }
    });
    start(world, Carrier::ProofValuePath, &|output| {
        // SAFETY: as above.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_root_path_cursor_init(
                world::at(held_value),
                world::at(output),
            )
        }
    });
    start(world, Carrier::Extension, &|output| {
        // SAFETY: as above.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extension_cursor_init(
                world::at(available),
                world::at(output),
            )
        }
    });
    start(world, Carrier::Extrinsic, &|output| {
        // SAFETY: as above.
        unsafe {
            walk::bittensor_metal_runtime_extrinsic_cursor_init(
                world::at(metadata),
                extrinsic,
                world::at(output),
            )
        }
    });
}

/// Starts the cursors over the signing transaction, the order and the Shield transaction.
fn subtensor_cursors(world: &mut World, call_types: CallTypes) {
    let signing_carrier = world.carrier(Carrier::Signing);
    let order = world.carrier(Carrier::Order);
    let initial = world.carrier(Carrier::Shield);
    start(world, Carrier::PreimageCursor, &|output| {
        // SAFETY: the handle is one init wrote; the cursor lies in the arena.
        unsafe {
            call_preimage::bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(
                world::at(signing_carrier),
                world::at(output),
            )
        }
    });
    let walked = world.copy(Carrier::PreimageCursor);
    let has_value = world.output(3);
    start(world, Carrier::Relation, &|output| {
        // SAFETY: as above.
        unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_cursor_next(
                world::at(walked),
                world::at(output),
                world::at(has_value),
            )
        }
    });
    assert_eq!(world.bytes(has_value, 1), [1], "the cursor holds a relation");
    let relation = world.carrier(Carrier::Relation);
    start(world, Carrier::PreimageValueCursor, &|output| {
        // SAFETY: as above.
        unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(world::at(relation), world::at(output))
        }
    });
    start(world, Carrier::OrderValueCursor, &|output| {
        // SAFETY: as above.
        unsafe {
            versioned_order::bittensor_metal_subtensor_versioned_order_value_cursor_init(
                world::at(order),
                world::at(output),
            )
        }
    });
    start(world, Carrier::ShieldValueCursor, &|output| {
        // SAFETY: as above.
        unsafe {
            cursor::bittensor_metal_shield_transaction_outer_extension_value_cursor_init(
                world::at(initial),
                0,
                world::at(output),
            )
        }
    });
    start(world, Carrier::PreimagePath, &|output| {
        // SAFETY: as above.
        unsafe {
            call_preimage::bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(world::at(relation), call_types.held, world::at(output))
        }
    });
    start(world, Carrier::ShieldPath, &|output| {
        // SAFETY: as above.
        unsafe {
            cursor::bittensor_metal_shield_transaction_outer_type_path_cursor_type_init(
                world::at(initial),
                call_types.available,
                world::at(output),
            )
        }
    });
}
