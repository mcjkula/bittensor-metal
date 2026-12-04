//! The type `pallet_commitments.types.Data`.

use runtime_interface::registry::pallet_commitments::kind::Kind;

use crate::registry::pallet_commitments::kind::alternatives_0::{
    Raw1, Raw2, Raw3, Raw4, Raw5, Raw6, Raw7, Raw8, Raw9, Raw10,
};
use crate::registry::pallet_commitments::kind::alternatives_1::{
    Raw11, Raw12, Raw13, Raw14, Raw15, Raw16, Raw17, Raw18, Raw19, Raw20,
};
use crate::registry::pallet_commitments::kind::alternatives_2::{
    Raw21, Raw22, Raw23, Raw24, Raw25, Raw26, Raw27, Raw28, Raw29, Raw30,
};
use crate::registry::pallet_commitments::kind::alternatives_3::{
    Raw31, Raw32, Raw33, Raw34, Raw35, Raw36, Raw37, Raw38, Raw39, Raw40,
};
use crate::registry::pallet_commitments::kind::alternatives_4::{
    Raw41, Raw42, Raw43, Raw44, Raw45, Raw46, Raw47, Raw48, Raw49, Raw50,
};
use crate::registry::pallet_commitments::kind::alternatives_5::{
    Raw51, Raw52, Raw53, Raw54, Raw55, Raw56, Raw57, Raw58, Raw59, Raw60,
};
use crate::registry::pallet_commitments::kind::alternatives_6::{
    Raw61, Raw62, Raw63, Raw64, Raw65, Raw66, Raw67, Raw68, Raw69, Raw70,
};
use crate::registry::pallet_commitments::kind::alternatives_7::{
    Raw71, Raw72, Raw73, Raw74, Raw75, Raw76, Raw77, Raw78, Raw79, Raw80,
};
use crate::registry::pallet_commitments::kind::alternatives_8::{
    Raw81, Raw82, Raw83, Raw84, Raw85, Raw86, Raw87, Raw88, Raw89, Raw90,
};
use crate::registry::pallet_commitments::kind::alternatives_9::{
    Raw91, Raw92, Raw93, Raw94, Raw95, Raw96, Raw97, Raw98, Raw99, Raw100,
};
use crate::registry::pallet_commitments::kind::alternatives_10::{
    Raw101, Raw102, Raw103, Raw104, Raw105, Raw106, Raw107, Raw108, Raw109, Raw110,
};
use crate::registry::pallet_commitments::kind::alternatives_11::{
    Raw111, Raw112, Raw113, Raw114, Raw115, Raw116, Raw117, Raw118, Raw119, Raw120,
};
use crate::registry::pallet_commitments::kind::alternatives_12::{
    BlakeTwo256, Raw121, Raw122, Raw123, Raw124, Raw125, Raw126, Raw127, Raw128, Sha256,
};
use crate::registry::pallet_commitments::kind::alternatives_13::{
    BigRaw, Keccak256, ShaThree256, TimelockEncrypted, TimelockRevealFailed,
};

