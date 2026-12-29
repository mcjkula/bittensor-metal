//! The hash to G1 of RFC 9380: `expand_message_xmd` with SHA-256, the
//! simplified SWU map to a curve 11-isogenous to G1, the isogeny, and the
//! clearing of the cofactor by multiplication by 1 - x.

use bittensor_crypto::hash::sha2::{self, Sha256};
use bittensor_timing::{Choice, DataIndependentTiming};

use crate::bls12_381::field::{Fp, InverseError};
use crate::bls12_381::group::g1::{self, SubgroupPoint};
use crate::bls12_381::jacobian::{Arithmetic as _, PublicField as _, TimingArithmetic as _};

/// Elements of Fp that `hash_to_field` derives from a message.
const FIELD_ELEMENTS: usize = 2;

/// Bytes of the expansion that one element of Fp reduces.
const ELEMENT_BYTES: usize = 64;

/// Bytes that `expand_message_xmd` writes for two elements of Fp.
pub const UNIFORM_BYTES: usize = FIELD_ELEMENTS * ELEMENT_BYTES;

/// The longest domain separation tag that `expand_message_xmd` takes, in bytes.
const MAX_DST_BYTES: usize = 255;

/// The constant A' of the isogenous curve, in Montgomery form.
pub const SWU_A: Fp = Fp::from_montgomery(&[
    0x2F65_AA0E_9AF5_AA51,
    0x8646_4C2D_1E84_16C3,
    0xB85C_E591_B7BD_31E2,
    0x27E1_1C91_B5F2_4E7C,
    0x2837_6EDA_6BFC_1835,
    0x1554_55C3_E507_1D85,
]);

/// The constant B' of the isogenous curve, in Montgomery form.
pub const SWU_B: Fp = Fp::from_montgomery(&[
    0xFB99_6971_FE22_A1E0,
    0x9AA9_3EB3_5B74_2D6F,
    0x8C47_6013_DE99_C5C4,
    0x873E_27C3_A221_E571,
    0xCA72_B5E4_5A52_D888,
    0x0682_4061_418A_386B,
]);

/// The constant Z = 11 of the simplified SWU map, in Montgomery form.
pub const SWU_Z: Fp = Fp::from_montgomery(&[
    0x886C_0000_0023_FFDC,
    0x0F70_008D_3090_001D,
    0x7767_2417_ED58_28C3,
    0x9DAC_23E9_43DC_1740,
    0x5055_3F1B_9C13_1521,
    0x078C_712F_BE0A_B6E8,
]);

/// sqrt(-Z^3), in Montgomery form.
const SQRT_MINUS_Z_CUBED: Fp = Fp::from_montgomery(&[
    0x43B5_71CA_D321_5F1F,
    0xCCB4_60EF_1C70_2DC2,
    0x742D_884F_4F97_100B,
    0xDB2C_3E32_38A3_382B,
    0xE40F_3FA1_3FCE_8F88,
    0x0073_A2AF_9892_A2FF,
]);

