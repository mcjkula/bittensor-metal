//! The type `System.Events`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ProxyType {
    /// The upstream `Any` variant.
    Any = 0,
    /// The upstream `Owner` variant.
    Owner = 1,
    /// The upstream `NonCritical` variant.
    NonCritical = 2,
    /// The upstream `NonTransfer` variant.
    NonTransfer = 3,
    /// The upstream `Senate` variant.
    Senate = 4,
    /// The upstream `NonFungible` variant.
    NonFungible = 5,
    /// The upstream `Triumvirate` variant.
    Triumvirate = 6,
    /// The upstream `Governance` variant.
    Governance = 7,
    /// The upstream `Staking` variant.
    Staking = 8,
    /// The upstream `Registration` variant.
    Registration = 9,
    /// The upstream `Transfer` variant.
    Transfer = 10,
    /// The upstream `SmallTransfer` variant.
    SmallTransfer = 11,
    /// The upstream `RootWeights` variant.
    RootWeights = 12,
    /// The upstream `ChildKeys` variant.
    ChildKeys = 13,
    /// The upstream `SudoUncheckedSetCode` variant.
    SudoUncheckedSetCode = 14,
    /// The upstream `SwapHotkey` variant.
    SwapHotkey = 15,
    /// The upstream `SubnetLeaseBeneficiary` variant.
    SubnetLeaseBeneficiary = 16,
    /// The upstream `RootClaim` variant.
    RootClaim = 17,
    /// The upstream `BasketTrading` variant.
    BasketTrading = 18,
    /// The upstream `Validate` variant.
    Validate = 19,
    /// The upstream `Weights` variant.
    Weights = 20,
    /// The upstream `Lock` variant.
    Lock = 21,
    /// The upstream `GammaSpend` variant.
    GammaSpend = 22,
}

const _: () =
    assert!(size_of::<ProxyType>() == 1 && align_of::<ProxyType>() == 1, "one SCALE tag byte");

impl ProxyType {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Any,
            1 => Self::Owner,
            2 => Self::NonCritical,
            3 => Self::NonTransfer,
            4 => Self::Senate,
            5 => Self::NonFungible,
            6 => Self::Triumvirate,
            7 => Self::Governance,
            8 => Self::Staking,
            9 => Self::Registration,
            10 => Self::Transfer,
            11 => Self::SmallTransfer,
            12 => Self::RootWeights,
            13 => Self::ChildKeys,
            14 => Self::SudoUncheckedSetCode,
            15 => Self::SwapHotkey,
            16 => Self::SubnetLeaseBeneficiary,
            17 => Self::RootClaim,
            18 => Self::BasketTrading,
            19 => Self::Validate,
            20 => Self::Weights,
            21 => Self::Lock,
            22 => Self::GammaSpend,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
impl Encode for ProxyType {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Any => input::write_bytes(&[0], output),
            Self::Owner => input::write_bytes(&[1], output),
            Self::NonCritical => input::write_bytes(&[2], output),
            Self::NonTransfer => input::write_bytes(&[3], output),
            Self::Senate => input::write_bytes(&[4], output),
            Self::NonFungible => input::write_bytes(&[5], output),
            Self::Triumvirate => input::write_bytes(&[6], output),
            Self::Governance => input::write_bytes(&[7], output),
            Self::Staking => input::write_bytes(&[8], output),
            Self::Registration => input::write_bytes(&[9], output),
            Self::Transfer => input::write_bytes(&[10], output),
            Self::SmallTransfer => input::write_bytes(&[11], output),
            Self::RootWeights => input::write_bytes(&[12], output),
            Self::ChildKeys => input::write_bytes(&[13], output),
            Self::SudoUncheckedSetCode => input::write_bytes(&[14], output),
            Self::SwapHotkey => input::write_bytes(&[15], output),
            Self::SubnetLeaseBeneficiary => input::write_bytes(&[16], output),
            Self::RootClaim => input::write_bytes(&[17], output),
            Self::BasketTrading => input::write_bytes(&[18], output),
            Self::Validate => input::write_bytes(&[19], output),
            Self::Weights => input::write_bytes(&[20], output),
            Self::Lock => input::write_bytes(&[21], output),
            Self::GammaSpend => input::write_bytes(&[22], output),
        }
    }
}
