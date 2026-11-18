//! Versioned order vectors of `versioned_order.zon`.

use crate::table::Table;

/// Encoded V1 and V2 orders with their signing forms and signatures.
pub static ORDERS: Table = Table::from_text(include_str!("../versioned_order.vectors.tsv"));
