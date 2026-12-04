//! The frozen C representation of a FRAME event record.

use runtime_interface::events::{
    admin_utils, balances, base_fee, commitments, contracts, crowdloan, drand, ethereum, evm,
    grandpa, hashed_accounts, limit_orders, mev_shield, multisig, preimage, proxy, safe_mode,
    scheduler, subtensor_module, sudo, swap, system, transaction_payment, utility,
};
use runtime_interface::fixed::{self, DecodeError};
use runtime_interface::registry::frame_system::phase;
use runtime_interface::sequence::pallet_subtensor_pallet_event_view_weights_batch_revealed_field2;

use crate::results::frame_system_phase;
use crate::sequence;
use crate::sequence::event_record::payload::Payload;

pub mod payload;

/// The runtime's event tag and selected pallet event.
#[repr(C)]
struct RuntimeEvent {
    /// The outer SCALE discriminant.
    kind: u8,
    /// The initialized bytes before the union.
    padding: [u8; 7],
    /// The pallet event.
    value: Payload,
}

const _: () = assert!(
    size_of::<RuntimeEvent>() == if size_of::<usize>() == 4 { 280 } else { 448 }
        && align_of::<RuntimeEvent>() == 8
        && core::mem::offset_of!(RuntimeEvent, value) == 8,
    "the frozen runtime event"
);

/// The C event record returned by the sequence cursors.
#[repr(C)]
pub struct EventRecord {
    /// The execution phase.
    phase: frame_system_phase::Phase,
    /// The initialized bytes before the event.
    padding_event: [u8; 0],
    /// The runtime event.
    event: RuntimeEvent,
    /// The initialized bytes before the topic cursor.
    padding_topics: [u8; 0],
    /// The borrowed topics.
    topics: sequence::Cursor<52>,
    /// The initialized bytes after the topic cursor.
    padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<EventRecord>() == if size_of::<usize>() == 4 { 312 } else { 496 }
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, phase) == 0
        && core::mem::offset_of!(EventRecord, event) == 8
        && core::mem::offset_of!(EventRecord, topics)
            == if size_of::<usize>() == 4 { 288 } else { 456 },
    "the frozen FRAME event record"
);

/// Reads one complete record from the front of the encoded sequence.
pub(crate) fn read(input: &[u8]) -> Result<(EventRecord, &[u8]), DecodeError> {
    let (decoded_phase, rest) = phase::Phase::read(input)?;
    let (kind, rest) = fixed::scalar::<u8>(rest)?;
    let mut value = Payload { inactive: [0; if size_of::<usize>() == 4 { 272 } else { 440 }] };
    let rest = match kind {
        0 => read_pallet(rest, system::read, |event| value.system = event)?,
        4 => read_pallet(rest, grandpa::read, |event| value.grandpa = event)?,
        5 => read_pallet(rest, balances::read, |event| value.balances = event)?,
        6 => {
            read_pallet(rest, transaction_payment::read, |event| value.transaction_payment = event)?
        }
        7 => read_pallet(rest, subtensor_module::read, |event| value.subtensor_module = event)?,
        11 => read_pallet(rest, utility::read, |event| value.utility = event)?,
        12 => read_pallet(rest, sudo::read, |event| value.sudo = event)?,
        13 => read_pallet(rest, multisig::read, |event| value.multisig = event)?,
        14 => read_pallet(rest, preimage::read, |event| value.preimage = event)?,
        15 => read_pallet(rest, scheduler::read, |event| value.scheduler = event)?,
        16 => read_pallet(rest, proxy::read, |event| value.proxy = event)?,
        18 => read_pallet(rest, commitments::read, |event| value.commitments = event)?,
        19 => read_pallet(rest, admin_utils::read, |event| value.admin_utils = event)?,
        20 => read_pallet(rest, safe_mode::read, |event| value.safe_mode = event)?,
        21 => read_pallet(rest, ethereum::read, |event| value.ethereum = event)?,
        22 => read_pallet(rest, evm::read, |event| value.evm = event)?,
        25 => read_pallet(rest, base_fee::read, |event| value.base_fee = event)?,
        26 => read_pallet(rest, drand::read, |event| value.drand = event)?,
        27 => read_pallet(rest, crowdloan::read, |event| value.crowdloan = event)?,
        28 => read_pallet(rest, swap::read, |event| value.swap = event)?,
        29 => read_pallet(rest, contracts::read, |event| value.contracts = event)?,
        30 => read_pallet(rest, mev_shield::read, |event| value.mev_shield = event)?,
        32 => read_pallet(rest, limit_orders::read, |event| value.limit_orders = event)?,
        33 => read_pallet(rest, hashed_accounts::read, |event| value.hashed_accounts = event)?,
        _ => return Err(DecodeError::InvalidTag),
    };
    let (topics, rest) =
        pallet_subtensor_pallet_event_view_weights_batch_revealed_field2::Cursor::read_event(rest)?;
    let event = RuntimeEvent { kind, padding: [0; 7], value };
    Ok((
        EventRecord {
            phase: frame_system_phase::Phase::from(decoded_phase),
            padding_event: [0; _],
            event,
            padding_topics: [0; _],
            topics: sequence::Cursor::<52>::start_counted(&topics.remaining()),
            padding: [0; _],
        },
        rest,
    ))
}

/// Reads a pallet event into the initialized runtime event union.
fn read_pallet<
    'input,
    T,
    C: From<T>,
    R: FnOnce(&'input [u8]) -> Result<(T, &'input [u8]), DecodeError>,
    P: FnOnce(C),
>(
    input: &'input [u8],
    read: R,
    publish: P,
) -> Result<&'input [u8], DecodeError> {
    let (event, rest) = read(input)?;
    publish(C::from(event));
    Ok(rest)
}
