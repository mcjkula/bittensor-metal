//! The type `pallet_hashed_accounts.mldsa.DerivedDescriptor`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::{subtensor_module_staking_hotkeys, system_extrinsic_data};

/// The SCALE variants of `pallet_hashed_accounts.mldsa.DerivedDescriptor`.
#[derive(Debug, Clone, Copy)]
pub enum DerivedDescriptor<'input> {
    /// The upstream `Multisig` variant.
    Multisig {
        /// The `threshold` field of this event.
        threshold: u16,
        /// The `signatories` field of this event.
        signatories: subtensor_module_staking_hotkeys::Cursor<'input>,
    },
    /// The upstream `Derivative` variant.
    Derivative {
        /// The `parent` field of this event.
        parent: AccountId32,
        /// The `index` field of this event.
        index: u16,
    },
    /// The upstream `PureProxy` variant.
    PureProxy {
        /// The `spawner` field of this event.
        spawner: AccountId32,
        /// The `proxy_type` field of this event.
        proxy_type: system_extrinsic_data::Cursor<'input>,
        /// The `index` field of this event.
        index: u16,
        /// The `height` field of this event.
        height: u32,
        /// The `extrinsic_index` field of this event.
        extrinsic_index: u32,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(DerivedDescriptor<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (threshold, rest) = fixed::scalar::<u16>(rest)?;
            let (signatories, rest) = subtensor_module_staking_hotkeys::Cursor::read_event(rest)?;
            Ok((DerivedDescriptor::Multisig { threshold, signatories }, rest))
        }
        1 => {
            let (parent, rest) = AccountId32::decode(rest)?;
            let (index, rest) = fixed::scalar::<u16>(rest)?;
            Ok((DerivedDescriptor::Derivative { parent, index }, rest))
        }
        2 => {
            let (spawner, rest) = AccountId32::decode(rest)?;
            let (proxy_type, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
            let (index, rest) = fixed::scalar::<u16>(rest)?;
            let (height, rest) = fixed::scalar::<u32>(rest)?;
            let (extrinsic_index, rest) = fixed::scalar::<u32>(rest)?;
            Ok((
                DerivedDescriptor::PureProxy {
                    spawner,
                    proxy_type,
                    index,
                    height,
                    extrinsic_index,
                },
                rest,
            ))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
