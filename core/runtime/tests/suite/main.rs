//! Extrinsic construction, signing and decoding against the pinned Subtensor metadata and
//! pinned vector tables.

use testing as _;
use zeroize as _;

#[cfg(test)]
mod conformance;
#[cfg(test)]
mod extensions;
#[cfg(test)]
mod fixture;
#[cfg(test)]
mod foundation;
#[cfg(all(test, target_pointer_width = "64"))]
mod long_extrinsic;
#[cfg(test)]
mod raw_and_general;
#[cfg(test)]
mod signed_encoding;
#[cfg(test)]
mod signing_payload;
