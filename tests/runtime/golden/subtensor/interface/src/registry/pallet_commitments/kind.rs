//! The type `pallet_commitments.types.Data`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::kind::payloads_0::{Raw1, Raw2, Raw3, Raw4, Raw5, Raw6};
use crate::registry::pallet_commitments::kind::payloads_1::{
    Raw7, Raw8, Raw9, Raw10, Raw11, Raw12, Raw13, Raw14,
};
use crate::registry::pallet_commitments::kind::payloads_2::{
    Raw15, Raw16, Raw17, Raw18, Raw19, Raw20, Raw21, Raw22,
};
use crate::registry::pallet_commitments::kind::payloads_3::{
    Raw23, Raw24, Raw25, Raw26, Raw27, Raw28, Raw29, Raw30,
};
use crate::registry::pallet_commitments::kind::payloads_4::{
    Raw31, Raw32, Raw33, Raw34, Raw35, Raw36, Raw37, Raw38,
};
use crate::registry::pallet_commitments::kind::payloads_5::{
    Raw39, Raw40, Raw41, Raw42, Raw43, Raw44, Raw45, Raw46,
};
use crate::registry::pallet_commitments::kind::payloads_6::{
    Raw47, Raw48, Raw49, Raw50, Raw51, Raw52, Raw53, Raw54,
};
use crate::registry::pallet_commitments::kind::payloads_7::{
    Raw55, Raw56, Raw57, Raw58, Raw59, Raw60, Raw61, Raw62,
};
use crate::registry::pallet_commitments::kind::payloads_8::{
    Raw63, Raw64, Raw65, Raw66, Raw67, Raw68, Raw69, Raw70,
};
use crate::registry::pallet_commitments::kind::payloads_9::{
    Raw71, Raw72, Raw73, Raw74, Raw75, Raw76, Raw77, Raw78,
};
use crate::registry::pallet_commitments::kind::payloads_10::{
    Raw79, Raw80, Raw81, Raw82, Raw83, Raw84, Raw85, Raw86,
};
use crate::registry::pallet_commitments::kind::payloads_11::{
    Raw87, Raw88, Raw89, Raw90, Raw91, Raw92, Raw93, Raw94,
};
use crate::registry::pallet_commitments::kind::payloads_12::{
    Raw95, Raw96, Raw97, Raw98, Raw99, Raw100, Raw101, Raw102,
};
use crate::registry::pallet_commitments::kind::payloads_13::{
    Raw103, Raw104, Raw105, Raw106, Raw107, Raw108, Raw109, Raw110,
};
use crate::registry::pallet_commitments::kind::payloads_14::{
    Raw111, Raw112, Raw113, Raw114, Raw115, Raw116, Raw117, Raw118,
};
use crate::registry::pallet_commitments::kind::payloads_15::{
    Raw119, Raw120, Raw121, Raw122, Raw123, Raw124, Raw125, Raw126,
};
use crate::registry::pallet_commitments::kind::payloads_16::{
    BlakeTwo256, Keccak256, Raw127, Raw128, Sha256, ShaThree256, TimelockEncrypted,
};
use crate::registry::pallet_commitments::kind::payloads_17::{BigRaw, TimelockRevealFailed};

pub mod payloads_0;
pub mod payloads_1;
pub mod payloads_10;
pub mod payloads_11;
pub mod payloads_12;
pub mod payloads_13;
pub mod payloads_14;
pub mod payloads_15;
pub mod payloads_16;
pub mod payloads_17;
pub mod payloads_2;
pub mod payloads_3;
pub mod payloads_4;
pub mod payloads_5;
pub mod payloads_6;
pub mod payloads_7;
pub mod payloads_8;
pub mod payloads_9;
mod tags_0;
mod tags_112;
mod tags_128;
mod tags_16;
mod tags_32;
mod tags_48;
mod tags_64;
mod tags_80;
mod tags_96;

