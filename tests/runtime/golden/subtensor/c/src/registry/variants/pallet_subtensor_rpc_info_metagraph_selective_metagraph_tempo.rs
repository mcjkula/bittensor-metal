//! The type `Option`.

use runtime_interface::registry::variants::pallet_subtensor_rpc_info_metagraph_selective_metagraph_tempo::OptionKind;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
}

const _: () = assert!(size_of::<Some>() == 2 && align_of::<Some>() == 2, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 2],
}

const _: () = assert!(
    size_of::<Payload>() == 2 && align_of::<Payload>() == 2,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 1],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionKindRecord>() == 4
        && align_of::<OptionKindRecord>() == 2
        && core::mem::offset_of!(OptionKindRecord, value) == 2,
    "the tag and aligned payload"
);

impl From<OptionKind> for OptionKindRecord {
    fn from(event: OptionKind) -> Self {
        let (kind, value) = match event {
            OptionKind::None => (0, Payload { inactive: [0; 2] }),
            OptionKind::Some { value } => (1, Payload { some: Some { value } }),
        };
        Self { kind, padding: [0; 1], value }
    }
}
