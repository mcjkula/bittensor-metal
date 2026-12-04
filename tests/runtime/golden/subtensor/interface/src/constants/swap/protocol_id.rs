//! The constant `Swap::ProtocolId`.

use crate::registry::frame_support::pallet_id::PalletId;

/// The value of the constant `Swap::ProtocolId`, decoded from the metadata.
pub const VALUE: PalletId = PalletId { value: [0x74, 0x65, 0x6E, 0x2F, 0x73, 0x77, 0x61, 0x70] };
