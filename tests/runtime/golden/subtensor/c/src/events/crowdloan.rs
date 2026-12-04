//! The events of the `Crowdloan` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::crowdloan::{self, Event};

use crate::events::crowdloan::alternatives_0::{
    AllRefunded, CapUpdated, Contributed, Created, Dissolved, EndUpdated, Finalized,
    MinContributionUpdated, PartiallyRefunded, Withdrew,
};
use crate::events::crowdloan::alternatives_1::MaxContributionUpdated;
use crate::registry::subtensor_runtime_common::currency::tao_balance::OptionalTaoBalance;
use crate::{decode, status};

mod alternatives_0;
mod alternatives_1;

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
union Payload {
    /// The `Created` payload.
    created: Created,
    /// The `Contributed` payload.
    contributed: Contributed,
    /// The `Withdrew` payload.
    withdrew: Withdrew,
    /// The `PartiallyRefunded` payload.
    partially_refunded: PartiallyRefunded,
    /// The `AllRefunded` payload.
    all_refunded: AllRefunded,
    /// The `Finalized` payload.
    finalized: Finalized,
    /// The `Dissolved` payload.
    dissolved: Dissolved,
    /// The `MinContributionUpdated` payload.
    min_contribution_updated: MinContributionUpdated,
    /// The `EndUpdated` payload.
    end_updated: EndUpdated,
    /// The `CapUpdated` payload.
    cap_updated: CapUpdated,
    /// The `MaxContributionUpdated` payload.
    max_contribution_updated: MaxContributionUpdated,
    /// The initialized storage for the fieldless variants.
    inactive: [u8; 48],
}

const _: () = assert!(
    size_of::<Payload>() == 48 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    kind: u8,
    /// The initialized bytes before the payload.
    padding: [u8; 7],
    /// The selected variant payload.
    value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 56
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::crowdloan::Event variant"
    )]
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::Created { crowdloan_id, creator, end, cap } => {
                (0, Payload { created: Created { crowdloan_id, creator, end, cap } })
            }
            Event::Contributed { crowdloan_id, contributor, amount } => (
                1,
                Payload {
                    contributed: Contributed {
                        crowdloan_id,
                        contributor,
                        padding_amount: [0; 4],
                        amount,
                    },
                },
            ),
            Event::Withdrew { crowdloan_id, contributor, amount } => (
                2,
                Payload {
                    withdrew: Withdrew {
                        crowdloan_id,
                        contributor,
                        padding_amount: [0; 4],
                        amount,
                    },
                },
            ),
            Event::PartiallyRefunded { crowdloan_id } => (
                3,
                Payload {
                    partially_refunded: PartiallyRefunded { crowdloan_id, padding: [0; 44] },
                },
            ),
            Event::AllRefunded { crowdloan_id } => {
                (4, Payload { all_refunded: AllRefunded { crowdloan_id, padding: [0; 44] } })
            }
            Event::Finalized { crowdloan_id } => {
                (5, Payload { finalized: Finalized { crowdloan_id, padding: [0; 44] } })
            }
            Event::Dissolved { crowdloan_id } => {
                (6, Payload { dissolved: Dissolved { crowdloan_id, padding: [0; 44] } })
            }
            Event::MinContributionUpdated { crowdloan_id, new_min_contribution } => (
                7,
                Payload {
                    min_contribution_updated: MinContributionUpdated {
                        crowdloan_id,
                        padding_new_min_contribution: [0; 4],
                        new_min_contribution,
                        padding: [0; 32],
                    },
                },
            ),
            Event::EndUpdated { crowdloan_id, new_end } => {
                (8, Payload { end_updated: EndUpdated { crowdloan_id, new_end, padding: [0; 40] } })
            }
            Event::CapUpdated { crowdloan_id, new_cap } => (
                9,
                Payload {
                    cap_updated: CapUpdated {
                        crowdloan_id,
                        padding_new_cap: [0; 4],
                        new_cap,
                        padding: [0; 32],
                    },
                },
            ),
            Event::MaxContributionUpdated { crowdloan_id, new_max_contribution } => (
                10,
                Payload {
                    max_contribution_updated: MaxContributionUpdated {
                        crowdloan_id,
                        padding_new_max_contribution: [0; 4],
                        new_max_contribution: OptionalTaoBalance::from(new_max_contribution),
                        padding: [0; 24],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `Crowdloan` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_crowdloan_decode(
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
            crowdloan::decode(input).map(EventRecord::from)
        })
    }
}