/// The coefficients of the numerator of x of the isogeny, lowest first, in Montgomery form.
const X_NUMERATOR: [Fp; 12] = [
    Fp::from_montgomery(&[
        0x4D18_B6F3_AF00_131C,
        0x19FA_2197_93FE_E28C,
        0x3F28_85F1_467F_19AE,
        0x23DC_EA34_F2FF_B304,
        0xD15B_58D2_FFC0_0054,
        0x0913_BE20_0A20_BEF4,
    ]),
    Fp::from_montgomery(&[
        0x8989_8538_5CDB_BD8B,
        0x3C79_E43C_C7D9_66AA,
        0x1597_E193_F4CD_233A,
        0x8637_EF1E_4D66_23AD,
        0x11B2_2DEE_D20D_827B,
        0x0709_7BC5_9987_84AD,
    ]),
    Fp::from_montgomery(&[
        0xA542_583A_480B_664B,
        0xFC71_69C0_26E5_68C6,
        0x5BA2_EF31_4ED8_B5A6,
        0x5B54_91C0_5102_F0E7,
        0xDF6E_9970_7D2A_0079,
        0x0784_151E_D760_5524,
    ]),
    Fp::from_montgomery(&[
        0x494E_2128_70F7_2741,
        0xAB9B_E52F_BDA4_3021,
        0x26F5_5779_94E3_4C3D,
        0x049D_FEE8_2AEF_BD60,
        0x65DA_DD78_2850_5289,
        0x0E93_D431_EA01_1AEB,
    ]),
    Fp::from_montgomery(&[
        0x90EE_774B_D6A7_4D45,
        0x7ADA_1C8A_41BF_B185,
        0x0F1A_8953_B325_F464,
        0x104C_2421_1BE4_805C,
        0x1691_39D3_19EA_7A8F,
        0x09F2_0EAD_8E53_2BF6,
    ]),
    Fp::from_montgomery(&[
        0x6DDD_93E2_F436_26B7,
        0xA548_2C9A_A1CC_D7BD,
        0x1432_4563_1883_F4BD,
        0x2E0A_94CC_F77E_C0DB,
        0xB028_2D48_0E56_489F,
        0x18F4_BFCB_B436_8929,
    ]),
    Fp::from_montgomery(&[
        0x23C5_F0C9_5340_2DFD,
        0x7A43_FF69_58CE_4FE9,
        0x2C39_0D3D_2DA5_DF63,
        0xD0DF_5C98_E1F9_D70F,
        0xFFD8_9869_A572_B297,
        0x1277_FFC7_2F25_E8FE,
    ]),
    Fp::from_montgomery(&[
        0x79F4_F049_0F06_A8A6,
        0x85F8_94A8_8030_FD81,
        0x12DA_3054_B18B_6410,
        0xE2A5_7F65_0588_0D65,
        0xBBA0_74F2_60E4_00F1,
        0x08B7_6279_F621_D028,
    ]),
    Fp::from_montgomery(&[
        0xE672_45BA_78D5_B00B,
        0x8456_BA9A_1F18_6475,
        0x7888_BFF6_E6B3_3BB4,
        0xE215_85B9_A30F_86CB,
        0x05A6_9CDC_EF55_FEEE,
        0x09E6_99DD_9ADF_A5AC,
    ]),
    Fp::from_montgomery(&[
        0x0DE5_C357_BFF5_7107,
        0x0A0D_B4AE_6B1A_10B2,
        0xE256_BB67_B3B3_CD8D,
        0x8AD4_5657_4E9D_B24F,
        0x0443_915F_50FD_4179,
        0x098C_4BF7_DE8B_6375,
    ]),
    Fp::from_montgomery(&[
        0xE6B0_617E_7DD9_29C7,
        0xFE6E_37D4_4253_7375,
        0x1DAF_DEDA_137A_489E,
        0xE4EF_D1AD_3F76_7CEB,
        0x4A51_D866_7F0F_E1CF,
        0x054F_DF4B_BF1D_821C,
    ]),
    Fp::from_montgomery(&[
        0x72DB_2A50_658D_767B,
        0x8ABF_91FA_A257_B3D5,
        0xE969_D683_3764_AB47,
        0x4641_7014_2A10_09EB,
        0xB14F_01AA_DB30_BE2F,
        0x18AE_6A85_6F40_715D,
    ]),
];

