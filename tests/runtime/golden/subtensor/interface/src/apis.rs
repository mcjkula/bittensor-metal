//! Runtime API input encoders and result decoders.

/// Runtime API `Core`.
pub mod core {
    /// `Core::version`.
    pub struct Version;

    impl Version {
        /// Runtime API trait name.
        pub const API: &str = "Core";

        /// Runtime API method name.
        pub const METHOD: &str = "version";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::RuntimeVersion<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_156)
        }
    }

    /// `Core::execute_block`.
    pub struct ExecuteBlock;

    impl ExecuteBlock {
        /// Runtime API trait name.
        pub const API: &str = "Core";

        /// Runtime API method name.
        pub const METHOD: &str = "execute_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            block: crate::types::SpRuntimeBlock<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_446(
                    &block,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            block: crate::types::SpRuntimeBlock<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_446(
                    &block,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
        }
    }

    /// `Core::initialize_block`.
    pub struct InitializeBlock;

    impl InitializeBlock {
        /// Runtime API trait name.
        pub const API: &str = "Core";

        /// Runtime API method name.
        pub const METHOD: &str = "initialize_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            header: crate::types::SpRuntimeHeader<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_447(
                    &header,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            header: crate::types::SpRuntimeHeader<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_447(
                    &header,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::ExtrinsicInclusionMode, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_738)
        }
    }
}

/// Runtime API `Metadata`.
pub mod metadata {
    /// `Metadata::metadata`.
    pub struct Metadata;

    impl Metadata {
        /// Runtime API trait name.
        pub const API: &str = "Metadata";

        /// Runtime API method name.
        pub const METHOD: &str = "metadata";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::OpaqueMetadata<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_739)
        }
    }

    /// `Metadata::metadata_at_version`.
    pub struct MetadataAtVersion;

    impl MetadataAtVersion {
        /// Runtime API trait name.
        pub const API: &str = "Metadata";

        /// Runtime API method name.
        pub const METHOD: &str = "metadata_at_version";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(version: u32) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_4(
                    &version,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            version: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_4(
                    &version,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::OpaqueMetadata<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_740)
        }
    }

    /// `Metadata::metadata_versions`.
    pub struct MetadataVersions;

    impl MetadataVersions {
        /// Runtime API trait name.
        pub const API: &str = "Metadata";

        /// Runtime API method name.
        pub const METHOD: &str = "metadata_versions";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::cursor::Cursor<'a, u32>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_741)
        }
    }
}

/// Runtime API `BlockBuilder`.
pub mod block_builder {
    /// `BlockBuilder::apply_extrinsic`.
    pub struct ApplyExtrinsic;

    impl ApplyExtrinsic {
        /// Runtime API trait name.
        pub const API: &str = "BlockBuilder";

        /// Runtime API method name.
        pub const METHOD: &str = "apply_extrinsic";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            extrinsic: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_448(
                    &extrinsic,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            extrinsic: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_448(
                    &extrinsic,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<Result<(), crate::types::DispatchError>, crate::types::TransactionValidityError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_742)
        }
    }

    /// `BlockBuilder::finalize_block`.
    pub struct FinalizeBlock;

    impl FinalizeBlock {
        /// Runtime API trait name.
        pub const API: &str = "BlockBuilder";

        /// Runtime API method name.
        pub const METHOD: &str = "finalize_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::SpRuntimeHeaderView<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_447)
        }
    }

    /// `BlockBuilder::inherent_extrinsics`.
    pub struct InherentExtrinsics;

    impl InherentExtrinsics {
        /// Runtime API trait name.
        pub const API: &str = "BlockBuilder";

        /// Runtime API method name.
        pub const METHOD: &str = "inherent_extrinsics";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            inherent: crate::types::InherentData<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_746(
                    &inherent,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            inherent: crate::types::InherentData<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_746(
                    &inherent,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::FpSelfContainedUncheckedExtrinsic<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_470)
        }
    }

    /// `BlockBuilder::check_inherents`.
    pub struct CheckInherents;

    impl CheckInherents {
        /// Runtime API trait name.
        pub const API: &str = "BlockBuilder";

        /// Runtime API method name.
        pub const METHOD: &str = "check_inherents";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            block: crate::types::SpRuntimeBlock<'_>,
            data: crate::types::InherentData<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_446(
                    &block,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_746(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            block: crate::types::SpRuntimeBlock<'_>,
            data: crate::types::InherentData<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_446(
                    &block,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_746(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::CheckInherentsResult<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_750)
        }
    }
}

/// Runtime API `GenesisBuilder`.
pub mod genesis_builder {
    /// `GenesisBuilder::build_state`.
    pub struct BuildState;

    impl BuildState {
        /// Runtime API trait name.
        pub const API: &str = "GenesisBuilder";

        /// Runtime API method name.
        pub const METHOD: &str = "build_state";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(json: &[u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_15(
                    &json,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            json: &[u8],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_15(
                    &json,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Result<(), &'a str>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_751)
        }
    }

    /// `GenesisBuilder::get_preset`.
    pub struct GetPreset;

    impl GetPreset {
        /// Runtime API trait name.
        pub const API: &str = "GenesisBuilder";

        /// Runtime API method name.
        pub const METHOD: &str = "get_preset";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(id: Option<&str>) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_752(
                    &id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            id: Option<&str>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_752(
                    &id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<&'a [u8]>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_516)
        }
    }

    /// `GenesisBuilder::preset_names`.
    pub struct PresetNames;

    impl PresetNames {
        /// Runtime API trait name.
        pub const API: &str = "GenesisBuilder";

        /// Runtime API method name.
        pub const METHOD: &str = "preset_names";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::cursor::Cursor<'a, &'a str>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_753)
        }
    }
}

/// Runtime API `TaggedTransactionQueue`.
pub mod tagged_transaction_queue {
    /// `TaggedTransactionQueue::validate_transaction`.
    pub struct ValidateTransaction;

    impl ValidateTransaction {
        /// Runtime API trait name.
        pub const API: &str = "TaggedTransactionQueue";

        /// Runtime API method name.
        pub const METHOD: &str = "validate_transaction";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            source: crate::types::TransactionSource,
            tx: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            block_hash: crate::types::H256,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_754(
                    &source,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_448(
                    &tx,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_14(
                    &block_hash,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            source: crate::types::TransactionSource,
            tx: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            block_hash: crate::types::H256,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_754(
                    &source,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_448(
                    &tx,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_14(
                    &block_hash,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Result<crate::types::ValidTransaction<'a>, crate::types::TransactionValidityError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_755)
        }
    }
}

/// Runtime API `OffchainWorkerApi`.
pub mod offchain_worker_api {
    /// `OffchainWorkerApi::offchain_worker`.
    pub struct OffchainWorker;

    impl OffchainWorker {
        /// Runtime API trait name.
        pub const API: &str = "OffchainWorkerApi";

        /// Runtime API method name.
        pub const METHOD: &str = "offchain_worker";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            header: crate::types::SpRuntimeHeader<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_447(
                    &header,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            header: crate::types::SpRuntimeHeader<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_447(
                    &header,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
        }
    }
}

/// Runtime API `AuraApi`.
pub mod aura_api {
    /// `AuraApi::slot_duration`.
    pub struct SlotDuration;

    impl SlotDuration {
        /// Runtime API trait name.
        pub const API: &str = "AuraApi";

        /// Runtime API method name.
        pub const METHOD: &str = "slot_duration";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::SlotDuration, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_757)
        }
    }

    /// `AuraApi::authorities`.
    pub struct Authorities;

    impl Authorities {
        /// Runtime API trait name.
        pub const API: &str = "AuraApi";

        /// Runtime API method name.
        pub const METHOD: &str = "authorities";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::AppSr25519Public>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_758)
        }
    }
}

/// Runtime API `PqConsensusApi`.
pub mod pq_consensus_api {
    /// `PqConsensusApi::pq_aura_from_slot`.
    pub struct PqAuraFromSlot;

    impl PqAuraFromSlot {
        /// Runtime API trait name.
        pub const API: &str = "PqConsensusApi";

        /// Runtime API method name.
        pub const METHOD: &str = "pq_aura_from_slot";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::Slot>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_642)
        }
    }

    /// `PqConsensusApi::pending_aura_authorities`.
    pub struct PendingAuraAuthorities;

    impl PendingAuraAuthorities {
        /// Runtime API trait name.
        pub const API: &str = "PqConsensusApi";

        /// Runtime API method name.
        pub const METHOD: &str = "pending_aura_authorities";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Option<(crate::types::Slot, crate::cursor::Cursor<'a, &'a [u8]>)>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_760)
        }
    }

    /// `PqConsensusApi::aura_authorities`.
    pub struct AuraAuthorities;

    impl AuraAuthorities {
        /// Runtime API trait name.
        pub const API: &str = "PqConsensusApi";

        /// Runtime API method name.
        pub const METHOD: &str = "aura_authorities";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::cursor::Cursor<'a, &'a [u8]>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_148)
        }
    }
}

