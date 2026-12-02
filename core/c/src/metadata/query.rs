//! The exports that look a type, a variant or a pallet up by name or index in a metadata handle,
//! and the header's name pairs they take.

use core::ptr::NonNull;

use metadata::decode::{ItemError, QueryError, VariantError, open};
use metadata::registry::TypeId;

use crate::admission;
use crate::metadata::handle::{self, AdmittedMetadata, Metadata};
use crate::range::{Extent, Separated, SingleCheck};
use crate::slice::{self, Slice};
use crate::status::Status;

/// Extents a name pair lends: the pair and its two names.
pub(crate) const NAME_PAIR_EXTENTS: usize = 3;

/// The header's `BittensorMetalMetadataCall`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MetadataCall {
    /// The pallet's name.
    pub pallet_name: Slice,
    /// The call's name.
    pub call_name: Slice,
}

/// The header's `BittensorMetalMetadataStorageEntry`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MetadataStorageEntry {
    /// The pallet's name.
    pub pallet_name: Slice,
    /// The entry's name.
    pub entry_name: Slice,
}

/// The header's `BittensorMetalMetadataConstant`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MetadataConstant {
    /// The pallet's name.
    pub pallet_name: Slice,
    /// The constant's name.
    pub constant_name: Slice,
}

/// The header's `BittensorMetalMetadataRuntimeApiMethod`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MetadataRuntimeApiMethod {
    /// The runtime API's name.
    pub api_name: Slice,
    /// The method's name.
    pub method_name: Slice,
}

/// The header's `BittensorMetalMetadataViewFunction`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MetadataViewFunction {
    /// The pallet's name.
    pub pallet_name: Slice,
    /// The view function's name.
    pub function_name: Slice,
}

/// Any of the header's name pairs, which all hold two slices.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub(crate) struct Names {
    /// The first name.
    first: Slice,
    /// The second name.
    second: Slice,
}

const _: () = assert!(
    size_of::<Names>() == 2 * size_of::<Slice>()
        && align_of::<Names>() == align_of::<Slice>()
        && size_of::<MetadataCall>() == size_of::<Names>()
        && size_of::<MetadataStorageEntry>() == size_of::<Names>()
        && size_of::<MetadataConstant>() == size_of::<Names>()
        && size_of::<MetadataRuntimeApiMethod>() == size_of::<Names>()
        && size_of::<MetadataViewFunction>() == size_of::<Names>()
        && align_of::<MetadataCall>() == align_of::<Slice>()
        && align_of::<MetadataStorageEntry>() == align_of::<Slice>()
        && align_of::<MetadataConstant>() == align_of::<Slice>()
        && align_of::<MetadataRuntimeApiMethod>() == align_of::<Slice>()
        && align_of::<MetadataViewFunction>() == align_of::<Slice>(),
    "each metadata name pair is two slices, as Names",
);

/// Looks up a type id by name pair from a metadata view.
type TypeLookup = fn(&open::MetadataView<'_, '_>, &[u8], &[u8]) -> Result<TypeId, Status>;

/// Looks up the outer call type when the pallet has the call.
fn lookup_call(
    metadata: &open::MetadataView<'_, '_>,
    first: &[u8],
    second: &[u8],
) -> Result<TypeId, Status> {
    metadata.call_type(first, second).map_err(status)?.ok_or(Status::MetadataUnknownObject)
}

/// Looks up a storage entry's value type.
fn lookup_storage_entry(
    metadata: &open::MetadataView<'_, '_>,
    first: &[u8],
    second: &[u8],
) -> Result<TypeId, Status> {
    metadata.storage_value_type(first, second).map_err(named_status)
}

/// Looks up a constant's type.
fn lookup_constant(
    metadata: &open::MetadataView<'_, '_>,
    first: &[u8],
    second: &[u8],
) -> Result<TypeId, Status> {
    metadata.constant_type(first, second).map_err(status)?.ok_or(Status::MetadataUnknownObject)
}

/// Looks up a runtime API method's result type.
fn lookup_api_method(
    metadata: &open::MetadataView<'_, '_>,
    first: &[u8],
    second: &[u8],
) -> Result<TypeId, Status> {
    metadata.api_result_type(first, second).map_err(named_status)
}