/// The SCALE variants of `pallet_commitments.types.Data`.
#[derive(Debug, Clone, Copy)]
pub enum Kind<'input> {
    /// The upstream `None` variant.
    None,
    /// The upstream `Raw0` variant.
    Raw0,
    /// The upstream `Raw1` variant.
    Raw1(Raw1),
    /// The upstream `Raw2` variant.
    Raw2(Raw2),
    /// The upstream `Raw3` variant.
    Raw3(Raw3),
    /// The upstream `Raw4` variant.
    Raw4(Raw4),
    /// The upstream `Raw5` variant.
    Raw5(Raw5),
    /// The upstream `Raw6` variant.
    Raw6(Raw6),
    /// The upstream `Raw7` variant.
    Raw7(Raw7),
    /// The upstream `Raw8` variant.
    Raw8(Raw8),
    /// The upstream `Raw9` variant.
    Raw9(Raw9),
    /// The upstream `Raw10` variant.
    Raw10(Raw10),
    /// The upstream `Raw11` variant.
    Raw11(Raw11),
    /// The upstream `Raw12` variant.
    Raw12(Raw12),
    /// The upstream `Raw13` variant.
    Raw13(Raw13),
    /// The upstream `Raw14` variant.
    Raw14(Raw14),
    /// The upstream `Raw15` variant.
    Raw15(Raw15),
    /// The upstream `Raw16` variant.
    Raw16(Raw16),
    /// The upstream `Raw17` variant.
    Raw17(Raw17),
    /// The upstream `Raw18` variant.
    Raw18(Raw18),
    /// The upstream `Raw19` variant.
    Raw19(Raw19),
    /// The upstream `Raw20` variant.
    Raw20(Raw20),
    /// The upstream `Raw21` variant.
    Raw21(Raw21),
    /// The upstream `Raw22` variant.
    Raw22(Raw22),
    /// The upstream `Raw23` variant.
    Raw23(Raw23),
    /// The upstream `Raw24` variant.
    Raw24(Raw24),
    /// The upstream `Raw25` variant.
    Raw25(Raw25),
    /// The upstream `Raw26` variant.
    Raw26(Raw26),
    /// The upstream `Raw27` variant.
    Raw27(Raw27),
    /// The upstream `Raw28` variant.
    Raw28(Raw28),
    /// The upstream `Raw29` variant.
    Raw29(Raw29),
    /// The upstream `Raw30` variant.
    Raw30(Raw30),
    /// The upstream `Raw31` variant.
    Raw31(Raw31),
    /// The upstream `Raw32` variant.
    Raw32(Raw32),
    /// The upstream `Raw33` variant.
    Raw33(Raw33),
    /// The upstream `Raw34` variant.
    Raw34(Raw34),
    /// The upstream `Raw35` variant.
    Raw35(Raw35),
    /// The upstream `Raw36` variant.
    Raw36(Raw36),
    /// The upstream `Raw37` variant.
    Raw37(Raw37),
    /// The upstream `Raw38` variant.
    Raw38(Raw38),
    /// The upstream `Raw39` variant.
    Raw39(Raw39),
    /// The upstream `Raw40` variant.
    Raw40(Raw40),
    /// The upstream `Raw41` variant.
    Raw41(Raw41),
    /// The upstream `Raw42` variant.
    Raw42(Raw42),
    /// The upstream `Raw43` variant.
    Raw43(Raw43),
    /// The upstream `Raw44` variant.
    Raw44(Raw44),
    /// The upstream `Raw45` variant.
    Raw45(Raw45),
    /// The upstream `Raw46` variant.
    Raw46(Raw46),
    /// The upstream `Raw47` variant.
    Raw47(Raw47),
    /// The upstream `Raw48` variant.
    Raw48(Raw48),
    /// The upstream `Raw49` variant.
    Raw49(Raw49),
    /// The upstream `Raw50` variant.
    Raw50(Raw50),
    /// The upstream `Raw51` variant.
    Raw51(Raw51),
    /// The upstream `Raw52` variant.
    Raw52(Raw52),
    /// The upstream `Raw53` variant.
    Raw53(Raw53),
    /// The upstream `Raw54` variant.
    Raw54(Raw54),
    /// The upstream `Raw55` variant.
    Raw55(Raw55),
    /// The upstream `Raw56` variant.
    Raw56(Raw56),
    /// The upstream `Raw57` variant.
    Raw57(Raw57),
    /// The upstream `Raw58` variant.
    Raw58(Raw58),
    /// The upstream `Raw59` variant.
    Raw59(Raw59),
    /// The upstream `Raw60` variant.
    Raw60(Raw60),
    /// The upstream `Raw61` variant.
    Raw61(Raw61),
    /// The upstream `Raw62` variant.
    Raw62(Raw62),
    /// The upstream `Raw63` variant.
    Raw63(Raw63),
    /// The upstream `Raw64` variant.
    Raw64(Raw64),
    /// The upstream `Raw65` variant.
    Raw65(Raw65),
    /// The upstream `Raw66` variant.
    Raw66(Raw66),
    /// The upstream `Raw67` variant.
    Raw67(Raw67),
    /// The upstream `Raw68` variant.
    Raw68(Raw68),
    /// The upstream `Raw69` variant.
    Raw69(Raw69),
    /// The upstream `Raw70` variant.
    Raw70(Raw70),
    /// The upstream `Raw71` variant.
    Raw71(Raw71),
    /// The upstream `Raw72` variant.
    Raw72(Raw72),
    /// The upstream `Raw73` variant.
    Raw73(Raw73),
    /// The upstream `Raw74` variant.
    Raw74(Raw74),
    /// The upstream `Raw75` variant.
    Raw75(Raw75),
    /// The upstream `Raw76` variant.
    Raw76(Raw76),
    /// The upstream `Raw77` variant.
    Raw77(Raw77),
    /// The upstream `Raw78` variant.
    Raw78(Raw78),
    /// The upstream `Raw79` variant.
    Raw79(Raw79),
    /// The upstream `Raw80` variant.
    Raw80(Raw80),
    /// The upstream `Raw81` variant.
    Raw81(Raw81),
    /// The upstream `Raw82` variant.
    Raw82(Raw82),
    /// The upstream `Raw83` variant.
    Raw83(Raw83),
    /// The upstream `Raw84` variant.
    Raw84(Raw84),
    /// The upstream `Raw85` variant.
    Raw85(Raw85),
    /// The upstream `Raw86` variant.
    Raw86(Raw86),
    /// The upstream `Raw87` variant.
    Raw87(Raw87),
    /// The upstream `Raw88` variant.
    Raw88(Raw88),
    /// The upstream `Raw89` variant.
    Raw89(Raw89),
    /// The upstream `Raw90` variant.
    Raw90(Raw90),
    /// The upstream `Raw91` variant.
    Raw91(Raw91),
    /// The upstream `Raw92` variant.
    Raw92(Raw92),
    /// The upstream `Raw93` variant.
    Raw93(Raw93),
    /// The upstream `Raw94` variant.
    Raw94(Raw94),
    /// The upstream `Raw95` variant.
    Raw95(Raw95),
    /// The upstream `Raw96` variant.
    Raw96(Raw96),
    /// The upstream `Raw97` variant.
    Raw97(Raw97),
    /// The upstream `Raw98` variant.
    Raw98(Raw98),
    /// The upstream `Raw99` variant.
    Raw99(Raw99),
    /// The upstream `Raw100` variant.
    Raw100(Raw100),
    /// The upstream `Raw101` variant.
    Raw101(Raw101),
    /// The upstream `Raw102` variant.
    Raw102(Raw102),
    /// The upstream `Raw103` variant.
    Raw103(Raw103),
    /// The upstream `Raw104` variant.
    Raw104(Raw104),
    /// The upstream `Raw105` variant.
    Raw105(Raw105),
    /// The upstream `Raw106` variant.
    Raw106(Raw106),
    /// The upstream `Raw107` variant.
    Raw107(Raw107),
    /// The upstream `Raw108` variant.
    Raw108(Raw108),
    /// The upstream `Raw109` variant.
    Raw109(Raw109),
    /// The upstream `Raw110` variant.
    Raw110(Raw110),
    /// The upstream `Raw111` variant.
    Raw111(Raw111),
    /// The upstream `Raw112` variant.
    Raw112(Raw112),
    /// The upstream `Raw113` variant.
    Raw113(Raw113),
    /// The upstream `Raw114` variant.
    Raw114(Raw114),
    /// The upstream `Raw115` variant.
    Raw115(Raw115),
    /// The upstream `Raw116` variant.
    Raw116(Raw116),
    /// The upstream `Raw117` variant.
    Raw117(Raw117),
    /// The upstream `Raw118` variant.
    Raw118(Raw118),
    /// The upstream `Raw119` variant.
    Raw119(Raw119),
    /// The upstream `Raw120` variant.
    Raw120(Raw120),
    /// The upstream `Raw121` variant.
    Raw121(Raw121),
    /// The upstream `Raw122` variant.
    Raw122(Raw122),
    /// The upstream `Raw123` variant.
    Raw123(Raw123),
    /// The upstream `Raw124` variant.
    Raw124(Raw124),
    /// The upstream `Raw125` variant.
    Raw125(Raw125),
    /// The upstream `Raw126` variant.
    Raw126(Raw126),
    /// The upstream `Raw127` variant.
    Raw127(Raw127),
    /// The upstream `Raw128` variant.
    Raw128(Raw128),
    /// The upstream `BlakeTwo256` variant.
    BlakeTwo256(BlakeTwo256),
    /// The upstream `Sha256` variant.
    Sha256(Sha256),
    /// The upstream `Keccak256` variant.
    Keccak256(Keccak256),
    /// The upstream `ShaThree256` variant.
    ShaThree256(ShaThree256),
    /// The upstream `TimelockEncrypted` variant.
    TimelockEncrypted(TimelockEncrypted<'input>),
    /// The upstream `ResetBondsFlag` variant.
    ResetBondsFlag,
    /// The upstream `BigRaw` variant.
    BigRaw(BigRaw<'input>),
    /// The upstream `TimelockRevealFailed` variant.
    TimelockRevealFailed(TimelockRevealFailed<'input>),
}

/// Reads one variant from the front of the input.
pub fn read(input: &[u8]) -> Result<(Kind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0..=15 => tags_0::read(tag, rest),
        16..=31 => tags_16::read(tag, rest),
        32..=47 => tags_32::read(tag, rest),
        48..=63 => tags_48::read(tag, rest),
        64..=79 => tags_64::read(tag, rest),
        80..=95 => tags_80::read(tag, rest),
        96..=111 => tags_96::read(tag, rest),
        112..=127 => tags_112::read(tag, rest),
        128..=143 => tags_128::read(tag, rest),
        _ => Err(DecodeError::InvalidTag),
    }
}