/// The coefficients of the denominator of x of the isogeny, lowest first, in Montgomery form.
const X_DENOMINATOR: [Fp; 11] = [
    Fp::from_montgomery(&[
        0xB962_A077_FDB0_F945,
        0xA6A9_740F_EFDA_13A0,
        0xC14D_568C_3ED6_C544,
        0xB43F_C37B_908B_133E,
        0x9C0B_3AC9_2959_9016,
        0x0165_AA6C_93AD_115F,
    ]),
    Fp::from_montgomery(&[
        0x2327_9A3B_A506_C1D9,
        0x92CF_CA0A_9465_176A,
        0x3B29_4AB1_3755_F0FF,
        0x116D_DA1C_5070_AE93,
        0xED45_3092_4CEC_2045,
        0x0833_83D6_ED81_F1CE,
    ]),
    Fp::from_montgomery(&[
        0x9885_C2A6_449F_ECFC,
        0x4A2B_54CC_D377_33F0,
        0x17DA_9FFD_8738_C142,
        0xA0FB_A727_32B3_FAFD,
        0xFF36_4F36_E54B_6812,
        0x0F29_C13C_6605_23E2,
    ]),
    Fp::from_montgomery(&[
        0xE349_CC11_8278_F041,
        0xD487_228F_2F32_04FB,
        0xC9D3_2584_9ADE_5150,
        0x43A9_2BD6_9C15_C2DF,
        0x1C2C_7844_BC41_7BE4,
        0x1202_5184_F407_440C,
    ]),
    Fp::from_montgomery(&[
        0x587F_65AE_6ACB_057B,
        0x1444_EF32_5140_201F,
        0xFBF9_95E7_1270_DA49,
        0xCCDA_0660_7243_6A42,
        0x7408_904F_0F18_6BB2,
        0x13B9_3C63_EDF6_C015,
    ]),
    Fp::from_montgomery(&[
        0xFB91_8622_CD14_1920,
        0x4A4C_6442_3ECA_DDB4,
        0x0BEB_2329_27F7_FB26,
        0x30F9_4DF6_F83A_3DC2,
        0xAEED_D424_D780_F388,
        0x06CC_402D_D594_BBEB,
    ]),
    Fp::from_montgomery(&[
        0xD41F_7611_51B2_3F8F,
        0x32A9_2465_4357_19B3,
        0x64F4_36E8_88C6_2CB9,
        0xDF70_A9A1_F757_C6E4,
        0x6933_A38D_5B59_4C81,
        0x0C6F_7F72_37B4_6606,
    ]),
    Fp::from_montgomery(&[
        0x693C_0874_7876_C8F7,
        0x22C9_850B_F9CF_80F0,
        0x8E90_71DA_B950_C124,
        0x89BC_62D6_1C7B_AF23,
        0xBC6B_E2D8_DAD5_7C23,
        0x1791_6987_AA14_A122,
    ]),
    Fp::from_montgomery(&[
        0x1BE3_FF43_9C13_16FD,
        0x9965_243A_7571_DFA7,
        0xC7F7_F629_62F5_CD81,
        0x32C6_AA9A_F394_361C,
        0xBBC2_EE18_E1C2_27F4,
        0x0C10_2CBA_C531_BB34,
    ]),
    Fp::from_montgomery(&[
        0x9976_14C9_7BAC_BF07,
        0x61F8_6372_B991_92C0,
        0x5B8C_95FC_1435_3FC3,
        0xCA2B_066C_2A87_492F,
        0x1617_8F5B_BF69_8711,
        0x12A6_DCD7_F0F4_E0E8,
    ]),
    Fp::from_montgomery(&[
        0x7609_0000_0002_FFFD,
        0xEBF4_000B_C40C_0002,
        0x5F48_9857_53C7_58BA,
        0x77CE_5853_7052_5745,
        0x5C07_1A97_A256_EC6D,
        0x15F6_5EC3_FA80_E493,
    ]),
];

