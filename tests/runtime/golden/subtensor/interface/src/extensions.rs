//! Unwrapped [`TransactionExtensions`] and individual transaction extension encoders.

/// Caller-supplied transaction extension values in metadata order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionExtensions {
    pub check_genesis: crate::types::H256,
    pub check_mortality: crate::types::Era,
    pub check_mortality_implicit: crate::types::H256,
    pub check_nonce: u32,
    pub charge_transaction_payment: crate::types::TaoBalance,
    pub check_metadata_hash_mode: crate::types::Mode,
    pub check_metadata_hash: Option<[u8; 32]>,
}

impl TransactionExtensions {
    pub(crate) fn encode_explicit_sink(
        &self,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let _ = sink;
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_456(&self.check_mortality, depth, sink)?;
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_143(&self.check_nonce, depth, sink)?;
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_182(&self.charge_transaction_payment, depth, sink)?;
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::encode::encode_type_468(&self.check_metadata_hash_mode, depth, sink)?;
        Ok(())
    }

    pub(crate) fn encode_implicit_sink(
        &self,
        sink: &mut crate::codec::Sink<'_>,
    ) -> Result<(), crate::error::EncodeError> {
        let _ = sink;
        sink.write_bytes(&crate::runtime::SPEC_VERSION.to_le_bytes())?;
        sink.write_bytes(&crate::runtime::TRANSACTION_VERSION.to_le_bytes())?;
        crate::codec::encode::encode_type_14(
            &self.check_genesis,
            bittensor_metadata::depth::Depth::ROOT,
            sink,
        )?;
        crate::codec::encode::encode_type_14(
            &self.check_mortality_implicit,
            bittensor_metadata::depth::Depth::ROOT,
            sink,
        )?;
        crate::codec::encode::encode_type_90(
            &self.check_metadata_hash,
            bittensor_metadata::depth::Depth::ROOT,
            sink,
        )?;
        Ok(())
    }

    /// Returns the SCALE-encoded length of all explicit extension values.
    pub fn explicit_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| self.encode_explicit_sink(sink))
    }

    /// Returns the SCALE-encoded length of all implicit extension values.
    pub fn implicit_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| self.encode_implicit_sink(sink))
    }

    /// Encodes all explicit extension values into `out`.
    pub fn encode_explicit_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| self.encode_explicit_sink(sink))
    }

    /// Encodes all implicit extension values into `out`.
    pub fn encode_implicit_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| self.encode_implicit_sink(sink))
    }
}

/// Transaction extension `CheckNonZeroSender`.
pub mod check_non_zero_sender {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckNonZeroSender";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `CheckSpecVersion`.
pub mod check_spec_version {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckSpecVersion";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Runtime-bound implicit version bytes.
    pub const IMPLICIT: [u8; 4] = crate::runtime::SPEC_VERSION.to_le_bytes();

    /// Encodes the runtime-bound implicit version into `out`.
    pub fn encode_implicit_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| sink.write_bytes(&IMPLICIT))
    }
}

/// Transaction extension `CheckTxVersion`.
pub mod check_tx_version {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckTxVersion";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Runtime-bound implicit version bytes.
    pub const IMPLICIT: [u8; 4] = crate::runtime::TRANSACTION_VERSION.to_le_bytes();

    /// Encodes the runtime-bound implicit version into `out`.
    pub fn encode_implicit_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| sink.write_bytes(&IMPLICIT))
    }
}

/// Transaction extension `CheckGenesis`.
pub mod check_genesis {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckGenesis";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the implicit value of `CheckGenesis` into `out`.
    pub fn encode_implicit_into(
        implicit: crate::types::H256,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_14(
                &implicit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )
        })
    }
}

/// Transaction extension `CheckMortality`.
pub mod check_mortality {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckMortality";

    /// Encodes the explicit value of `CheckMortality` into `out`.
    pub fn encode_explicit_into(
        value: crate::types::Era,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_456(&value, depth, sink)
        })
    }

    /// Encodes the implicit value of `CheckMortality` into `out`.
    pub fn encode_implicit_into(
        implicit: crate::types::H256,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_14(
                &implicit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )
        })
    }
}

/// Transaction extension `CheckNonce`.
pub mod check_nonce {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckNonce";

    /// Encodes the explicit value of `CheckNonce` into `out`.
    pub fn encode_explicit_into(
        value: u32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_143(&value, depth, sink)
        })
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `CheckWeight`.
pub mod check_weight {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckWeight";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `ChargeTransactionPayment`.
pub mod charge_transaction_payment {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "ChargeTransactionPayment";

    /// Encodes the explicit value of `ChargeTransactionPayment` into `out`.
    pub fn encode_explicit_into(
        value: crate::types::TaoBalance,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_182(&value, depth, sink)
        })
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `SudoTransactionExtension`.
pub mod sudo_transaction_extension {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "SudoTransactionExtension";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `CheckShieldedTxValidity`.
pub mod check_shielded_tx_validity {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckShieldedTxValidity";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `SubtensorTransactionExtension`.
pub mod subtensor_transaction_extension {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "SubtensorTransactionExtension";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `DrandPriority`.
pub mod drand_priority {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "DrandPriority";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `CheckPqBinding`.
pub mod check_pq_binding {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckPqBinding";

    /// Encodes the empty explicit value (writes zero bytes).
    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }

    /// Encodes the empty implicit value (writes zero bytes).
    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        Ok(0)
    }
}

/// Transaction extension `CheckMetadataHash`.
pub mod check_metadata_hash {
    /// Metadata identifier of this extension.
    pub const IDENTIFIER: &str = "CheckMetadataHash";

    /// Encodes the explicit value of `CheckMetadataHash` into `out`.
    pub fn encode_explicit_into(
        value: crate::types::Mode,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        let depth = bittensor_metadata::depth::Depth::try_from_level(1)
            .map_err(|_| crate::error::EncodeError::NestingTooDeep)?;
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_468(&value, depth, sink)
        })
    }

    /// Encodes the implicit value of `CheckMetadataHash` into `out`.
    pub fn encode_implicit_into(
        implicit: Option<[u8; 32]>,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_90(
                &implicit,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )
        })
    }
}
