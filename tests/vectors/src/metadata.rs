//! Metadata captures stored under `tests/vectors/`.

/// Metadata V16 of Polkadot Asset Hub, spec 2005000.
pub static POLKADOT_ASSET_HUB_V16: &[u8] = include_bytes!("../polkadot_asset_hub_v16.scale");

/// Metadata V15 of Rococo, spec 1021002.
pub static ROCOCO_V15: &[u8] = include_bytes!("../rococo_v15.scale");

/// The pinned Subtensor metadata with 2,048 extra unit extensions.
pub static SUBTENSOR_LARGE_EXTENSIONS: &[u8] =
    include_bytes!("../subtensor_large_extensions.scale");

/// Metadata V15 of Subtensor spec 419.
pub static SUBTENSOR_SPEC419_V15: &[u8] = include_bytes!("../subtensor_spec_419_v15.scale");

/// Metadata of Subtensor spec 432.
pub static SUBTENSOR_SPEC432: &[u8] = include_bytes!("../subtensor_spec_432.scale");

/// Metadata V15 of Subtensor spec 452, converted from `subtensor_spec_452_v16.scale` with the same digest.
pub static SUBTENSOR_SPEC452_V15: &[u8] = include_bytes!("../subtensor_spec_452_v15.scale");

/// Archived Metadata V16 of Subtensor spec 452.
pub static SUBTENSOR_SPEC452_V16: &[u8] = include_bytes!("../subtensor_spec_452_v16.scale");
