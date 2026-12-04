//! The layout of the compact item `BittensorMetalNodeSubtensorSpWeightsWeightV2WeightRefTime`.

use scale::compact;

use crate::fixed::DecodeError;

/// The value of the compact item `BittensorMetalNodeSubtensorSpWeightsWeightV2WeightRefTime`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SpWeightsWeightV2WeightRefTime {
    /// The value held by the compact.
    pub value: u64,
}

const _: () = assert!(
    size_of::<SpWeightsWeightV2WeightRefTime>() == 8,
    "`BittensorMetalNodeSubtensorSpWeightsWeightV2WeightRefTime` is 8 bytes"
);
const _: () = assert!(
    align_of::<SpWeightsWeightV2WeightRefTime>() == 8,
    "`BittensorMetalNodeSubtensorSpWeightsWeightV2WeightRefTime` is aligned to 8"
);

impl SpWeightsWeightV2WeightRefTime {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u64>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: raw }, rest))
    }
}
