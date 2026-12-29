//! Laws of `Uid` and `Weight`, quantified over every 16-bit value.

use bittensor_weights::{Uid, Weight};

/// `Uid::new`, `Uid::get`, `From<u16>`, and `From<Uid>` are exact bijections on `u16`.
pub fn uid_conversions_are_exact_bijections(raw: u16, uid: Uid) {
    assert_eq!(Uid::new(raw).get(), raw);
    assert_eq!(Uid::new(uid.get()), uid);
    assert_eq!(Uid::from(raw), Uid::new(raw));
    assert_eq!(u16::from(uid), uid.get());
}

/// `Weight::new`, `Weight::get`, `From<u16>`, and `From<Weight>` are exact bijections on `u16`.
pub fn weight_conversions_are_exact_bijections(raw: u16, weight: Weight) {
    assert_eq!(Weight::new(raw).get(), raw);
    assert_eq!(Weight::new(weight.get()), weight);
    assert_eq!(Weight::from(raw), Weight::new(raw));
    assert_eq!(u16::from(weight), weight.get());
}