/// The coefficients of the numerator of y of the isogeny, lowest first, in Montgomery form.
const Y_NUMERATOR: [Fp; 16] = [
    Fp::from_montgomery(&[
        0x2B56_7FF3_E283_7267,
        0x1D4D_9E57_B958_A767,
        0xCE02_8FEA_04BD_7373,
        0xCC31_A30A_0B6C_D3DF,
        0x7D7B_18A6_8269_2693,
        0x0D30_0744_D42A_0310,
    ]),
    Fp::from_montgomery(&[
        0x99C2_555F_A542_493F,
        0xFE7F_53CC_4874_F878,
        0x5DF0_608B_8F97_608A,
        0x14E0_3832_052B_49C8,
        0x7063_26A6_957D_D5A4,
        0x0A8D_ADD9_C241_4555,
    ]),
    Fp::from_montgomery(&[
        0x13D9_4292_2A5C_F63A,
        0x357E_33E3_6E26_1E7D,
        0xCF05_A27C_8456_088D,
        0x0000_BD1D_E7BA_50F0,
        0x83D0_C753_2F8C_1FDE,
        0x13F7_0BF3_8BBF_2905,
    ]),
    Fp::from_montgomery(&[
        0x5C57_FD95_BFAF_BDBB,
        0x28A3_59A6_5E54_1707,
        0x3983_CEB4_F636_0B6D,
        0xAFE1_9FF6_F97E_6D53,
        0xB346_8F45_5019_2BF7,
        0x0BB6_CDE4_9D8B_A257,
    ]),
    Fp::from_montgomery(&[
        0x590B_62C7_FF8A_513F,
        0x314B_4CE3_72CA_CEFD,
        0x6BEF_32CE_94B8_A800,
        0x6DDF_84A0_9571_3D5F,
        0x64EA_CE4C_B098_2191,
        0x0386_213C_651B_888D,
    ]),
    Fp::from_montgomery(&[
        0xA531_0A31_111B_BCDD,
        0xA14A_C0F5_DA14_8982,
        0xF9AD_9CC9_5423_D2E9,
        0xAA6E_C095_283E_E4A7,
        0xCF5B_1F02_2E1C_9107,
        0x01FD_DF5A_ED88_1793,
    ]),
    Fp::from_montgomery(&[
        0x65A5_72B0_D7A7_D950,
        0xE25C_2D81_8347_3A19,
        0xC2FC_EBE7_CB87_7DBD,
        0x05B2_D36C_769A_89B0,
        0xBA12_961B_E86E_9EFB,
        0x07EB_1B29_C1DF_DE1F,
    ]),
    Fp::from_montgomery(&[
        0x93E0_9572_F7C4_CD24,
        0x364E_9290_7679_5091,
        0x8569_467E_68AF_51B5,
        0xA47D_A894_39F5_340F,
        0xF4FA_9180_82E4_4D64,
        0x0AD5_2BA3_E669_5A79,
    ]),
    Fp::from_montgomery(&[
        0x9114_2984_4E0D_5F54,
        0xD03F_51A3_516B_B233,
        0x3D58_7E56_4053_6E66,
        0xFA86_D2A3_A9A7_3482,
        0xA90E_D5AD_F1ED_5537,
        0x149C_9C32_6A5E_7393,
    ]),
    Fp::from_montgomery(&[
        0x462B_BEB0_3C12_921A,
        0xDC9A_F5FA_0A27_4A17,
        0x9A55_8EBD_E836_EBED,
        0x649E_F8F1_1A4F_AE46,
        0x8100_E165_2B3C_DC62,
        0x1862_BD62_C291_DACB,
    ]),
    Fp::from_montgomery(&[
        0x05C9_B8CA_89F1_2C26,
        0x0194_160F_A9B9_AC4F,
        0x6A64_3D5A_6879_FA2C,
        0x1466_5BDD_8846_E19D,
        0xBB1D_0D53_AF3F_F6BF,
        0x12C7_E1C3_B289_62E5,
    ]),
    Fp::from_montgomery(&[
        0xB55E_BF90_0B8A_3E17,
        0xFEDC_77EC_1A92_01C4,
        0x1F07_DB10_EA1A_4DF4,
        0x0DFB_D15D_C41A_594D,
        0x3895_47F2_334A_5391,
        0x0241_9F98_1658_71A4,
    ]),
    Fp::from_montgomery(&[
        0xB416_AF00_0745_FC20,
        0x8E56_3E9D_1EA6_D0F5,
        0x7C76_3E17_763A_0652,
        0x0145_8EF0_159E_BBEF,
        0x8346_FE42_1F96_BB13,
        0x0D2D_7B82_9CE3_24D2,
    ]),
    Fp::from_montgomery(&[
        0x9309_6BB5_38D6_4615,
        0x6F2A_2619_951D_823A,
        0x8F66_B3EA_5951_4FA4,
        0xF563_E637_04F7_092F,
        0x724B_136C_4CF2_D9FA,
        0x0469_59CF_CFD0_BF49,
    ]),
    Fp::from_montgomery(&[
        0xEA74_8D4B_6E40_5346,
        0x91E9_079C_2C02_D58F,
        0x4106_4965_946D_9B59,
        0xA067_31F1_D2BB_E1EE,
        0x07F8_97E2_67A3_3F1B,
        0x1017_2909_1921_0E5F,
    ]),
    Fp::from_montgomery(&[
        0x872A_A6C1_7D98_5097,
        0xEECC_5316_1264_562A,
        0x07AF_E37A_FFF5_5002,
        0x5475_9078_E5BE_6838,
        0xC4B9_2D15_DB8A_CCA8,
        0x106D_87D1_B51D_13B9,
    ]),
];