/// Runtime API `PqGrandpaConsensusApi`.
pub mod pq_grandpa_consensus_api {
    /// `PqGrandpaConsensusApi::pq_aura_from_slot`.
    pub struct PqAuraFromSlot;

    impl PqAuraFromSlot {
        /// Runtime API trait name.
        pub const API: &str = "PqGrandpaConsensusApi";

        /// Runtime API method name.
        pub const METHOD: &str = "pq_aura_from_slot";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<Option<u64>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_202)
        }
    }

    /// `PqGrandpaConsensusApi::pq_grandpa_from_set_id`.
    pub struct PqGrandpaFromSetId;

    impl PqGrandpaFromSetId {
        /// Runtime API trait name.
        pub const API: &str = "PqGrandpaConsensusApi";

        /// Runtime API method name.
        pub const METHOD: &str = "pq_grandpa_from_set_id";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<Option<u64>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_202)
        }
    }

    /// `PqGrandpaConsensusApi::pq_grandpa_authorities`.
    pub struct PqGrandpaAuthorities;

    impl PqGrandpaAuthorities {
        /// Runtime API trait name.
        pub const API: &str = "PqGrandpaConsensusApi";

        /// Runtime API method name.
        pub const METHOD: &str = "pq_grandpa_authorities";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, u64)>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_34)
        }
    }
}

/// Runtime API `SessionKeys`.
pub mod session_keys {
    /// `SessionKeys::generate_session_keys`.
    pub struct GenerateSessionKeys;

    impl GenerateSessionKeys {
        /// Runtime API trait name.
        pub const API: &str = "SessionKeys";

        /// Runtime API method name.
        pub const METHOD: &str = "generate_session_keys";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(seed: Option<&[u8]>) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_516(
                    &seed,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            seed: Option<&[u8]>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_516(
                    &seed,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(encoded: &'a [u8]) -> Result<&'a [u8], crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_15)
        }
    }

    /// `SessionKeys::decode_session_keys`.
    pub struct DecodeSessionKeys;

    impl DecodeSessionKeys {
        /// Runtime API trait name.
        pub const API: &str = "SessionKeys";

        /// Runtime API method name.
        pub const METHOD: &str = "decode_session_keys";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(encoded: &[u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_15(
                    &encoded,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            encoded: &[u8],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_15(
                    &encoded,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Option<crate::cursor::Cursor<'a, (&'a [u8], crate::types::KeyTypeId)>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_762)
        }
    }
}

/// Runtime API `GrandpaApi`.
pub mod grandpa_api {
    /// `GrandpaApi::grandpa_authorities`.
    pub struct GrandpaAuthorities;

    impl GrandpaAuthorities {
        /// Runtime API trait name.
        pub const API: &str = "GrandpaApi";

        /// Runtime API method name.
        pub const METHOD: &str = "grandpa_authorities";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, (crate::types::SpConsensusGrandpaPublic, u64)>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_349)
        }
    }

    /// `GrandpaApi::submit_report_equivocation_unsigned_extrinsic`.
    pub struct SubmitReportEquivocationUnsignedExtrinsic;

    impl SubmitReportEquivocationUnsignedExtrinsic {
        /// Runtime API trait name.
        pub const API: &str = "GrandpaApi";

        /// Runtime API method name.
        pub const METHOD: &str = "submit_report_equivocation_unsigned_extrinsic";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            equivocation_proof: crate::types::SpConsensusGrandpaEquivocationProof<'_>,
            key_owner_proof: crate::types::OpaqueValue<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_165(
                    &equivocation_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_766(
                    &key_owner_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            equivocation_proof: crate::types::SpConsensusGrandpaEquivocationProof<'_>,
            key_owner_proof: crate::types::OpaqueValue<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_165(
                    &equivocation_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_766(
                    &key_owner_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<Option<()>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_767)
        }
    }

    /// `GrandpaApi::generate_key_ownership_proof`.
    pub struct GenerateKeyOwnershipProof;

    impl GenerateKeyOwnershipProof {
        /// Runtime API trait name.
        pub const API: &str = "GrandpaApi";

        /// Runtime API method name.
        pub const METHOD: &str = "generate_key_ownership_proof";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            set_id: u64,
            authority_id: crate::types::PqAuthorityId<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_7(
                    &set_id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_36(
                    &authority_id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            set_id: u64,
            authority_id: crate::types::PqAuthorityId<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_7(
                    &set_id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_36(
                    &authority_id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::OpaqueValue<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_768)
        }
    }

    /// `GrandpaApi::current_set_id`.
    pub struct CurrentSetId;

    impl CurrentSetId {
        /// Runtime API trait name.
        pub const API: &str = "GrandpaApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_set_id";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
        }
    }
}

/// Runtime API `AccountNonceApi`.
pub mod account_nonce_api {
    /// `AccountNonceApi::account_nonce`.
    pub struct AccountNonce;

    impl AccountNonce {
        /// Runtime API trait name.
        pub const API: &str = "AccountNonceApi";

        /// Runtime API method name.
        pub const METHOD: &str = "account_nonce";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            account: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            account: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<u32, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_4)
        }
    }
}

/// Runtime API `TransactionPaymentApi`.
pub mod transaction_payment_api {
    /// `TransactionPaymentApi::query_info`.
    pub struct QueryInfo;

