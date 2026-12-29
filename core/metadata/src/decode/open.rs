//! A decoded metadata: its bytes, the workspace tables over them and the runtime configuration.

use bittensor_crypto::hash;

use crate::cast;
use crate::decode::api::{self, RuntimeApi, RuntimeApiMethod, RuntimeItems};
use crate::decode::census::{self, SizeError, WorkspaceCounts};
use crate::decode::directory::{Directory, PalletCallRef, StorageEntryRef};
use crate::decode::encoding::{
    ByteSliceRef, CallEncoding, PalletConstantMetadata, ParameterTypeSequenceRef,
    StorageEntryEncoding, StorageKeyEncoding, ViewFunctionEncoding,
};
use crate::decode::extrinsic::{
    self, ExtrinsicHeader, ExtrinsicMetadata, TransactionExtension, TransactionExtensionCursor,
};
use crate::decode::header::{self, Version};
use crate::decode::layout::Layout;
use crate::decode::opened::{self, Opened};
use crate::decode::pallet::{Constant, MethodParam, Pallet, PalletEnum};
use crate::decode::reachability::Reachability;
use crate::decode::resolve::TypeTables;
use crate::decode::table::{self, DirectoryPallet, TypeChild, TypeOffset, TypeSummary};
use crate::decode::{
    self, DecodeError, ExtensionsError, FixedSizeError, ItemError, OpenError, QueryError, Scope,
    VariantError, analysis, configuration, fill,
};
use crate::depth::Depth;
use crate::registry::field::{self, Field};
use crate::registry::path::Path;
use crate::registry::sequence::Element as _;
use crate::registry::variant::{self, Variant};
use crate::registry::wire::{self, ViewError};
use crate::registry::{self, PortableType, TypeDef, TypeId};

/// A compact borrowed view of a decoded Metadata V15 or V16: its bytes, its aligned workspace
/// tables, and a reference to its [`Opened`] counts and configuration.
///
/// Slicing individual tables on demand avoids rebuilding and copying all ten table slices on the
/// stack for every C API call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetadataView<'metadata, 'opened> {
    /// The metadata bytes.
    bytes: &'metadata [u8],
    /// The word-aligned workspace tables.
    tables: &'metadata [u8],
    /// The table counts, version and configuration.
    opened: &'opened Opened,
}

const _: () = assert!(
    size_of::<MetadataView<'_, '_>>() == if size_of::<usize>() == 4 { 20 } else { 40 },
    "MetadataView stays a compact 20-byte handle on 32-bit targets",
);

/// A decoded Metadata V15 or V16: the bytes and the workspace tables that index them.
///
/// Both stay borrowed while the value lives, so neither changes under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata<'metadata> {
    /// The metadata bytes.
    bytes: &'metadata [u8],
    /// The word-aligned workspace tables.
    tables: &'metadata [u8],
    /// The table counts, version and configuration.
    opened: Opened,
}