/// The coefficients of the denominator of y of the isogeny, lowest first, in Montgomery form.
const Y_DENOMINATOR: [Fp; 16] = [
    Fp::from_montgomery(&[
        0xEB6C_359D_47E5_2B1C,
        0x18EF_5F8A_1063_4D60,
        0xDDFA_71A0_889D_5B7E,
        0x723E_71DC_C5FC_1323,
        0x52F4_5700_B70D_5C69,
        0x0A8B_981E_E476_91F1,
    ]),
    Fp::from_montgomery(&[
        0x616A_3C4F_5535_B9FB,
        0x6F5F_0373_95DB_D911,
        0xF25F_4CC5_E35C_65DA,
        0x3E50_DFFE_A3C6_2658,
        0x6A33_DCA5_2356_0776,
        0x0FAD_EFF7_7B6B_FE3E,
    ]),
    Fp::from_montgomery(&[
        0x2BE9_B66D_F470_059C,
        0x24A2_C159_A3D3_6742,
        0x115D_BE7A_D10C_2A37,
        0xB663_4A65_2EE5_884D,
        0x04FE_8BB2_B8D8_1AF4,
        0x01C2_A7A2_56FE_9C41,
    ]),
    Fp::from_montgomery(&[
        0xF27B_F8EF_3B75_A386,
        0x898B_3674_76C9_073F,
        0x2448_2E6B_8C2F_4E5F,
        0xC8E0_BBD6_FE11_0806,
        0x59B0_C17F_7631_448A,
        0x1103_7CD5_8B3D_BFBD,
    ]),
    Fp::from_montgomery(&[
        0x31C7_912E_A267_EEC6,
        0x1DBF_6F1C_5FCD_B700,
        0xD30D_4FE3_BA86_FDB1,
        0x3CAE_528F_BEE9_A2A4,
        0xB1CC_E69B_6AA9_AD9A,
        0x0443_93BB_632D_94FB,
    ]),
    Fp::from_montgomery(&[
        0xC66E_F6EF_EEB5_C7E8,
        0x9824_C289_DD72_BB55,
        0x71B1_A4D2_F119_981D,
        0x104F_C1AA_FB09_19CC,
        0x0E49_DF01_D942_A628,
        0x096C_3A09_7732_72D4,
    ]),
    Fp::from_montgomery(&[
        0x9ABC_11EB_5FAD_EFF4,
        0x32DC_A50A_8857_28F0,
        0xFB1F_A372_1569_734C,
        0xC4B7_6271_EA65_06B3,
        0xD466_A755_99CE_728E,
        0x0C81_D464_5F4C_B6ED,
    ]),
    Fp::from_montgomery(&[
        0x4199_F10E_5B8B_E45B,
        0xDA64_E495_B1E8_7930,
        0xCB35_3EFE_9B33_E4FF,
        0x9E9E_FB24_AA64_24C6,
        0xF08D_3368_0A23_7465,
        0x0D33_7802_3E4C_7406,
    ]),
    Fp::from_montgomery(&[
        0x7EB4_AE92_EC74_D3A5,
        0xC341_B4AA_9FAC_3497,
        0x5BE6_0389_9E90_7687,
        0x03BF_D9CC_A75C_BDEB,
        0x564C_2935_A96B_FA93,
        0x0EF3_C333_71E2_FDB5,
    ]),
    Fp::from_montgomery(&[
        0x7EE9_1FD4_49F6_AC2E,
        0xE5D5_BD5C_B935_7A30,
        0x773A_8CA5_196B_1380,
        0xD0FD_A172_174E_D023,
        0x6CB9_5E0F_A776_AEAD,
        0x0D22_D5A4_0CEC_7CFF,
    ]),
    Fp::from_montgomery(&[
        0xF727_E092_85FD_8519,
        0xDC9D_55A8_3017_897B,
        0x7549_D8BD_0578_94AE,
        0x1784_1961_3D90_D8F8,
        0xFCE9_5EBD_EB5B_490A,
        0x0467_FFAE_F23F_C49E,
    ]),
    Fp::from_montgomery(&[
        0xC176_9E6A_7C38_5F1B,
        0x79BC_930D_EAC0_1C03,
        0x5461_C75A_23ED_E3B5,
        0x6E20_829E_5C23_0C45,
        0x828E_0F1E_772A_53CD,
        0x116A_EFA7_4912_7BFF,
    ]),
    Fp::from_montgomery(&[
        0x101C_10BF_2744_C10A,
        0xBBF1_8D05_3A6A_3154,
        0xA0EC_F39E_F026_F602,
        0xFC00_9D49_96DC_5153,
        0xB900_0209_D5BD_08D3,
        0x189E_5FE4_470C_D73C,
    ]),
    Fp::from_montgomery(&[
        0x7EBD_546C_A157_5ED2,
        0xE47D_5A98_1D08_1B55,
        0x57B2_B625_B6D4_CA21,
        0xB0A1_BA04_2285_20CC,
        0x9873_8983_C210_7FF3,
        0x13DD_DBC4_799D_81D6,
    ]),
    Fp::from_montgomery(&[
        0x0931_9F2E_3983_4935,
        0x039E_952C_BDB0_5C21,
        0x55BA_77A9_A2F7_6493,
        0xFD04_E3DF_C608_6467,
        0xFB95_832E_7D78_742E,
        0x0EF9_C24E_CCAF_5E0E,
    ]),
    Fp::from_montgomery(&[
        0x7609_0000_0002_FFFD,
        0xEBF4_000B_C40C_0002,
        0x5F48_9857_53C7_58BA,
        0x77CE_5853_7052_5745,
        0x5C07_1A97_A256_EC6D,
        0x15F6_5EC3_FA80_E493,
    ]),
];

