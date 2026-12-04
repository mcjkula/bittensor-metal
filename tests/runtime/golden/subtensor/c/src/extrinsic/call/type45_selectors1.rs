//! Tag selection for `BittensorMetalNodeSubtensorPalletSubtensorPalletCall`.

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_96(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        96 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_3,
        )),
        100 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_5,
        )),
        97 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_6,
        )),
        98 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_9,
        )),
        101..=102 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_39,
        )),
        103 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_40,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_108(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        119 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_1,
        )),
        115 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_4,
        )),
        116 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_7,
        )),
        117 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload0::visit_payload_8,
        )),
        114 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_18,
        )),
        109 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_24,
        )),
        110 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_41,
        )),
        111 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_42,
        )),
        112 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_43,
        )),
        113 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_44,
        )),
        118 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_45,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_120(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        126 | 128 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        120 | 129..=130 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_37,
        )),
        121 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_46,
        )),
        124 | 131 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_50,
        )),
        125 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_51,
        )),
        127 => Some(crate::extrinsic::call::Payload::Empty),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_132(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        136 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_12,
        )),
        137 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_26,
        )),
        141 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_37,
        )),
        133 => Some(crate::extrinsic::call::Payload::Empty),
        132 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_53,
        )),
        134 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_54,
        )),
        135 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_55,
        )),
        138 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_56,
        )),
        139 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_57,
        )),
        140 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_58,
        )),
        142 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_59,
        )),
        143 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_60,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_144(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        148 | 155 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        152 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_19,
        )),
        149 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_36,
        )),
        147 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload3::visit_payload_47,
        )),
        150 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_48,
        )),
        151 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_49,
        )),
        154 => Some(crate::extrinsic::call::Payload::Empty),
        153 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload4::visit_payload_59,
        )),
        144 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_61,
        )),
        145 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_62,
        )),
        _ => None,
    }
}

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_156(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        156 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        157 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_24,
        )),
        161 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload2::visit_payload_26,
        )),
        166 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_63,
        )),
        167 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_64,
        )),
        160 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_65,
        )),
        163 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_66,
        )),
        _ => None,
    }
}
