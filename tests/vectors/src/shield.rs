//! A Shield transaction of `shield_transaction.zon`, captured from FINNEY.

use crate::table::Table;

/// The outer call, extension, implicit and proof of the transaction, with the state proof of the next key.
pub static TRANSACTION: Table = Table::from_text(include_str!("../shield_transaction.tsv"));