/// The lookups by pallet name of [`pallet_type`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PalletType {
    /// The pallet's error type.
    Error,
    /// The pallet's event type.
    Event,
}

impl PalletType {
    /// Looks the type up; an absent type is an unknown object.
    pub(crate) fn lookup(
        self,
        metadata: &open::MetadataView<'_, '_>,
        name: &[u8],
    ) -> Result<TypeId, Status> {
        let found = match self {
            Self::Error => metadata.pallet_error_type(name),
            Self::Event => metadata.pallet_event_type(name),
        };
        found.map_err(status)?.ok_or(Status::MetadataUnknownObject)
    }
}

/// A header name pair whose pointer is admitted: its extent and its names.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NamePair {
    /// The extent of the pair itself.
    extent: Extent,
    /// The names.
    names: Names,
}

impl NamePair {
    /// The extents a call lends with the pair: the pair, then its two names.
    pub(crate) fn extents(self) -> [Extent; NAME_PAIR_EXTENTS] {
        [self.extent, self.names.first.extent(), self.names.second.extent()]
    }

    /// The two names.
    ///
    /// # Safety
    ///
    /// Each name describes bytes the caller lends for the call.
    pub(crate) unsafe fn names<'call>(self) -> Result<(&'call [u8], &'call [u8]), Status> {
        // SAFETY: the caller guarantees the first name is lent for the call.
        let first = unsafe { admission::input(self.names.first) }?;
        // SAFETY: as for the first name.
        let second = unsafe { admission::input(self.names.second) }?;
        Ok((first, second))
    }
}

/// The status of a failed metadata lookup.
pub(crate) const fn status(failure: QueryError) -> Status {
    match failure {
        QueryError::Malformed | QueryError::UnknownType => Status::MetadataMalformed,
    }
}

/// The status of a failed name pair lookup; an unknown item is an unknown object.
const fn named_status(failure: ItemError) -> Status {
    match failure {
        ItemError::UnknownStorageEntry
        | ItemError::UnknownApiMethod
        | ItemError::UnknownConstant
        | ItemError::UnknownViewFunction => Status::MetadataUnknownObject,
        ItemError::Malformed | ItemError::UnknownType => Status::MetadataMalformed,
    }
}

/// The status of a failed variant lookup.
const fn variant_status(failure: VariantError) -> Status {
    match failure {
        VariantError::NotVariant => Status::MetadataTypeNotVariant,
        VariantError::VariantNotFound => Status::MetadataUnknownVariant,
        VariantError::UnknownType => Status::RuntimeUnknownType,
        VariantError::Malformed => Status::MetadataMalformed,
    }
}

/// Returns the type of the call a `call` names, in `out_type_id`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote; `call`, when not
/// null, addresses a pair of slices that describe readable bytes; `out_type_id`, when not null,
/// is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_call_type_id(
    metadata: Option<NonNull<Metadata>>,
    call: Option<NonNull<MetadataCall>>,
    output_type_id: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_type(metadata, call.map(NonNull::cast), output_type_id, lookup_call)
    })
}

/// Returns the value type of the storage entry `entry` names, in `output_type_id`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_call_type_id`], with `entry` for `call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_storage_entry_type_id(
    metadata: Option<NonNull<Metadata>>,
    entry: Option<NonNull<MetadataStorageEntry>>,
    output_type_id: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_type(metadata, entry.map(NonNull::cast), output_type_id, lookup_storage_entry)
    })
}

/// Returns the type of the constant `constant` names, in `output_type_id`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_call_type_id`], with `constant` for `call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_constant_type_id(
    metadata: Option<NonNull<Metadata>>,
    constant: Option<NonNull<MetadataConstant>>,
    output_type_id: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_type(metadata, constant.map(NonNull::cast), output_type_id, lookup_constant)
    })
}