    impl QueryInfo {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            len: u32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            len: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::RuntimeDispatchInfo, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_769)
        }
    }

    /// `TransactionPaymentApi::query_fee_details`.
    pub struct QueryFeeDetails;

    impl QueryFeeDetails {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_fee_details";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            len: u32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            len: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::FeeDetails, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_770)
        }
    }

    /// `TransactionPaymentApi::query_weight_to_fee`.
    pub struct QueryWeightToFee;

    impl QueryWeightToFee {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_weight_to_fee";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(weight: crate::types::Weight) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_12(
                    &weight,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            weight: crate::types::Weight,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_12(
                    &weight,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `TransactionPaymentApi::query_length_to_fee`.
    pub struct QueryLengthToFee;

    impl QueryLengthToFee {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_length_to_fee";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(length: u32) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_4(
                    &length,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            length: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_4(
                    &length,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }
}

/// Runtime API `TransactionPaymentCallApi`.
pub mod transaction_payment_call_api {
    /// `TransactionPaymentCallApi::query_call_info`.
    pub struct QueryCallInfo;

    impl QueryCallInfo {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentCallApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_call_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            call: &crate::calls::RuntimeCall<'_>,
            len: u32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_162(
                    call,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            call: &crate::calls::RuntimeCall<'_>,
            len: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_162(
                    call,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::RuntimeDispatchInfo, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_769)
        }
    }

    /// `TransactionPaymentCallApi::query_call_fee_details`.
    pub struct QueryCallFeeDetails;

    impl QueryCallFeeDetails {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentCallApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_call_fee_details";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            call: &crate::calls::RuntimeCall<'_>,
            len: u32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_162(
                    call,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            call: &crate::calls::RuntimeCall<'_>,
            len: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_162(
                    call,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &len,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::FeeDetails, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_770)
        }
    }

    /// `TransactionPaymentCallApi::query_weight_to_fee`.
    pub struct QueryWeightToFee;

    impl QueryWeightToFee {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentCallApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_weight_to_fee";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(weight: crate::types::Weight) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_12(
                    &weight,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            weight: crate::types::Weight,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_12(
                    &weight,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `TransactionPaymentCallApi::query_length_to_fee`.
    pub struct QueryLengthToFee;

    impl QueryLengthToFee {
        /// Runtime API trait name.
        pub const API: &str = "TransactionPaymentCallApi";

        /// Runtime API method name.
        pub const METHOD: &str = "query_length_to_fee";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(length: u32) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_4(
                    &length,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            length: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_4(
                    &length,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }
}

/// Runtime API `EthereumRuntimeRPCApi`.
pub mod ethereum_runtime_rpc_api {
    /// `EthereumRuntimeRPCApi::chain_id`.
    pub struct ChainId;

    impl ChainId {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "chain_id";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
        }
    }

    /// `EthereumRuntimeRPCApi::account_basic`.
    pub struct AccountBasic;

    impl AccountBasic {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "account_basic";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(address: crate::types::H160) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_55(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            address: crate::types::H160,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_55(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::Basic, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_773)
        }
    }

    /// `EthereumRuntimeRPCApi::gas_price`.
    pub struct GasPrice;

    impl GasPrice {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "gas_price";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::U256, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_114)
        }
    }

    /// `EthereumRuntimeRPCApi::account_code_at`.
    pub struct AccountCodeAt;

    impl AccountCodeAt {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "account_code_at";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(address: crate::types::H160) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_55(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            address: crate::types::H160,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_55(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(encoded: &'a [u8]) -> Result<&'a [u8], crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_15)
        }
    }

    /// `EthereumRuntimeRPCApi::author`.
    pub struct Author;

    impl Author {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "author";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::H160, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_55)
        }
    }

    /// `EthereumRuntimeRPCApi::storage_at`.
    pub struct StorageAt;

    impl StorageAt {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "storage_at";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            address: crate::types::H160,
            index: crate::types::U256,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_55(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &index,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            address: crate::types::H160,
            index: crate::types::U256,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_55(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &index,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::H256, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_14)
        }
    }

    /// `EthereumRuntimeRPCApi::call`.
    pub struct Call;

    impl Call {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "call";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            from: crate::types::H160,
            to: crate::types::H160,
            data: &[u8],
            value: crate::types::U256,
            gas_limit: crate::types::U256,
            max_fee_per_gas: Option<crate::types::U256>,
            max_priority_fee_per_gas: Option<crate::types::U256>,
            nonce: Option<crate::types::U256>,
            estimate: bool,
            access_list: Option<&[(crate::types::H160, &[crate::types::H256])]>,
            authorization_list: Option<&[crate::types::AuthorizationListItem]>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_55(
                    &from,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_55(
                    &to,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_priority_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &nonce,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_10(
                    &estimate,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_774(
                    &access_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_775(
                    &authorization_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            from: crate::types::H160,
            to: crate::types::H160,
            data: &[u8],
            value: crate::types::U256,
            gas_limit: crate::types::U256,
            max_fee_per_gas: Option<crate::types::U256>,
            max_priority_fee_per_gas: Option<crate::types::U256>,
            nonce: Option<crate::types::U256>,
            estimate: bool,
            access_list: Option<&[(crate::types::H160, &[crate::types::H256])]>,
            authorization_list: Option<&[crate::types::AuthorizationListItem]>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_55(
                    &from,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_55(
                    &to,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_priority_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &nonce,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_10(
                    &estimate,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_774(
                    &access_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_775(
                    &authorization_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Result<crate::types::ExecutionInfoV2Bytes<'a>, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_776)
        }
    }

    /// `EthereumRuntimeRPCApi::create`.
    pub struct Create;

    impl Create {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "create";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            from: crate::types::H160,
            data: &[u8],
            value: crate::types::U256,
            gas_limit: crate::types::U256,
            max_fee_per_gas: Option<crate::types::U256>,
            max_priority_fee_per_gas: Option<crate::types::U256>,
            nonce: Option<crate::types::U256>,
            estimate: bool,
            access_list: Option<&[(crate::types::H160, &[crate::types::H256])]>,
            authorization_list: Option<&[crate::types::AuthorizationListItem]>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_55(
                    &from,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_priority_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &nonce,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_10(
                    &estimate,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_774(
                    &access_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_775(
                    &authorization_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            from: crate::types::H160,
            data: &[u8],
            value: crate::types::U256,
            gas_limit: crate::types::U256,
            max_fee_per_gas: Option<crate::types::U256>,
            max_priority_fee_per_gas: Option<crate::types::U256>,
            nonce: Option<crate::types::U256>,
            estimate: bool,
            access_list: Option<&[(crate::types::H160, &[crate::types::H256])]>,
            authorization_list: Option<&[crate::types::AuthorizationListItem]>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_55(
                    &from,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_114(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &max_priority_fee_per_gas,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_385(
                    &nonce,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_10(
                    &estimate,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_774(
                    &access_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_775(
                    &authorization_list,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Result<crate::types::ExecutionInfoV2H160<'a>, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_781)
        }
    }

    /// `EthereumRuntimeRPCApi::current_block`.
    pub struct CurrentBlock;

    impl CurrentBlock {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::EthereumBlock<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_783)
        }
    }

    /// `EthereumRuntimeRPCApi::current_receipts`.
    pub struct CurrentReceipts;

    impl CurrentReceipts {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_receipts";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Option<crate::cursor::Cursor<'a, crate::types::ReceiptV4<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_784)
        }
    }

    /// `EthereumRuntimeRPCApi::current_transaction_statuses`.
    pub struct CurrentTransactionStatuses;

    impl CurrentTransactionStatuses {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_transaction_statuses";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Option<crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_785)
        }
    }

    /// `EthereumRuntimeRPCApi::current_all`.
    pub struct CurrentAll;

    impl CurrentAll {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_all";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            (
                Option<crate::types::EthereumBlock<'a>>,
                Option<crate::cursor::Cursor<'a, crate::types::ReceiptV4<'a>>>,
                Option<crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>>,
            ),
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_786)
        }
    }

    /// `EthereumRuntimeRPCApi::extrinsic_filter`.
    pub struct ExtrinsicFilter;

    impl ExtrinsicFilter {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "extrinsic_filter";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            xts: &[crate::types::FpSelfContainedUncheckedExtrinsic<'_>],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_470(
                    &xts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            xts: &[crate::types::FpSelfContainedUncheckedExtrinsic<'_>],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_470(
                    &xts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::TransactionV3View<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_662)
        }
    }

    /// `EthereumRuntimeRPCApi::elasticity`.
    pub struct Elasticity;

    impl Elasticity {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "elasticity";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::Permill>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_787)
        }
    }

    /// `EthereumRuntimeRPCApi::gas_limit_multiplier_support`.
    pub struct GasLimitMultiplierSupport;

    impl GasLimitMultiplierSupport {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "gas_limit_multiplier_support";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
        }
    }

    /// `EthereumRuntimeRPCApi::pending_block`.
    pub struct PendingBlock;

    impl PendingBlock {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "pending_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            xts: &[crate::types::FpSelfContainedUncheckedExtrinsic<'_>],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_470(
                    &xts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            xts: &[crate::types::FpSelfContainedUncheckedExtrinsic<'_>],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_470(
                    &xts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            (
                Option<crate::types::EthereumBlock<'a>>,
                Option<crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>>,
            ),
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_788)
        }
    }

    /// `EthereumRuntimeRPCApi::initialize_pending_block`.
    pub struct InitializePendingBlock;

    impl InitializePendingBlock {
        /// Runtime API trait name.
        pub const API: &str = "EthereumRuntimeRPCApi";

        /// Runtime API method name.
        pub const METHOD: &str = "initialize_pending_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            header: crate::types::SpRuntimeHeader<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_447(
                    &header,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            header: crate::types::SpRuntimeHeader<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_447(
                    &header,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
        }
    }
}

/// Runtime API `ConvertTransactionRuntimeApi`.
pub mod convert_transaction_runtime_api {
    /// `ConvertTransactionRuntimeApi::convert_transaction`.
    pub struct ConvertTransaction;

    impl ConvertTransaction {
        /// Runtime API trait name.
        pub const API: &str = "ConvertTransactionRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "convert_transaction";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            transaction: crate::types::TransactionV3<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_370(
                    &transaction,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            transaction: crate::types::TransactionV3<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_370(
                    &transaction,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::FpSelfContainedUncheckedExtrinsic<'a>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_448)
        }
    }
}

/// Runtime API `ContractsApi`.
pub mod contracts_api {
    /// `ContractsApi::call`.
    pub struct Call;

    impl Call {
        /// Runtime API trait name.
        pub const API: &str = "ContractsApi";

        /// Runtime API method name.
        pub const METHOD: &str = "call";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            origin: crate::types::AccountId32,
            dest: crate::types::AccountId32,
            value: crate::types::TaoBalance,
            gas_limit: Option<crate::types::Weight>,
            storage_deposit_limit: Option<crate::types::TaoBalance>,
            input_data: &[u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &dest,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_152(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_119(
                    &storage_deposit_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &input_data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            origin: crate::types::AccountId32,
            dest: crate::types::AccountId32,
            value: crate::types::TaoBalance,
            gas_limit: Option<crate::types::Weight>,
            storage_deposit_limit: Option<crate::types::TaoBalance>,
            input_data: &[u8],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &dest,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_152(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_119(
                    &storage_deposit_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &input_data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::ContractResultExecReturnValue<'a>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_789)
        }
    }

    /// `ContractsApi::instantiate`.
    pub struct Instantiate;

    impl Instantiate {
        /// Runtime API trait name.
        pub const API: &str = "ContractsApi";

        /// Runtime API method name.
        pub const METHOD: &str = "instantiate";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            origin: crate::types::AccountId32,
            value: crate::types::TaoBalance,
            gas_limit: Option<crate::types::Weight>,
            storage_deposit_limit: Option<crate::types::TaoBalance>,
            code: crate::types::Code<'_>,
            data: &[u8],
            salt: &[u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_152(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_119(
                    &storage_deposit_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_796(
                    &code,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &salt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            origin: crate::types::AccountId32,
            value: crate::types::TaoBalance,
            gas_limit: Option<crate::types::Weight>,
            storage_deposit_limit: Option<crate::types::TaoBalance>,
            code: crate::types::Code<'_>,
            data: &[u8],
            salt: &[u8],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &value,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_152(
                    &gas_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_119(
                    &storage_deposit_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_796(
                    &code,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &data,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &salt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::ContractResultInstantiateReturnValue<'a>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_797)
        }
    }

    /// `ContractsApi::upload_code`.
    pub struct UploadCode;

    impl UploadCode {
        /// Runtime API trait name.
        pub const API: &str = "ContractsApi";

        /// Runtime API method name.
        pub const METHOD: &str = "upload_code";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            origin: crate::types::AccountId32,
            code: &[u8],
            storage_deposit_limit: Option<crate::types::TaoBalance>,
            determinism: crate::types::Determinism,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &code,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_119(
                    &storage_deposit_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_415(
                    &determinism,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            origin: crate::types::AccountId32,
            code: &[u8],
            storage_deposit_limit: Option<crate::types::TaoBalance>,
            determinism: crate::types::Determinism,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &code,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_119(
                    &storage_deposit_limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_415(
                    &determinism,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<crate::types::CodeUploadReturnValue, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_800)
        }
    }

    /// `ContractsApi::get_storage`.
    pub struct GetStorage;

    impl GetStorage {
        /// Runtime API trait name.
        pub const API: &str = "ContractsApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_storage";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            address: crate::types::AccountId32,
            key: &[u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            address: crate::types::AccountId32,
            key: &[u8],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &address,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_15(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Result<Option<&'a [u8]>, crate::types::ContractAccessError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_802)
        }
    }
}

/// Runtime API `DelegateInfoRuntimeApi`.
pub mod delegate_info_runtime_api {
    /// `DelegateInfoRuntimeApi::get_delegates`.
    pub struct GetDelegates;

    impl GetDelegates {
        /// Runtime API trait name.
        pub const API: &str = "DelegateInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_delegates";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::DelegateInfo<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_804)
        }
    }

    /// `DelegateInfoRuntimeApi::get_delegate`.
    pub struct GetDelegate;

    impl GetDelegate {
        /// Runtime API trait name.
        pub const API: &str = "DelegateInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_delegate";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            delegate_account: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &delegate_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            delegate_account: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &delegate_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::DelegateInfo<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_811)
        }
    }

    /// `DelegateInfoRuntimeApi::get_delegated`.
    pub struct GetDelegated;

    impl GetDelegated {
        /// Runtime API trait name.
        pub const API: &str = "DelegateInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_delegated";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            delegatee_account: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &delegatee_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            delegatee_account: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &delegatee_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<
                'a,
                (
                    crate::types::DelegateInfo<'a>,
                    (crate::types::NetUid, crate::types::AlphaBalance),
                ),
            >,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_812)
        }
    }
}

/// Runtime API `NeuronInfoRuntimeApi`.
pub mod neuron_info_runtime_api {
    /// `NeuronInfoRuntimeApi::get_neurons`.
    pub struct GetNeurons;

    impl GetNeurons {
        /// Runtime API trait name.
        pub const API: &str = "NeuronInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_neurons";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::NeuronInfo<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_816)
        }
    }

    /// `NeuronInfoRuntimeApi::get_neuron`.
    pub struct GetNeuron;

    impl GetNeuron {
        /// Runtime API trait name.
        pub const API: &str = "NeuronInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_neuron";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            uid: u16,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_43(
                    &uid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            uid: u16,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_43(
                    &uid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::NeuronInfo<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_820)
        }
    }

    /// `NeuronInfoRuntimeApi::get_neurons_lite`.
    pub struct GetNeuronsLite;

    impl GetNeuronsLite {
        /// Runtime API trait name.
        pub const API: &str = "NeuronInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_neurons_lite";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::NeuronInfoLite<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_821)
        }
    }

    /// `NeuronInfoRuntimeApi::get_neuron_lite`.
    pub struct GetNeuronLite;

    impl GetNeuronLite {
        /// Runtime API trait name.
        pub const API: &str = "NeuronInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_neuron_lite";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            uid: u16,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_43(
                    &uid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            uid: u16,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_43(
                    &uid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::NeuronInfoLite<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_823)
        }
    }
}

/// Runtime API `SubnetInfoRuntimeApi`.
pub mod subnet_info_runtime_api {
    /// `SubnetInfoRuntimeApi::get_subnet_info`.
    pub struct GetSubnetInfo;

    impl GetSubnetInfo {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::SubnetInfo<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_824)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnets_info`.
    pub struct GetSubnetsInfo;

    impl GetSubnetsInfo {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnets_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, Option<crate::types::SubnetInfo<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_828)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_info_v2`.
    pub struct GetSubnetInfoV2;

    impl GetSubnetInfoV2 {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_info_v2";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::SubnetInfov2<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_829)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnets_info_v2`.
    pub struct GetSubnetsInfoV2;

    impl GetSubnetsInfoV2 {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnets_info_v2";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, Option<crate::types::SubnetInfov2<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_831)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_hyperparams`.
    pub struct GetSubnetHyperparams;

    impl GetSubnetHyperparams {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_hyperparams";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::SubnetHyperparams>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_832)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_hyperparams_v2`.
    pub struct GetSubnetHyperparamsV2;

    impl GetSubnetHyperparamsV2 {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_hyperparams_v2";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::SubnetHyperparamsV2>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_834)
        }
    }

    /// `SubnetInfoRuntimeApi::get_all_dynamic_info`.
    pub struct GetAllDynamicInfo;

    impl GetAllDynamicInfo {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_all_dynamic_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, Option<crate::types::DynamicInfo<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_837)
        }
    }

    /// `SubnetInfoRuntimeApi::get_all_metagraphs`.
    pub struct GetAllMetagraphs;

    impl GetAllMetagraphs {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_all_metagraphs";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, Option<crate::types::Metagraph<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_843)
        }
    }

    /// `SubnetInfoRuntimeApi::get_metagraph`.
    pub struct GetMetagraph;

    impl GetMetagraph {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_metagraph";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::Metagraph<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_844)
        }
    }

    /// `SubnetInfoRuntimeApi::get_all_mechagraphs`.
    pub struct GetAllMechagraphs;

    impl GetAllMechagraphs {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_all_mechagraphs";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, Option<crate::types::Metagraph<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_843)
        }
    }

    /// `SubnetInfoRuntimeApi::get_mechagraph`.
    pub struct GetMechagraph;

    impl GetMechagraph {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_mechagraph";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::Metagraph<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_844)
        }
    }

    /// `SubnetInfoRuntimeApi::get_dynamic_info`.
    pub struct GetDynamicInfo;

    impl GetDynamicInfo {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_dynamic_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::DynamicInfo<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_838)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_state`.
    pub struct GetSubnetState;

    impl GetSubnetState {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_state";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::SubnetState<'a>>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_855)
        }
    }

    /// `SubnetInfoRuntimeApi::get_selective_metagraph`.
    pub struct GetSelectiveMetagraph;

    impl GetSelectiveMetagraph {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_selective_metagraph";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            metagraph_indexes: &[u16],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_186(
                    &metagraph_indexes,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            metagraph_indexes: &[u16],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_186(
                    &metagraph_indexes,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::SelectiveMetagraph<'a>>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_858)
        }
    }

    /// `SubnetInfoRuntimeApi::get_coldkey_auto_stake_hotkey`.
    pub struct GetColdkeyAutoStakeHotkey;

    impl GetColdkeyAutoStakeHotkey {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_coldkey_auto_stake_hotkey";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::AccountId32>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_81)
        }
    }

    /// `SubnetInfoRuntimeApi::get_selective_mechagraph`.
    pub struct GetSelectiveMechagraph;

    impl GetSelectiveMechagraph {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_selective_mechagraph";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            subid: crate::types::MechId,
            metagraph_indexes: &[u16],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &subid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_186(
                    &metagraph_indexes,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            subid: crate::types::MechId,
            metagraph_indexes: &[u16],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &subid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_186(
                    &metagraph_indexes,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::SelectiveMetagraph<'a>>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_858)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_to_prune`.
    pub struct GetSubnetToPrune;

    impl GetSubnetToPrune {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_to_prune";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::NetUid>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_194)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_account_id`.
    pub struct GetSubnetAccountId;

    impl GetSubnetAccountId {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_account_id";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::AccountId32>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_81)
        }
    }

    /// `SubnetInfoRuntimeApi::get_next_epoch_start_block`.
    pub struct GetNextEpochStartBlock;

    impl GetNextEpochStartBlock {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_next_epoch_start_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<Option<u64>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_202)
        }
    }

    /// `SubnetInfoRuntimeApi::get_block_emission`.
    pub struct GetBlockEmission;

    impl GetBlockEmission {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_block_emission";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_hyperparams_v3`.
    pub struct GetSubnetHyperparamsV3;

    impl GetSubnetHyperparamsV3 {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_hyperparams_v3";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Option<crate::cursor::Cursor<'a, crate::types::HyperparamEntry<'a>>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_882)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_emission_weights`.
    pub struct GetSubnetEmissionWeights;

    impl GetSubnetEmissionWeights {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_emission_weights";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::SubnetEmissionWeightsInfo<'a>>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_886)
        }
    }

    /// `SubnetInfoRuntimeApi::get_subnet_emission_weights_v2`.
    pub struct GetSubnetEmissionWeightsV2;

    impl GetSubnetEmissionWeightsV2 {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_subnet_emission_weights_v2";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::SubnetEmissionWeightsInfoV2<'a>>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_888)
        }
    }

    /// `SubnetInfoRuntimeApi::get_credited_flow`.
    pub struct GetCreditedFlow;

    impl GetCreditedFlow {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_credited_flow";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<(Option<u64>, bool, i128, u128, i128), crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_890)
        }
    }

    /// `SubnetInfoRuntimeApi::get_all_credited_flow`.
    pub struct GetAllCreditedFlow;

    impl GetAllCreditedFlow {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_all_credited_flow";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, (crate::types::NetUid, i128, u128, i128, u16)>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_891)
        }
    }

    /// `SubnetInfoRuntimeApi::get_emission_gate_info`.
    pub struct GetEmissionGateInfo;

    impl GetEmissionGateInfo {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_emission_gate_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::EmissionGateInfo>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_893)
        }
    }

    /// `SubnetInfoRuntimeApi::get_all_emission_gate_info`.
    pub struct GetAllEmissionGateInfo;

    impl GetAllEmissionGateInfo {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_all_emission_gate_info";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::EmissionGateInfo>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_895)
        }
    }

    /// `SubnetInfoRuntimeApi::get_flow_params`.
    pub struct GetFlowParams;

    impl GetFlowParams {
        /// Runtime API trait name.
        pub const API: &str = "SubnetInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_flow_params";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::FlowParams, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_896)
        }
    }
}

