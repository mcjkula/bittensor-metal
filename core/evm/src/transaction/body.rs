//! The fields of an unsigned transaction in wire order, their lengths, their signing hash and
//! their signed encoding.

use bittensor_crypto::hash::keccak::{self, Keccak256};

use crate::rlp::{self, MeasureError};
use crate::transaction::field::{self, Field};
use crate::writer::Writer;

/// Most integer and address fields before the data: the chain id, the nonce, two fees, the gas
/// limit, the destination and the value.
pub(crate) const MAX_HEAD_FIELDS: usize = 7;

/// Most encoded lists after the data: the access list and the authorization list.
pub(crate) const MAX_LISTS: usize = 2;

/// The fields of a signature on the wire: v or the y parity, then r and s.
pub(crate) const SIGNATURE_FIELDS: usize = 3;

/// The two empty strings that close a legacy signing payload.
const LEGACY_HASH_TAIL: [u8; 2] = [0x80, 0x80];

/// An unsigned transaction as the fields its encodings walk, borrowed from the transaction.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Body<'transaction> {
    /// The EIP-2718 type byte; absent for a legacy transaction.
    transaction_type: Option<u8>,
    /// The fields before the data, in wire order; unused slots are empty.
    head: [Field<'transaction>; MAX_HEAD_FIELDS],
    /// Number of used slots of `head`.
    head_count: usize,
    /// The call data.
    data: &'transaction [u8],
    /// The encoded lists after the data; unused slots are empty.
    lists: [&'transaction [u8]; MAX_LISTS],
    /// The EIP-155 chain id a legacy signing hash appends; absent for a typed transaction.
    legacy_chain_id: Option<u64>,
}

impl<'transaction> Body<'transaction> {
    /// The fields of a transaction: `fields` before `data`, then `lists`; a legacy transaction
    /// has no type and appends `legacy_chain_id` to its signing payload.
    pub(crate) fn new(
        transaction_type: Option<u8>,
        fields: &[Field<'transaction>],
        data: &'transaction [u8],
        lists: &[&'transaction [u8]; MAX_LISTS],
        legacy_chain_id: Option<u64>,
    ) -> Self {
        let mut head = [Field::Address(None); MAX_HEAD_FIELDS];
        let mut head_count: usize = 0;
        // reason: a transaction has at most MAX_HEAD_FIELDS head fields; extra ones are a bug
        // the tests of every type see.
        for (slot, field) in head.iter_mut().zip(fields) {
            *slot = *field;
            head_count = head_count.saturating_add(1);
        }
        Self { transaction_type, head, head_count, data, lists: *lists, legacy_chain_id }
    }

    /// The EIP-2718 type byte; absent for a legacy transaction.
    pub(crate) const fn transaction_type(&self) -> Option<u8> {
        self.transaction_type
    }

    /// Bytes of the unsigned fields: every head field, the data and the lists; a legacy chain
    /// id and its two empty strings are not counted.
    pub(crate) fn common_len(&self) -> Result<usize, MeasureError> {
        let mut payload_len = rlp::encoded_bytes_len(self.data)?;
        for field in self.head() {
            payload_len = add(payload_len, field.encoded_len())?;
        }
        for list in self.lists {
            payload_len = add(payload_len, list.len())?;
        }
        Ok(payload_len)
    }

    /// Writes to `digest` the Keccak-256 an EIP-155 or EIP-2718 signer signs, of a payload of
    /// `common_len` bytes.
    // reason: kept out of line so that the sponge is not in the frame of a signer while it signs:
    // on Cortex-M33 the legacy sign peaked at 4,296 bytes of stack with it inline.
    #[inline(never)]
    pub(crate) fn signing_hash(
        &self,
        common_len: usize,
        digest: &mut [u8; keccak::DIGEST_256_BYTES],
    ) -> Result<(), MeasureError> {
        let mut encoded = [0_u8; field::MAX_ENCODED_FIELD_BYTES];
        let payload_len = match self.legacy_chain_id {
            Some(chain_id) => {
                let chain_len = Field::Integer(chain_id).encoded_len();
                add(add(common_len, chain_len)?, LEGACY_HASH_TAIL.len())?
            }
            None => common_len,
        };
        let mut keccak = Keccak256::EMPTY;
        if let Some(transaction_type) = self.transaction_type {
            keccak.update_public(&[transaction_type]);
        }
        keccak.update_public(rlp::list_prefix(payload_len).as_bytes());
        for field in self.head() {
            keccak.update_public(field.encode(&mut encoded));
        }
        keccak.update_public(rlp::bytes_prefix(self.data).as_bytes());
        keccak.update_public(self.data);
        for list in self.lists {
            keccak.update_public(list);
        }
        if let Some(chain_id) = self.legacy_chain_id {
            keccak.update_public(Field::Integer(chain_id).encode(&mut encoded));
            keccak.update_public(&LEGACY_HASH_TAIL);
        }
        keccak.finalize_public(digest);
        Ok(())
    }

    /// Bytes of the signed encoding with `signature`, over unsigned fields of `common_len`
    /// bytes, and the payload of its list.
    pub(crate) fn signed_len(
        &self,
        common_len: usize,
        signature: &[Field<'_>; SIGNATURE_FIELDS],
    ) -> Result<(usize, usize), MeasureError> {
        let mut payload_len = common_len;
        for field in signature {
            payload_len = add(payload_len, field.encoded_len())?;
        }
        let list_len = rlp::encoded_list_len(payload_len)?;
        let encoded_len = match self.transaction_type {
            Some(_) => add(list_len, 1)?,
            None => list_len,
        };
        Ok((encoded_len, payload_len))
    }

    /// Writes the signed encoding with `signature` and a list payload of `payload_len` bytes to
    /// `output`, or returns `None` when it does not fit.
    pub(crate) fn write_signed(
        &self,
        payload_len: usize,
        signature: &[Field<'_>; SIGNATURE_FIELDS],
        output: &mut [u8],
    ) -> Option<()> {
        let mut encoded = [0_u8; field::MAX_ENCODED_FIELD_BYTES];
        let mut writer = Writer::new(output);
        if let Some(transaction_type) = self.transaction_type {
            writer.put(&[transaction_type]).ok()?;
        }
        writer.put(rlp::list_prefix(payload_len).as_bytes()).ok()?;
        for field in self.head() {
            writer.put(field.encode(&mut encoded)).ok()?;
        }
        writer.put(rlp::bytes_prefix(self.data).as_bytes()).ok()?;
        writer.put(self.data).ok()?;
        for list in self.lists {
            writer.put(list).ok()?;
        }
        for field in signature {
            writer.put(field.encode(&mut encoded)).ok()?;
        }
        Some(())
    }

    /// The used fields before the data.
    fn head(&self) -> &[Field<'transaction>] {
        self.head.get(..self.head_count).unwrap_or(&[])
    }
}

/// `total` plus `amount`.
pub(crate) fn add(total: usize, amount: usize) -> Result<usize, MeasureError> {
    total.checked_add(amount).ok_or(MeasureError::LengthOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_reports_overflow_at_the_top_of_usize() {
        assert_eq!(add(usize::MAX - 1, 1), Ok(usize::MAX));
        assert_eq!(add(usize::MAX, 1), Err(MeasureError::LengthOverflow));
    }
}