/// Returns the result type of the runtime API method `method` names, in `output_type_id`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_call_type_id`], with `method` for `call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_runtime_api_method_type_id(
    metadata: Option<NonNull<Metadata>>,
    method: Option<NonNull<MetadataRuntimeApiMethod>>,
    output_type_id: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_type(metadata, method.map(NonNull::cast), output_type_id, lookup_api_method)
    })
}

/// Returns the error type of the pallet `pallet_name`, in `out_type_id`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote; `pallet_name`
/// describes readable bytes; `out_type_id`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_pallet_error_type_id(
    metadata: Option<NonNull<Metadata>>,
    pallet_name: Slice,
    out_type_id: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        pallet_type(metadata, pallet_name, out_type_id, PalletType::Error)
    })
}

/// Returns the event type of the pallet `pallet_name`, in `out_type_id`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_pallet_error_type_id`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_pallet_event_type_id(
    metadata: Option<NonNull<Metadata>>,
    pallet_name: Slice,
    out_type_id: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        pallet_type(metadata, pallet_name, out_type_id, PalletType::Event)
    })
}

/// Returns the name of the variant at `variant_index` of the enum `type_id`, in `out_name`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote; `out_name`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_variant_name(
    metadata: Option<NonNull<Metadata>>,
    type_id: u32,
    variant_index: u8,
    out_name: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        variant_name(metadata, TypeId::new(type_id), variant_index, out_name)
    })
}

/// Returns the index of the variant `variant_name` of the enum `type_id`, in
/// `out_variant_index`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote; `variant_name`
/// describes readable bytes; `out_variant_index`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_variant_index(
    metadata: Option<NonNull<Metadata>>,
    type_id: u32,
    variant_name: Slice,
    output_variant_index: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        variant_index(metadata, TypeId::new(type_id), variant_name, output_variant_index)
    })
}

/// Returns the name of the pallet at `pallet_index`, in `out_name`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_variant_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_pallet_name(
    metadata: Option<NonNull<Metadata>>,
    pallet_index: u8,
    out_name: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { pallet_name(metadata, pallet_index, out_name) })
}

/// Admits an aligned header name pair pointer and reads its names.
///
/// # Safety
///
/// `pointer`, when not null and aligned, addresses a readable pair.
pub(crate) unsafe fn name_pair(pointer: Option<NonNull<Names>>) -> Result<NamePair, Status> {
    let pair = slice::aligned(pointer).map_err(Status::pointer)?;
    // SAFETY: `aligned` checked the alignment and the extent; the caller guarantees the pair is
    // readable, and every bit pattern is a pair of slices.
    let names = unsafe { pair.read() };
    Ok(NamePair { extent: Extent::pointee(Some(pair)), names })
}

/// Admits a metadata handle and the buffers of a call: the handle first, then the writable
/// buffers against each other, against what the handle retains and against the `lent` extents.
/// Returns the handle and the evidence of separation.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a handle `bittensor_metal_metadata_init`
/// wrote.
#[inline]
pub(crate) unsafe fn admitted_metadata<const WRITABLE: usize, const LENT: usize>(
    carrier: Option<NonNull<Metadata>>,
    writable: [Extent; WRITABLE],
    lent: [Extent; LENT],
) -> Result<(AdmittedMetadata, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    unsafe { admitted_metadata_slices(carrier, &writable, &lent) }
}

/// Admits a metadata handle with one writable extent without staging `[Extent; 1]`.
///
/// # Safety
///
/// As [`admitted_metadata`].
// reason: stack-frame barrier keeping 1-output admission out of `pallet_name`, `variant_name`,
// and `type_path_cursor_type_init` on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn admitted_metadata_one(
    carrier: Option<NonNull<Metadata>>,
    writable: Extent,
) -> Result<AdmittedMetadata, Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(carrier) }?;
    let check = SingleCheck::new(writable).map_err(Status::ranges)?;
    let _ = bound.check_single(&check).map_err(Status::ranges)?;
    Ok(bound)
}