/// Runtime API `StakeInfoRuntimeApi`.
pub mod stake_info_runtime_api {
    /// `StakeInfoRuntimeApi::get_stake_info_for_coldkey`.
    pub struct GetStakeInfoForColdkey;

    impl GetStakeInfoForColdkey {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_stake_info_for_coldkey";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey_account: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey_account: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::cursor::Cursor<'a, crate::types::StakeInfo>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_897)
        }
    }

    /// `StakeInfoRuntimeApi::get_stake_info_for_coldkeys`.
    pub struct GetStakeInfoForColdkeys;

    impl GetStakeInfoForColdkeys {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_stake_info_for_coldkeys";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey_accounts: &[crate::types::AccountId32],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_183(
                    &coldkey_accounts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey_accounts: &[crate::types::AccountId32],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_183(
                    &coldkey_accounts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<
                'a,
                (crate::types::AccountId32, crate::cursor::Cursor<'a, crate::types::StakeInfo>),
            >,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_899)
        }
    }

    /// `StakeInfoRuntimeApi::get_stake_info_for_hotkey_coldkey_netuid`.
    pub struct GetStakeInfoForHotkeyColdkeyNetuid;

    impl GetStakeInfoForHotkeyColdkeyNetuid {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_stake_info_for_hotkey_coldkey_netuid";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey_account: crate::types::AccountId32,
            coldkey_account: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey_account: crate::types::AccountId32,
            coldkey_account: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::StakeInfo>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_901)
        }
    }

    /// `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.
    pub struct GetStakeAvailabilityForColdkeys;

    impl GetStakeAvailabilityForColdkeys {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_stake_availability_for_coldkeys";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey_accounts: &[crate::types::AccountId32],
            netuids: Option<&[crate::types::NetUid]>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_183(
                    &coldkey_accounts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_902(
                    &netuids,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey_accounts: &[crate::types::AccountId32],
            netuids: Option<&[crate::types::NetUid]>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_183(
                    &coldkey_accounts,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_902(
                    &netuids,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<
                'a,
                (
                    crate::types::AccountId32,
                    crate::cursor::Cursor<
                        'a,
                        (crate::types::NetUid, crate::types::StakeAvailability),
                    >,
                ),
            >,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_903)
        }
    }

    /// `StakeInfoRuntimeApi::get_stake_fee`.
    pub struct GetStakeFee;

    impl GetStakeFee {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_stake_fee";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            origin: Option<(crate::types::AccountId32, crate::types::NetUid)>,
            origin_coldkey_account: crate::types::AccountId32,
            destination: Option<(crate::types::AccountId32, crate::types::NetUid)>,
            destination_coldkey_account: crate::types::AccountId32,
            amount: u64,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_910(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &origin_coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_910(
                    &destination,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &destination_coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &amount,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            origin: Option<(crate::types::AccountId32, crate::types::NetUid)>,
            origin_coldkey_account: crate::types::AccountId32,
            destination: Option<(crate::types::AccountId32, crate::types::NetUid)>,
            destination_coldkey_account: crate::types::AccountId32,
            amount: u64,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_910(
                    &origin,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &origin_coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_910(
                    &destination,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &destination_coldkey_account,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &amount,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
        }
    }

    /// `StakeInfoRuntimeApi::get_coldkey_lock`.
    pub struct GetColdkeyLock;

    impl GetColdkeyLock {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_coldkey_lock";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::LockState>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_911)
        }
    }

    /// `StakeInfoRuntimeApi::get_hotkey_conviction`.
    pub struct GetHotkeyConviction;

    impl GetHotkeyConviction {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_hotkey_conviction";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::SubstrateFixedU128, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_59)
        }
    }

    /// `StakeInfoRuntimeApi::get_most_convicted_hotkey_on_subnet`.
    pub struct GetMostConvictedHotkeyOnSubnet;

    impl GetMostConvictedHotkeyOnSubnet {
        /// Runtime API trait name.
        pub const API: &str = "StakeInfoRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_most_convicted_hotkey_on_subnet";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::AccountId32>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_81)
        }
    }
}

