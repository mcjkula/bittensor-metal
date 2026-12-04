//! The layout of the compact item
//! `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoNeuronInfoNeuronUid`.

use scale::compact;

use crate::fixed::DecodeError;

/// The value of the compact item
/// `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoNeuronInfoNeuronUid`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoNeuronInfoNeuronUid {
    /// The value held by the compact.
    pub value: u16,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoNeuronInfoNeuronUid>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoNeuronInfoNeuronUid` is 2 bytes"
);
const _: () = assert!(
    align_of::<PalletSubtensorRpcInfoNeuronInfoNeuronUid>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoNeuronInfoNeuronUid` is aligned to 2"
);

impl PalletSubtensorRpcInfoNeuronInfoNeuronUid {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u16>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: raw }, rest))
    }
}