/// Separates `writable` from each other, from an already-admitted metadata handle's retained
/// ranges, and from `lent`.
// reason: 1 shared slice separation helper avoids monomorphizing const-generic admission copies.
#[inline(never)]
pub(crate) fn separate_metadata_slices(
    bound: &AdmittedMetadata,
    writable: &[Extent],
    lent: &[Extent],
) -> Result<Separated, Status> {
    let separated = admission::validate_writable(writable)?;
    let separated = bound.separate_retained(writable, separated)?;
    if lent.is_empty() {
        return Ok(separated);
    }
    admission::check_borrowed_slices(writable, lent, separated)
}

/// Admits a metadata handle and the buffers of a call from slices.
///
/// # Safety
///
/// As [`admitted_metadata`].
// reason: one slice implementation replaces seven const-generic copies (1,556 bytes of
// Cortex-M33 PR1 link code).
#[inline(never)]
pub(crate) unsafe fn admitted_metadata_slices(
    carrier: Option<NonNull<Metadata>>,
    writable: &[Extent],
    lent: &[Extent],
) -> Result<(AdmittedMetadata, Separated), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(carrier) }?;
    let separated = separate_metadata_slices(&bound, writable, lent)?;
    Ok((bound, separated))
}

/// Admitted inputs of a named type lookup call.
struct AdmittedNamedType<'call> {
    /// The admitted metadata handle.
    bound: AdmittedMetadata,
    /// The first name.
    first: &'call [u8],
    /// The second name.
    second: &'call [u8],
    /// The admitted type id destination.
    output: NonNull<u32>,
}

/// Admits a metadata handle and name pair out of line so admission arrays stay off `named_type`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_call_type_id`].
// reason: stack-frame barrier keeping admission arrays and `NamePair` off `named_type` during
// metadata lookups on Cortex-M33.
#[inline(never)]
unsafe fn admit_named_type<'call>(
    carrier: Option<NonNull<Metadata>>,
    pair: Option<NonNull<Names>>,
    output: Option<NonNull<u32>>,
) -> Result<AdmittedNamedType<'call>, Status> {
    // SAFETY: the caller guarantees a readable pair.
    let pair = unsafe { name_pair(pair) }?;
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) =
        unsafe { admitted_metadata(carrier, [Extent::pointee(output)], pair.extents()) }?;
    // SAFETY: the caller guarantees the names are readable.
    let (first, second) = unsafe { pair.names() }?;
    let output = admission::admitted(output)?;
    Ok(AdmittedNamedType { bound, first, second, output })
}

/// Looks a type up by a name pair.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_call_type_id`].
unsafe fn named_type(
    carrier: Option<NonNull<Metadata>>,
    pair: Option<NonNull<Names>>,
    output: Option<NonNull<u32>>,
    lookup: TypeLookup,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let admitted = unsafe { admit_named_type(carrier, pair, output) }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { admitted.bound.view() }?;
    let found = lookup(&metadata, admitted.first, admitted.second)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(admitted.output, found.get()) };
    Ok(())
}

/// Looks the error or event type of a pallet up.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_pallet_error_type_id`].
unsafe fn pallet_type(
    carrier: Option<NonNull<Metadata>>,
    pallet_name: Slice,
    output: Option<NonNull<u32>>,
    lookup: PalletType,
) -> Result<(), Status> {
    let writable = [Extent::pointee(output)];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_metadata(carrier, writable, [pallet_name.extent()]) }?;
    let output = admission::admitted(output)?;
    // SAFETY: the caller guarantees the name is readable.
    let name = unsafe { admission::input(pallet_name) }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let found = lookup.lookup(&metadata, name)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, found.get()) };
    Ok(())
}

/// Looks a variant's name up by its index.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_variant_name`].
unsafe fn variant_name(
    carrier: Option<NonNull<Metadata>>,
    type_id: TypeId,
    variant_index: u8,
    output: Option<NonNull<Slice>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { admitted_metadata_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let name = metadata.variant_name(type_id, variant_index).map_err(variant_status)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, Slice { ptr: name.as_ptr(), len: name.len() }) };
    Ok(())
}

