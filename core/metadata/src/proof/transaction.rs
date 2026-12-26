//! A transaction's call, extension and implicit values with the RFC-0078 proof that covers them.

use crate::cursor::ValueCursor;
use crate::proof::ProofError;
use crate::proof::parts::{Parts, TransactionExtension};
use crate::proof::verified::Verified;
use crate::proof::verify::{self, Measurement, VerifiedView};
use crate::registry::TypeId;
use crate::registry::path::Path;
use crate::value::walk;

/// The bytes a proof transaction verifies: the proof, and the call, extension and implicit
/// values it covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionValues<'bytes> {
    /// The proof.
    pub proof: &'bytes [u8],
    /// The call.
    pub call: &'bytes [u8],
    /// The explicit extension values, in order.
    pub extension: &'bytes [u8],
    /// The implicit extension values, in order.
    pub implicit: &'bytes [u8],
}

/// A verified proof and the transaction parts it covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction<'bytes> {
    /// The proof and the extension values.
    parts: Parts<'bytes>,
    /// The call.
    call: &'bytes [u8],
}

impl<'bytes> Transaction<'bytes> {
    /// Returns the workspace bytes [`Self::open`] needs for `proof`.
    pub fn workspace_len(proof: &[u8]) -> Result<usize, ProofError> {
        Parts::workspace_len(proof)
    }

    /// Verifies `proof`, the extension and implicit values and the call it covers.
    pub fn open(
        proof: &'bytes [u8],
        call: &'bytes [u8],
        extension: &'bytes [u8],
        implicit: &'bytes [u8],
        workspace: &'bytes mut [u8],
    ) -> Result<Self, ProofError> {
        let measurement = verify::measure(proof)?;
        let parts = Parts::open(proof, &measurement, extension, implicit, workspace)?;
        let call = parts.validate_call(call)?;
        Ok(Self { parts, call })
    }

    /// Verifies a previously measured proof and its transaction parts into `workspace`, writing
    /// its [`Verified`] record into `output` without staging a [`Transaction`] or [`VerifiedView`]
    /// return value.
    pub fn verify_measured_into<'measured>(
        values: &TransactionValues<'measured>,
        measurement: &Measurement<'measured>,
        workspace: &'measured mut [u8],
        output: &mut Verified,
    ) -> Result<(), ProofError> {
        let leaf = Parts::open_into(
            values.proof,
            measurement,
            values.extension,
            values.implicit,
            workspace,
            output,
        )?;
        if let Err(failure) = walk::validate(&leaf, output.call_ty(), values.call) {
            *output = Verified::ZERO;
            return Err(ProofError::walk(failure));
        }
        Ok(())
    }

    /// Rebuilds the transaction [`Self::open`] returned from the proof that `verified` records,
    /// the same call, extension and implicit values, and the `workspace` it filled.
    pub fn reopen(
        values: &TransactionValues<'bytes>,
        workspace: &'bytes [u8],
        verified: &Verified,
    ) -> Result<Self, ProofError> {
        let &TransactionValues { proof, call, extension, implicit } = values;
        let parts = Parts::reopen(proof, extension, implicit, workspace, verified)?;
        Ok(Self { parts, call })
    }

    /// Returns the transaction as integers: the proof's verification, for [`Self::reopen`].
    pub fn verified(&self) -> Result<Verified, ProofError> {
        self.parts.verified()
    }

    /// Returns the proof and extension values.
    pub const fn parts(&self) -> &Parts<'bytes> {
        &self.parts
    }

    /// Returns the call.
    pub const fn call(&self) -> &'bytes [u8] {
        self.call
    }

    /// Returns the number of extensions.
    pub const fn extension_count(&self) -> usize {
        self.parts.extension_count()
    }

    /// Returns the extension at `index`.
    pub fn extension_at(&self, index: usize) -> Result<TransactionExtension<'bytes>, ProofError> {
        self.parts.extension_at(index)
    }

    /// Returns a cursor over the call.
    pub const fn call_value_cursor(&self) -> ValueCursor<'_, VerifiedView<'_>> {
        let view = self.parts.view();
        ValueCursor::new(view, view.call_ty(), self.call)
    }

    /// Returns a cursor over the explicit value of the extension at `index`.
    pub fn extension_value_cursor(
        &self,
        index: usize,
    ) -> Result<ValueCursor<'_, VerifiedView<'_>>, ProofError> {
        self.parts.extension_value_cursor(index)
    }

    /// Returns a cursor over the implicit value of the extension at `index`.
    pub fn implicit_value_cursor(
        &self,
        index: usize,
    ) -> Result<ValueCursor<'_, VerifiedView<'_>>, ProofError> {
        self.parts.implicit_value_cursor(index)
    }

    /// Returns the path of `type_id`.
    pub fn path(&self, type_id: TypeId) -> Result<Path<'bytes>, ProofError> {
        self.parts.path(type_id)
    }
}
