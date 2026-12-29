//! Field and scalar arithmetic against the same arithmetic on wide
//! integers, at the limb, byte and carry boundaries.

use bittensor_crypto::curve25519::field::FieldElement;
use bittensor_crypto::curve25519::scalar::CanonicalScalar;

use crate::wide::Wide;

/// Bits of a field limb.
const LIMB_BITS: u32 = 51;

/// The largest limb the field arithmetic admits as an operand.
const LOOSE_LIMB_BOUND: u64 = 20_910_832_243_433_060;

/// Returns the integer the limbs of `element` hold, unreduced.
fn value_of(element: &FieldElement) -> Wide {
    let mut value = Wide::ZERO;
    for (index, limb) in element.limbs.iter().enumerate() {
        let shift = u32::try_from(index).unwrap().checked_mul(LIMB_BITS).unwrap();
        let term = Wide::from_words(&[*limb]).checked_mul(Wide::power_of_two(shift)).unwrap();
        value = value.checked_add(term).unwrap();
    }
    value
}

/// Returns the canonical encoding of `element`, as a wide integer.
fn encoded(element: &FieldElement) -> Wide {
    Wide::from_le_bytes(&element.encode())
}

/// Returns the encoding of the scalar, as a wide integer.
fn scalar_value(scalar: &CanonicalScalar) -> Wide {
    Wide::from_le_bytes(scalar.expose_secret())
}

#[test]
fn field_products_powers_and_squares_agree_at_loose_limb_bounds() {
    let mask = (1_u64 << LIMB_BITS).wrapping_sub(1);
    let bound = LOOSE_LIMB_BOUND;
    let values = [
        FieldElement::ZERO,
        FieldElement::ONE,
        FieldElement { limbs: [mask; 5] },
        FieldElement { limbs: [bound; 5] },
        FieldElement { limbs: [bound, 0, bound, 0, bound] },
        FieldElement { limbs: [0, bound, 0, bound, 0] },
        FieldElement {
            limbs: [
                1_234_567_891_234_567,
                2_345_678_912_345_678,
                3_456_789_123_456_789,
                4_567_891_234_567_890,
                5_678_912_345_678_901,
            ],
        },
    ];
    let prime = Wide::PRIME;
    let inverse_exponent = prime.checked_sub(Wide::from_words(&[2])).unwrap();
    let root_exponent = Wide::from_le_bytes(&{
        let mut bytes = [0xFF_u8; 32];
        bytes[0] = 0xFD;
        bytes[31] = 0x0F;
        bytes
    });
    for left in &values {
        let left_value = value_of(left).rem(prime);
        for right in &values {
            let right_value = value_of(right).rem(prime);
            assert_eq!(encoded(&left.mul(right)), Wide::mul_mod(left_value, right_value, prime));
        }
        assert_eq!(encoded(&left.square()), Wide::mul_mod(left_value, left_value, prime));
        assert_eq!(encoded(&left.invert()), Wide::pow_mod(left_value, inverse_exponent, prime));
        assert_eq!(encoded(&left.pow_p58()), Wide::pow_mod(left_value, root_exponent, prime));
        assert_eq!(encoded(&FieldElement::from_bytes(&left.encode())), encoded(left));
    }
}

#[test]
fn scalar_arithmetic_matches_wide_division_at_byte_and_carry_boundaries() {
    let order = Wide::ORDER;
    let mut values = vec![
        Wide::ZERO,
        Wide::from_words(&[1]),
        order.checked_sub(Wide::from_words(&[1])).unwrap(),
        order,
        order.checked_add(Wide::from_words(&[1])).unwrap(),
        Wide::power_of_two(256).checked_sub(Wide::from_words(&[1])).unwrap(),
        Wide::power_of_two(255),
        Wide::power_of_two(248),
    ];
    let mut state = 0x4D65_7461_6C53_6361_u64;
    while values.len() < 32 {
        let mut words = [0_u64; 4];
        for word in &mut words {
            state ^= state << 13_u32;
            state ^= state >> 7_u32;
            state ^= state << 17_u32;
            *word = state;
        }
        values.push(Wide::from_words(&words));
    }
    for (left_index, left) in values.iter().enumerate() {
        let left_bytes = left.to_le_bytes_32();
        for (right_index, right) in values.iter().enumerate() {
            let addend_index = left_index.wrapping_add(right_index).checked_rem(values.len());
            let addend = values[addend_index.unwrap()];
            let right_bytes = right.to_le_bytes_32();
            let sum = left.checked_add(*right).unwrap().rem(order);
            assert_eq!(scalar_value(&CanonicalScalar::add(&left_bytes, &right_bytes)), sum);
            let product_sum =
                left.checked_mul(*right).unwrap().checked_add(addend).unwrap().rem(order);
            let result =
                CanonicalScalar::mul_add(&left_bytes, &right_bytes, &addend.to_le_bytes_32());
            assert_eq!(scalar_value(&result), product_sum);
        }
        let next = values[left_index.wrapping_add(1).checked_rem(values.len()).unwrap()];
        let wide = left.checked_mul(Wide::power_of_two(256)).unwrap().checked_add(next).unwrap();
        let reduced = CanonicalScalar::from_wide_bytes(&wide.to_le_bytes_64());
        assert_eq!(scalar_value(&reduced), wide.rem(order));
    }
}