impl<'metadata> Metadata<'metadata> {
    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Decodes `bytes` into `workspace`, which must hold the size [`census::workspace_len`]
    /// returns.
    pub fn init(bytes: &'metadata [u8], workspace: &'metadata mut [u8]) -> Result<Self, OpenError> {
        let mut required: usize = 0;
        Self::open(bytes, workspace, &mut required)?.ok_or(OpenError::InsufficientWorkspace)
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Decodes `bytes` into `workspace`, or returns `None` when the workspace is too short.
    ///
    /// `required` receives the workspace size once the metadata is counted: when the workspace
    /// is too short, when the metadata has trailing bytes, and on success.
    pub fn open(
        bytes: &'metadata [u8],
        workspace: &'metadata mut [u8],
        required: &mut usize,
    ) -> Result<Option<Self>, OpenError> {
        let census = census::count(bytes, workspace).map_err(counted)?;
        let size = census::workspace_bytes(&census.counts).map_err(OpenError::MalformedMetadata)?;
        if workspace.len() < size {
            *required = size;
            return Ok(None);
        }
        let align = workspace.as_ptr().align_offset(table::WORD_BYTES);
        let aligned_len = census::aligned_workspace_bytes(&census.counts)
            .map_err(OpenError::MalformedMetadata)?;
        let Some(aligned) = workspace.get_mut(align..).and_then(|rest| rest.get_mut(..aligned_len))
        else {
            *required = size;
            return Ok(None);
        };
        let opened = {
            let mut layout = Layout::split(aligned, &census.counts)?;
            let filled = fill::workspace(bytes, census.version, census.registry, &mut layout)
                .map_err(OpenError::MalformedMetadata)?;
            if filled.end != bytes.len() {
                *required = size;
                return Err(OpenError::MalformedMetadata(DecodeError::Malformed));
            }
            let (Some(version), Some(ss58_prefix)) = (filled.version, filled.ss58_prefix) else {
                return Err(OpenError::MalformedMetadata(DecodeError::Malformed));
            };
            *required = size;
            let extension_count = filled.extrinsic.extension_count();
            let declared = extension_count.map(cast::widen_u32_to_usize).unwrap_or(0);
            let active = layout.extension_offsets.len().min(declared);
            let mut parts = layout.parts(bytes, active).map_err(opened)?;
            analysis::initialize(&mut parts, &filled.extrinsic.header).map_err(opened)?;
            let types = parts.settled.types(parts.summaries);
            let configuration = configuration::decode(&types, &version, &ss58_prefix)
                .map_err(OpenError::MalformedMetadata)?;
            let spec_name = configuration.version.spec_name;
            let spec_name_offset = wire::offset_in(bytes, spec_name).map_err(opened)?;
            Opened {
                counts: census.counts,
                extrinsic_offset: filled.extrinsic_offset,
                runtime_apis_offset: filled.runtime_apis_offset,
                spec_name: ByteSliceRef { offset: spec_name_offset, len: spec_name.len() },
                spec_version: configuration.version.spec_version,
                transaction_version: configuration.version.transaction_version,
                call_ty: filled.call_ty,
                extension_count: extension_count.unwrap_or(0),
                ss58_prefix: configuration.ss58_prefix,
                extensions_declared: u8::from(extension_count.is_some()),
                version: version_byte(census.version),
                tail: [0; opened::OPENED_TAIL],
            }
        };
        Ok(Some(Self { bytes, tables: aligned, opened }))
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Rebuilds the metadata `opened` records over the `bytes` it was opened from and the
    /// `tables` its workspace holds from their word-aligned start.
    pub fn reopen(
        bytes: &'metadata [u8],
        tables: &'metadata [u8],
        opened: &Opened,
    ) -> Result<Self, QueryError> {
        let Ok((version, _)) = header::decode(bytes) else { return Err(QueryError::Malformed) };
        if opened.version()? != version {
            return Err(QueryError::Malformed);
        }
        let align = tables.as_ptr().align_offset(table::WORD_BYTES);
        let tables = tables.get(align..).ok_or(QueryError::Malformed)?;
        let needed = opened.table_bytes()?;
        if tables.len() < needed {
            return Err(QueryError::Malformed);
        }
        let _: MetadataView<'_, '_> = MetadataView::try_from_opened(bytes, tables, opened)?;
        Ok(Self { bytes, tables, opened: *opened })
    }

    /// Returns a compact borrowed view of this metadata.
    #[must_use]
    pub const fn view(&self) -> MetadataView<'metadata, '_> {
        MetadataView { bytes: self.bytes, tables: self.tables, opened: &self.opened }
    }

    /// Returns the metadata as integers, for [`Self::reopen`].
    #[must_use]
    pub const fn opened(&self) -> Opened {
        self.opened
    }

    /// Returns the metadata bytes.
    #[must_use]
    pub const fn bytes(&self) -> &'metadata [u8] {
        self.bytes
    }

    /// Returns the metadata version.
    #[must_use]
    pub const fn version(&self) -> Version {
        self.view().version()
    }

    /// Returns the number of types in the registry.
    #[must_use]
    pub fn type_count(&self) -> u32 {
        self.view().type_count()
    }

    /// Returns whether `id` names a type in the registry.
    pub(crate) const fn has_type(&self, id: TypeId) -> bool {
        id.index() < self.opened.counts.type_count
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Returns the runtime's name, from the `System` pallet's `Version` constant.
    #[must_use]
    pub const fn spec_name(&self) -> &'metadata [u8] {
        match self.opened.spec_name.slice_of(self.bytes) {
            Ok(name) => name,
            Err(_) => &[],
        }
    }

    /// Returns the runtime's version.
    #[must_use]
    pub const fn spec_version(&self) -> u32 {
        self.opened.spec_version
    }

    /// Returns the transaction format version.
    #[must_use]
    pub const fn transaction_version(&self) -> u32 {
        self.opened.transaction_version
    }

    /// Returns the SS58 address prefix, from the `System` pallet's `SS58Prefix` constant.
    #[must_use]
    pub const fn ss58_prefix(&self) -> u16 {
        self.opened.ss58_prefix
    }

    /// Returns the outer call type.
    #[must_use]
    pub const fn call_ty(&self) -> TypeId {
        self.opened.call_ty
    }

    /// Returns the number of transaction extensions a signed v4 extrinsic encodes, or `None`
    /// when the metadata has no extensions for extrinsic version 4.
    #[must_use]
    pub const fn extension_count(&self) -> Option<u32> {
        self.view().extension_count()
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the type `id`: its path and definition, with its variants as the wire sequence.
    pub fn resolve(&self, id: TypeId) -> Result<PortableType<'metadata>, QueryError> {
        self.view().resolve(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the definition of `id`, with its variants indexed.
    pub fn resolve_definition(&self, id: TypeId) -> Result<TypeDef<'metadata>, QueryError> {
        self.view().resolve_definition(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the path of `id`.
    pub fn path(&self, id: TypeId) -> Result<Path<'metadata>, QueryError> {
        self.view().path(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the composite field or tuple item record at `index`.
    pub fn cursor_child_at(&self, index: usize) -> Result<Field<'metadata>, ViewError> {
        self.view().cursor_child_at(index)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the fixed encoded size of `id`, or `None` when it depends on the value.
    pub fn fixed_encoded_len(&self, id: TypeId) -> Result<Option<usize>, FixedSizeError> {
        self.view().fixed_encoded_len(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the fixed encoded size of `id` as a 32-bit count, or `None` when it depends on
    /// the value.
    pub fn canonical_fixed_size(&self, id: TypeId) -> Result<Option<u32>, FixedSizeError> {
        self.view().canonical_fixed_size(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether `id` encodes in zero bytes within the budget `depth`.
    pub fn zero_sized_at_depth(&self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        self.view().zero_sized_at_depth(id, depth)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether the value of the zero-sized `source` holds a value of `target`, or `None`
    /// when `source` owns no zero-reachability row.
    pub fn zero_contains(
        &self,
        source: TypeId,
        target: TypeId,
    ) -> Result<Option<bool>, QueryError> {
        self.view().zero_contains(source, target)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether the zero-sized `source` reaches the type `target`, or `None` when
    /// `source` owns no zero-reachability row or nests deeper than `depth`.
    pub fn static_contains(
        &self,
        source: TypeId,
        target: TypeId,
        depth: Depth,
    ) -> Result<Option<bool>, QueryError> {
        self.view().static_contains(source, target, depth)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether an extrinsic reaches the type at `index`.
    pub fn extrinsic_type_accessible(&self, index: usize) -> bool {
        self.view().extrinsic_type_accessible(index)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the rank of `id` among the types an extrinsic reaches, or `None` when it reaches
    /// no value of `id`.
    pub fn extrinsic_type_dense(&self, id: TypeId) -> Result<Option<u32>, QueryError> {
        self.view().extrinsic_type_dense(id)
    }

    // laws: unverified -- hashes bytes via foreign bittensor_crypto BLAKE2b-256 function
    /// Returns the BLAKE2b-256 digest of the metadata bytes.
    pub fn content_hash(&self) -> [u8; hash::BLAKE2_256_BYTES] {
        self.view().content_hash()
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the storage entry `entry_name` of the pallet `pallet_name`, if both exist.
    pub fn storage_entry_by_name(
        &self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Option<StorageEntryRef<'metadata>>, QueryError> {
        self.view().storage_entry_by_name(pallet_name, entry_name)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the extrinsic metadata.
    pub fn extrinsic(&self) -> Result<ExtrinsicMetadata<'metadata>, QueryError> {
        self.view().extrinsic()
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the extrinsic metadata's versions and types, without its extensions.
    pub fn extrinsic_header(&self) -> Result<ExtrinsicHeader<'metadata>, QueryError> {
        self.view().extrinsic_header()
    }

    /// Returns a cursor over the transaction extensions a signed v4 extrinsic encodes.
    pub const fn transaction_extension_cursor(
        &self,
    ) -> Result<TransactionExtensionCursor, ExtensionsError> {
        self.view().transaction_extension_cursor()
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the call `call_name` of the pallet `pallet_name`, if both exist.
    pub fn call_by_name(
        &self,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<PalletCallRef<'metadata>>, QueryError> {
        self.view().call_by_name(pallet_name, call_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the outer call type when the pallet `pallet_name` has the call `call_name`.
    pub fn call_type(
        &self,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<TypeId>, QueryError> {
        self.view().call_type(pallet_name, call_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding the call `call_name` of the pallet `pallet_name` needs.
    pub fn call_encoding(
        &self,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<CallEncoding>, QueryError> {
        self.view().call_encoding(pallet_name, call_name)
    }

    // laws: unverified -- computes byte offset inside slice via slice::as_ptr
    /// Returns what encoding the call `found` needs.
    pub fn call_encoding_at(&self, found: &PalletCallRef<'_>) -> Result<CallEncoding, QueryError> {
        self.view().call_encoding_at(found)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Reads the field at `offset` and returns its type, advancing `offset` past it.
    pub fn next_field_type(&self, offset: &mut usize) -> Result<TypeId, QueryError> {
        self.view().next_field_type(offset)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Reads the parameter at `offset` and returns its type, advancing `offset` past it.
    pub fn next_parameter_type(&self, offset: &mut usize) -> Result<TypeId, QueryError> {
        self.view().next_parameter_type(offset)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Reads the type id at `offset`, advancing `offset` past it.
    pub fn next_type_id(&self, offset: &mut usize) -> Result<TypeId, QueryError> {
        self.view().next_type_id(offset)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the value type of the storage entry `entry_name` of the pallet `pallet_name`.
    pub fn storage_value_type(
        &self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<TypeId, ItemError> {
        self.view().storage_value_type(pallet_name, entry_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding a key of the storage entry `entry_name` needs.
    pub fn storage_key_encoding(
        &self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Option<StorageKeyEncoding>, QueryError> {
        self.view().storage_key_encoding(pallet_name, entry_name)
    }

    /// Returns the zero-contains bit set bytes of `source`, or `None` when `source` owns no row.
    pub(crate) fn zero_contains_bits(
        &self,
        source: TypeId,
    ) -> Result<Option<&'metadata [u8]>, QueryError> {
        self.view().zero_contains_bits(source)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the `index`-th transaction extension of a signed v4 extrinsic directly, or `None`
    /// when `index` is out of range.
    pub fn extension_at(
        &self,
        index: u32,
    ) -> Result<Option<TransactionExtension<'metadata>>, QueryError> {
        self.view().extension_at(index)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding a key and decoding a value of the storage entry `entry_name` need.
    pub fn storage_entry_encoding(
        &self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Option<StorageEntryEncoding>, QueryError> {
        self.view().storage_entry_encoding(pallet_name, entry_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the type of the constant `constant_name` of the pallet `pallet_name`.
    pub fn constant_type(
        &self,
        pallet_name: &[u8],
        constant_name: &[u8],
    ) -> Result<Option<TypeId>, QueryError> {
        self.view().constant_type(pallet_name, constant_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the constant `constant_name` of the pallet `pallet_name`, if both exist.
    pub fn constant_by_names(
        &self,
        pallet_name: &[u8],
        constant_name: &[u8],
    ) -> Result<Option<Constant<'metadata>>, QueryError> {
        self.view().constant_by_names(pallet_name, constant_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the value and type of the constant `constant_name` of the pallet `pallet_name`.
    pub fn constant_value(
        &self,
        pallet_name: &[u8],
        constant_name: &[u8],
    ) -> Result<PalletConstantMetadata<'metadata>, ItemError> {
        self.view().constant_value(pallet_name, constant_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the error type of the pallet `pallet_name`, if it has one.
    pub fn pallet_error_type(&self, pallet_name: &[u8]) -> Result<Option<TypeId>, QueryError> {
        self.view().pallet_error_type(pallet_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the event type of the pallet `pallet_name`, if it has one.
    pub fn pallet_event_type(&self, pallet_name: &[u8]) -> Result<Option<TypeId>, QueryError> {
        self.view().pallet_event_type(pallet_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the name of the variant at `variant_index` of the enum `type_id`.
    pub fn variant_name(
        &self,
        type_id: TypeId,
        variant_index: u8,
    ) -> Result<&'metadata [u8], VariantError> {
        self.view().variant_name(type_id, variant_index)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the index of the variant `variant_name` of the enum `type_id`, if it has one.
    pub fn variant_index(
        &self,
        type_id: TypeId,
        variant_name: &[u8],
    ) -> Result<Option<u8>, VariantError> {
        self.view().variant_index(type_id, variant_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the variant `variant_name` of the enum `type_id`, if it has one.
    pub fn variant_by_name(
        &self,
        type_id: TypeId,
        variant_name: &[u8],
    ) -> Result<Option<Variant<'metadata>>, VariantError> {
        self.view().variant_by_name(type_id, variant_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the name of the pallet at `pallet_index`, if there is one.
    pub fn pallet_name(&self, pallet_index: u8) -> Result<Option<&'metadata [u8]>, QueryError> {
        self.view().pallet_name(pallet_index)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the pallet at `position` of the declaration order, or `None` past the last.
    pub fn pallet_at(&self, position: usize) -> Result<Option<Pallet<'metadata>>, QueryError> {
        self.view().pallet_at(position)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the runtime APIs, the outer enum types and the custom values.
    pub fn runtime_items(&self) -> Result<RuntimeItems<'metadata>, QueryError> {
        self.view().runtime_items()
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the method `method_name` of the runtime API `api_name`, if both exist.
    pub fn runtime_api_method_by_name(
        &self,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<Option<RuntimeApiMethod<'metadata>>, QueryError> {
        self.view().runtime_api_method_by_name(api_name, method_name)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the result type of the method `method_name` of the runtime API `api_name`.
    pub fn api_result_type(
        &self,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<TypeId, ItemError> {
        self.view().api_result_type(api_name, method_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the result type of the view function `function_name` of the pallet
    /// `pallet_name`.
    pub fn view_function_result_type(
        &self,
        pallet_name: &[u8],
        function_name: &[u8],
    ) -> Result<TypeId, ItemError> {
        self.view().view_function_result_type(pallet_name, function_name)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns where the parameters of the method `method_name` of the runtime API `api_name`
    /// are, if both exist.
    pub fn runtime_api_params(
        &self,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<Option<ParameterTypeSequenceRef>, QueryError> {
        self.view().runtime_api_params(api_name, method_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding a query of the view function `function_name` of the pallet
    /// `pallet_name` needs, if both exist.
    pub fn view_function_encoding(
        &self,
        pallet_name: &[u8],
        function_name: &[u8],
    ) -> Result<Option<ViewFunctionEncoding>, QueryError> {
        self.view().view_function_encoding(pallet_name, function_name)
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Returns the bytes `reference` locates.
    pub fn byte_slice(&self, reference: ByteSliceRef) -> Result<&'metadata [u8], QueryError> {
        self.view().byte_slice(reference)
    }

    // laws: unverified -- computes byte offset inside slice via slice::as_ptr
    /// Returns where `source` is in the metadata.
    pub fn byte_slice_ref(&self, source: &[u8]) -> Result<ByteSliceRef, QueryError> {
        self.view().byte_slice_ref(source)
    }
}

impl<'metadata, 'opened> MetadataView<'metadata, 'opened> {
    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Builds a compact borrowed view from already-aligned `tables` and `opened` without
    /// re-parsing the metadata header or slicing all ten tables up front.
    pub fn try_from_opened(
        bytes: &'metadata [u8],
        tables: &'metadata [u8],
        opened: &'opened Opened,
    ) -> Result<Self, QueryError> {
        let _: Version = opened.version()?;
        let _: Option<u32> = opened.declared_extension_count()?;
        if u32::try_from(opened.counts.type_count).is_err() {
            return Err(QueryError::Malformed);
        }
        let _: &[u8] = opened.spec_name.slice_of(bytes)?;
        Ok(Self { bytes, tables, opened })
    }

    /// Returns the metadata bytes.
    #[must_use]
    pub const fn bytes(self) -> &'metadata [u8] {
        self.bytes
    }

    /// Returns the metadata version.
    #[must_use]
    pub const fn version(self) -> Version {
        match self.opened.version {
            15 => Version::V15,
            _ => Version::V16,
        }
    }

    /// Returns the number of types in the registry.
    #[must_use]
    pub fn type_count(self) -> u32 {
        u32::try_from(self.opened.counts.type_count).unwrap_or(0)
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Returns the runtime's name.
    #[must_use]
    pub fn spec_name(self) -> &'metadata [u8] {
        self.opened.spec_name.slice_of(self.bytes).unwrap_or(&[])
    }

    /// Returns the runtime's version.
    #[must_use]
    pub const fn spec_version(self) -> u32 {
        self.opened.spec_version
    }

    /// Returns the transaction format version.
    #[must_use]
    pub const fn transaction_version(self) -> u32 {
        self.opened.transaction_version
    }

    /// Returns the SS58 address prefix.
    #[must_use]
    pub const fn ss58_prefix(self) -> u16 {
        self.opened.ss58_prefix
    }

    /// Returns the outer call type.
    #[must_use]
    pub const fn call_ty(self) -> TypeId {
        self.opened.call_ty
    }

    /// Returns the number of transaction extensions a signed v4 extrinsic encodes, or `None`
    /// when the metadata has no extensions for extrinsic version 4.
    #[must_use]
    pub const fn extension_count(self) -> Option<u32> {
        match self.opened.extensions_declared {
            0 => None,
            _ => Some(self.opened.extension_count),
        }
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the path of `id`, reading only the `type_offsets` table at offset 0.
    // reason: decodes the type id and path segments in 1 frame instead of stacking 2 frames on Cortex-M33.
    #[inline(never)]
    pub fn path(self, id: TypeId) -> Result<Path<'metadata>, QueryError> {
        let count = self.opened.counts.type_count;
        if id.index() >= count {
            return Err(QueryError::UnknownType);
        }
        let (offsets, _) = table_slice::<{ table::TYPE_OFFSET_BYTES }>(self.tables, 0, count)?;
        let &wire = offsets.get(id.index()).ok_or(QueryError::Malformed)?;
        let offset = TypeOffset::from_wire(wire).entry_offset;
        let entry =
            self.bytes.get(cast::widen_u32_to_usize(offset)..).ok_or(QueryError::Malformed)?;
        let (decoded_id, rest) = wire::compact_u32(entry).map_err(decode::unreadable)?;
        if decoded_id != id.get() {
            return Err(QueryError::Malformed);
        }
        let (len, mut cursor) = wire::length(rest).map_err(decode::unreadable)?;
        let start = cursor;
        for _ in 0..len {
            (_, cursor) = wire::text(cursor).map_err(decode::unreadable)?;
        }
        let used = wire::consumed(start, cursor);
        let bytes = start.get(..used).ok_or(QueryError::Malformed)?;
        Ok(Path::from_parts(len, bytes, ()))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the type `id`: its path and definition, with its variants as the wire sequence.
    pub fn resolve(self, id: TypeId) -> Result<PortableType<'metadata>, QueryError> {
        self.type_tables()?.resolve(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the definition of `id`, with its variants indexed.
    pub fn resolve_definition(self, id: TypeId) -> Result<TypeDef<'metadata>, QueryError> {
        self.type_tables()?.resolve_definition(id)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the composite field or tuple item record at `index`, slicing only the `children`
    /// table.
    pub fn cursor_child_at(self, index: usize) -> Result<Field<'metadata>, ViewError> {
        TypeChild::from_wire(self.cursor_child_wire(index)?).to_field(self.bytes)
    }

    /// Returns only the type id of the composite field or tuple item at `index`.
    pub(crate) fn cursor_child_type_at(self, index: usize) -> Result<TypeId, ViewError> {
        Ok(TypeId::new(TypeChild::from_wire(self.cursor_child_wire(index)?).type_id))
    }

    /// Returns the number of indexed composite/tuple children in the workspace.
    pub(crate) const fn child_count(self) -> usize {
        self.opened.counts.type_children
    }

    /// Returns the summary of type `id` without slicing the remaining tables.
    pub(crate) fn summary_of(self, id: TypeId) -> Result<TypeSummary, QueryError> {
        let counts = &self.opened.counts;
        if id.index() >= counts.type_count {
            return Err(QueryError::UnknownType);
        }
        let start = self.summaries_start()?;
        let (summaries, _) =
            table_slice::<{ table::TYPE_SUMMARY_BYTES }>(self.tables, start, counts.type_count)?;
        let &wire = summaries.get(id.index()).ok_or(QueryError::Malformed)?;
        TypeSummary::decode(&wire).map_err(decode::unreadable)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the fixed encoded size of `id`, or `None` when it depends on the value.
    pub fn fixed_encoded_len(self, id: TypeId) -> Result<Option<usize>, FixedSizeError> {
        let summary = self.summary_of(id).map_err(size_looked_up)?;
        decode::resolve::fixed_encoded_len_of(&summary)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the fixed encoded size of `id` as a 32-bit count, or `None` when it depends on
    /// the value.
    pub fn canonical_fixed_size(self, id: TypeId) -> Result<Option<u32>, FixedSizeError> {
        let Some(size) = self.fixed_encoded_len(id)? else { return Ok(None) };
        let Ok(size) = u32::try_from(size) else { return Err(FixedSizeError::Malformed) };
        Ok(Some(size))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether `id` encodes in zero bytes within the budget `depth`.
    pub fn zero_sized_at_depth(self, id: TypeId, depth: Depth) -> Result<bool, FixedSizeError> {
        let summary = self.summary_of(id).map_err(size_looked_up)?;
        decode::resolve::zero_sized_of(&summary, depth)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether the value of the zero-sized `source` holds a value of `target`, or `None`
    /// when `source` owns no zero-reachability row.
    pub fn zero_contains(self, source: TypeId, target: TypeId) -> Result<Option<bool>, QueryError> {
        let types = self.type_tables()?;
        self.reachability()?.zero_contains(&types, source, target)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether the zero-sized `source` reaches the type `target`, or `None` when
    /// `source` owns no zero-reachability row or nests deeper than `depth`.
    pub fn static_contains(
        self,
        source: TypeId,
        target: TypeId,
        depth: Depth,
    ) -> Result<Option<bool>, QueryError> {
        let types = self.type_tables()?;
        self.reachability()?.static_contains(&types, source, target, depth)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns whether an extrinsic reaches the type at `index`.
    pub fn extrinsic_type_accessible(self, index: usize) -> bool {
        let Ok(raw) = u32::try_from(index) else { return false };
        self.summary_of(TypeId::new(raw)).is_ok_and(|summary| summary.accessible != 0)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the rank of `id` among the types an extrinsic reaches, or `None` when it reaches
    /// no value of `id`.
    pub fn extrinsic_type_dense(self, id: TypeId) -> Result<Option<u32>, QueryError> {
        let types = self.type_tables()?;
        self.reachability()?.extrinsic_type_dense(&types, id)
    }

    // laws: unverified -- hashes bytes via foreign bittensor_crypto BLAKE2b-256 function
    /// Returns the BLAKE2b-256 digest of the metadata bytes.
    pub fn content_hash(self) -> [u8; hash::BLAKE2_256_BYTES] {
        let mut output = [0; hash::BLAKE2_256_BYTES];
        hash::blake2_256_public(self.bytes, &mut output);
        output
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the storage entry `entry_name` of the pallet `pallet_name`, if both exist.
    pub fn storage_entry_by_name(
        self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Option<StorageEntryRef<'metadata>>, QueryError> {
        self.directory()?.storage_entry_by_name(pallet_name, entry_name)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the extrinsic metadata.
    pub fn extrinsic(self) -> Result<ExtrinsicMetadata<'metadata>, QueryError> {
        let input = self.starting_at(self.opened.extrinsic_offset)?;
        Ok(extrinsic::decode(input, self.type_count(), self.version())
            .map_err(decode::undecodable)?
            .0)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the extrinsic metadata's versions and types, without its extensions.
    // reason: out of line, the extrinsic header decoder is one body for its eight callers in the
    // runtime crate; Cortex-M33 module/runtime 145,015 -> 144,719 bytes.
    #[inline(never)]
    pub fn extrinsic_header(self) -> Result<ExtrinsicHeader<'metadata>, QueryError> {
        let input = self.starting_at(self.opened.extrinsic_offset)?;
        Ok(extrinsic::decode_header(input, self.type_count(), self.version())
            .map_err(decode::undecodable)?
            .0)
    }

    /// Returns a cursor over the transaction extensions a signed v4 extrinsic encodes.
    pub const fn transaction_extension_cursor(
        self,
    ) -> Result<TransactionExtensionCursor, ExtensionsError> {
        let Some(count) = self.extension_count() else {
            return Err(ExtensionsError::UnsupportedExtrinsicVersion);
        };
        Ok(TransactionExtensionCursor::new(count))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the call `call_name` of the pallet `pallet_name`, if both exist.
    pub fn call_by_name(
        self,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<PalletCallRef<'metadata>>, QueryError> {
        let types = self.type_tables()?;
        self.directory()?.call_by_name(&types, pallet_name, call_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the outer call type when the pallet `pallet_name` has the call `call_name`.
    pub fn call_type(
        self,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<TypeId>, QueryError> {
        let types = self.type_tables()?;
        let found = self.directory()?.has_call(&types, pallet_name, call_name)?;
        if found { Ok(Some(self.opened.call_ty)) } else { Ok(None) }
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding the call `call_name` of the pallet `pallet_name` needs.
    pub fn call_encoding(
        self,
        pallet_name: &[u8],
        call_name: &[u8],
    ) -> Result<Option<CallEncoding>, QueryError> {
        let types = self.type_tables()?;
        self.directory()?.call_encoding(&types, pallet_name, call_name)
    }

    // laws: unverified -- computes byte offset inside slice via slice::as_ptr
    /// Returns what encoding the call `found` needs.
    pub fn call_encoding_at(self, found: &PalletCallRef<'_>) -> Result<CallEncoding, QueryError> {
        CallEncoding::locate(self.bytes, found)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Reads the field at `offset` and returns its type, advancing `offset` past it.
    pub fn next_field_type(self, offset: &mut usize) -> Result<TypeId, QueryError> {
        let input = self.starting_at(*offset)?;
        let (found, rest) =
            field::decode_cursor(input, self.type_count()).map_err(decode::unreadable)?;
        *offset = wire::consumed(self.bytes, rest);
        Ok(found.ty)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Reads the parameter at `offset` and returns its type, advancing `offset` past it.
    pub fn next_parameter_type(self, offset: &mut usize) -> Result<TypeId, QueryError> {
        let input = self.starting_at(*offset)?;
        let (param, rest) =
            MethodParam::decode(input, self.type_count()).map_err(decode::undecodable)?;
        *offset = wire::consumed(self.bytes, rest);
        Ok(param.ty)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Reads the type id at `offset`, advancing `offset` past it.
    pub fn next_type_id(self, offset: &mut usize) -> Result<TypeId, QueryError> {
        let input = self.starting_at(*offset)?;
        let (ty, rest) = wire::type_id(input, self.type_count()).map_err(decode::unreadable)?;
        *offset = wire::consumed(self.bytes, rest);
        Ok(ty)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the value type of the storage entry `entry_name` of the pallet `pallet_name`.
    pub fn storage_value_type(
        self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<TypeId, ItemError> {
        let found = self.storage_entry_by_name(pallet_name, entry_name).map_err(decode::item)?;
        let Some(found) = found else { return Err(ItemError::UnknownStorageEntry) };
        Ok(found.entry.ty.value_ty())
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding a key of the storage entry `entry_name` needs.
    pub fn storage_key_encoding(
        self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Option<StorageKeyEncoding>, QueryError> {
        let found = self.storage_entry_encoding(pallet_name, entry_name)?;
        Ok(found.map(|selected| selected.key))
    }

    /// Returns the zero-contains bit set bytes of `source`, or `None` when `source` owns no row.
    pub(crate) fn zero_contains_bits(
        self,
        source: TypeId,
    ) -> Result<Option<&'metadata [u8]>, QueryError> {
        let types = self.type_tables()?;
        self.reachability()?.zero_contains_bits(&types, source)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the `index`-th transaction extension of a signed v4 extrinsic directly, or `None`
    /// when `index` is out of range.
    pub fn extension_at(
        self,
        index: u32,
    ) -> Result<Option<TransactionExtension<'metadata>>, QueryError> {
        let Some(&entry) = self.extension_offsets().get(cast::widen_u32_to_usize(index)) else {
            return Ok(None);
        };
        let offset = cast::widen_u32_to_usize(u32::from_le_bytes(entry));
        let input = self.starting_at(offset)?;
        let (extension, _) =
            TransactionExtension::decode(input, self.type_count()).map_err(decode::undecodable)?;
        Ok(Some(extension))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding a key and decoding a value of the storage entry `entry_name` need.
    pub fn storage_entry_encoding(
        self,
        pallet_name: &[u8],
        entry_name: &[u8],
    ) -> Result<Option<StorageEntryEncoding>, QueryError> {
        let Some(found) = self.storage_entry_by_name(pallet_name, entry_name)? else {
            return Ok(None);
        };
        Ok(Some(StorageEntryEncoding::locate(self.bytes, &found)?))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the type of the constant `constant_name` of the pallet `pallet_name`.
    pub fn constant_type(
        self,
        pallet_name: &[u8],
        constant_name: &[u8],
    ) -> Result<Option<TypeId>, QueryError> {
        let found = self.constant_by_names(pallet_name, constant_name)?;
        Ok(found.map(|constant| constant.ty))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the constant `constant_name` of the pallet `pallet_name`, if both exist.
    pub fn constant_by_names(
        self,
        pallet_name: &[u8],
        constant_name: &[u8],
    ) -> Result<Option<Constant<'metadata>>, QueryError> {
        self.directory()?.constant_by_names(pallet_name, constant_name)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the value and type of the constant `constant_name` of the pallet `pallet_name`.
    pub fn constant_value(
        self,
        pallet_name: &[u8],
        constant_name: &[u8],
    ) -> Result<PalletConstantMetadata<'metadata>, ItemError> {
        let found = self.constant_by_names(pallet_name, constant_name).map_err(decode::item)?;
        let Some(constant) = found else { return Err(ItemError::UnknownConstant) };
        Ok(PalletConstantMetadata { type_id: constant.ty, encoded: constant.value })
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the error type of the pallet `pallet_name`, if it has one.
    pub fn pallet_error_type(self, pallet_name: &[u8]) -> Result<Option<TypeId>, QueryError> {
        self.directory()?.pallet_enum_type_by_name(pallet_name, PalletEnum::Error)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the event type of the pallet `pallet_name`, if it has one.
    pub fn pallet_event_type(self, pallet_name: &[u8]) -> Result<Option<TypeId>, QueryError> {
        self.directory()?.pallet_enum_type_by_name(pallet_name, PalletEnum::Event)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the name of the variant at `variant_index` of the enum `type_id`.
    pub fn variant_name(
        self,
        type_id: TypeId,
        variant_index: u8,
    ) -> Result<&'metadata [u8], VariantError> {
        let types = self.type_tables().map_err(|_err| VariantError::Malformed)?;
        let variants = types.variants(type_id)?;
        let found = variants.name_by_index(variant_index).map_err(variant_unreadable)?;
        found.ok_or(VariantError::VariantNotFound)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the index of the variant `variant_name` of the enum `type_id`, if it has one.
    pub fn variant_index(
        self,
        type_id: TypeId,
        variant_name: &[u8],
    ) -> Result<Option<u8>, VariantError> {
        let types = self.type_tables().map_err(|_err| VariantError::Malformed)?;
        let variants = types.variants(type_id)?;
        variants.index_by_name(variant_name).map_err(variant_unreadable)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the variant `variant_name` of the enum `type_id`, if it has one.
    pub fn variant_by_name(
        self,
        type_id: TypeId,
        variant_name: &[u8],
    ) -> Result<Option<Variant<'metadata>>, VariantError> {
        let types = self.type_tables().map_err(|_err| VariantError::Malformed)?;
        let variants = types.variants(type_id)?;
        variants.by_name(variant_name).map_err(variant_unreadable)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the name of the pallet at `pallet_index`, if there is one, reading only the pallet
    /// directory table.
    pub fn pallet_name(self, pallet_index: u8) -> Result<Option<&'metadata [u8]>, QueryError> {
        let pallets_offset = pallets_start(&self.opened.counts)?;
        let (pallets, _) = table_slice::<{ table::DIRECTORY_PALLET_BYTES }>(
            self.tables,
            pallets_offset,
            self.opened.counts.pallets,
        )?;
        for &record in pallets {
            let pallet = DirectoryPallet::from_wire(&record);
            if pallet.index == pallet_index {
                let name_input =
                    self.starting_at(cast::widen_u32_to_usize(pallet.name.byte_offset))?;
                let (name, _) = wire::bytes(name_input).map_err(decode::unreadable)?;
                return Ok(Some(wire::utf8_bytes(name).map_err(decode::unreadable)?));
            }
        }
        Ok(None)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the pallet at `position` of the declaration order, or `None` past the last.
    pub fn pallet_at(self, position: usize) -> Result<Option<Pallet<'metadata>>, QueryError> {
        self.directory()?.pallet_at(position)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the runtime APIs, the outer enum types and the custom values.
    pub fn runtime_items(self) -> Result<RuntimeItems<'metadata>, QueryError> {
        let input = self.starting_at(self.opened.runtime_apis_offset)?;
        let scope = Scope { version: self.version(), type_count: self.type_count() };
        api::decode_runtime_items(input, scope).map_err(decode::undecodable)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the method `method_name` of the runtime API `api_name`, if both exist.
    pub fn runtime_api_method_by_name(
        self,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<Option<RuntimeApiMethod<'metadata>>, QueryError> {
        let input = self.starting_at(self.opened.runtime_apis_offset)?;
        let scope = Scope { version: self.version(), type_count: self.type_count() };
        let found = RuntimeApi::by_name(input, scope, api_name).map_err(decode::undecodable)?;
        let Some(runtime_api) = found else { return Ok(None) };
        runtime_api.method_by_name(method_name).map_err(decode::undecodable)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns the result type of the method `method_name` of the runtime API `api_name`.
    pub fn api_result_type(self, api_name: &[u8], method_name: &[u8]) -> Result<TypeId, ItemError> {
        let input = self.starting_at(self.opened.runtime_apis_offset).map_err(decode::item)?;
        let scope = Scope { version: self.version(), type_count: self.type_count() };
        let found = RuntimeApi::output_type_by_name(input, scope, api_name, method_name)
            .map_err(decode::undecodable)
            .map_err(decode::item)?;
        found.ok_or(ItemError::UnknownApiMethod)
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns the result type of the view function `function_name` of the pallet
    /// `pallet_name`.
    pub fn view_function_result_type(
        self,
        pallet_name: &[u8],
        function_name: &[u8],
    ) -> Result<TypeId, ItemError> {
        let found = self
            .directory()
            .map_err(decode::item)?
            .view_function_by_names(pallet_name, function_name)
            .map_err(decode::item)?;
        let Some(function) = found else { return Err(ItemError::UnknownViewFunction) };
        Ok(function.output_ty)
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns where the parameters of the method `method_name` of the runtime API `api_name`
    /// are, if both exist.
    pub fn runtime_api_params(
        self,
        api_name: &[u8],
        method_name: &[u8],
    ) -> Result<Option<ParameterTypeSequenceRef>, QueryError> {
        let Some(method) = self.runtime_api_method_by_name(api_name, method_name)? else {
            return Ok(None);
        };
        Ok(Some(ParameterTypeSequenceRef::locate(self.bytes, &method.params)?))
    }

    // laws: unverified -- indexes slice subrange via core::slice::get
    /// Returns what encoding a query of the view function `function_name` of the pallet
    /// `pallet_name` needs, if both exist.
    pub fn view_function_encoding(
        self,
        pallet_name: &[u8],
        function_name: &[u8],
    ) -> Result<Option<ViewFunctionEncoding>, QueryError> {
        let found = self.directory()?.view_function_by_names(pallet_name, function_name)?;
        let Some(function) = found else { return Ok(None) };
        Ok(Some(ViewFunctionEncoding::locate(self.bytes, &function)?))
    }

    // laws: unverified -- splits byte slice via core::slice::split_at_checked
    /// Returns the bytes `reference` locates.
    pub fn byte_slice(self, reference: ByteSliceRef) -> Result<&'metadata [u8], QueryError> {
        reference.slice_of(self.bytes)
    }

    // laws: unverified -- computes byte offset inside slice via slice::as_ptr
    /// Returns where `source` is in the metadata.
    pub fn byte_slice_ref(self, source: &[u8]) -> Result<ByteSliceRef, QueryError> {
        ByteSliceRef::locate(self.bytes, source)
    }

    /// Returns the type tables sliced from the workspace.
    pub(crate) fn type_tables(self) -> Result<TypeTables<'metadata>, QueryError> {
        let counts = &self.opened.counts;
        let (type_offsets, after_offsets) =
            table_slice::<{ table::TYPE_OFFSET_BYTES }>(self.tables, 0, counts.type_count)?;
        let shared = census::shared_words(counts).map_err(decode::undecodable)?;
        let summaries_start = advance(after_offsets, shared, table::WORD_BYTES)?;
        let (summaries, after_summaries) = table_slice::<{ table::TYPE_SUMMARY_BYTES }>(
            self.tables,
            summaries_start,
            counts.type_count,
        )?;
        let (children, after_children) = table_slice::<{ table::TYPE_CHILD_BYTES }>(
            self.tables,
            after_summaries,
            counts.type_children,
        )?;
        let (variant_records, after_variants) = table_slice::<{ variant::VARIANT_RECORD_BYTES }>(
            self.tables,
            after_children,
            counts.variants,
        )?;
        let after_extensions =
            advance(after_variants, counts.extensions, table::EXTENSION_OFFSET_BYTES)?;
        let after_pallets =
            advance(after_extensions, counts.pallets, table::DIRECTORY_PALLET_BYTES)?;
        let after_storage = advance(after_pallets, counts.storage, table::NAME_OFFSET_BYTES)?;
        let (variant_children, _) = table_slice::<{ registry::TYPE_ID_BYTES }>(
            self.tables,
            after_storage,
            counts.variant_children,
        )?;
        Ok(TypeTables {
            bytes: self.bytes,
            type_count: self.type_count(),
            type_offsets,
            summaries,
            children,
            variant_records,
            variant_children,
        })
    }

    /// Returns the pallet directory sliced from the workspace.
    pub(crate) fn directory(self) -> Result<Directory<'metadata>, QueryError> {
        let counts = &self.opened.counts;
        let pallets_offset = pallets_start(counts)?;
        let (pallets, after_pallets) = table_slice::<{ table::DIRECTORY_PALLET_BYTES }>(
            self.tables,
            pallets_offset,
            counts.pallets,
        )?;
        let (storage, _) = table_slice::<{ table::NAME_OFFSET_BYTES }>(
            self.tables,
            after_pallets,
            counts.storage,
        )?;
        let scope = Scope { version: self.version(), type_count: self.type_count() };
        Ok(Directory::new(self.bytes, scope, pallets, storage))
    }

    /// Returns the offset of each active transaction extension.
    pub(crate) fn extension_offsets(self) -> &'metadata [[u8; table::EXTENSION_OFFSET_BYTES]] {
        let counts = &self.opened.counts;
        let Ok(start) = extension_offsets_start(counts) else { return &[] };
        let Ok((all, _)) =
            table_slice::<{ table::EXTENSION_OFFSET_BYTES }>(self.tables, start, counts.extensions)
        else {
            return &[];
        };
        let declared = self.extension_count().map(cast::widen_u32_to_usize).unwrap_or(0);
        let active = all.len().min(declared);
        all.get(..active).unwrap_or(&[])
    }

    /// Returns the zero-reachability and dense extrinsic-type tables sliced from the workspace.
    pub(crate) fn reachability(self) -> Result<Reachability<'metadata>, QueryError> {
        let counts = &self.opened.counts;
        let dense_start = advance(0, counts.type_count, table::TYPE_OFFSET_BYTES)?;
        let (dense, _) =
            table_slice::<{ table::WORD_BYTES }>(self.tables, dense_start, counts.type_count)?;
        let pallets_offset = pallets_start(counts)?;
        let after_pallets = advance(pallets_offset, counts.pallets, table::DIRECTORY_PALLET_BYTES)?;
        let after_storage = advance(after_pallets, counts.storage, table::NAME_OFFSET_BYTES)?;
        let zero_start = advance(after_storage, counts.variant_children, registry::TYPE_ID_BYTES)?;
        let zero_bytes = counts
            .zero_rows
            .checked_mul(census::zero_row_bytes(counts.type_count))
            .ok_or(QueryError::Malformed)?;
        let zero_end = zero_start.checked_add(zero_bytes).ok_or(QueryError::Malformed)?;
        let zero_reachability =
            self.tables.get(zero_start..zero_end).ok_or(QueryError::Malformed)?;
        Ok(Reachability::new(zero_reachability, dense))
    }

    /// Returns the byte offset of the `summaries` table in the aligned workspace.
    fn summaries_start(self) -> Result<usize, QueryError> {
        let counts = &self.opened.counts;
        let after_offsets = advance(0, counts.type_count, table::TYPE_OFFSET_BYTES)?;
        let shared = census::shared_words(counts).map_err(decode::undecodable)?;
        advance(after_offsets, shared, table::WORD_BYTES)
    }

    /// Returns the raw workspace record of the indexed child at `index`.
    fn cursor_child_wire(self, index: usize) -> Result<[u8; table::TYPE_CHILD_BYTES], ViewError> {
        let counts = &self.opened.counts;
        if index >= counts.type_children {
            return Err(ViewError::Malformed);
        }
        let start = self.summaries_start().map_err(|_err| ViewError::Malformed)?;
        let children_start = advance(start, counts.type_count, table::TYPE_SUMMARY_BYTES)
            .map_err(|_err| ViewError::Malformed)?;
        let (children, _) = table_slice::<{ table::TYPE_CHILD_BYTES }>(
            self.tables,
            children_start,
            counts.type_children,
        )
        .map_err(|_err| ViewError::Malformed)?;
        children.get(index).copied().ok_or(ViewError::Malformed)
    }

    /// Returns the metadata from `offset` on.
    fn starting_at(self, offset: usize) -> Result<&'metadata [u8], QueryError> {
        self.bytes.get(offset..).ok_or(QueryError::Malformed)
    }
}

/// Returns the byte offset of the `extension_offsets` table in the aligned workspace.
fn extension_offsets_start(counts: &WorkspaceCounts) -> Result<usize, QueryError> {
    let shared = census::shared_words(counts).map_err(decode::undecodable)?;
    let offset = advance(0, counts.type_count, table::TYPE_OFFSET_BYTES)?;
    let offset = advance(offset, shared, table::WORD_BYTES)?;
    let offset = advance(offset, counts.type_count, table::TYPE_SUMMARY_BYTES)?;
    let offset = advance(offset, counts.type_children, table::TYPE_CHILD_BYTES)?;
    advance(offset, counts.variants, variant::VARIANT_RECORD_BYTES)
}

/// Returns the byte offset of the `pallets` table in the aligned workspace.
fn pallets_start(counts: &WorkspaceCounts) -> Result<usize, QueryError> {
    let offset = extension_offsets_start(counts)?;
    advance(offset, counts.extensions, table::EXTENSION_OFFSET_BYTES)
}

/// Advances a table byte offset by `count * width`.
fn advance(offset: usize, count: usize, width: usize) -> Result<usize, QueryError> {
    let bytes = count.checked_mul(width).ok_or(QueryError::Malformed)?;
    offset.checked_add(bytes).ok_or(QueryError::Malformed)
}

/// Slices `count` records of `N` bytes starting at `offset` in `tables`, returning the slice and
/// the byte offset after it.
fn table_slice<const N: usize>(
    tables: &[u8],
    offset: usize,
    count: usize,
) -> Result<(&[[u8; N]], usize), QueryError> {
    let end = advance(offset, count, N)?;
    let raw = tables.get(offset..end).ok_or(QueryError::Malformed)?;
    Ok((raw.as_chunks().0, end))
}

/// Returns the wire byte of `version`.
const fn version_byte(version: Version) -> u8 {
    match version {
        Version::V15 => 15,
        Version::V16 => 16,
    }
}

/// Maps a failed count to its open error.
const fn counted(failure: SizeError) -> OpenError {
    match failure {
        SizeError::InvalidHeader(header) => OpenError::InvalidHeader(header),
        SizeError::MalformedMetadata(decode) => OpenError::MalformedMetadata(decode),
    }
}

/// Maps a rejected analysis to malformed metadata.
const fn opened(_: ViewError) -> OpenError {
    OpenError::MalformedMetadata(DecodeError::Malformed)
}

/// Maps a failed summary lookup to a failed size lookup.
const fn size_looked_up(failure: QueryError) -> FixedSizeError {
    match failure {
        QueryError::UnknownType => FixedSizeError::UnknownType,
        QueryError::Malformed => FixedSizeError::Malformed,
    }
}

/// Maps a malformed view to a failed variant lookup.
const fn variant_unreadable(_: ViewError) -> VariantError {
    VariantError::Malformed
}
