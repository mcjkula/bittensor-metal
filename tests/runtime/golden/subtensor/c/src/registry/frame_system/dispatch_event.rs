//! The type `frame_system.DispatchEventInfo`.

use runtime_interface::registry::frame_support::dispatch::dispatch_class::DispatchClass;
use runtime_interface::registry::frame_support::dispatch::pays::Pays;
use runtime_interface::registry::frame_system::dispatch_event::DispatchEvent;

use crate::results::sp_weights_weight_v2_weight_fields::Weight;

/// The fixed C fields of the `DispatchEventRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DispatchEventRecord {
    /// The `weight` field of this event.
    pub weight: Weight,
    /// The `class` field of this event.
    pub class: DispatchClass,
    /// The `pays_fee` field of this event.
    pub pays_fee: Pays,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 6],
}

const _: () = assert!(
    size_of::<DispatchEventRecord>() == 24 && align_of::<DispatchEventRecord>() == 8,
    "the initialized payload"
);

impl From<DispatchEvent> for DispatchEventRecord {
    fn from(decoded: DispatchEvent) -> Self {
        let DispatchEvent { weight, class, pays_fee } = decoded;
        Self { weight: Weight::from(weight), class, pays_fee, padding: [0; 6] }
    }
}
