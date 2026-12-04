//! Tag selection for `BittensorMetalNodeSubtensorPalletSubtensorPalletCall`.

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_0(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        0 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_0,
        )),
        2 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_11,
        )),
        3 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_12,
        )),
        4 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_13,
        )),
        5 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_15,
        )),
        6 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_16,
        )),
        7 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_18,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_36(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        40 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_14,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_48(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        59 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_60(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        65..=66 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_10,
        )),
        62 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        70 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_20,
        )),
        71 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_22,
        )),
        69 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_24,
        )),
        61 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_26,
        )),
        67 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_27,
        )),
        68 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_28,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_72(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        80 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_2,
        )),
        73 | 83 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        72 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_21,
        )),
        75 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_23,
        )),
        76..=77 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_25,
        )),
        78 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_29,
        )),
        79 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_30,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_84(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        84 | 91 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        85..=86 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_31,
        )),
        87 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_32,
        )),
        88 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_33,
        )),
        89 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_34,
        )),
        90 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_35,
        )),
        92 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_37,
        )),
        93 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_38,
        )),
        _ => None,
    }
}