/// A point (X, Y, Z) of the isogenous curve that stands for (X / Z, Y / Z).
#[derive(Debug, Clone, Copy)]
#[expect(clippy::min_ident_chars, reason = "x, y and z are the projective coordinates X, Y and Z")]
pub struct Point {
    /// X.
    pub x: Fp,
    /// Y.
    pub y: Fp,
    /// Z.
    pub z: Fp,
}

// laws: unverified -- hashes message blocks through foreign Sha256 hasher
/// Writes the 128 uniform bytes of `expand_message_xmd` with SHA-256 for `message` and the
/// domain separation tag `domain_tag`.
pub fn expand_message_xmd<const N: usize>(
    message: &[u8],
    domain_tag: &[u8; N],
    output: &mut [u8; UNIFORM_BYTES],
) {
    const { assert!(N <= MAX_DST_BYTES, "expand_message_xmd takes a DST of at most 255 bytes") };
    let [tag_len, ..] = N.to_le_bytes();
    let mut b0 = [0_u8; sha2::SHA256_DIGEST_BYTES];
    let mut state = Sha256::EMPTY;
    state.update(&[0; sha2::SHA256_BLOCK_BYTES]);
    state.update(message);
    let [.., length_high, length_low] = UNIFORM_BYTES.to_be_bytes();
    state.update(&[length_high, length_low, 0]);
    state.update(domain_tag);
    state.update(&[tag_len]);
    state.finalize(&mut b0);

    let mut previous = [0_u8; sha2::SHA256_DIGEST_BYTES];
    let (blocks, _) = output.as_chunks_mut::<{ sha2::SHA256_DIGEST_BYTES }>();
    for (counter, block) in (1_u8..).zip(blocks) {
        let mut mixed = b0;
        // reason: both hold one SHA-256 digest.
        for (byte, previous_byte) in mixed.iter_mut().zip(&previous) {
            *byte ^= previous_byte;
        }
        let mut block_state = Sha256::EMPTY;
        block_state.update(&mixed);
        block_state.update(&[counter]);
        block_state.update(domain_tag);
        block_state.update(&[tag_len]);
        block_state.finalize(block);
        previous = *block;
    }
}

// laws: unverified -- hashes message blocks through foreign Sha256 hasher
/// Returns the two elements of Fp that `hash_to_field` derives from `message`.
// reason: kept out of line so its SHA-256 and 128-byte uniform buffer pop before map_to_isogenous
// and isogeny run inside hash on Cortex-M33.
#[inline(never)]
#[must_use]
pub fn hash_to_field<const N: usize>(message: &[u8], domain_tag: &[u8; N]) -> [Fp; FIELD_ELEMENTS] {
    let mut uniform = [0_u8; UNIFORM_BYTES];
    expand_message_xmd(message, domain_tag, &mut uniform);
    let mut values = [Fp::ZERO; FIELD_ELEMENTS];
    let (halves, _) = uniform.as_chunks::<ELEMENT_BYTES>();
    // reason: the 128 bytes are two halves, one for each element.
    for (value, half) in values.iter_mut().zip(halves) {
        *value = Fp::reduce_be_wide(half);
    }
    values
}

