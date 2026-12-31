//! Generated C exports for runtime `subtensor` (spec version 607).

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
pub const SPEC_VERSION: u32 = 607;

/// Runtime transaction version pinned by this generated package.
pub const TRANSACTION_VERSION: u32 = 3;

/// BLAKE2b-256 digest binding this package to its exact Metadata V16.
pub const METADATA_HASH: [u8; 32] = [
    0x2B, 0x0D, 0xEF, 0x65, 0x11, 0x8A, 0x3E, 0xD6, 0xD5, 0x2E, 0xB1, 0x3C, 0xC6, 0x30, 0x68, 0xA6,
    0x1A, 0x03, 0x22, 0x37, 0x9C, 0x49, 0xD7, 0x2A, 0x73, 0x8E, 0xAC, 0x42, 0xBA, 0x87, 0xF1, 0xB4,
];
