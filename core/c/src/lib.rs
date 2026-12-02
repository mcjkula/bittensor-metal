//! The C interface of Bittensor Metal.
//!
//! Every export returns a [`status::Status`], never unwinds, and touches caller memory only after it
//! has admitted the pointers that describe it.

#![no_std]
#![expect(unsafe_code, reason = "this crate exports the library to C callers (UNSAFE-2 entry 1)")]

pub mod admission;
pub mod crypto;
pub mod evm;
pub mod metadata;
pub mod panic;
pub mod range;
pub mod rpc;
pub mod runtime;
pub mod scale;
pub mod shield;
pub mod slice;
pub mod status;
pub mod subtensor;
pub mod timelock;
