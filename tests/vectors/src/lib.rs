//! Test vectors shared by the suites: the fixtures of `tests/fixtures/` as
//! tables of tab-separated text, read by [`table::Table`], and the binary
//! captures as bytes. `SOURCES` names the provenance of every file.

#![no_std]
#![forbid(unsafe_code)]

pub mod bit_sequence;
pub mod call_preimage;
pub mod crypto;
pub mod evm;
pub mod foreign;
pub mod metadata;
pub mod metadata_proof;
pub mod polkadot;
pub mod regression;
pub mod rpc;
pub mod scale;
pub mod shield;
pub mod signing;
pub mod state_proof;
pub mod table;
pub mod versioned_order;