/// Runtime API `SubnetRegistrationRuntimeApi`.
pub mod subnet_registration_runtime_api {
    /// `SubnetRegistrationRuntimeApi::get_network_registration_cost`.
    pub struct GetNetworkRegistrationCost;

    impl GetNetworkRegistrationCost {
        /// Runtime API trait name.
        pub const API: &str = "SubnetRegistrationRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_network_registration_cost";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `SubnetRegistrationRuntimeApi::get_commit_burn`.
    pub struct GetCommitBurn;

    impl GetCommitBurn {
        /// Runtime API trait name.
        pub const API: &str = "SubnetRegistrationRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_commit_burn";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
            channel: u8,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_2(
                    &channel,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
            channel: u8,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_2(
                    &channel,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::CommitBurnParameters>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_912)
        }
    }

    /// `SubnetRegistrationRuntimeApi::get_channel_commitment`.
    pub struct GetChannelCommitment;

    impl GetChannelCommitment {
        /// Runtime API trait name.
        pub const API: &str = "SubnetRegistrationRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_channel_commitment";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
            channel: u8,
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_2(
                    &channel,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
            channel: u8,
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_2(
                    &channel,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<&'a [u8]>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_516)
        }
    }

    /// `SubnetRegistrationRuntimeApi::get_mech_weight_delegate`.
    pub struct GetMechWeightDelegate;

