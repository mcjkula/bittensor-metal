//! The weight carriers that subtensor and timelock share.

#![no_std]
#![forbid(unsafe_code)]

/// The uid of a neuron on a subnet (`BittensorMetalUid`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Uid {
    /// The uid.
    pub value: u16,
}

const _: () = assert!(
    size_of::<Uid>() == size_of::<u16>() && align_of::<Uid>() == align_of::<u16>(),
    "BittensorMetalUid layout"
);

/// The weight one neuron sets on another, before normalization (`BittensorMetalWeightValue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Weight {
    /// The weight.
    pub value: u16,
}

const _: () = assert!(
    size_of::<Weight>() == size_of::<u16>() && align_of::<Weight>() == align_of::<u16>(),
    "BittensorMetalWeightValue layout"
);
