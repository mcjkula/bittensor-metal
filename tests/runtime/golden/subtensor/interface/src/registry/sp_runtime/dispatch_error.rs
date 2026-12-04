//! The type `sp_runtime.DispatchError`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_arithmetic::arithmetic_error::ArithmeticError;
use crate::registry::sp_runtime::module_error::ModuleError;
use crate::registry::sp_runtime::proving_trie::trie_error::TrieError;
use crate::registry::sp_runtime::token_error::TokenError;
use crate::registry::sp_runtime::transactional_error::TransactionalError;

/// The SCALE variants of `sp_runtime.DispatchError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchError {
    /// The upstream `Arithmetic` variant.
    Arithmetic {
        /// The `value` field of this event.
        value: ArithmeticError,
    },
    /// The upstream `CannotLookup` variant.
    CannotLookup,
    /// The upstream `ConsumerRemaining` variant.
    ConsumerRemaining,
    /// The upstream `Corruption` variant.
    Corruption,
    /// The upstream `Exhausted` variant.
    Exhausted,
    /// The upstream `BadOrigin` variant.
    InvalidOrigin,
    /// The upstream `Module` variant.
    Module {
        /// The `value` field of this event.
        value: ModuleError,
    },
    /// The upstream `NoProviders` variant.
    NoProviders,
    /// The upstream `RootNotAllowed` variant.
    RootNotAllowed,
    /// The upstream `Token` variant.
    Token {
        /// The `value` field of this event.
        value: TokenError,
    },
    /// The upstream `TooManyConsumers` variant.
    TooManyConsumers,
    /// The upstream `Transactional` variant.
    Transactional {
        /// The `value` field of this event.
        value: TransactionalError,
    },
    /// The upstream `Trie` variant.
    Trie {
        /// The `value` field of this event.
        value: TrieError,
    },
    /// The upstream `Unavailable` variant.
    Unavailable,
    /// The upstream `Other` variant.
    Unspecified,
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(DispatchError, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((DispatchError::Unspecified, rest)),
        1 => Ok((DispatchError::CannotLookup, rest)),
        2 => Ok((DispatchError::InvalidOrigin, rest)),
        3 => {
            let (value, rest) = ModuleError::decode(rest)?;
            Ok((DispatchError::Module { value }, rest))
        }
        4 => Ok((DispatchError::ConsumerRemaining, rest)),
        5 => Ok((DispatchError::NoProviders, rest)),
        6 => Ok((DispatchError::TooManyConsumers, rest)),
        7 => {
            let (value, rest) = TokenError::read(rest)?;
            Ok((DispatchError::Token { value }, rest))
        }
        8 => {
            let (value, rest) = ArithmeticError::read(rest)?;
            Ok((DispatchError::Arithmetic { value }, rest))
        }
        9 => {
            let (value, rest) = TransactionalError::read(rest)?;
            Ok((DispatchError::Transactional { value }, rest))
        }
        10 => Ok((DispatchError::Exhausted, rest)),
        11 => Ok((DispatchError::Corruption, rest)),
        12 => Ok((DispatchError::Unavailable, rest)),
        13 => Ok((DispatchError::RootNotAllowed, rest)),
        14 => {
            let (value, rest) = TrieError::read(rest)?;
            Ok((DispatchError::Trie { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
