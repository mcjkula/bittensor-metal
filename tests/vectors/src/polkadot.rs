//! Metadata proofs of Rococo and Polkadot Asset Hub, of `polkadot_proofs.zon`.

use crate::table::Table;

/// Proofs and digests of a call against [`crate::metadata::ROCOCO_V15`] and [`crate::metadata::POLKADOT_ASSET_HUB_V16`].
pub static PROOFS: Table = Table::from_text(include_str!("../polkadot_proofs.tsv"));