// laws: unverified -- runs simplified SWU map under bittensor_timing data-independent timing barrier
/// Returns the point of the isogenous curve that the simplified SWU map gives `value`, by the
/// straight-line map of RFC 9380, appendix F.2, without an inversion.
// reason: keeps 1 SWU frame separate from hash_to_field and isogeny locals on Cortex-M33.
#[inline(never)]
#[must_use]
#[expect(clippy::min_ident_chars, reason = "a, b and z are the constants A', B' and Z of RFC 9380")]
pub fn map_to_isogenous(value: &Fp) -> Point {
    let _timing_guard = DataIndependentTiming::enable();
    let a = SWU_A;
    let b = SWU_B;
    let z = SWU_Z;
    let value_squared = value.square_in_timing();
    let z_u2 = z.mul_in_timing(&value_squared);
    let ta = z_u2.square_in_timing().add_in_timing(&z_u2);
    let numerator_x1 = b.mul_in_timing(&ta.add_in_timing(&Fp::ONE));
    let divisor = a.mul_in_timing(&Fp::select(
        Choice::from_low_bit(u8::from(ta.is_zero())),
        &z,
        &ta.neg_in_timing(),
    ));
    let divisor2 = divisor.square_in_timing();
    let divisor3 = divisor2.mul_in_timing(&divisor);
    let numerator_g_x1 = numerator_x1
        .square_in_timing()
        .add_in_timing(&a.mul_in_timing(&divisor2))
        .mul_in_timing(&numerator_x1)
        .add_in_timing(&b.mul_in_timing(&divisor3));
    let uv = numerator_g_x1.mul_in_timing(&divisor3);
    let root =
        uv.mul_in_timing(&uv.mul_in_timing(&divisor3.square_in_timing()).pow_pm3_div4_in_timing());
    let square = Choice::from_low_bit(u8::from(
        root.square_in_timing().mul_in_timing(&divisor3).eql(&numerator_g_x1),
    ));
    let x_numerator_selected =
        Fp::select(square, &numerator_x1, &z_u2.mul_in_timing(&numerator_x1));
    let y1 =
        SQRT_MINUS_Z_CUBED.mul_in_timing(&value_squared).mul_in_timing(value).mul_in_timing(&root);
    let y_selected = Fp::select(square, &root, &y1);
    let y = Fp::select(
        Choice::from_low_bit(u8::from(y_selected.is_odd() != value.is_odd())),
        &y_selected.neg_in_timing(),
        &y_selected,
    );
    Point { x: x_numerator_selected, y: y.mul_in_timing(&divisor), z: divisor }
}

// laws: unverified -- evaluates BLS12-381 isogeny under bittensor_timing data-independent timing barrier
/// Returns the image in G1, in Jacobian coordinates, of a point of the isogenous curve.
// reason: keeps 1 isogeny frame out of callers' frames on Cortex-M33.
#[inline(never)]
#[must_use]
pub fn isogeny(point: &Point) -> g1::Projective {
    match point.z.inverse() {
        Ok(z_inverse) => isogeny_affine(point, &z_inverse),
        Err(InverseError::NotInvertible) => g1::Projective::INFINITY,
    }
}

// laws: unverified -- hashes message through foreign Sha256 and BLS12-381 curve arithmetic
/// Returns the hash of `message` to G1 under the domain separation tag `domain_tag`.
#[must_use]
pub fn hash<const N: usize>(message: &[u8], domain_tag: &[u8; N]) -> SubgroupPoint {
    let [first, second] = hash_to_field(message, domain_tag);
    let swu0 = map_to_isogenous(&first);
    let swu1 = map_to_isogenous(&second);
    combine_isogenous(&swu0, &swu1)
}

/// Maps two isogenous points to G1 with a single batched inversion, adds them, and clears the
/// cofactor.
// reason: saves 1,188 bytes on `hash`'s stack frame (cutting `timelock_pulse_verify` and
// `timelock_decrypt` peak stack by 204-244 bytes below baseline) on Cortex-M33.
#[inline(never)]
fn combine_isogenous(swu0: &Point, swu1: &Point) -> SubgroupPoint {
    let (q0, q1) = match swu0.z.mul(&swu1.z).inverse() {
        Ok(product_inverse) => {
            let z0_inverse = product_inverse.mul(&swu1.z);
            let z1_inverse = product_inverse.mul(&swu0.z);
            (isogeny_affine(swu0, &z0_inverse), isogeny_affine(swu1, &z1_inverse))
        }
        Err(InverseError::NotInvertible) => (isogeny(swu0), isogeny(swu1)),
    };
    let sum = q0.add(&q1);
    SubgroupPoint::cleared(&sum.add(&sum.mul_by_curve_parameter().neg()).affine())
}