mod alternatives_0;
mod alternatives_1;
mod alternatives_10;
mod alternatives_11;
mod alternatives_12;
mod alternatives_13;
mod alternatives_2;
mod alternatives_3;
mod alternatives_4;
mod alternatives_5;
mod alternatives_6;
mod alternatives_7;
mod alternatives_8;
mod alternatives_9;

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
union Payload {
    /// The `Raw1` payload.
    raw1: Raw1,
    /// The `Raw2` payload.
    raw2: Raw2,
    /// The `Raw3` payload.
    raw3: Raw3,
    /// The `Raw4` payload.
    raw4: Raw4,
    /// The `Raw5` payload.
    raw5: Raw5,
    /// The `Raw6` payload.
    raw6: Raw6,
    /// The `Raw7` payload.
    raw7: Raw7,
    /// The `Raw8` payload.
    raw8: Raw8,
    /// The `Raw9` payload.
    raw9: Raw9,
    /// The `Raw10` payload.
    raw10: Raw10,
    /// The `Raw11` payload.
    raw11: Raw11,
    /// The `Raw12` payload.
    raw12: Raw12,
    /// The `Raw13` payload.
    raw13: Raw13,
    /// The `Raw14` payload.
    raw14: Raw14,
    /// The `Raw15` payload.
    raw15: Raw15,
    /// The `Raw16` payload.
    raw16: Raw16,
    /// The `Raw17` payload.
    raw17: Raw17,
    /// The `Raw18` payload.
    raw18: Raw18,
    /// The `Raw19` payload.
    raw19: Raw19,
    /// The `Raw20` payload.
    raw20: Raw20,
    /// The `Raw21` payload.
    raw21: Raw21,
    /// The `Raw22` payload.
    raw22: Raw22,
    /// The `Raw23` payload.
    raw23: Raw23,
    /// The `Raw24` payload.
    raw24: Raw24,
    /// The `Raw25` payload.
    raw25: Raw25,
    /// The `Raw26` payload.
    raw26: Raw26,
    /// The `Raw27` payload.
    raw27: Raw27,
    /// The `Raw28` payload.
    raw28: Raw28,
    /// The `Raw29` payload.
    raw29: Raw29,
    /// The `Raw30` payload.
    raw30: Raw30,
    /// The `Raw31` payload.
    raw31: Raw31,
    /// The `Raw32` payload.
    raw32: Raw32,
    /// The `Raw33` payload.
    raw33: Raw33,
    /// The `Raw34` payload.
    raw34: Raw34,
    /// The `Raw35` payload.
    raw35: Raw35,
    /// The `Raw36` payload.
    raw36: Raw36,
    /// The `Raw37` payload.
    raw37: Raw37,
    /// The `Raw38` payload.
    raw38: Raw38,
    /// The `Raw39` payload.
    raw39: Raw39,
    /// The `Raw40` payload.
    raw40: Raw40,
    /// The `Raw41` payload.
    raw41: Raw41,
    /// The `Raw42` payload.
    raw42: Raw42,
    /// The `Raw43` payload.
    raw43: Raw43,
    /// The `Raw44` payload.
    raw44: Raw44,
    /// The `Raw45` payload.
    raw45: Raw45,
    /// The `Raw46` payload.
    raw46: Raw46,
    /// The `Raw47` payload.
    raw47: Raw47,
    /// The `Raw48` payload.
    raw48: Raw48,
    /// The `Raw49` payload.
    raw49: Raw49,
    /// The `Raw50` payload.
    raw50: Raw50,
    /// The `Raw51` payload.
    raw51: Raw51,
    /// The `Raw52` payload.
    raw52: Raw52,
    /// The `Raw53` payload.
    raw53: Raw53,
    /// The `Raw54` payload.
    raw54: Raw54,
    /// The `Raw55` payload.
    raw55: Raw55,
    /// The `Raw56` payload.
    raw56: Raw56,
    /// The `Raw57` payload.
    raw57: Raw57,
    /// The `Raw58` payload.
    raw58: Raw58,
    /// The `Raw59` payload.
    raw59: Raw59,
    /// The `Raw60` payload.
    raw60: Raw60,
    /// The `Raw61` payload.
    raw61: Raw61,
    /// The `Raw62` payload.
    raw62: Raw62,
    /// The `Raw63` payload.
    raw63: Raw63,
    /// The `Raw64` payload.
    raw64: Raw64,
    /// The `Raw65` payload.
    raw65: Raw65,
    /// The `Raw66` payload.
    raw66: Raw66,
    /// The `Raw67` payload.
    raw67: Raw67,
    /// The `Raw68` payload.
    raw68: Raw68,
    /// The `Raw69` payload.
    raw69: Raw69,
    /// The `Raw70` payload.
    raw70: Raw70,
    /// The `Raw71` payload.
    raw71: Raw71,
    /// The `Raw72` payload.
    raw72: Raw72,
    /// The `Raw73` payload.
    raw73: Raw73,
    /// The `Raw74` payload.
    raw74: Raw74,
    /// The `Raw75` payload.
    raw75: Raw75,
    /// The `Raw76` payload.
    raw76: Raw76,
    /// The `Raw77` payload.
    raw77: Raw77,
    /// The `Raw78` payload.
    raw78: Raw78,
    /// The `Raw79` payload.
    raw79: Raw79,
    /// The `Raw80` payload.
    raw80: Raw80,
    /// The `Raw81` payload.
    raw81: Raw81,
    /// The `Raw82` payload.
    raw82: Raw82,
    /// The `Raw83` payload.
    raw83: Raw83,
    /// The `Raw84` payload.
    raw84: Raw84,
    /// The `Raw85` payload.
    raw85: Raw85,
    /// The `Raw86` payload.
    raw86: Raw86,
    /// The `Raw87` payload.
    raw87: Raw87,
    /// The `Raw88` payload.
    raw88: Raw88,
    /// The `Raw89` payload.
    raw89: Raw89,
    /// The `Raw90` payload.
    raw90: Raw90,
    /// The `Raw91` payload.
    raw91: Raw91,
    /// The `Raw92` payload.
    raw92: Raw92,
    /// The `Raw93` payload.
    raw93: Raw93,
    /// The `Raw94` payload.
    raw94: Raw94,
    /// The `Raw95` payload.
    raw95: Raw95,
    /// The `Raw96` payload.
    raw96: Raw96,
    /// The `Raw97` payload.
    raw97: Raw97,
    /// The `Raw98` payload.
    raw98: Raw98,
    /// The `Raw99` payload.
    raw99: Raw99,
    /// The `Raw100` payload.
    raw100: Raw100,
    /// The `Raw101` payload.
    raw101: Raw101,
    /// The `Raw102` payload.
    raw102: Raw102,
    /// The `Raw103` payload.
    raw103: Raw103,
    /// The `Raw104` payload.
    raw104: Raw104,
    /// The `Raw105` payload.
    raw105: Raw105,
    /// The `Raw106` payload.
    raw106: Raw106,
    /// The `Raw107` payload.
    raw107: Raw107,
    /// The `Raw108` payload.
    raw108: Raw108,
    /// The `Raw109` payload.
    raw109: Raw109,
    /// The `Raw110` payload.
    raw110: Raw110,
    /// The `Raw111` payload.
    raw111: Raw111,
    /// The `Raw112` payload.
    raw112: Raw112,
    /// The `Raw113` payload.
    raw113: Raw113,
    /// The `Raw114` payload.
    raw114: Raw114,
    /// The `Raw115` payload.
    raw115: Raw115,
    /// The `Raw116` payload.
    raw116: Raw116,
    /// The `Raw117` payload.
    raw117: Raw117,
    /// The `Raw118` payload.
    raw118: Raw118,
    /// The `Raw119` payload.
    raw119: Raw119,
    /// The `Raw120` payload.
    raw120: Raw120,
    /// The `Raw121` payload.
    raw121: Raw121,
    /// The `Raw122` payload.
    raw122: Raw122,
    /// The `Raw123` payload.
    raw123: Raw123,
    /// The `Raw124` payload.
    raw124: Raw124,
    /// The `Raw125` payload.
    raw125: Raw125,
    /// The `Raw126` payload.
    raw126: Raw126,
    /// The `Raw127` payload.
    raw127: Raw127,
    /// The `Raw128` payload.
    raw128: Raw128,
    /// The `BlakeTwo256` payload.
    blake_two256: BlakeTwo256,
    /// The `Sha256` payload.
    sha256: Sha256,
    /// The `Keccak256` payload.
    keccak256: Keccak256,
    /// The `ShaThree256` payload.
    sha_three256: ShaThree256,
    /// The `TimelockEncrypted` payload.
    timelock_encrypted: TimelockEncrypted,
    /// The `BigRaw` payload.
    big_raw: BigRaw,
    /// The `TimelockRevealFailed` payload.
    timelock_reveal_failed: TimelockRevealFailed,
    /// The initialized storage for the fieldless variants.
    inactive: [u8; 128],
}

