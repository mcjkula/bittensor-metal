//! Compiles Metadata V16 into the generated C header and standalone Rust and C packages.

#![forbid(unsafe_code)]

pub mod admission;
pub mod c_emit;
mod cast;
pub mod growth;
pub mod header;
pub mod model;
pub mod names;
pub mod rust;
pub mod rust_emit;
pub mod table;
