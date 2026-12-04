//! The type `sp_runtime.DispatchError`.

use runtime_interface::registry::sp_arithmetic::arithmetic_error::ArithmeticError;
use runtime_interface::registry::sp_runtime::dispatch_error::DispatchError;
use runtime_interface::registry::sp_runtime::module_error::ModuleError;
use runtime_interface::registry::sp_runtime::proving_trie::trie_error::TrieError;
use runtime_interface::registry::sp_runtime::token_error::TokenError;
use runtime_interface::registry::sp_runtime::transactional_error::TransactionalError;

/// The fixed C fields of the `Module` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Module {
    /// The `value` field of this event.
    pub value: ModuleError,
}

const _: () =
    assert!(size_of::<Module>() == 5 && align_of::<Module>() == 1, "the initialized payload");

/// The fixed C fields of the `Token` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Token {
    /// The `value` field of this event.
    pub value: TokenError,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () =
    assert!(size_of::<Token>() == 5 && align_of::<Token>() == 1, "the initialized payload");

/// The fixed C fields of the `Arithmetic` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Arithmetic {
    /// The `value` field of this event.
    pub value: ArithmeticError,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(
    size_of::<Arithmetic>() == 5 && align_of::<Arithmetic>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Transactional` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Transactional {
    /// The `value` field of this event.
    pub value: TransactionalError,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(
    size_of::<Transactional>() == 5 && align_of::<Transactional>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `Trie` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Trie {
    /// The `value` field of this event.
    pub value: TrieError,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(size_of::<Trie>() == 5 && align_of::<Trie>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Module` payload.
    pub module: Module,
    /// The `Token` payload.
    pub token: Token,
    /// The `Arithmetic` payload.
    pub arithmetic: Arithmetic,
    /// The `Transactional` payload.
    pub transactional: Transactional,
    /// The `Trie` payload.
    pub trie: Trie,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 5],
}

const _: () = assert!(
    size_of::<Payload>() == 5 && align_of::<Payload>() == 1,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DispatchErrorRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<DispatchErrorRecord>() == 6
        && align_of::<DispatchErrorRecord>() == 1
        && core::mem::offset_of!(DispatchErrorRecord, value) == 1,
    "the tag and aligned payload"
);

impl From<DispatchError> for DispatchErrorRecord {
    fn from(event: DispatchError) -> Self {
        let (kind, value) = match event {
            DispatchError::Unspecified => (0, Payload { inactive: [0; 5] }),
            DispatchError::CannotLookup => (1, Payload { inactive: [0; 5] }),
            DispatchError::InvalidOrigin => (2, Payload { inactive: [0; 5] }),
            DispatchError::Module { value } => (3, Payload { module: Module { value } }),
            DispatchError::ConsumerRemaining => (4, Payload { inactive: [0; 5] }),
            DispatchError::NoProviders => (5, Payload { inactive: [0; 5] }),
            DispatchError::TooManyConsumers => (6, Payload { inactive: [0; 5] }),
            DispatchError::Token { value } => {
                (7, Payload { token: Token { value, padding: [0; 4] } })
            }
            DispatchError::Arithmetic { value } => {
                (8, Payload { arithmetic: Arithmetic { value, padding: [0; 4] } })
            }
            DispatchError::Transactional { value } => {
                (9, Payload { transactional: Transactional { value, padding: [0; 4] } })
            }
            DispatchError::Exhausted => (10, Payload { inactive: [0; 5] }),
            DispatchError::Corruption => (11, Payload { inactive: [0; 5] }),
            DispatchError::Unavailable => (12, Payload { inactive: [0; 5] }),
            DispatchError::RootNotAllowed => (13, Payload { inactive: [0; 5] }),
            DispatchError::Trie { value } => {
                (14, Payload { trie: Trie { value, padding: [0; 4] } })
            }
        };
        Self { kind, value }
    }
}
