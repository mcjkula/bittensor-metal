//! The events of the `Proxy` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::proxy::{self, Event};
use runtime_interface::registry::pallet_subtensor_proxy::deposit_kind::DepositKind;
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;

use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKindRecord;
use crate::{decode, status};

/// The fixed C fields of the `ProxyExecuted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ProxyExecuted {
    /// The `result` field of this event.
    pub result: ResultKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 89],
}

const _: () = assert!(
    size_of::<ProxyExecuted>() == 96 && align_of::<ProxyExecuted>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `PureCreated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PureCreated {
    /// The `pure` field of this event.
    pub pure: AccountId32,
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `proxy_type` field of this event.
    pub proxy_type: ProxyType,
    /// The initialized bytes before `disambiguation_index`.
    pub padding_disambiguation_index: [u8; 1],
    /// The `disambiguation_index` field of this event.
    pub disambiguation_index: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 28],
}

const _: () = assert!(
    size_of::<PureCreated>() == 96 && align_of::<PureCreated>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `PureKilled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PureKilled {
    /// The `pure` field of this event.
    pub pure: AccountId32,
    /// The `spawner` field of this event.
    pub spawner: AccountId32,
    /// The `proxy_type` field of this event.
    pub proxy_type: ProxyType,
    /// The initialized bytes before `disambiguation_index`.
    pub padding_disambiguation_index: [u8; 1],
    /// The `disambiguation_index` field of this event.
    pub disambiguation_index: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 28],
}

const _: () = assert!(
    size_of::<PureKilled>() == 96 && align_of::<PureKilled>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `Announced` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Announced {
    /// The `real` field of this event.
    pub real: AccountId32,
    /// The `proxy` field of this event.
    pub proxy: AccountId32,
    /// The `call_hash` field of this event.
    pub call_hash: h256::H256,
}

const _: () = assert!(
    size_of::<Announced>() == 96 && align_of::<Announced>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `ProxyAdded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ProxyAdded {
    /// The `delegator` field of this event.
    pub delegator: AccountId32,
    /// The `delegatee` field of this event.
    pub delegatee: AccountId32,
    /// The `proxy_type` field of this event.
    pub proxy_type: ProxyType,
    /// The initialized bytes before `delay`.
    pub padding_delay: [u8; 3],
    /// The `delay` field of this event.
    pub delay: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () = assert!(
    size_of::<ProxyAdded>() == 96 && align_of::<ProxyAdded>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `ProxyRemoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ProxyRemoved {
    /// The `delegator` field of this event.
    pub delegator: AccountId32,
    /// The `delegatee` field of this event.
    pub delegatee: AccountId32,
    /// The `proxy_type` field of this event.
    pub proxy_type: ProxyType,
    /// The initialized bytes before `delay`.
    pub padding_delay: [u8; 3],
    /// The `delay` field of this event.
    pub delay: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 24],
}

const _: () = assert!(
    size_of::<ProxyRemoved>() == 96 && align_of::<ProxyRemoved>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `DepositPoked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DepositPoked {
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The `kind` field of this event.
    pub kind: DepositKind,
    /// The initialized bytes before `old_deposit`.
    pub padding_old_deposit: [u8; 7],
    /// The `old_deposit` field of this event.
    pub old_deposit: TaoBalance,
    /// The `new_deposit` field of this event.
    pub new_deposit: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<DepositPoked>() == 96 && align_of::<DepositPoked>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `RealPaysFeeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RealPaysFeeSet {
    /// The `real` field of this event.
    pub real: AccountId32,
    /// The `delegate` field of this event.
    pub delegate: AccountId32,
    /// The `pays_fee` field of this event.
    pub pays_fee: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 31],
}

const _: () = assert!(
    size_of::<RealPaysFeeSet>() == 96 && align_of::<RealPaysFeeSet>() == 1,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `ProxyExecuted` payload.
    pub proxy_executed: ProxyExecuted,
    /// The `PureCreated` payload.
    pub pure_created: PureCreated,
    /// The `PureKilled` payload.
    pub pure_killed: PureKilled,
    /// The `Announced` payload.
    pub announced: Announced,
    /// The `ProxyAdded` payload.
    pub proxy_added: ProxyAdded,
    /// The `ProxyRemoved` payload.
    pub proxy_removed: ProxyRemoved,
    /// The `DepositPoked` payload.
    pub deposit_poked: DepositPoked,
    /// The `RealPaysFeeSet` payload.
    pub real_pays_fee_set: RealPaysFeeSet,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 96],
}

const _: () = assert!(
    size_of::<Payload>() == 96 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 104
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::proxy::Event variant"
    )]
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::ProxyExecuted { result } => (
                0,
                Payload {
                    proxy_executed: ProxyExecuted {
                        result: ResultKindRecord::from(result),
                        padding: [0; 89],
                    },
                },
            ),
            Event::PureCreated { pure, who, proxy_type, disambiguation_index } => (
                1,
                Payload {
                    pure_created: PureCreated {
                        pure,
                        who,
                        proxy_type,
                        padding_disambiguation_index: [0; 1],
                        disambiguation_index,
                        padding: [0; 28],
                    },
                },
            ),
            Event::PureKilled { pure, spawner, proxy_type, disambiguation_index } => (
                2,
                Payload {
                    pure_killed: PureKilled {
                        pure,
                        spawner,
                        proxy_type,
                        padding_disambiguation_index: [0; 1],
                        disambiguation_index,
                        padding: [0; 28],
                    },
                },
            ),
            Event::Announced { real, proxy, call_hash } => {
                (3, Payload { announced: Announced { real, proxy, call_hash } })
            }
            Event::ProxyAdded { delegator, delegatee, proxy_type, delay } => (
                4,
                Payload {
                    proxy_added: ProxyAdded {
                        delegator,
                        delegatee,
                        proxy_type,
                        padding_delay: [0; 3],
                        delay,
                        padding: [0; 24],
                    },
                },
            ),
            Event::ProxyRemoved { delegator, delegatee, proxy_type, delay } => (
                5,
                Payload {
                    proxy_removed: ProxyRemoved {
                        delegator,
                        delegatee,
                        proxy_type,
                        padding_delay: [0; 3],
                        delay,
                        padding: [0; 24],
                    },
                },
            ),
            Event::DepositPoked { who, kind, old_deposit, new_deposit } => (
                6,
                Payload {
                    deposit_poked: DepositPoked {
                        who,
                        kind,
                        padding_old_deposit: [0; 7],
                        old_deposit,
                        new_deposit,
                        padding: [0; 40],
                    },
                },
            ),
            Event::RealPaysFeeSet { real, delegate, pays_fee } => (
                7,
                Payload {
                    real_pays_fee_set: RealPaysFeeSet {
                        real,
                        delegate,
                        pays_fee,
                        padding: [0; 31],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `Proxy` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_proxy_decode(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the event.
///
/// # Safety
///
/// The caller lends the input and writable event.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable event.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            proxy::decode(input).map(EventRecord::from)
        })
    }
}