/// Looks a variant's index up by its name.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_variant_index`].
unsafe fn variant_index(
    carrier: Option<NonNull<Metadata>>,
    type_id: TypeId,
    variant_name: Slice,
    output: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(output)];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_metadata(carrier, writable, [variant_name.extent()]) }?;
    // SAFETY: the caller guarantees the name is readable.
    let name = unsafe { admission::input(variant_name) }?;
    let output = admission::admitted(output)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let found = metadata.variant_index(type_id, name).map_err(variant_status)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, found.ok_or(Status::MetadataUnknownVariant)?) };
    Ok(())
}

/// Looks a pallet's name up by its index.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_pallet_name`].
unsafe fn pallet_name(
    carrier: Option<NonNull<Metadata>>,
    pallet_index: u8,
    output: Option<NonNull<Slice>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { admitted_metadata_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let found = metadata.pallet_name(pallet_index).map_err(status)?;
    let name = found.ok_or(Status::MetadataUnknownObject)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, Slice { ptr: name.as_ptr(), len: name.len() }) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use super::*;
    use crate::metadata::tests::{self, Carrier, Opened};

    /// A type id a failed lookup leaves in place.
    const UNTOUCHED_TYPE: u32 = 0xA5A5_A5A5;

    /// A name a failed lookup leaves in place.
    const UNTOUCHED_NAME: Slice = Slice { ptr: ptr::without_provenance(8), len: 0xA5A5 };

    /// A name no pallet, item or variant has.
    const ABSENT: &[u8] = b"Absent";

    /// A type the pinned registry holds that is not an enum.
    const NOT_VARIANT: u32 = 4;

    /// The pinned type of the call `System.remark`.
    const REMARK_CALL: u32 = 149;

    /// The pinned type of the storage value `Balances.TotalIssuance`.
    const TOTAL_ISSUANCE: u32 = 6;

    /// The pinned type of the constant `System.Version`.
    const VERSION: u32 = 143;

    /// The pinned result type of `AccountNonceApi.account_nonce`.
    const ACCOUNT_NONCE: u32 = 4;

    /// The queries of the name pair exports.
    const QUERIES: [Query; 4] = [
        Query { lookup: lookup_call, first: b"System", second: b"remark", type_id: REMARK_CALL },
        Query {
            lookup: lookup_storage_entry,
            first: b"Balances",
            second: b"TotalIssuance",
            type_id: TOTAL_ISSUANCE,
        },
        Query { lookup: lookup_constant, first: b"System", second: b"Version", type_id: VERSION },
        Query {
            lookup: lookup_api_method,
            first: b"AccountNonceApi",
            second: b"account_nonce",
            type_id: ACCOUNT_NONCE,
        },
    ];

    /// A pallet type export.
    type PalletLookup =
        unsafe extern "C" fn(Option<NonNull<Metadata>>, Slice, Option<NonNull<u32>>) -> Status;

    /// A name pair query and the type the pinned metadata answers.
    #[derive(Debug, Clone, Copy)]
    struct Query {
        /// The lookup.
        lookup: TypeLookup,
        /// The first name.
        first: &'static [u8],
        /// The second name.
        second: &'static [u8],
        /// The type found.
        type_id: u32,
    }

    /// Runs `lookup` on `names` as a name pair export does.
    fn named(
        opened: &Opened,
        lookup: TypeLookup,
        names: Option<NonNull<Names>>,
        output: &mut u32,
    ) -> Status {
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        Status::from_result(unsafe {
            named_type(opened.handle(), names, Some(NonNull::from(output)), lookup)
        })
    }

    /// The name pair of `first` and `second`.
    const fn pair(first: &[u8], second: &[u8]) -> Names {
        Names { first: tests::lent(first), second: tests::lent(second) }
    }

    /// Asserts that `query` finds its type, and that null, aliased, misaligned and absent names
    /// leave the output.
    fn check_query(opened: &Opened, query: &Query) {
        let lookup = query.lookup;
        let mut found = UNTOUCHED_TYPE;
        assert_eq!(named(opened, lookup, None, &mut found), Status::InvalidArgument);
        assert_eq!(found, UNTOUCHED_TYPE);
        let mut names = pair(query.first, query.second);
        let aliased = NonNull::from(&mut names);
        // SAFETY: the output aliases the name pair, which the export rejects before writing.
        let overlapping = Status::from_result(unsafe {
            named_type(opened.handle(), Some(aliased), Some(aliased.cast()), lookup)
        });
        assert_eq!(overlapping, Status::OverlappingRanges);
        assert_eq!(
            (names.first.ptr, names.second.ptr),
            (query.first.as_ptr(), query.second.as_ptr())
        );
        assert_eq!(named(opened, lookup, Some(NonNull::from(&mut names)), &mut found), Status::Ok);
        assert_eq!(found, query.type_id);
        for mut absent in [pair(ABSENT, query.second), pair(query.first, ABSENT)] {
            found = UNTOUCHED_TYPE;
            let unknown = named(opened, lookup, Some(NonNull::from(&mut absent)), &mut found);
            assert_eq!((unknown, found), (Status::MetadataUnknownObject, UNTOUCHED_TYPE));
        }
        let mut carrier = Carrier::filled(size_of::<Names>().checked_add(1).unwrap(), 0);
        let misaligned = named(opened, lookup, carrier.at(1), &mut found);
        assert_eq!((misaligned, found), (Status::MisalignedBuffer, UNTOUCHED_TYPE));
    }

    /// Looks the pallet type of `pallet` up through `export`.
    fn pallet_type_of(
        opened: &Opened,
        export: PalletLookup,
        pallet: &[u8],
        found: &mut u32,
    ) -> Status {
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        unsafe { export(opened.handle(), tests::lent(pallet), Some(NonNull::from(found))) }
    }

    /// Looks the name of variant `index` of `type_id` up.
    fn variant_name_of(opened: &Opened, type_id: u32, index: u8, name: &mut Slice) -> Status {
        // SAFETY: as for `pallet_type_of`.
        unsafe {
            bittensor_metal_metadata_variant_name(
                opened.handle(),
                type_id,
                index,
                Some(NonNull::from(name)),
            )
        }
    }

    /// Looks the index of the variant `name` of `type_id` up.
    fn variant_index_of(opened: &Opened, type_id: u32, name: Slice, index: &mut u8) -> Status {
        // SAFETY: as for `pallet_type_of`.
        unsafe {
            bittensor_metal_metadata_variant_index(
                opened.handle(),
                type_id,
                name,
                Some(NonNull::from(index)),
            )
        }
    }

    /// Looks the name of pallet `index` up.
    fn pallet_name_of(opened: &Opened, index: u8, name: &mut Slice) -> Status {
        // SAFETY: as for `pallet_type_of`.
        unsafe {
            bittensor_metal_metadata_pallet_name(opened.handle(), index, Some(NonNull::from(name)))
        }
    }

    #[test]
    fn name_pair_lookups_report_their_types_and_reject_absent_names() {
        let opened = Opened::pinned();
        for query in QUERIES {
            check_query(opened, &query);
        }
    }

    #[test]
    fn the_typed_name_pair_exports_reach_the_pinned_types() {
        let opened = Opened::pinned();
        let handle = opened.handle();
        let call =
            MetadataCall { pallet_name: tests::lent(b"System"), call_name: tests::lent(b"remark") };
        let entry = MetadataStorageEntry {
            pallet_name: tests::lent(b"Balances"),
            entry_name: tests::lent(b"TotalIssuance"),
        };
        let constant = MetadataConstant {
            pallet_name: tests::lent(b"System"),
            constant_name: tests::lent(b"Version"),
        };
        let method = MetadataRuntimeApiMethod {
            api_name: tests::lent(b"AccountNonceApi"),
            method_name: tests::lent(b"account_nonce"),
        };
        let mut found = [UNTOUCHED_TYPE; 4];
        let [call_type, entry_type, constant_type, method_type] = &mut found;
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        let call_status = unsafe {
            bittensor_metal_metadata_call_type_id(
                handle,
                Some(NonNull::from(&call)),
                Some(NonNull::from(call_type)),
            )
        };
        // SAFETY: as above.
        let entry_status = unsafe {
            bittensor_metal_metadata_storage_entry_type_id(
                handle,
                Some(NonNull::from(&entry)),
                Some(NonNull::from(entry_type)),
            )
        };
        // SAFETY: as above.
        let constant_status = unsafe {
            bittensor_metal_metadata_constant_type_id(
                handle,
                Some(NonNull::from(&constant)),
                Some(NonNull::from(constant_type)),
            )
        };
        // SAFETY: as above.
        let method_status = unsafe {
            bittensor_metal_metadata_runtime_api_method_type_id(
                handle,
                Some(NonNull::from(&method)),
                Some(NonNull::from(method_type)),
            )
        };
        assert_eq!([call_status, entry_status, constant_status, method_status], [Status::Ok; 4]);
        assert_eq!(found, [REMARK_CALL, TOTAL_ISSUANCE, VERSION, ACCOUNT_NONCE]);
    }

    #[test]
    fn pallet_name_reports_the_name_and_rejects_an_absent_pallet() {
        let opened = Opened::pinned();
        let mut name = UNTOUCHED_NAME;
        assert_eq!(pallet_name_of(opened, 0, &mut name), Status::Ok);
        // SAFETY: the name borrows the pinned metadata.
        assert_eq!(unsafe { admission::input(name) }.unwrap(), b"System");
        let mut untouched = UNTOUCHED_NAME;
        assert_eq!(pallet_name_of(opened, u8::MAX, &mut untouched), Status::MetadataUnknownObject);
        assert_eq!((untouched.ptr, untouched.len), (UNTOUCHED_NAME.ptr, UNTOUCHED_NAME.len));
    }

    #[test]
    fn pallet_type_exports_report_types_and_reject_absent_pallets() {
        let opened = Opened::pinned();
        let metadata = opened.metadata();
        let event = metadata.pallet_event_type(b"System").unwrap().unwrap().get();
        let error = metadata.pallet_error_type(b"Balances").unwrap().unwrap().get();
        let event_export: PalletLookup = bittensor_metal_metadata_pallet_event_type_id;
        let error_export: PalletLookup = bittensor_metal_metadata_pallet_error_type_id;
        for (export, (pallet, expected)) in
            [(event_export, (b"System".as_slice(), event)), (error_export, (b"Balances", error))]
        {
            let mut found = UNTOUCHED_TYPE;
            assert_eq!(pallet_type_of(opened, export, pallet, &mut found), Status::Ok);
            assert_eq!(found, expected);
            let mut untouched = UNTOUCHED_TYPE;
            let absent = pallet_type_of(opened, export, ABSENT, &mut untouched);
            assert_eq!((absent, untouched), (Status::MetadataUnknownObject, UNTOUCHED_TYPE));
        }
    }

    #[test]
    fn variant_query_statuses_preserve_type_facts_and_outputs() {
        let opened = Opened::pinned();
        let event = opened.metadata().pallet_event_type(b"System").unwrap().unwrap().get();
        for (type_id, expected) in [
            (NOT_VARIANT, Status::MetadataTypeNotVariant),
            (u32::MAX, Status::RuntimeUnknownType),
            (event, Status::MetadataUnknownVariant),
        ] {
            let mut index = tests::MARKER;
            assert_eq!(
                variant_index_of(opened, type_id, tests::lent(ABSENT), &mut index),
                expected
            );
            assert_eq!(index, tests::MARKER);
            let variant_index = if type_id == event { u8::MAX } else { 0 };
            let mut name = UNTOUCHED_NAME;
            assert_eq!(variant_name_of(opened, type_id, variant_index, &mut name), expected);
            assert_eq!((name.ptr, name.len), (UNTOUCHED_NAME.ptr, UNTOUCHED_NAME.len));
        }
        let mut name = UNTOUCHED_NAME;
        assert_eq!(variant_name_of(opened, event, 0, &mut name), Status::Ok);
        let expected = opened.metadata().variant_name(TypeId::new(event), 0).unwrap();
        assert_eq!((name.ptr, name.len), (expected.as_ptr(), expected.len()));
        let mut index = tests::MARKER;
        assert_eq!(variant_index_of(opened, event, name, &mut index), Status::Ok);
        assert_eq!(index, 0);
    }
}