    impl GetMechWeightDelegate {
        /// Runtime API trait name.
        pub const API: &str = "SubnetRegistrationRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_mech_weight_delegate";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            mecid: crate::types::MechId,
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_80(
                    &mecid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::AccountId32>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_81)
        }
    }
}

/// Runtime API `BetaBasketRuntimeApi`.
pub mod beta_basket_runtime_api {
    /// `BetaBasketRuntimeApi::get_root_basket_owed`.
    pub struct GetRootBasketOwed;

    impl GetRootBasketOwed {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_root_basket_owed";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `BetaBasketRuntimeApi::get_basket_payout`.
    pub struct GetBasketPayout;

    impl GetBasketPayout {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_basket_payout";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `BetaBasketRuntimeApi::get_validator_basket_nav`.
    pub struct GetValidatorBasketNav;

    impl GetValidatorBasketNav {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_validator_basket_nav";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `BetaBasketRuntimeApi::get_validator_basket`.
    pub struct GetValidatorBasket;

    impl GetValidatorBasket {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_validator_basket";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<
                'a,
                (crate::types::NetUid, crate::types::AlphaBalance, crate::types::TaoBalance),
            >,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_913)
        }
    }

    /// `BetaBasketRuntimeApi::get_root_basket_total_nav`.
    pub struct GetRootBasketTotalNav;

    impl GetRootBasketTotalNav {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_root_basket_total_nav";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `BetaBasketRuntimeApi::get_validator_basket_summary`.
    pub struct GetValidatorBasketSummary;

    impl GetValidatorBasketSummary {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_validator_basket_summary";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::BasketSummary<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_915)
        }
    }

    /// `BetaBasketRuntimeApi::get_all_validator_baskets`.
    pub struct GetAllValidatorBaskets;

    impl GetAllValidatorBaskets {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_all_validator_baskets";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::BasketSummary<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_918)
        }
    }

    /// `BetaBasketRuntimeApi::get_root_basket_positions`.
    pub struct GetRootBasketPositions;

    impl GetRootBasketPositions {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_root_basket_positions";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, (crate::types::AccountId32, u64, crate::types::TaoBalance)>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_919)
        }
    }

    /// `BetaBasketRuntimeApi::get_basket_position`.
    pub struct GetBasketPosition;

    impl GetBasketPosition {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_basket_position";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::BasketPosition>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_921)
        }
    }

    /// `BetaBasketRuntimeApi::get_root_basket_portfolio`.
    pub struct GetRootBasketPortfolio;

    impl GetRootBasketPortfolio {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_root_basket_portfolio";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::BasketPosition>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_923)
        }
    }

    /// `BetaBasketRuntimeApi::get_beta_pricing`.
    pub struct GetBetaPricing;

    impl GetBetaPricing {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_beta_pricing";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::BetaPricing>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_924)
        }
    }

    /// `BetaBasketRuntimeApi::get_all_beta_pricing`.
    pub struct GetAllBetaPricing;

    impl GetAllBetaPricing {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_all_beta_pricing";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            start_after: Option<crate::types::AccountId32>,
            limit: u32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_81(
                    &start_after,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            start_after: Option<crate::types::AccountId32>,
            limit: u32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_81(
                    &start_after,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_4(
                    &limit,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::BetaPricingPage<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_926)
        }
    }

    /// `BetaBasketRuntimeApi::get_beta_index`.
    pub struct GetBetaIndex;

    impl GetBetaIndex {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_beta_index";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            (crate::types::SubstrateFixedU128, crate::types::SubstrateFixedU128),
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_520)
        }
    }

    /// `BetaBasketRuntimeApi::get_beta_position`.
    pub struct GetBetaPosition;

    impl GetBetaPosition {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_beta_position";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::BetaPosition>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_928)
        }
    }

    /// `BetaBasketRuntimeApi::get_beta_portfolio`.
    pub struct GetBetaPortfolio;

    impl GetBetaPortfolio {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_beta_portfolio";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::cursor::Cursor<'a, crate::types::BetaPosition>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_930)
        }
    }

    /// `BetaBasketRuntimeApi::get_basket_trading_status`.
    pub struct GetBasketTradingStatus;

    impl GetBasketTradingStatus {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_basket_trading_status";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::BasketTradingStatus, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_931)
        }
    }

    /// `BetaBasketRuntimeApi::get_basket_claim_preview`.
    pub struct GetBasketClaimPreview;

    impl GetBasketClaimPreview {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_basket_claim_preview";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::BasketClaimPreview>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_932)
        }
    }

    /// `BetaBasketRuntimeApi::get_root_basket_claim_previews`.
    pub struct GetRootBasketClaimPreviews;

    impl GetRootBasketClaimPreviews {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_root_basket_claim_previews";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::BasketClaimPreview>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_934)
        }
    }

    /// `BetaBasketRuntimeApi::get_basket_redeem_preview`.
    pub struct GetBasketRedeemPreview;

    impl GetBasketRedeemPreview {
        /// Runtime API trait name.
        pub const API: &str = "BetaBasketRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_basket_redeem_preview";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
            shares: Option<u64>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_202(
                    &shares,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            hotkey: crate::types::AccountId32,
            coldkey: crate::types::AccountId32,
            shares: Option<u64>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_202(
                    &shares,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::BasketRedeemPreview>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_935)
        }
    }
}

