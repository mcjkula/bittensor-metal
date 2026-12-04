//! The decoded sequence `Scheduler.Agenda`.

use crate::fixed;
use crate::registry::variants::scheduler_agenda_item::{self, OptionKind};
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `Scheduler.Agenda`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, scheduler_agenda_item::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<OptionKind<'input>>, fixed::DecodeError> {
        self.items.next_item(scheduler_agenda_item::read)
    }
}
