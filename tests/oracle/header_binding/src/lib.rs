//! Binds the C header to the Rust side: every header type's layout and every
//! macro against the Rust item it describes, from explicit lists, and the
//! header's declared function set against the static archive's export set.

use bittensor_c as _;

/// The header translated by bindgen.
#[allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    reason = "bindgen output keeps the C names"
)]
pub mod header {
    include!(concat!(env!("OUT_DIR"), "/header.rs"));
}

/// Every function the header declares, sorted.
pub const DECLARED_FUNCTIONS: &[&str] = include!(concat!(env!("OUT_DIR"), "/declared.rs"));

/// Every declared function name paired with its linked extern symbol address.
pub fn declared_function_pointers() -> Vec<(&'static str, usize)> {
    let pairs: &[(&'static str, *const ())] =
        include!(concat!(env!("OUT_DIR"), "/declared_pointers.rs"));
    pairs.iter().map(|&(name, ptr)| (name, ptr.addr())).collect()
}