/// Returns the image in G1, in Jacobian coordinates, of `point` given `z_inverse = point.z^-1`,
/// by affine Horner evaluation.
// reason: keeps the 4 polynomial evaluations in 1 frame on Cortex-M33.
#[inline(never)]
fn isogeny_affine(point: &Point, z_inverse: &Fp) -> g1::Projective {
    let _timing_guard = DataIndependentTiming::enable();
    let affine_x = point.x.mul_in_timing(z_inverse);
    let affine_y = point.y.mul_in_timing(z_inverse);
    let x_num = evaluate_horner_in_timing(&affine_x, &X_NUMERATOR);
    let x_den = evaluate_horner_in_timing(&affine_x, &X_DENOMINATOR);
    let y_num = evaluate_horner_in_timing(&affine_x, &Y_NUMERATOR).mul_in_timing(&affine_y);
    let y_den = evaluate_horner_in_timing(&affine_x, &Y_DENOMINATOR);
    let homogeneous_x = x_num.mul_in_timing(&y_den);
    let homogeneous_y = y_num.mul_in_timing(&x_den);
    let homogeneous_z = x_den.mul_in_timing(&y_den);
    let z2 = homogeneous_z.square_in_timing();
    g1::Projective {
        x: homogeneous_x.mul_in_timing(&homogeneous_z),
        y: homogeneous_y.mul_in_timing(&z2),
        z: homogeneous_z,
    }
}

/// Returns the value at `x` of the polynomial `coefficients` (lowest first), by Horner's rule.
#[expect(clippy::min_ident_chars, reason = "x is the affine x coordinate")]
fn evaluate_horner_in_timing(x: &Fp, coefficients: &[Fp]) -> Fp {
    let Some((top_coefficient, low_coefficients)) = coefficients.split_last() else {
        return Fp::ZERO;
    };
    let mut result = *top_coefficient;
    for coefficient in low_coefficients.iter().rev() {
        result = result.mul_in_timing(x).add_in_timing(coefficient);
    }
    result
}

#[cfg(test)]
mod tests {
    use vectors::foreign;

    use super::*;
    use crate::bls12_381::field;

    /// The SHA-256 of the encodings of the isogeny coefficients, in the order of RFC 9380: the
    /// numerator and denominator of x, then of y.
    const ISOGENY_DIGEST: [u8; sha2::SHA256_DIGEST_BYTES] = [
        0x3D, 0x5E, 0x4B, 0x7F, 0x62, 0xB6, 0xA0, 0xCC, 0xDF, 0x1F, 0x42, 0x03, 0x4A, 0x33, 0x72,
        0xD8, 0xE4, 0x4D, 0x5D, 0x2A, 0x97, 0x7C, 0x17, 0x7E, 0x29, 0xE9, 0x4D, 0xF1, 0x67, 0x97,
        0xEB, 0x06,
    ];

    /// The SHA-256 of the encodings of the isogeny coefficients.
    fn isogeny_digest() -> [u8; sha2::SHA256_DIGEST_BYTES] {
        let mut state = Sha256::EMPTY;
        let coefficients = X_NUMERATOR.iter().chain(&X_DENOMINATOR);
        for coefficient in coefficients.chain(&Y_NUMERATOR).chain(&Y_DENOMINATOR) {
            state.update(&coefficient.encode());
        }
        let mut digest = [0; sha2::SHA256_DIGEST_BYTES];
        state.finalize(&mut digest);
        digest
    }

    #[test]
    fn the_isogeny_coefficients_are_those_of_rfc_9380() {
        assert_eq!(isogeny_digest(), ISOGENY_DIGEST);
    }

    #[test]
    fn the_isogeny_coefficients_are_those_of_the_parameter_row() {
        let row =
            foreign::BLS12_381_HASH_TO_CURVE_PARAMETERS.rows().next().expect("the table has a row");
        let expected = row.get("isogeny_coefficients_sha256").unwrap().parse_bytes().unwrap();
        assert_eq!(isogeny_digest(), expected);
    }

    #[test]
    fn the_effective_cofactor_is_one_minus_the_curve_parameter() {
        assert_eq!(1 + field::CURVE_PARAMETER, 0xD201_0000_0001_0001);
    }

    #[test]
    fn z_is_eleven() {
        assert!(SWU_Z.eql(&Fp::try_from_limbs(&[11, 0, 0, 0, 0, 0]).unwrap()));
    }

    #[test]
    fn the_root_constant_is_the_square_root_of_minus_z_cubed() {
        let minus_z_cubed = SWU_Z.square().mul(&SWU_Z).neg();
        assert!(SQRT_MINUS_Z_CUBED.square().eql(&minus_z_cubed));
        assert!(SQRT_MINUS_Z_CUBED.eql(&minus_z_cubed.sqrt().unwrap()));
    }
}
