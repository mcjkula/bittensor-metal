//! The generated standalone call descriptor and C boundary.

/// The layout and visitor shared by the standalone calls.
pub(crate) const DESCRIPTOR: &str =
    "/// The frozen C argument layout and the selected payload traversal.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Standalone<const PREFIX: usize> {
    /// Bytes of the C argument struct.
    bytes: usize,
    /// Alignment the top-level C argument struct must satisfy.
    alignment: usize,
    /// The operation prefix, if any.
    prefix: [u8; PREFIX],
    /// Visits the arguments in their SCALE order.
    arguments: &'static [Argument],
}

/// One argument at its offset in the C operation carrier.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Argument {
    /// The byte offset in the C struct.
    offset: usize,
    /// Visits this argument from its own metadata root.
    visit: Visit,
}

impl Argument {
    /// Selects the visitor for one C field at its layout offset.
    pub(crate) const fn new(offset: usize, visit: Visit) -> Self {
        Self { offset, visit }
    }
}

";

/// The admission and publication shared by these standalone calls.
pub(crate) const C_ENTRY: &str = "use core::ptr::NonNull;

use c::range::{self, Extent, Lending};
use c::slice::{self, MutSlice};
use c::status::Status;
use runtime_interface::input::EncodeError;

use crate::extrinsic::call::{Depth, Encoder, Visit};
use crate::input;

impl<const PREFIX: usize> Standalone<PREFIX> {
    /// Associates a C carrier and its SCALE prefix with the selected visitors.
    pub(crate) const fn new(bytes: usize, alignment: usize, prefix: [u8; PREFIX], arguments: &'static [Argument]) -> Self {
        Self { bytes, alignment, prefix, arguments }
    }

    /// Encodes the argument fields and reports the length of the complete call.
    ///
    /// # Safety
    ///
    /// The caller lends the initialized argument fields and the objects they point to for reads,
    /// and both outputs for writes, for this call.
    pub(crate) unsafe fn encode(
        &self, input: Option<NonNull<u8>>, output: MutSlice, output_written: Option<NonNull<usize>>,
    ) -> Result<(), Status> {
        let input = input.ok_or(Status::InvalidArgument)?;
        if !input.addr().get().is_multiple_of(self.alignment) {
            return Err(Status::InvalidArgument);
        }
        let arguments = Extent::elements(input.as_ptr(), self.bytes);
        if arguments.range().is_err() || output.extent().range().is_err() {
            return Err(Status::InvalidArgument);
        }
        let written = slice::unaligned(output_written).map_err(|_failure| Status::InvalidArgument)?;
        let length = Extent::pointee(Some(written));
        let separated = range::admit([output.extent(), length], [arguments])
            .map_err(Status::ranges)?;
        let none = Extent::pointee(None::<NonNull<u8>>);
        let mut lending = Lending::new(&[output.extent(), none], &[length, none])
            .map_err(Status::extent)?;
        // SOUNDNESS: the C argument struct and both outputs passed top-level admission.
        let required = unsafe { self.encoded_len(input.as_ptr(), &mut lending) }
            .map_err(input::status)?;
        if output.len < required {
            // SOUNDNESS: measurement checked all borrows against the admitted length slot.
            unsafe { written.write_unaligned(required) };
            return Err(Status::OutputTooSmall);
        }
        if lending.reaches([required, 0]) {
            return Err(Status::OverlappingRanges);
        }
        let target = MutSlice { ptr: output.ptr, len: required };
        // SOUNDNESS: admission and measurement excluded all input bytes from this prefix.
        let target_bytes = unsafe { target.zeroed_prefix(required, separated) }
            .map_err(Status::extent)?;
        // SOUNDNESS: the same initialized inputs passed measurement and the output is disjoint.
        unsafe { self.write(input.as_ptr(), target_bytes) }.map_err(input::status)?;
        // SOUNDNESS: all borrowed and writable extents were checked against the length slot.
        unsafe { written.write_unaligned(required) };
        Ok(())
    }

    /// Measures the payload and includes the prefix length.
    ///
    /// # Safety
    ///
    /// The caller lends the selected input fields and the objects they point to.
    unsafe fn encoded_len(&self, input: *const u8, lending: &mut Lending) -> Result<usize, EncodeError> {
        let mut total = Some(self.prefix.len());
        for argument in self.arguments {
            let mut encoder = Encoder::measuring(lending);
            let value = input.wrapping_add(argument.offset);
            // SOUNDNESS: the argument carrier and its selected fields are lent by the caller.
            unsafe { (argument.visit)(value, Depth(@ROOT_DEPTH@), &mut encoder) }?;
            total = total.and_then(|size| size.checked_add(encoder.len()));
        }
        total.ok_or(EncodeError::LengthOverflow)
    }

    /// Writes a measured call into its admitted output prefix.
    ///
    /// # Safety
    ///
    /// The same fields passed measurement and exclude all output bytes.
    unsafe fn write(&self, input: *const u8, output: &mut [u8]) -> Result<(), EncodeError> {
        let mut encoder = Encoder::write(output);
        encoder.bytes(&self.prefix)?;
        for argument in self.arguments {
            let value = input.wrapping_add(argument.offset);
            // SOUNDNESS: the input is unchanged after measurement and is disjoint from the output.
            unsafe { (argument.visit)(value, Depth(@ROOT_DEPTH@), &mut encoder) }?;
        }
        Ok(())
    }
}
";