/// Runtime API `GammaRuntimeApi`.
pub mod gamma_runtime_api {
    /// `GammaRuntimeApi::get_gamma_deposit`.
    pub struct GetGammaDeposit;

    impl GetGammaDeposit {
        /// Runtime API trait name.
        pub const API: &str = "GammaRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_gamma_deposit";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            hotkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            hotkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_0(
                    &hotkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::GammaDepositInfo>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_937)
        }
    }

    /// `GammaRuntimeApi::get_gamma_deposits_for_coldkey`.
    pub struct GetGammaDepositsForColdkey;

    impl GetGammaDepositsForColdkey {
        /// Runtime API trait name.
        pub const API: &str = "GammaRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_gamma_deposits_for_coldkey";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::GammaDepositInfo>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_939)
        }
    }

    /// `GammaRuntimeApi::sim_mint_gamma`.
    pub struct SimMintGamma;

    impl SimMintGamma {
        /// Runtime API trait name.
        pub const API: &str = "GammaRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "sim_mint_gamma";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            amount: crate::types::TaoBalance,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &amount,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            amount: crate::types::TaoBalance,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &amount,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<
                (crate::types::AlphaBalance, crate::types::TaoBalance, crate::types::GammaBalance),
                crate::types::DispatchError,
            >,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_940)
        }
    }

    /// `GammaRuntimeApi::sim_mint_gamma_with_stake`.
    pub struct SimMintGammaWithStake;

    impl SimMintGammaWithStake {
        /// Runtime API trait name.
        pub const API: &str = "GammaRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "sim_mint_gamma_with_stake";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            alpha_amount: crate::types::AlphaBalance,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_44(
                    &alpha_amount,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            alpha_amount: crate::types::AlphaBalance,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_44(
                    &alpha_amount,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<
                (crate::types::AlphaBalance, crate::types::TaoBalance, crate::types::GammaBalance),
                crate::types::DispatchError,
            >,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_940)
        }
    }

    /// `GammaRuntimeApi::get_gamma_balances`.
    pub struct GetGammaBalances;

    impl GetGammaBalances {
        /// Runtime API trait name.
        pub const API: &str = "GammaRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_gamma_balances";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, (crate::types::NetUid, crate::types::GammaBalance)>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_942)
        }
    }
}

/// Runtime API `ProxyFilterRuntimeApi`.
pub mod proxy_filter_runtime_api {
    /// `ProxyFilterRuntimeApi::get_proxy_types`.
    pub struct GetProxyTypes;

    impl GetProxyTypes {
        /// Runtime API trait name.
        pub const API: &str = "ProxyFilterRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_proxy_types";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::ProxyTypeInfo<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_944)
        }
    }

    /// `ProxyFilterRuntimeApi::get_proxy_filters`.
    pub struct GetProxyFilters;

    impl GetProxyFilters {
        /// Runtime API trait name.
        pub const API: &str = "ProxyFilterRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_proxy_filters";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(proxy_types: Option<&[u8]>) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_516(
                    &proxy_types,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            proxy_types: Option<&[u8]>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_516(
                    &proxy_types,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::ProxyFilterInfo<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_946)
        }
    }
}

/// Runtime API `TaoRemovalRuntimeApi`.
pub mod tao_removal_runtime_api {
    /// `TaoRemovalRuntimeApi::get_total_tao_burned`.
    pub struct GetTotalTaoBurned;

    impl GetTotalTaoBurned {
        /// Runtime API trait name.
        pub const API: &str = "TaoRemovalRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_total_tao_burned";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `TaoRemovalRuntimeApi::get_total_tao_recycled`.
    pub struct GetTotalTaoRecycled;

    impl GetTotalTaoRecycled {
        /// Runtime API trait name.
        pub const API: &str = "TaoRemovalRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_total_tao_recycled";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `TaoRemovalRuntimeApi::get_tao_burned_last_block`.
    pub struct GetTaoBurnedLastBlock;

    impl GetTaoBurnedLastBlock {
        /// Runtime API trait name.
        pub const API: &str = "TaoRemovalRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_tao_burned_last_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `TaoRemovalRuntimeApi::get_tao_recycled_last_block`.
    pub struct GetTaoRecycledLastBlock;

    impl GetTaoRecycledLastBlock {
        /// Runtime API trait name.
        pub const API: &str = "TaoRemovalRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_tao_recycled_last_block";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
        }
    }

    /// `TaoRemovalRuntimeApi::get_tao_removal_mode`.
    pub struct GetTaoRemovalMode;

    impl GetTaoRemovalMode {
        /// Runtime API trait name.
        pub const API: &str = "TaoRemovalRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "get_tao_removal_mode";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<u8, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_2)
        }
    }
}

/// Runtime API `BabeApi`.
pub mod babe_api {
    /// `BabeApi::configuration`.
    pub struct Configuration;

    impl Configuration {
        /// Runtime API trait name.
        pub const API: &str = "BabeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "configuration";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::BabeConfiguration<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_953)
        }
    }

    /// `BabeApi::current_epoch_start`.
    pub struct CurrentEpochStart;

