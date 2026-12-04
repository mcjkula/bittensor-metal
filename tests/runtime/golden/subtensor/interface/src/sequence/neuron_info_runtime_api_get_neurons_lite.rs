//! The decoded sequence `NeuronInfoRuntimeApi.get_neurons_lite`.

use crate::fixed;
use crate::registry::pallet_subtensor::rpc_info::neuron_info::neuron_info_lite::NeuronInfoLite;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `NeuronInfoRuntimeApi.get_neurons_lite`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, NeuronInfoLite::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<NeuronInfoLite<'input>>, fixed::DecodeError> {
        self.items.next_item(NeuronInfoLite::read)
    }
}
