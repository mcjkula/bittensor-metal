//! Values over any input against the value type of `System::Number` in the pinned metadata and
//! against a registry of a `char` and an `Lsb0` bit sequence of `u8`: totality of validation.

#![no_main]

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::registry::portable::decode_portable_type;
use bittensor_metadata::registry::{PortableType, TypeDef, TypeId};
use bittensor_metadata::value::Resolver;
use bittensor_metadata::value::walk::validate;

/// The portable types of the registry, by type id: a `char`, a bit sequence of store `u8` and
/// order `Lsb0`, a `u8`, and `bitvec::order::Lsb0`.
const FORMS: [&[u8]; 4] = [
    &[0x00, 0x00, 0x00, 0x05, 0x01, 0x00],
    &[0x04, 0x00, 0x00, 0x07, 0x08, 0x0C, 0x00],
    &[0x08, 0x00, 0x00, 0x05, 0x03, 0x00],
    b"\x0c\x0c\x18bitvec\x14order\x10Lsb0\x00\x00\x00\x00",
];

/// The type id of the `char`.
const CHARACTER: TypeId = TypeId::new(0);

/// The type id of the bit sequence.
const BITS: TypeId = TypeId::new(1);

/// The registry of [`FORMS`].
#[derive(Debug)]
struct Forms;

impl Resolver<'static> for Forms {
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'static>, QueryError> {
        let index = usize::try_from(id.get()).map_err(|_| QueryError::UnknownType)?;
        let encoded = FORMS.get(index).ok_or(QueryError::UnknownType)?;
        let (portable, rest) = decode_portable_type(encoded, 4).expect("the forms decode");
        assert!(rest.is_empty(), "a form is one portable type");
        Ok(portable)
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'static>, QueryError> {
        Ok(self.portable_type(id)?.type_def)
    }

    fn cursor_base(&self) -> &'static [u8] {
        &[]
    }
}

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let metadata = fuzz::pinned_metadata();
    let number = metadata.storage_value_type(b"System", b"Number").expect("System::Number exists");
    let _: Result<_, _> = validate(metadata, number, input);
    let _: Result<_, _> = validate(&Forms, CHARACTER, input);
    let _: Result<_, _> = validate(&Forms, BITS, input);
});