#[test]
fn scalar_negation_agrees_at_zero_boundaries_and_on_drawn_values() {
    let order = Wide::ORDER;
    let multiplier = Wide::from_words(&[0x4385_DF64_9FCC_F645, 0x2360_ED05_1FC6_5DA4]);
    let increment = Wide::from_words(&[0x9E37_79B9_7F4A_7C15]);
    let mut state = Wide::from_words(&[0x713A_921B_BE54_CD08]);
    let two_251 = Wide::power_of_two(251);
    let one = Wide::from_words(&[1]);
    let fixed = [
        Wide::ZERO,
        one,
        Wide::from_words(&[2]),
        order.checked_sub(one).unwrap(),
        order.checked_sub(Wide::from_words(&[2])).unwrap(),
        two_251.checked_sub(one).unwrap(),
        two_251,
        two_251.checked_add(one).unwrap(),
    ];
    for index in 0_usize..1032 {
        state = state.wrapping_mul(multiplier).low_256().checked_add(increment).unwrap().low_256();
        let value = match fixed.get(index) {
            Some(fixed_value) => *fixed_value,
            None => state.rem(order),
        };
        let scalar = CanonicalScalar::decode(&value.to_le_bytes_32()).unwrap();
        let expected =
            if value == Wide::ZERO { Wide::ZERO } else { order.checked_sub(value).unwrap() };
        assert_eq!(scalar_value(&scalar.negate()), expected, "{index}");
    }
}

#[test]
fn scalar_arithmetic_agrees_with_wide_integers_at_its_bounds() {
    let order = Wide::ORDER;
    let one = Wide::from_words(&[1]);
    let all_ones_256 = Wide::power_of_two(256).checked_sub(one).unwrap();
    let cases = [
        Wide::ZERO,
        one,
        Wide::from_words(&[7]),
        Wide::from_words(&[8]),
        order.checked_sub(one).unwrap(),
        order,
        order.checked_add(one).unwrap(),
        Wide::power_of_two(252).checked_sub(one).unwrap(),
        Wide::power_of_two(252),
        Wide::power_of_two(253).checked_sub(one).unwrap(),
        Wide::power_of_two(255),
        all_ones_256,
    ];
    for left in &cases {
        let left_bytes = left.to_le_bytes_32();
        for right in &cases {
            let right_bytes = right.to_le_bytes_32();
            let sum = CanonicalScalar::add(&left_bytes, &right_bytes);
            assert_eq!(scalar_value(&sum), left.checked_add(*right).unwrap().rem(order));
            for addend in &cases {
                let result =
                    CanonicalScalar::mul_add(&left_bytes, &right_bytes, &addend.to_le_bytes_32());
                let expected =
                    left.checked_mul(*right).unwrap().checked_add(*addend).unwrap().rem(order);
                assert_eq!(scalar_value(&result), expected);
            }
        }
    }
    let all_ones_512 = Wide::from_le_bytes(&[0xFF; 64]);
    let wide_cases = [
        Wide::ZERO,
        one,
        order.checked_sub(one).unwrap(),
        order,
        order.checked_add(one).unwrap(),
        all_ones_256,
        Wide::power_of_two(256),
        Wide::power_of_two(511).checked_sub(one).unwrap(),
        Wide::power_of_two(511),
        all_ones_512,
    ];
    for wide in wide_cases {
        let reduced = CanonicalScalar::from_wide_bytes(&wide.to_le_bytes_64());
        assert_eq!(scalar_value(&reduced), wide.rem(order));
    }
}
