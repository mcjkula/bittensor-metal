//! The type the field `max` of `frame_system::limits::BlockLength`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The layout of the field `max` of `frame_system::limits::BlockLength`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BlockLengthMax {
    /// The field `normal`, of type `u32`.
    pub normal: u32,
    /// The field `operational`, of type `u32`.
    pub operational: u32,
    /// The field `mandatory`, of type `u32`.
    pub mandatory: u32,
}

const _: () = assert!(
    size_of::<BlockLengthMax>() == 12,
    "the C struct of the field `max` of `frame_system::limits::BlockLength` is 12 bytes"
);
const _: () = assert!(
    align_of::<BlockLengthMax>() == 4,
    "the C struct of the field `max` of `frame_system::limits::BlockLength` is aligned to 4"
);

impl BlockLengthMax {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 12;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (normal_wire, after_normal) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *normal_wire = self.normal.to_wire();
        rest = after_normal;
        let (operational_wire, after_operational) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *operational_wire = self.operational.to_wire();
        rest = after_operational;
        let (mandatory_wire, after_mandatory) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *mandatory_wire = self.mandatory.to_wire();
        rest = after_mandatory;
        Ok(rest)
    }
}

/// The layout of `frame_system::limits::BlockLength`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BlockLength {
    /// The field `max`, of type `frame_support::dispatch::PerDispatchClass`.
    pub max: BlockLengthMax,
}

const _: () = assert!(
    size_of::<BlockLength>() == 12,
    "`BittensorMetalNodeSubtensorFrameSystemLimitsBlockLength` is 12 bytes"
);
const _: () = assert!(
    align_of::<BlockLength>() == 4,
    "`BittensorMetalNodeSubtensorFrameSystemLimitsBlockLength` is aligned to 4"
);

impl BlockLength {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 12;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.max.encode_into(rest)?;
        Ok(rest)
    }
}
