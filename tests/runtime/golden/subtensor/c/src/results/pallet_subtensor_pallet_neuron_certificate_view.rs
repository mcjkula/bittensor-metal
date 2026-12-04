//! The C layout of `BittensorMetalNodeSubtensorPalletSubtensorPalletNeuronCertificateView`.

use runtime_interface::registry::pallet_subtensor::pallet::neuron_certificate::NeuronCertificate;

use crate::sequence::Cursor;

/// The layout of `BittensorMetalNodeSubtensorPalletSubtensorPalletNeuronCertificateView`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The C field `public_key`.
    public_key: Cursor<16>,
    /// The C field `algorithm`.
    algorithm: u8,
    /// Initialized alignment bytes at the end of the C view.
    tail: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
}

const _: () = {
    assert!(
        size_of::<View>() == if size_of::<usize>() == 4 { 24 } else { 48 }
            && align_of::<View>() == if size_of::<usize>() == 4 { 4 } else { 8 },
        "the C view's size and alignment"
    );
    assert!(core::mem::offset_of!(View, public_key) == 0, "the C offset of public_key");
    assert!(
        core::mem::offset_of!(View, algorithm) == if size_of::<usize>() == 4 { 20 } else { 40 },
        "the C offset of algorithm"
    );
};

impl From<&NeuronCertificate<'_>> for View {
    fn from(value: &NeuronCertificate<'_>) -> Self {
        Self {
            public_key: Cursor::start_bytes(value.public_key),
            algorithm: value.algorithm,
            tail: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
        }
    }
}
