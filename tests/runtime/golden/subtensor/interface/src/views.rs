//! Pallet view function input encoders and result decoders.

/// View functions of pallet `Proxy`.
pub mod proxy {
    /// `Proxy::check_permissions`.
    pub struct CheckPermissions;

    impl CheckPermissions {
        /// View function query identifier prepended to encoded arguments.
        pub const QUERY_ID: &[u8] = &[
            0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
            0xA3, 0x23, 0xCB, 0xC5, 0x14, 0x88, 0xD9, 0x2A, 0x1A, 0xA7, 0x13, 0x7B, 0x03, 0xBF,
            0xB5, 0x0E, 0xFC, 0x17,
        ];

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            call: &crate::calls::RuntimeCall<'_>,
            proxy_type: crate::types::ProxyType,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                sink.write_bytes(Self::QUERY_ID)?;
                crate::codec::encode::encode_type_162(
                    call,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_92(
                    &proxy_type,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            call: &crate::calls::RuntimeCall<'_>,
            proxy_type: crate::types::ProxyType,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                sink.write_bytes(Self::QUERY_ID)?;
                crate::codec::encode::encode_type_162(
                    call,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_92(
                    &proxy_type,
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

    /// `Proxy::is_superset`.
    pub struct IsSuperset;

    impl IsSuperset {
        /// View function query identifier prepended to encoded arguments.
        pub const QUERY_ID: &[u8] = &[
            0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF,
            0xA3, 0x23, 0x17, 0x14, 0xB0, 0x60, 0x7D, 0x62, 0xAF, 0x0A, 0x3B, 0x3B, 0x0A, 0xD2,
            0xC5, 0xD5, 0x5C, 0x58,
        ];

        /// Returns the SCALE-encoded input byte length.
        pub fn input_len(
            to_check: crate::types::ProxyType,
            against: crate::types::ProxyType,
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::measure(|sink| {
                sink.write_bytes(Self::QUERY_ID)?;
                crate::codec::encode::encode_type_92(
                    &to_check,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_92(
                    &against,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                Ok(())
            })
        }

        /// Encodes the input arguments into `out`.
        pub fn encode_input_into(
            to_check: crate::types::ProxyType,
            against: crate::types::ProxyType,
            out: &mut [u8],
        ) -> Result<usize, crate::error::EncodeError> {
            crate::codec::publish(out, |sink| {
                sink.write_bytes(Self::QUERY_ID)?;
                crate::codec::encode::encode_type_92(
                    &to_check,
                    bittensor_metadata::depth::Depth::ROOT,
                    sink,
                )?;
                crate::codec::encode::encode_type_92(
                    &against,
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
