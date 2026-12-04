//! The constant `System::BlockLength`.

use crate::registry::frame_system::limits::block_length::{BlockLength, BlockLengthMax};

/// The value of the constant `System::BlockLength`, decoded from the metadata.
pub const VALUE: BlockLength = BlockLength {
    max: BlockLengthMax { normal: 7_864_320, operational: 10_485_760, mandatory: 10_485_760 },
};
