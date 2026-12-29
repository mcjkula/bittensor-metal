//! Every C export with a null for each of its pointers and with each written range overlapping
//! each other range, checking status and output atomicity, and every handle and cursor in the
//! place of every other.

#![expect(unsafe_code, reason = "these tests call the exported C functions (UNSAFE-2 entry 1)")]

use bittensor_crypto as _;
use bittensor_evm as _;
use bittensor_metadata as _;
use bittensor_rpc as _;
use bittensor_runtime as _;
use bittensor_scale as _;
use bittensor_shield as _;
use bittensor_subtensor as _;
use bittensor_timelock as _;
use bittensor_timing as _;
use subtensor_metadata as _;
use vectors as _;
use zeroize as _;

#[cfg(test)]
mod export;
#[cfg(test)]
mod handles;
#[cfg(test)]
mod support;
