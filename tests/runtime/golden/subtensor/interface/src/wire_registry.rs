//! The shared static metadata registry for wire validation.

mod types_from_0;
mod types_from_160;
mod types_from_224;
mod types_from_288;
mod types_from_352;
mod types_from_421;
mod types_from_535;
mod types_from_771;
mod types_from_81;
mod wire_from_0;
mod wire_from_106496;
mod wire_from_114688;
mod wire_from_122880;
mod wire_from_131072;
mod wire_from_139264;
mod wire_from_147456;
mod wire_from_155648;
mod wire_from_16384;
mod wire_from_163840;
mod wire_from_172032;
mod wire_from_180224;
mod wire_from_188416;
mod wire_from_196608;
mod wire_from_204800;
mod wire_from_212992;
mod wire_from_221184;
mod wire_from_229376;
mod wire_from_237568;
mod wire_from_24576;
mod wire_from_245760;
mod wire_from_253952;
mod wire_from_262144;
mod wire_from_32768;
mod wire_from_40960;
mod wire_from_49152;
mod wire_from_57344;
mod wire_from_65536;
mod wire_from_73728;
mod wire_from_8192;
mod wire_from_81920;
mod wire_from_90112;
mod wire_from_98304;

use metadata::registry::TypeId;
use metadata::registry::static_registry::{Definition, Entry, Records, StaticRegistry};

/// The original ids of the reachable types.
static IDS: [TypeId; 561] = crate::registry_parts::join(
    TypeId::new(0),
    &[
        &types_from_0::IDS,
        &types_from_81::IDS,
        &types_from_160::IDS,
        &types_from_224::IDS,
        &types_from_288::IDS,
        &types_from_352::IDS,
        &types_from_421::IDS,
        &types_from_535::IDS,
        &types_from_771::IDS,
    ],
);

/// Definitions in the order of their original ids.
static ENTRIES: [Entry; 561] = crate::registry_parts::join(
    Entry {
        path: Records { start: 0, end: 0, count: 0 },
        definition: Definition::Primitive(metadata::registry::Primitive::Bool),
        zero_depth: None,
    },
    &[
        &types_from_0::ENTRIES,
        &types_from_81::ENTRIES,
        &types_from_160::ENTRIES,
        &types_from_224::ENTRIES,
        &types_from_288::ENTRIES,
        &types_from_352::ENTRIES,
        &types_from_421::ENTRIES,
        &types_from_535::ENTRIES,
        &types_from_771::ENTRIES,
    ],
);

/// The source bytes of the counted records.
static BYTES: [u8; 262_888] = crate::registry_parts::join(
    0,
    &[
        wire_from_0::BYTES,
        wire_from_8192::BYTES,
        wire_from_16384::BYTES,
        wire_from_24576::BYTES,
        wire_from_32768::BYTES,
        wire_from_40960::BYTES,
        wire_from_49152::BYTES,
        wire_from_57344::BYTES,
        wire_from_65536::BYTES,
        wire_from_73728::BYTES,
        wire_from_81920::BYTES,
        wire_from_90112::BYTES,
        wire_from_98304::BYTES,
        wire_from_106496::BYTES,
        wire_from_114688::BYTES,
        wire_from_122880::BYTES,
        wire_from_131072::BYTES,
        wire_from_139264::BYTES,
        wire_from_147456::BYTES,
        wire_from_155648::BYTES,
        wire_from_163840::BYTES,
        wire_from_172032::BYTES,
        wire_from_180224::BYTES,
        wire_from_188416::BYTES,
        wire_from_196608::BYTES,
        wire_from_204800::BYTES,
        wire_from_212992::BYTES,
        wire_from_221184::BYTES,
        wire_from_229376::BYTES,
        wire_from_237568::BYTES,
        wire_from_245760::BYTES,
        wire_from_253952::BYTES,
        wire_from_262144::BYTES,
    ],
);

/// The admitted source definitions for sequence validation.
pub(crate) static REGISTRY: StaticRegistry<'static> =
    StaticRegistry::new(887, &IDS, &ENTRIES, &BYTES);