const _: () = assert!(
    size_of::<Payload>() == 128 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct KindRecord {
    /// The SCALE variant index.
    kind: u8,
    /// The initialized bytes before the payload.
    padding: [u8; 7],
    /// The selected variant payload.
    value: Payload,
}

const _: () = assert!(
    size_of::<KindRecord>() == 136
        && align_of::<KindRecord>() == 8
        && core::mem::offset_of!(KindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Kind<'_>> for KindRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::registry::pallet_commitments::kind::Kind variant"
    )]
    fn from(event: Kind<'_>) -> Self {
        match event {
            Kind::None => Self { kind: 0, padding: [0; 7], value: Payload { inactive: [0; 128] } },
            Kind::Raw0 => Self { kind: 1, padding: [0; 7], value: Payload { inactive: [0; 128] } },
            Kind::Raw1(fields) => alternatives_0::publish_2(fields),
            Kind::Raw2(fields) => alternatives_0::publish_3(fields),
            Kind::Raw3(fields) => alternatives_0::publish_4(fields),
            Kind::Raw4(fields) => alternatives_0::publish_5(fields),
            Kind::Raw5(fields) => alternatives_0::publish_6(fields),
            Kind::Raw6(fields) => alternatives_0::publish_7(fields),
            Kind::Raw7(fields) => alternatives_0::publish_8(fields),
            Kind::Raw8(fields) => alternatives_0::publish_9(fields),
            Kind::Raw9(fields) => alternatives_0::publish_10(fields),
            Kind::Raw10(fields) => alternatives_0::publish_11(fields),
            Kind::Raw11(fields) => alternatives_1::publish_12(fields),
            Kind::Raw12(fields) => alternatives_1::publish_13(fields),
            Kind::Raw13(fields) => alternatives_1::publish_14(fields),
            Kind::Raw14(fields) => alternatives_1::publish_15(fields),
            Kind::Raw15(fields) => alternatives_1::publish_16(fields),
            Kind::Raw16(fields) => alternatives_1::publish_17(fields),
            Kind::Raw17(fields) => alternatives_1::publish_18(&fields),
            Kind::Raw18(fields) => alternatives_1::publish_19(&fields),
            Kind::Raw19(fields) => alternatives_1::publish_20(&fields),
            Kind::Raw20(fields) => alternatives_1::publish_21(&fields),
            Kind::Raw21(fields) => alternatives_2::publish_22(&fields),
            Kind::Raw22(fields) => alternatives_2::publish_23(&fields),
            Kind::Raw23(fields) => alternatives_2::publish_24(&fields),
            Kind::Raw24(fields) => alternatives_2::publish_25(&fields),
            Kind::Raw25(fields) => alternatives_2::publish_26(&fields),
            Kind::Raw26(fields) => alternatives_2::publish_27(&fields),
            Kind::Raw27(fields) => alternatives_2::publish_28(&fields),
            Kind::Raw28(fields) => alternatives_2::publish_29(&fields),
            Kind::Raw29(fields) => alternatives_2::publish_30(&fields),
            Kind::Raw30(fields) => alternatives_2::publish_31(&fields),
            Kind::Raw31(fields) => alternatives_3::publish_32(&fields),
            Kind::Raw32(fields) => alternatives_3::publish_33(&fields),
            Kind::Raw33(fields) => alternatives_3::publish_34(&fields),
            Kind::Raw34(fields) => alternatives_3::publish_35(&fields),
            Kind::Raw35(fields) => alternatives_3::publish_36(&fields),
            Kind::Raw36(fields) => alternatives_3::publish_37(&fields),
            Kind::Raw37(fields) => alternatives_3::publish_38(&fields),
            Kind::Raw38(fields) => alternatives_3::publish_39(&fields),
            Kind::Raw39(fields) => alternatives_3::publish_40(&fields),
            Kind::Raw40(fields) => alternatives_3::publish_41(&fields),
            Kind::Raw41(fields) => alternatives_4::publish_42(&fields),
            Kind::Raw42(fields) => alternatives_4::publish_43(&fields),
            Kind::Raw43(fields) => alternatives_4::publish_44(&fields),
            Kind::Raw44(fields) => alternatives_4::publish_45(&fields),
            Kind::Raw45(fields) => alternatives_4::publish_46(&fields),
            Kind::Raw46(fields) => alternatives_4::publish_47(&fields),
            Kind::Raw47(fields) => alternatives_4::publish_48(&fields),
            Kind::Raw48(fields) => alternatives_4::publish_49(&fields),
            Kind::Raw49(fields) => alternatives_4::publish_50(&fields),
            Kind::Raw50(fields) => alternatives_4::publish_51(&fields),
            Kind::Raw51(fields) => alternatives_5::publish_52(&fields),
            Kind::Raw52(fields) => alternatives_5::publish_53(&fields),
            Kind::Raw53(fields) => alternatives_5::publish_54(&fields),
            Kind::Raw54(fields) => alternatives_5::publish_55(&fields),
            Kind::Raw55(fields) => alternatives_5::publish_56(&fields),
            Kind::Raw56(fields) => alternatives_5::publish_57(&fields),
            Kind::Raw57(fields) => alternatives_5::publish_58(&fields),
            Kind::Raw58(fields) => alternatives_5::publish_59(&fields),
            Kind::Raw59(fields) => alternatives_5::publish_60(&fields),
            Kind::Raw60(fields) => alternatives_5::publish_61(&fields),
            Kind::Raw61(fields) => alternatives_6::publish_62(&fields),
            Kind::Raw62(fields) => alternatives_6::publish_63(&fields),
            Kind::Raw63(fields) => alternatives_6::publish_64(&fields),
            Kind::Raw64(fields) => alternatives_6::publish_65(&fields),
            Kind::Raw65(fields) => alternatives_6::publish_66(&fields),
            Kind::Raw66(fields) => alternatives_6::publish_67(&fields),
            Kind::Raw67(fields) => alternatives_6::publish_68(&fields),
            Kind::Raw68(fields) => alternatives_6::publish_69(&fields),
            Kind::Raw69(fields) => alternatives_6::publish_70(&fields),
            Kind::Raw70(fields) => alternatives_6::publish_71(&fields),
            Kind::Raw71(fields) => alternatives_7::publish_72(&fields),
            Kind::Raw72(fields) => alternatives_7::publish_73(&fields),
            Kind::Raw73(fields) => alternatives_7::publish_74(&fields),
            Kind::Raw74(fields) => alternatives_7::publish_75(&fields),
            Kind::Raw75(fields) => alternatives_7::publish_76(&fields),
            Kind::Raw76(fields) => alternatives_7::publish_77(&fields),
            Kind::Raw77(fields) => alternatives_7::publish_78(&fields),
            Kind::Raw78(fields) => alternatives_7::publish_79(&fields),
            Kind::Raw79(fields) => alternatives_7::publish_80(&fields),
            Kind::Raw80(fields) => alternatives_7::publish_81(&fields),
            Kind::Raw81(fields) => alternatives_8::publish_82(&fields),
            Kind::Raw82(fields) => alternatives_8::publish_83(&fields),
            Kind::Raw83(fields) => alternatives_8::publish_84(&fields),
            Kind::Raw84(fields) => alternatives_8::publish_85(&fields),
            Kind::Raw85(fields) => alternatives_8::publish_86(&fields),
            Kind::Raw86(fields) => alternatives_8::publish_87(&fields),
            Kind::Raw87(fields) => alternatives_8::publish_88(&fields),
            Kind::Raw88(fields) => alternatives_8::publish_89(&fields),
            Kind::Raw89(fields) => alternatives_8::publish_90(&fields),
            Kind::Raw90(fields) => alternatives_8::publish_91(&fields),
            Kind::Raw91(fields) => alternatives_9::publish_92(&fields),
            Kind::Raw92(fields) => alternatives_9::publish_93(&fields),
            Kind::Raw93(fields) => alternatives_9::publish_94(&fields),
            Kind::Raw94(fields) => alternatives_9::publish_95(&fields),
            Kind::Raw95(fields) => alternatives_9::publish_96(&fields),
            Kind::Raw96(fields) => alternatives_9::publish_97(&fields),
            Kind::Raw97(fields) => alternatives_9::publish_98(&fields),
            Kind::Raw98(fields) => alternatives_9::publish_99(&fields),
            Kind::Raw99(fields) => alternatives_9::publish_100(&fields),
            Kind::Raw100(fields) => alternatives_9::publish_101(&fields),
            Kind::Raw101(fields) => alternatives_10::publish_102(&fields),
            Kind::Raw102(fields) => alternatives_10::publish_103(&fields),
            Kind::Raw103(fields) => alternatives_10::publish_104(&fields),
            Kind::Raw104(fields) => alternatives_10::publish_105(&fields),
            Kind::Raw105(fields) => alternatives_10::publish_106(&fields),
            Kind::Raw106(fields) => alternatives_10::publish_107(&fields),
            Kind::Raw107(fields) => alternatives_10::publish_108(&fields),
            Kind::Raw108(fields) => alternatives_10::publish_109(&fields),
            Kind::Raw109(fields) => alternatives_10::publish_110(&fields),
            Kind::Raw110(fields) => alternatives_10::publish_111(&fields),
            Kind::Raw111(fields) => alternatives_11::publish_112(&fields),
            Kind::Raw112(fields) => alternatives_11::publish_113(&fields),
            Kind::Raw113(fields) => alternatives_11::publish_114(&fields),
            Kind::Raw114(fields) => alternatives_11::publish_115(&fields),
            Kind::Raw115(fields) => alternatives_11::publish_116(&fields),
            Kind::Raw116(fields) => alternatives_11::publish_117(&fields),
            Kind::Raw117(fields) => alternatives_11::publish_118(&fields),
            Kind::Raw118(fields) => alternatives_11::publish_119(&fields),
            Kind::Raw119(fields) => alternatives_11::publish_120(&fields),
            Kind::Raw120(fields) => alternatives_11::publish_121(&fields),
            Kind::Raw121(fields) => alternatives_12::publish_122(&fields),
            Kind::Raw122(fields) => alternatives_12::publish_123(&fields),
            Kind::Raw123(fields) => alternatives_12::publish_124(&fields),
            Kind::Raw124(fields) => alternatives_12::publish_125(&fields),
            Kind::Raw125(fields) => alternatives_12::publish_126(&fields),
            Kind::Raw126(fields) => alternatives_12::publish_127(&fields),
            Kind::Raw127(fields) => alternatives_12::publish_128(&fields),
            Kind::Raw128(fields) => alternatives_12::publish_129(&fields),
            Kind::BlakeTwo256(fields) => alternatives_12::publish_130(&fields),
            Kind::Sha256(fields) => alternatives_12::publish_131(&fields),
            Kind::Keccak256(fields) => alternatives_13::publish_132(&fields),
            Kind::ShaThree256(fields) => alternatives_13::publish_133(&fields),
            Kind::TimelockEncrypted(fields) => alternatives_13::publish_134(&fields),
            Kind::ResetBondsFlag => {
                Self { kind: 135, padding: [0; 7], value: Payload { inactive: [0; 128] } }
            }
            Kind::BigRaw(fields) => alternatives_13::publish_136(&fields),
            Kind::TimelockRevealFailed(fields) => alternatives_13::publish_137(&fields),
        }
    }
}
