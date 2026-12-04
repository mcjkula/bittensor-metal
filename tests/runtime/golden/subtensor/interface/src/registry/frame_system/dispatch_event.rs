//! The type `frame_system.DispatchEventInfo`.

use crate::fixed::DecodeError;
use crate::registry::frame_support::dispatch::dispatch_class::DispatchClass;
use crate::registry::frame_support::dispatch::pays::Pays;
use crate::registry::sp_weights::weight_v2::weight::Weight;

/// The decoded fields of `frame_system.DispatchEventInfo`.
#[derive(Debug, Clone, Copy)]
pub struct DispatchEvent {
    /// The `weight` field of this event.
    pub weight: Weight,
    /// The `class` field of this event.
    pub class: DispatchClass,
    /// The `pays_fee` field of this event.
    pub pays_fee: Pays,
}

impl DispatchEvent {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (weight, rest) = Weight::read(rest)?;
        let (class, rest) = DispatchClass::read(rest)?;
        let (pays_fee, rest) = Pays::read(rest)?;
        Ok((Self { weight, class, pays_fee }, rest))
    }
}
