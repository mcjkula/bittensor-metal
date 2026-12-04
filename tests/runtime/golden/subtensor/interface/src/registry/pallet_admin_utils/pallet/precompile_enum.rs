//! The type `System.Events`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PrecompileEnum {
    /// The upstream `BalanceTransfer` variant.
    BalanceTransfer = 0,
    /// The upstream `Staking` variant.
    Staking = 1,
    /// The upstream `Subnet` variant.
    Subnet = 2,
    /// The upstream `Metagraph` variant.
    Metagraph = 3,
    /// The upstream `Neuron` variant.
    Neuron = 4,
    /// The upstream `UidLookup` variant.
    UidLookup = 5,
    /// The upstream `Alpha` variant.
    Alpha = 6,
    /// The upstream `Crowdloan` variant.
    Crowdloan = 7,
    /// The upstream `Proxy` variant.
    Proxy = 8,
    /// The upstream `Leasing` variant.
    Leasing = 9,
    /// The upstream `AddressMapping` variant.
    AddressMapping = 10,
    /// The upstream `VotingPower` variant.
    VotingPower = 11,
    /// The upstream `AccountBalance` variant.
    AccountBalance = 12,
    /// The upstream `Scheduler` variant.
    Scheduler = 13,
    /// The upstream `Drand` variant.
    Drand = 14,
    /// The upstream `Timestamp` variant.
    Timestamp = 15,
    /// The upstream `RuntimeConfiguration` variant.
    RuntimeConfiguration = 16,
    /// The upstream `PrecompileRegistry` variant.
    PrecompileRegistry = 17,
    /// The upstream `Gamma` variant.
    Gamma = 18,
}

const _: () = assert!(
    size_of::<PrecompileEnum>() == 1 && align_of::<PrecompileEnum>() == 1,
    "one SCALE tag byte"
);

impl PrecompileEnum {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::BalanceTransfer,
            1 => Self::Staking,
            2 => Self::Subnet,
            3 => Self::Metagraph,
            4 => Self::Neuron,
            5 => Self::UidLookup,
            6 => Self::Alpha,
            7 => Self::Crowdloan,
            8 => Self::Proxy,
            9 => Self::Leasing,
            10 => Self::AddressMapping,
            11 => Self::VotingPower,
            12 => Self::AccountBalance,
            13 => Self::Scheduler,
            14 => Self::Drand,
            15 => Self::Timestamp,
            16 => Self::RuntimeConfiguration,
            17 => Self::PrecompileRegistry,
            18 => Self::Gamma,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
impl Encode for PrecompileEnum {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::BalanceTransfer => input::write_bytes(&[0], output),
            Self::Staking => input::write_bytes(&[1], output),
            Self::Subnet => input::write_bytes(&[2], output),
            Self::Metagraph => input::write_bytes(&[3], output),
            Self::Neuron => input::write_bytes(&[4], output),
            Self::UidLookup => input::write_bytes(&[5], output),
            Self::Alpha => input::write_bytes(&[6], output),
            Self::Crowdloan => input::write_bytes(&[7], output),
            Self::Proxy => input::write_bytes(&[8], output),
            Self::Leasing => input::write_bytes(&[9], output),
            Self::AddressMapping => input::write_bytes(&[10], output),
            Self::VotingPower => input::write_bytes(&[11], output),
            Self::AccountBalance => input::write_bytes(&[12], output),
            Self::Scheduler => input::write_bytes(&[13], output),
            Self::Drand => input::write_bytes(&[14], output),
            Self::Timestamp => input::write_bytes(&[15], output),
            Self::RuntimeConfiguration => input::write_bytes(&[16], output),
            Self::PrecompileRegistry => input::write_bytes(&[17], output),
            Self::Gamma => input::write_bytes(&[18], output),
        }
    }
}
