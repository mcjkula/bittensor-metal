//! Integration tests of the generated Subtensor runtime interface and its failure atomicity.

#![forbid(unsafe_code)]

#[cfg(test)]
mod c_api;
#[cfg(test)]
mod cursor_atomicity;
#[cfg(test)]
mod depth_atomicity;
#[cfg(test)]
mod extrinsic_atomicity;
#[cfg(test)]
mod four_forms;
#[cfg(test)]
mod storage_atomicity;
#[cfg(test)]
mod support;
