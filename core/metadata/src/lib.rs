//! Metadata V16 decoding, traversal, encoding and RFC-0078 proofs.

#![no_std]
#![forbid(unsafe_code)]

mod cast;
pub mod cursor;
pub mod decode;
pub mod depth;
pub mod encoder;
pub mod proof;
pub mod query;
pub mod registry;
pub mod schema;
pub mod storage;
pub mod trie;
pub mod value;
