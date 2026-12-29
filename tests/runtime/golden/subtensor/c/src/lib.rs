//! Generated C exports for runtime `subtensor` (spec version 499).

#![no_std]

pub mod apis;
pub mod calls;
pub mod constants;
pub mod cursors;
pub mod decode;
pub mod encode;
pub mod events;
pub mod extensions;
pub mod extrinsic;
pub mod skip;
pub mod storage;
pub mod support;
pub mod types;

/// Runtime spec version pinned by this generated package.
pub const SPEC_VERSION: u32 = 499;

/// Runtime transaction version pinned by this generated package.
pub const TRANSACTION_VERSION: u32 = 2;

/// BLAKE2b-256 digest binding this package to its exact Metadata V16.
pub const METADATA_HASH: [u8; 32] = [
    0x11, 0x48, 0x22, 0xF6, 0x4C, 0x58, 0x9A, 0x86, 0xB9, 0x9F, 0x20, 0xA9, 0x96, 0x30, 0xBD, 0x30,
    0x2E, 0xC0, 0x4B, 0x68, 0xB3, 0xB0, 0x2F, 0xA0, 0xC7, 0x31, 0x07, 0x5E, 0x46, 0xEF, 0xAB, 0x64,
];