    impl CurrentEpochStart {
        /// Runtime API trait name.
        pub const API: &str = "BabeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_epoch_start";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::Slot, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_99)
        }
    }

    /// `BabeApi::current_epoch`.
    pub struct CurrentEpoch;

    impl CurrentEpoch {
        /// Runtime API trait name.
        pub const API: &str = "BabeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_epoch";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::Epoch<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_958)
        }
    }

    /// `BabeApi::next_epoch`.
    pub struct NextEpoch;

    impl NextEpoch {
        /// Runtime API trait name.
        pub const API: &str = "BabeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "next_epoch";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::types::Epoch<'a>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_958)
        }
    }

    /// `BabeApi::generate_key_ownership_proof`.
    pub struct GenerateKeyOwnershipProof;

    impl GenerateKeyOwnershipProof {
        /// Runtime API trait name.
        pub const API: &str = "BabeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "generate_key_ownership_proof";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            slot: crate::types::Slot,
            authority_id: crate::types::SpConsensusBabePublic,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_99(
                    &slot,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_956(
                    &authority_id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            slot: crate::types::Slot,
            authority_id: crate::types::SpConsensusBabePublic,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_99(
                    &slot,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_956(
                    &authority_id,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::OpaqueKeyOwnershipProof<'a>>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_960)
        }
    }

    /// `BabeApi::submit_report_equivocation_unsigned_extrinsic`.
    pub struct SubmitReportEquivocationUnsignedExtrinsic;

    impl SubmitReportEquivocationUnsignedExtrinsic {
        /// Runtime API trait name.
        pub const API: &str = "BabeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "submit_report_equivocation_unsigned_extrinsic";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            equivocation_proof: crate::types::SpConsensusSlotsEquivocationProof<'_>,
            key_owner_proof: crate::types::OpaqueKeyOwnershipProof<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_962(
                    &equivocation_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_961(
                    &key_owner_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            equivocation_proof: crate::types::SpConsensusSlotsEquivocationProof<'_>,
            key_owner_proof: crate::types::OpaqueKeyOwnershipProof<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_962(
                    &equivocation_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_961(
                    &key_owner_proof,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<Option<()>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_767)
        }
    }
}

/// Runtime API `LendingRuntimeApi`.
pub mod lending_runtime_api {
    /// `LendingRuntimeApi::params`.
    pub struct Params;

    impl Params {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "params";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::ParamsView, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_963)
        }
    }

    /// `LendingRuntimeApi::market`.
    pub struct Market;

    impl Market {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "market";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::MarketViewV1>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_964)
        }
    }

    /// `LendingRuntimeApi::market_v2`.
    pub struct MarketV2;

    impl MarketV2 {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "market_v2";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::MarketView>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_966)
        }
    }

    /// `LendingRuntimeApi::position`.
    pub struct Position;

    impl Position {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "position";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::PositionView>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_968)
        }
    }

    /// `LendingRuntimeApi::positions_of`.
    pub struct PositionsOf;

    impl PositionsOf {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "positions_of";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::cursor::Cursor<'a, crate::types::PositionView>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_970)
        }
    }

    /// `LendingRuntimeApi::quote_open_short`.
    pub struct QuoteOpenShort;

    impl QuoteOpenShort {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "quote_open_short";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            q: u64,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &q,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            q: u64,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &q,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<crate::types::OpenQuote, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_971)
        }
    }

    /// `LendingRuntimeApi::quote_close_short`.
    pub struct QuoteCloseShort;

    impl QuoteCloseShort {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "quote_close_short";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<crate::types::CloseQuote, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_973)
        }
    }

    /// `LendingRuntimeApi::long_params`.
    pub struct LongParams;

    impl LongParams {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "long_params";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::LongParamsView, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_975)
        }
    }

    /// `LendingRuntimeApi::long_position`.
    pub struct LongPosition;

    impl LongPosition {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "long_position";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::LongPositionView>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_976)
        }
    }

    /// `LendingRuntimeApi::longs_of`.
    pub struct LongsOf;

    impl LongsOf {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "longs_of";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::LongPositionView>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_978)
        }
    }

    /// `LendingRuntimeApi::quote_open_long`.
    pub struct QuoteOpenLong;

    impl QuoteOpenLong {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "quote_open_long";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            lifted_tao: u64,
            collateral_alpha: u64,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &lifted_tao,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &collateral_alpha,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            lifted_tao: u64,
            collateral_alpha: u64,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &lifted_tao,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &collateral_alpha,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<crate::types::LongOpenQuote, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_979)
        }
    }

    /// `LendingRuntimeApi::quote_close_long`.
    pub struct QuoteCloseLong;

    impl QuoteCloseLong {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "quote_close_long";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<crate::types::LongCloseQuote, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_981)
        }
    }

    /// `LendingRuntimeApi::buy_long_position`.
    pub struct BuyLongPosition;

    impl BuyLongPosition {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "buy_long_position";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<Option<crate::types::LongPositionView>, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_976)
        }
    }

    /// `LendingRuntimeApi::buy_longs_of`.
    pub struct BuyLongsOf;

    impl BuyLongsOf {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "buy_longs_of";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            crate::cursor::Cursor<'a, crate::types::LongPositionView>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_978)
        }
    }

    /// `LendingRuntimeApi::quote_open_buy_long`.
    pub struct QuoteOpenBuyLong;

    impl QuoteOpenBuyLong {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "quote_open_buy_long";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            lifted_tao: u64,
            collateral_alpha: u64,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &lifted_tao,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &collateral_alpha,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            lifted_tao: u64,
            collateral_alpha: u64,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &lifted_tao,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_7(
                    &collateral_alpha,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<crate::types::BuyLongOpenQuote, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_983)
        }
    }

    /// `LendingRuntimeApi::quote_close_buy_long`.
    pub struct QuoteCloseBuyLong;

    impl QuoteCloseBuyLong {
        /// Runtime API trait name.
        pub const API: &str = "LendingRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "quote_close_buy_long";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            coldkey: crate::types::AccountId32,
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_0(
                    &coldkey,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<
            Result<crate::types::BuyLongCloseQuote, crate::types::DispatchError>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_985)
        }
    }
}

/// Runtime API `SwapRuntimeApi`.
pub mod swap_runtime_api {
    /// `SwapRuntimeApi::current_alpha_price`.
    pub struct CurrentAlphaPrice;

    impl CurrentAlphaPrice {
        /// Runtime API trait name.
        pub const API: &str = "SwapRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_alpha_price";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(netuid: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
        }
    }

    /// `SwapRuntimeApi::current_alpha_price_all`.
    pub struct CurrentAlphaPriceAll;

    impl CurrentAlphaPriceAll {
        /// Runtime API trait name.
        pub const API: &str = "SwapRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "current_alpha_price_all";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len() -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                let _ = sink;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<crate::cursor::Cursor<'a, crate::types::SubnetPrice>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_987)
        }
    }

    /// `SwapRuntimeApi::sim_swap_tao_for_alpha`.
    pub struct SimSwapTaoForAlpha;

    impl SimSwapTaoForAlpha {
        /// Runtime API trait name.
        pub const API: &str = "SwapRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "sim_swap_tao_for_alpha";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            tao: crate::types::TaoBalance,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &tao,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            tao: crate::types::TaoBalance,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_6(
                    &tao,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::SimSwapResult, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_989)
        }
    }

    /// `SwapRuntimeApi::sim_swap_alpha_for_tao`.
    pub struct SimSwapAlphaForTao;

    impl SimSwapAlphaForTao {
        /// Runtime API trait name.
        pub const API: &str = "SwapRuntimeApi";

        /// Runtime API method name.
        pub const METHOD: &str = "sim_swap_alpha_for_tao";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            netuid: crate::types::NetUid,
            alpha: crate::types::AlphaBalance,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_44(
                    &alpha,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            netuid: crate::types::NetUid,
            alpha: crate::types::AlphaBalance,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_42(
                    &netuid,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_44(
                    &alpha,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(
            encoded: &[u8],
        ) -> Result<crate::types::SimSwapResult, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_989)
        }
    }
}

/// Runtime API `ShieldApi`.
pub mod shield_api {
    /// `ShieldApi::try_decode_shielded_tx`.
    pub struct TryDecodeShieldedTx;

    impl TryDecodeShieldedTx {
        /// Runtime API trait name.
        pub const API: &str = "ShieldApi";

        /// Runtime API method name.
        pub const METHOD: &str = "try_decode_shielded_tx";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<Option<crate::types::ShieldedTransaction<'a>>, crate::error::DecodeError>
        {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_990)
        }
    }

    /// `ShieldApi::is_shielded_using_current_key`.
    pub struct IsShieldedUsingCurrentKey;

    impl IsShieldedUsingCurrentKey {
        /// Runtime API trait name.
        pub const API: &str = "ShieldApi";

        /// Runtime API method name.
        pub const METHOD: &str = "is_shielded_using_current_key";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(key_hash: [u8; 16]) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_234(
                    &key_hash,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            key_hash: [u8; 16],
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_234(
                    &key_hash,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<bool, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_10)
        }
    }

    /// `ShieldApi::try_unshield_tx`.
    pub struct TryUnshieldTx;

    impl TryUnshieldTx {
        /// Runtime API trait name.
        pub const API: &str = "ShieldApi";

        /// Runtime API method name.
        pub const METHOD: &str = "try_unshield_tx";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            dec_key_bytes: &[u8],
            shielded_tx: crate::types::ShieldedTransaction<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_15(
                    &dec_key_bytes,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_991(
                    &shielded_tx,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            dec_key_bytes: &[u8],
            shielded_tx: crate::types::ShieldedTransaction<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_15(
                    &dec_key_bytes,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_991(
                    &shielded_tx,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output<'a>(
            encoded: &'a [u8],
        ) -> Result<
            Option<crate::types::FpSelfContainedUncheckedExtrinsic<'a>>,
            crate::error::DecodeError,
        > {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_992)
        }
    }

    /// `ShieldApi::carrier_dispatched`.
    pub struct CarrierDispatched;

    impl CarrierDispatched {
        /// Runtime API trait name.
        pub const API: &str = "ShieldApi";

        /// Runtime API method name.
        pub const METHOD: &str = "carrier_dispatched";

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            uxt: crate::types::FpSelfContainedUncheckedExtrinsic<'_>,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                crate::codec::encode::encode_type_448(
                    &uxt,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Decodes the result from SCALE wire bytes.
        pub fn decode_output(encoded: &[u8]) -> Result<bool, crate::error::DecodeError> {
            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_10)
        }
    }
}
