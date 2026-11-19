//! SCALE codec primitives: fixed-width integers, compact integers and sequences.
//!
//! Decoders read from the front of their input and return the value with the unread rest; a
//! failure leaves the caller's input as it was. Encoders write at the front of an output and
//! return the number of bytes written; a failure writes nothing.

#![no_std]
#![forbid(unsafe_code)]

mod cast;
pub mod compact;
pub mod output;
pub mod primitive;
pub mod sequence;
