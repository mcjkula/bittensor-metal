//! Tag selection for `BittensorMetalNodeSubtensorPalletSubtensorPalletCall`.

/// Selects the payload for an admitted C variant tag.
pub(crate) fn visit_payload_from_168(tag: u8) -> Option<crate::extrinsic::call::Payload> {
    match tag {
        178 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload1::visit_payload_17,
        )),
        168 | 176 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_67,
        )),
        175 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_68,
        )),
        177 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_69,
        )),
        169 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_70,
        )),
        170 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload5::visit_payload_71,
        )),
        171 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload6::visit_payload_72,
        )),
        172 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload6::visit_payload_73,
        )),
        173 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload6::visit_payload_74,
        )),
        174 => Some(crate::extrinsic::call::Payload::Fields(
            crate::extrinsic::call::type45_payload6::visit_payload_75,
        )),
        _ => None,
    }
}
