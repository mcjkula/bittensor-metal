//! Every C export with a null for each of its pointers and with each written range overlapping
//! each other range, checking status and output atomicity, and every handle and cursor in the
//! place of every other.

#![expect(unsafe_code, reason = "these tests call the exported C functions (UNSAFE-2 entry 1)")]

use crypto as _;
use evm as _;
use metadata as _;
use rpc as _;
use runtime as _;
use scale as _;
use shield as _;
use subtensor as _;
use subtensor_metadata as _;
use timelock as _;
use timing as _;
use vectors as _;
use zeroize as _;

#[cfg(test)]
mod export;
#[cfg(test)]
mod handles;
#[cfg(test)]
mod support;
