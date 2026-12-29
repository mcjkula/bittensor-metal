//! The group G2 of points over Fp2 of y^2 = x^3 + 4 (u + 1).

use bittensor_timing::{Choice, DataIndependentTiming};

use crate::bls12_381::field::{self, Fp, InverseError};
use crate::bls12_381::fp2::Fp2;
use crate::bls12_381::group::{self, DecodeError};
use crate::bls12_381::jacobian::{
    self, Arithmetic as _, CanonicalScalar, CombEntry, Jacobian, PublicField as _, ScalarScratch,
    SecretField as _, TimingArithmetic as _,
};

/// Bytes of a compressed point.
pub const COMPRESSED_BYTES: usize = 2 * field::FP_BYTES;

/// The constant b = 4 (u + 1) of the curve.
pub const CURVE_B: Fp2 = Fp2 { c0: Fp::FOUR, c1: Fp::FOUR };

/// The generator of G2, in Montgomery form.
pub const GENERATOR: Point = Point {
    x: Fp2 {
        c0: Fp::from_montgomery(&[
            0xF5F2_8FA2_0294_0A10,
            0xB3F5_FB26_87B4_961A,
            0xA1A8_93B5_3E2A_E580,
            0x9894_999D_1A3C_AEE9,
            0x6F67_B763_1863_366B,
            0x0581_9192_4350_BCD7,
        ]),
        c1: Fp::from_montgomery(&[
            0xA5A9_C075_9E23_F606,
            0xAAA0_C59D_BCCD_60C3,
            0x3BB1_7E18_E286_7806,
            0x1B1A_B6CC_8541_B367,
            0xC2B6_ED0E_F215_8547,
            0x1192_2A09_7360_EDF3,
        ]),
    },
    y: Fp2 {
        c0: Fp::from_montgomery(&[
            0x4C73_0AF8_6049_4C4A,
            0x597C_FA1F_5E36_9C5A,
            0xE7E6_856C_AA0A_635A,
            0xBBEF_B5E9_6E0D_495F,
            0x07D3_A975_F0EF_25A2,
            0x0083_FD8E_7E80_DAE5,
        ]),
        c1: Fp::from_montgomery(&[
            0xADC0_FC92_DF64_B05D,
            0x18AA_270A_2B14_61DC,
            0x86AD_AC6A_3BE4_EBA0,
            0x7949_5C4E_C93D_A33A,
            0xE717_5850_A43C_CAED,
            0x0B2B_C2A1_63DE_1BF2,
        ]),
    },
    infinity: false,
};

/// The comb table of the generator G: entry `i` is the sum of those of G, 2^64 G, 2^128 G and
/// 2^192 G whose bits are set in `i`, in affine Montgomery form; entry zero stands for infinity.
pub const GENERATOR_COMB: [CombEntry<Fp2>; jacobian::TABLE_LEN] = [
    comb_entry(
        &[
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
        ],
        &[
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
        ],
        &[
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
        ],
        &[
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
            0x0000_0000_0000_0000,
        ],
    ),
    comb_entry(
        &[
            0xF5F2_8FA2_0294_0A10,
            0xB3F5_FB26_87B4_961A,
            0xA1A8_93B5_3E2A_E580,
            0x9894_999D_1A3C_AEE9,
            0x6F67_B763_1863_366B,
            0x0581_9192_4350_BCD7,
        ],
        &[
            0xA5A9_C075_9E23_F606,
            0xAAA0_C59D_BCCD_60C3,
            0x3BB1_7E18_E286_7806,
            0x1B1A_B6CC_8541_B367,
            0xC2B6_ED0E_F215_8547,
            0x1192_2A09_7360_EDF3,
        ],
        &[
            0x4C73_0AF8_6049_4C4A,
            0x597C_FA1F_5E36_9C5A,
            0xE7E6_856C_AA0A_635A,
            0xBBEF_B5E9_6E0D_495F,
            0x07D3_A975_F0EF_25A2,
            0x0083_FD8E_7E80_DAE5,
        ],
        &[
            0xADC0_FC92_DF64_B05D,
            0x18AA_270A_2B14_61DC,
            0x86AD_AC6A_3BE4_EBA0,
            0x7949_5C4E_C93D_A33A,
            0xE717_5850_A43C_CAED,
            0x0B2B_C2A1_63DE_1BF2,
        ],
    ),
    comb_entry(
        &[
            0x5DCE_2E53_4974_1AC4,
            0x3BBC_7ED8_D56B_9F01,
            0x1EB1_7281_462D_3217,
            0xDF2B_608B_61C7_5BD0,
            0x1706_0366_3319_C361,
            0x19B1_E91E_7E86_061A,
        ],
        &[
            0xCEBC_60BD_A5C0_3844,
            0x55D9_9D40_BAAD_DC0A,
            0xBC3A_EFD8_60FE_D13F,
            0x48BB_8291_9A6D_668E,
            0x3424_BC33_0C52_1E3F,
            0x0D05_9DCB_0EB4_CAFE,
        ],
        &[
            0x9C95_03F0_CD47_744A,
            0x1F3F_EE83_B29E_66D2,
            0x9DA8_9547_11B9_0D2B,
            0xF201_8962_C59D_4A55,
            0xE5EC_AEF7_3684_2FE1,
            0x0A06_3CB1_9675_0434,
        ],
        &[
            0xB7C7_F0A9_8CA9_B9B7,
            0xA4CA_655A_819C_75FB,
            0xE993_FAD8_426D_A1A2,
            0x7A49_2AE5_6259_2F85,
            0xC3AC_01AD_8077_1E9F,
            0x092A_ADCE_4B85_50F2,
        ],
    ),
    comb_entry(
        &[
            0xAB7A_8FC3_BB3C_AD7D,
            0x8934_3065_242C_3EA2,
            0x3AE2_3608_0BB0_6FDE,
            0x1C7B_5F6D_EE14_DE33,
            0x9131_4777_DC77_72BB,
            0x116A_7F71_CC05_D83B,
        ],
        &[
            0x0F3A_721E_EBB9_F28F,
            0x26B4_C7C5_C6B8_AEBB,
            0x17CE_16BA_939C_5BFB,
            0xB832_35C8_7BB9_50A0,
            0x7858_CF8F_F4FB_B4D6,
            0x01DE_4AAC_103C_415D,
        ],
        &[
            0xD3FC_E601_901F_07EE,
            0xEAE7_96E3_55E6_9C75,
            0xFE78_7051_68B3_665D,
            0x32BC_2C6A_3B23_FF5A,
            0x576C_B9B0_8D38_ED62,
            0x056E_E02E_D542_1D2A,
        ],
        &[
            0x50C7_0C90_7202_2AC7,
            0x6C62_769F_112B_E61F,
            0xEDCA_0C99_6C8F_1361,
            0xD0EA_80B6_A99C_C5F4,
            0xEAAB_935C_A713_9EFA,
            0x0E39_DF2C_32DF_837E,
        ],
    ),
    comb_entry(
        &[
            0x8CB6_E176_2395_7725,
            0x4A1C_0166_394C_6E26,
            0x282F_F88B_CB1D_AA06,
            0x9B69_7D7C_3523_DCEC,
            0x84CD_166E_BACF_0833,
            0x0D51_71D1_AE91_0616,
        ],
        &[
            0x33AB_2DB2_257C_85FE,
            0xC231_4EF5_CF62_1C08,
            0x0367_AFB9_65C2_92A5,
            0xF562_04DA_2D7E_DEFE,
            0xD0A9_847A_9D60_1E06,
            0x05F7_6848_6268_F46B,
        ],
        &[
            0x0DA9_55B8_30B8_A889,
            0x4EEC_A086_FB11_B8BB,
            0x08A7_4FB3_3AEA_C768,
            0xF7E5_E434_EFED_CD17,
            0x13B8_A382_A424_23EB,
            0x0893_6BEC_ABF0_149D,
        ],
        &[
            0xAA3E_14D9_3888_1268,
            0xF5EB_A548_0B06_4A2A,
            0xD8BD_5E25_D2C0_745E,
            0xACD7_3C7B_7ABA_C7AD,
            0x15B1_6DBC_BC84_5C31,
            0x0AA9_8098_23A5_478A,
        ],
    ),
    comb_entry(
        &[
            0xD8EB_0E99_06B0_3630,
            0x2195_49EE_375C_A923,
            0xA9FC_4CC2_3732_AB7A,
            0x1B41_0BE0_449B_270C,
            0x5554_DF60_1312_CEB8,
            0x0902_7F55_AE60_9E46,
        ],
        &[
            0x2E86_4FF9_620F_FA12,
            0x10B8_18D4_3B65_ED8B,
            0x455C_7BE1_5833_DEBC,
            0x14FC_61B8_06EC_4E3B,
            0xC3F2_602E_021C_F3BF,
            0x116D_FDE8_63BC_8B75,
        ],
        &[
            0x43E3_6E07_D508_102F,
            0xD764_3488_F712_0417,
            0xE6D2_C595_B942_B3A9,
            0xFDAB_CC08_F22B_85C9,
            0x0FE9_A7A5_DF03_8686,
            0x028A_A1D1_9579_222A,
        ],
        &[
            0x762D_22C9_2BA6_C283,
            0xDBA1_25F5_8B90_3936,
            0xAE19_93A4_D89A_D024,
            0x7661_8440_A447_87DF,
            0xA22B_0B47_D1A7_C689,
            0x0169_35E3_E0C5_100F,
        ],
    ),
    comb_entry(
        &[
            0x5D3C_91EF_8D27_34A9,
            0x8E35_8755_4ED2_6DB0,
            0xD646_3125_2CF9_799F,
            0xB276_6E3F_16D3_EF32,
            0xBA9F_A7D4_606C_420B,
            0x1467_7A27_F3AF_7A4B,
        ],
        &[
            0x562B_6FB8_AF9C_E78B,
            0x5E75_207C_50A7_F74B,
            0x8282_7B3C_40F6_9A0D,
            0x5406_5172_12CC_F1B9,
            0xC45E_A645_13CA_D428,
            0x01DC_5223_4617_1393,
        ],
        &[
            0x3312_62AD_1BD9_B9ED,
            0x1CCD_8670_0369_828A,
            0x15F9_A42C_96A4_5E5A,
            0xC201_2D89_47C5_8215,
            0xB250_30D6_8E24_EB35,
            0x15DF_2297_81F2_5152,
        ],
        &[
            0x7455_2338_4708_310E,
            0x6B71_1C1B_7EA3_7DC6,
            0x8968_5A7A_2626_26E3,
            0x32A6_8863_12AC_9253,
            0xB6C4_B205_1F51_078D,
            0x01EB_6D92_C8CB_5644,
        ],
    ),
    comb_entry(
        &[
            0x1095_DEFD_7942_0BE6,
            0x74B4_E833_A29A_068C,
            0x2A6E_6506_7E4B_E94F,
            0x86B9_AC02_586A_2E31,
            0x3B52_D282_0CFA_351E,
            0x0A1E_975E_19BE_3DD1,
        ],
        &[
            0x2571_98D8_D514_CC43,
            0x7CCE_4DD6_3C25_80BB,
            0xC848_7987_8749_05C3,
            0xE53A_5682_6EA6_CE78,
            0x13F0_C464_18D8_D768,
            0x0B04_5082_F6F2_012B,
        ],
        &[
            0x389F_4C7B_CE23_3E29,
            0x209A_6F75_9D44_F185,
            0x5292_AEBF_AEDB_EBF1,
            0x84AA_C8B5_F736_4DDD,
            0x2732_82A1_959C_D5CE,
            0x15F9_0F4E_D008_ED54,
        ],
        &[
            0xE451_5175_FA21_C35D,
            0x1876_2A43_5D4E_2878,
            0x700C_EC52_48A4_5C4A,
            0x67B7_419D_40A1_2651,
            0xE6AC_B28A_6F48_AE10,
            0x0DAA_0E43_113C_0C57,
        ],
    ),
    comb_entry(
        &[
            0xEBBB_B476_A9DF_3F28,
            0x486E_AF7C_1F4C_36C3,
            0xB74E_B781_0AEC_8203,
            0x7F27_C6A4_722E_DC21,
            0x1590_1469_8BF1_7755,
            0x007E_7A64_C431_3EDA,
        ],
        &[
            0xF1EA_9761_643F_4214,
            0x53ED_FBFD_EAD6_5058,
            0xA23A_8FA4_86F6_62F0,
            0x1E13_0862_26A1_3B36,
            0xB34A_7977_F22C_AEC7,
            0x13A0_6FDD_25E8_D6CA,
        ],
        &[
            0xA83B_34DF_35E7_41DD,
            0xC90F_D61A_3A50_A5BF,
            0x06C0_BC92_9CD6_99A0,
            0x942C_50BC_208F_E983,
            0xC878_38F4_68B6_6FE8,
            0x1743_09DC_BF33_207D,
        ],
        &[
            0xC72D_5098_21B7_628E,
            0xAD4B_03DD_04F4_5768,
            0xB957_7755_9B5C_EE98,
            0x8F60_7E96_E931_C86D,
            0x8EA2_4A63_423B_BF79,
            0x11EC_E60C_9DA1_D81F,
        ],
    ),
    comb_entry(
        &[
            0x80CE_FF1F_22E1_2A50,
            0xC1B6_1EA5_F888_F3F9,
            0x3FD4_D32B_99AE_E465,
            0x1086_9EF7_67AC_FE7E,
            0x7884_3004_095B_999B,
            0x0326_23A9_8CF9_05A9,
        ],
        &[
            0x774D_2BA6_978D_C134,
            0x0E82_180E_15E2_CFC7,
            0xCAD4_506F_EDBB_6327,
            0xDA25_9367_93AF_A762,
            0xB782_66F3_AC36_CF5E,
            0x0253_1C34_BF5D_BAED,
        ],
        &[
            0xF5E5_C8F0_4E19_51FE,
            0x77B0_9C4C_3C19_049E,
            0x3D31_650F_6565_700B,
            0x4BF3_8A69_EEF2_1B8E,
            0x9C0B_F849_A073_E388,
            0x165E_D4EB_D49C_D5E2,
        ],
        &[
            0x88F2_5541_EAC3_4503,
            0x701E_7E25_ED41_CD4F,
            0xEA3A_41EE_767F_F9EE,
            0xE444_628B_7654_F290,
            0xAFDB_37A6_DF1C_D94C,
            0x194D_D31D_460A_7ED2,
        ],
    ),
    comb_entry(
        &[
            0x5881_835B_A67F_6E2C,
            0x001C_6BAF_8C0C_4FF1,
            0x7E95_D9FB_3DDF_B066,
            0xC432_3915_2A16_9E86,
            0xC8F0_FC6E_43A8_620E,
            0x0B65_78A6_44A6_7D6A,
        ],
        &[
            0x7D5E_460B_FD61_44FA,
            0x2223_245A_D2E6_7267,
            0xCB7C_8BA9_AF41_3C3D,
            0x1B87_3F48_D0B1_63AF,
            0xE6DE_4E0D_6BDC_6132,
            0x17FE_C245_9A37_4CAF,
        ],
        &[
            0xE7FA_2280_B9C3_F261,
            0xC920_255E_A325_B800,
            0xA551_5A14_B6AA_009A,
            0x5F9C_6C19_01A5_D714,
            0xE3A5_7B93_6194_8AB5,
            0x0676_C804_4EFB_BC0E,
        ],
        &[
            0xCD32_F706_6176_CEC6,
            0x782A_202D_7388_5E44,
            0x229A_0520_84ED_C908,
            0x2CDF_3B1D_FF44_8F4F,
            0x72A4_4D1D_6C2F_50E0,
            0x13C7_79C6_A9EE_E05D,
        ],
    ),
    comb_entry(
        &[
            0xC61A_99AA_E109_62A1,
            0xE70B_7F8C_FF0C_BDEF,
            0x91E1_E9F0_5CA3_C0F5,
            0x4472_C642_320D_3E40,
            0x7A3D_FBBC_7BEC_4888,
            0x06B1_5455_694E_0C5F,
        ],
        &[
            0xA389_614E_F04B_4FB6,
            0x98D6_2CF3_2CFF_5D7C,
            0x112C_5EFB_B85C_683A,
            0x243E_0755_33A0_DA2D,
            0x1075_2CF7_A997_CA07,
            0x0435_9A3C_DA7A_F4B1,
        ],
        &[
            0x65B5_D4E7_BB45_2CE3,
            0xF9CC_E645_5E59_3E81,
            0xE77F_74F4_DE10_1C89,
            0x8E51_BC15_6990_646D,
            0x188D_BE32_8C6E_266D,
            0x1309_CD67_5966_3072,
        ],
        &[
            0x67CE_4712_136F_48D9,
            0xB2DC_946D_B9B9_44CF,
            0x3F0A_3B80_78CF_7733,
            0x19F2_1583_5C78_29A1,
            0x507A_A208_6981_850D,
            0x0C33_4DB3_8089_7CFD,
        ],
    ),
    comb_entry(
        &[
            0x5B05_1119_A558_2FC4,
            0x48EE_B65E_9D98_CF4E,
            0x58BF_ECFC_160F_2E3F,
            0x8822_1261_E1C6_FB3A,
            0x0FD0_8EB2_B969_F8A2,
            0x11D3_4F24_D5B3_4B5E,
        ],
        &[
            0xF73B_1BF3_729F_9D59,
            0x0E72_97BF_BC82_8CB4,
            0x11B2_CCFD_8735_00C4,
            0x8830_4433_8868_35B2,
            0x5CC7_6EE9_4C74_0965,
            0x0CCF_119B_D1FD_D902,
        ],
        &[
            0x5E1E_7D22_5252_7900,
            0xF565_D7F0_3063_08F2,
            0xA64C_877F_7B52_6265,
            0x56C3_AE3C_4DD9_C8CF,
            0x9577_3634_F0F9_F20F,
            0x0DC1_7A59_0A97_5B0F,
        ],
        &[
            0x7442_2A02_7C8A_530F,
            0x4021_39FE_88D4_5E51,
            0xB26D_AF2E_6F49_92F3,
            0xE689_471A_56FF_7A91,
            0xBEDD_64C7_A5EE_E6BD,
            0x05CD_92B6_18B9_8959,
        ],
    ),
    comb_entry(
        &[
            0xF628_8AC7_FB4F_8F88,
            0x3E26_FF09_DBB8_AB08,
            0x33F6_D063_47BD_D437,
            0xB449_C59C_DC82_3CB6,
            0x516F_4CF0_B9FA_2DD5,
            0x1897_9546_3558_6948,
        ],
        &[
            0xEF17_C7C9_448C_FB9C,
            0x1918_816E_8333_6054,
            0x4152_A2B8_334A_5F94,
            0xF6EE_C3BE_94AA_5B59,
            0x2AAF_3141_619B_DF90,
            0x0B88_2A46_D009_F182,
        ],
        &[
            0xF53F_52A4_6414_B727,
            0xA5C2_7C13_7B23_378E,
            0xF6E2_DA9C_3463_BA62,
            0xE374_0F06_8D21_3AA9,
            0x0599_EB5C_E3CF_773C,
            0x1445_86E7_D83F_B6F3,
        ],
        &[
            0x06A5_1F26_71B1_1B9E,
            0x55C6_1E14_534D_0A7F,
            0x91BD_FBD1_BB8C_4725,
            0xDFA5_70C8_6D00_3BE7,
            0x0625_3A7A_DE79_05E1,
            0x0098_E697_7846_CFE1,
        ],
    ),
    comb_entry(
        &[
            0x5FA8_DC99_0D66_C3AA,
            0xC299_7B0B_21E5_ACFE,
            0x616A_D246_71A7_0B1D,
            0xB104_69FB_6BFC_C828,
            0x1B4E_E267_7A4C_3E11,
            0x13FA_01D3_3509_66E2,
        ],
        &[
            0xB2A8_8EA1_C8EF_E1FE,
            0x2C84_5689_E6FA_B692,
            0xDB6B_C1C2_1D12_A196,
            0x112B_81B1_FF9B_B298,
            0xD30F_1480_C6B8_1B3D,
            0x1238_E775_AEB4_F725,
        ],
        &[
            0x77BB_D0A8_5E7B_67DE,
            0xFBEE_327D_CE7F_3F41,
            0xA10C_C040_C455_DA20,
            0x4F01_FCD1_CA55_FD06,
            0xDC37_E93C_E248_C708,
            0x1035_B42D_0840_3982,
        ],
        &[
            0xE2C6_3D16_CA57_D162,
            0x5019_31E8_C4C0_E049,
            0x4542_B925_9DD9_CFE8,
            0xBA6A_19E4_CB65_81C5,
            0xFB49_8850_3DD2_B62F,
            0x11D7_8AE6_DFA2_D801,
        ],
    ),
    comb_entry(
        &[
            0x2D79_367E_C476_BFE0,
            0x43CB_9C55_1661_9A9D,
            0x7CA6_5796_58E7_A820,
            0xDE32_EA6F_7472_663B,
            0x6439_F91E_BD91_423B,
            0x061B_43A1_AAA7_4FAD,
        ],
        &[
            0x87A1_DAF5_2624_9E3C,
            0x7C7D_ED65_F66E_A709,
            0x1353_83EA_785C_D5A2,
            0x963E_FA6A_72C1_5564,
            0x69B0_F504_66CC_FF94,
            0x0D78_4F6A_D3A3_FA5F,
        ],
        &[
            0xF7B6_1AF4_64C9_55F7,
            0x26D3_A470_2BD8_7DD7,
            0xEA9A_FEF4_5A49_3480,
            0xCF2D_4A88_F4CF_764D,
            0x93FB_DF03_1C32_F384,
            0x1882_4BFD_1CC6_E743,
        ],
        &[
            0x8EED_B2CF_1CE3_06EF,
            0xA946_7AAB_181D_68F3,
            0x1E50_C657_3749_1F6B,
            0xDF71_2F9A_ED3C_4108,
            0xC189_2EFD_8FBE_A926,
            0x0E35_76E9_FE25_C29E,
        ],
    ),
];

/// The x factor of the endomorphism psi, in Montgomery form.
pub const PSI_X: Fp2 = Fp2 {
    c0: Fp::ZERO,
    c1: Fp::from_montgomery(&[
        0x890D_C9E4_8675_45C3,
        0x2AF3_2253_3285_A5D5,
        0x5088_0866_309B_7E2C,
        0xA20D_1B8C_7E88_1024,
        0x14E4_F04F_E2DB_9068,
        0x14E5_6D3F_1564_853A,
    ]),
};

/// The y factor of the endomorphism psi, in Montgomery form.
const PSI_Y: Fp2 = Fp2 {
    c0: Fp::from_montgomery(&[
        0x3E2F_585D_A55C_9AD1,
        0x4294_213D_86C1_8183,
        0x3828_44C8_8B62_3732,
        0x92AD_2AFD_1910_3E18,
        0x1D79_4E4F_AC7C_F0B9,
        0x0BD5_92FC_7D82_5EC8,
    ]),
    c1: Fp::from_montgomery(&[
        0x7BCF_A7A2_5AA3_0FDA,
        0xDC17_DEC1_2A92_7E7C,
        0x2F08_8DD8_6B4E_BEF1,
        0xD1CA_2087_DA74_D4A7,
        0x2DA2_5966_96CE_BC1D,
        0x0E2B_7EED_BBFD_87D2,
    ]),
};

/// A point of G2 in Jacobian coordinates.
pub type Projective = Jacobian<Fp2>;

/// A point of G2 in affine coordinates.
pub type Point = jacobian::Affine<Fp2>;

/// A point that decoded and lies in the prime-order subgroup.
#[derive(Debug, Clone, Copy)]
pub struct SubgroupPoint {
    /// The point.
    point: Point,
}

impl SubgroupPoint {
    /// The generator.
    pub const GENERATOR: Self = Self { point: GENERATOR };

    /// The point.
    #[must_use]
    pub const fn point(&self) -> &Point {
        &self.point
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Writes `scalar * base` into `output`, by the endomorphism psi and the four base-x digits of the
/// scalar.
// reason: acts as a timing barrier so no secret arithmetic moves past restoring DIT.
#[inline(never)]
pub fn mul_scalar_projective_secret(
    base: &SubgroupPoint,
    scalar: &CanonicalScalar,
    scratch: &mut ScalarScratch<Fp2>,
    output: &mut Projective,
) -> Result<(), InverseError> {
    let _timing_guard = DataIndependentTiming::enable();
    fill_endomorphism_basis(base, scratch);
    Projective::mul_endomorphism_from_table_in_timing(scalar, scratch, output)
}

/// Fills the four G2 endomorphism basis slots (`P, -psi(P), psi^2(P), -psi^3(P)`) and infinity
/// mask in `scratch`, for a caller that holds the timing mode.
// reason: saves 608 bytes of peak stack on `bt_timelock_encrypt` by keeping basis
// setup off `mul_scalar_projective_secret` during `safegcd::invert_fp` on Cortex-M33.
#[inline(never)]
fn fill_endomorphism_basis(base: &SubgroupPoint, scratch: &mut ScalarScratch<Fp2>) {
    let inf = u64::from(base.point.infinity);
    let zero = Fp2::ZERO;
    let one = Fp2::ONE;
    let ([first, second, third, fourth], infinity_mask) = scratch.basis_slots_mut();
    first.x = Fp2::select_in_timing(inf, &zero, &base.point.x);
    first.y = Fp2::select_in_timing(inf, &one, &base.point.y);
    psi_neg_comb_into_in_timing(first, second);
    second.x.select_assign_in_timing(inf, &zero);
    second.y.select_assign_in_timing(inf, &one);
    psi_neg_comb_into_in_timing(second, third);
    third.x.select_assign_in_timing(inf, &zero);
    third.y.select_assign_in_timing(inf, &one);
    psi_neg_comb_into_in_timing(third, fourth);
    fourth.x.select_assign_in_timing(inf, &zero);
    fourth.y.select_assign_in_timing(inf, &one);
    *infinity_mask = 1 | (inf << 1_u32) | (inf << 2_u32) | (inf << 4_u32) | (inf << 8_u32);
}

/// Writes `-psi(point)` of an affine entry into `output`, for a caller that holds the timing mode.
fn psi_neg_comb_into_in_timing(point: &CombEntry<Fp2>, output: &mut CombEntry<Fp2>) {
    let x_conj = point.x.conjugate_in_timing();
    Fp2::mul_into_in_timing(&x_conj, &PSI_X, &mut output.x);
    let y_conj = point.y.conjugate_in_timing();
    let y_scaled = y_conj.mul_in_timing(&PSI_Y);
    Fp2::neg_into_in_timing(&y_scaled, &mut output.y);
}

/// Returns psi(P) of a finite affine point.
fn psi_affine(point: &Point) -> Point {
    Point {
        x: point.x.conjugate().mul(&PSI_X),
        y: point.y.conjugate().mul(&PSI_Y),
        infinity: point.infinity,
    }
}

// laws: unverified -- uses bittensor_timing selection and BLS12-381 curve arithmetic
/// Returns whether a point of the curve lies in the prime-order subgroup, by the test of Scott:
/// psi(P) equals x P.
// reason: kept out of line so decode_compressed does not combine G2 square-root temporaries with
// mul_by_curve_parameter's G2 Jacobian frame (-2.4 KB M33 stack).
#[inline(never)]
#[must_use]
pub fn is_in_subgroup(point: &Point) -> bool {
    if point.infinity {
        return true;
    }
    let mut scaled = Projective::INFINITY;
    Projective::mul_by_curve_parameter_affine_into(point, &mut scaled);
    scaled.eql_affine(&psi_affine(point))
}

/// Decodes a compressed G2 curve point into `output` without checking subgroup membership.
// reason: keeps 1 Fp2 square-root frame separate from is_in_subgroup on Cortex-M33.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "x and y are the affine coordinates")]
fn decode_on_curve(bytes: &[u8], output: &mut Point) -> Result<(), DecodeError> {
    let encoded =
        <&[u8; COMPRESSED_BYTES]>::try_from(bytes).map_err(|_length| DecodeError::InvalidLength)?;
    let (c1_encoded, c0_encoded) =
        encoded.split_first_chunk::<{ field::FP_BYTES }>().ok_or(DecodeError::InvalidLength)?;
    let mut c1_bytes = *c1_encoded;
    let c0_bytes = c0_encoded;
    let [flags, ..] = c1_bytes;
    if flags & group::COMPRESSION_FLAG == 0 {
        return Err(DecodeError::MissingCompression);
    }
    let infinity = flags & group::INFINITY_FLAG != 0;
    let sort = flags & group::SORT_FLAG != 0;
    c1_bytes[0] &= group::COORDINATE_MASK;
    if infinity {
        if sort || !group::payload_zero(&c1_bytes) || !group::payload_zero(c0_bytes) {
            return Err(DecodeError::InvalidInfinity);
        }
        *output = Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true };
        return Ok(());
    }
    let c1 = Fp::decode(&c1_bytes).map_err(group::coordinate_error)?;
    let c0 = Fp::decode(c0_bytes).map_err(group::coordinate_error)?;
    let x = Fp2 { c0, c1 };
    let rhs = x.square().mul(&x).add(&CURVE_B);
    let root = rhs.sqrt().map_err(group::sqrt_error)?;
    let flip = Choice::from_low_bit(u8::from(sort != root.ark_sort()));
    let y = Fp2::select(flip, &root.neg(), &root);
    *output = Point { x, y, infinity: false };
    Ok(())
}

// laws: unverified -- decodes compressed G2 bytes via slice conversion and curve arithmetic
/// Decodes a compressed point of 96 bytes, c1 of x before c0, and checks that it lies in the
/// subgroup.
pub fn decode_compressed(bytes: &[u8]) -> Result<SubgroupPoint, DecodeError> {
    let mut point = Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true };
    decode_on_curve(bytes, &mut point)?;
    if !is_in_subgroup(&point) {
        return Err(DecodeError::NotInSubgroup);
    }
    Ok(SubgroupPoint { point })
}

// laws: unverified -- encodes G2 point via slice chunks and bittensor_timing selection
/// Returns the compressed encoding of a point: c1 of x before c0, with the compression, infinity
/// and sort flags in the top three bits.
#[must_use]
pub fn encode_compressed(point: &Point) -> [u8; COMPRESSED_BYTES] {
    let mut finite = [0_u8; COMPRESSED_BYTES];
    let (halves, _) = finite.as_chunks_mut::<{ field::FP_BYTES }>();
    if let [c1, c0] = halves {
        *c1 = point.x.c1.encode();
        *c0 = point.x.c0.encode();
        c1[0] |= group::COMPRESSION_FLAG | (u8::from(point.y.ark_sort()) << group::SORT_BIT);
    }
    let mut infinity = [0_u8; COMPRESSED_BYTES];
    infinity[0] = group::COMPRESSION_FLAG | group::INFINITY_FLAG;
    bittensor_timing::select(infinity, finite, Choice::from_low_bit(u8::from(point.infinity)))
}

/// Returns an entry of a comb table from the Montgomery limbs of x.c0, x.c1, y.c0 and y.c1.
const fn comb_entry(
    x0: &[u64; field::FP_LIMBS],
    x1: &[u64; field::FP_LIMBS],
    y0: &[u64; field::FP_LIMBS],
    y1: &[u64; field::FP_LIMBS],
) -> CombEntry<Fp2> {
    CombEntry {
        x: Fp2 { c0: Fp::from_montgomery(x0), c1: Fp::from_montgomery(x1) },
        y: Fp2 { c0: Fp::from_montgomery(y0), c1: Fp::from_montgomery(y1) },
    }
}

#[cfg(test)]
mod tests {
    use vectors::foreign;
    use vectors::table::Row;
    use zeroize::Zeroize as _;

    use super::*;
    use crate::bls12_381::field::reduction::ReductionScratch;
    use crate::bls12_381::field::{Fr, ReduceError, montgomery};

    /// The element of Fp whose encoding is the cell `field_name` of `row`.
    fn coordinate(row: &Row, field_name: &str) -> Fp {
        Fp::decode(&row.get(field_name).unwrap().parse_bytes::<{ field::FP_BYTES }>().unwrap())
            .unwrap()
    }

    /// The point of the row `id` of `BLS12_381_G2_POINTS`.
    fn point_row(id: &str) -> Point {
        let row = foreign::BLS12_381_G2_POINTS
            .rows()
            .find(|row| row.get("id").unwrap().as_str() == id)
            .expect("the row exists");
        Point {
            x: Fp2 { c0: coordinate(&row, "x_c0"), c1: coordinate(&row, "x_c1") },
            y: Fp2 { c0: coordinate(&row, "y_c0"), c1: coordinate(&row, "y_c1") },
            infinity: false,
        }
    }

    /// Returns the inverse of the nonresidue u + 1 raised to (p - 1) / `divisor`.
    fn inverse_nonresidue_power(divisor: u64) -> Fp2 {
        let (exponent, remainder) = montgomery::tests::div_small(
            &montgomery::tests::sub_big(
                &montgomery::tests::big(montgomery::FP_MODULUS.limbs()),
                &montgomery::tests::big(&[1]),
            ),
            divisor,
        );
        assert_eq!(remainder, 0);
        montgomery::tests::pow(&Fp2 { c0: Fp::ONE, c1: Fp::ONE }, &exponent).inverse().unwrap()
    }

    /// Returns the canonical scalar of the little-endian `bytes`.
    fn canonical(bytes: &[u8; field::FR_BYTES]) -> CanonicalScalar {
        let mut scalar = CanonicalScalar::ZERO;
        scalar.encode_from(&Fr::decode(bytes).unwrap());
        scalar
    }

    #[test]
    fn secret_comb_multiplication_agrees_with_public_multiplication() {
        let mut bytes = [0xE4_u8; field::FR_BYTES];
        bytes[31] = 0x64;
        let expected = Projective::from_affine(&GENERATOR).mul_scalar(&bytes).affine();
        let scalar = canonical(&bytes);
        let mut scratch = ScalarScratch::ZERO;
        let mut projective = Projective::INFINITY;
        Projective::mul_scalar_projective_comb_secret(
            &GENERATOR_COMB,
            &scalar,
            &mut scratch,
            &mut projective,
        );
        let mut actual = Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true };
        Projective::to_affine_secret(&projective, &mut scratch, &mut actual).unwrap();
        assert!(expected.eql(&actual));
        scratch.zeroize();
    }

    #[test]
    fn secret_endomorphism_multiplication_retains_table_entry_fifteen() {
        let seed = Fr::try_from_limbs(&[field::CURVE_PARAMETER, 0, 0, 0]).unwrap();
        let seed_squared = seed.mul(&seed);
        let sum = Fr::ONE.add(&seed).add(&seed_squared).add(&seed_squared.mul(&seed));
        let bytes = sum.encode();
        let scalar = canonical(&bytes);
        let expected = Projective::from_affine(&GENERATOR).mul_scalar(&bytes).affine();
        let mut scratch = ScalarScratch::ZERO;
        let mut projective = Projective::INFINITY;
        mul_scalar_projective_secret(
            &SubgroupPoint::GENERATOR,
            &scalar,
            &mut scratch,
            &mut projective,
        )
        .unwrap();
        assert!(expected.eql(&projective.affine()));
    }

    #[test]
    fn secret_multiplications_support_zero_and_one() {
        let mut scratch = ScalarScratch::ZERO;
        for one in [false, true] {
            let mut bytes = [0_u8; field::FR_BYTES];
            bytes[0] = u8::from(one);
            let scalar = canonical(&bytes);
            let mut actual = Projective::INFINITY;
            mul_scalar_projective_secret(
                &SubgroupPoint::GENERATOR,
                &scalar,
                &mut scratch,
                &mut actual,
            )
            .unwrap();
            if one {
                assert!(GENERATOR.eql(&actual.affine()));
            } else {
                assert!(actual.is_infinity());
            }
            Projective::mul_scalar_projective_comb_secret(
                &GENERATOR_COMB,
                &scalar,
                &mut scratch,
                &mut actual,
            );
            if one {
                assert!(GENERATOR.eql(&actual.affine()));
            } else {
                assert!(actual.is_infinity());
            }
            let mut affine = Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: false };
            Projective::to_affine_secret(&actual, &mut scratch, &mut affine).unwrap();
            if one {
                assert!(GENERATOR.eql(&affine));
            } else {
                assert!(affine.infinity);
            }
        }
        let mut reduction = ReductionScratch::ZERO;
        let mut result = Fr::ZERO;
        assert_eq!(
            Fr::reduce_be_into(&[0; 65], &mut reduction, &mut result),
            Err(ReduceError::TooLong)
        );
    }

    #[test]
    fn secret_comb_multiplication_is_complete_at_r_minus_two() {
        let two = Fr::try_from_limbs(&[2, 0, 0, 0]).unwrap();
        let r_minus_two = Fr::ZERO.sub(&two);
        let mut scalar = CanonicalScalar::ZERO;
        scalar.encode_from(&r_minus_two);
        let expected =
            Projective::from_affine(&GENERATOR).mul_scalar(scalar.expose_secret()).affine();
        let mut scratch = ScalarScratch::ZERO;
        let mut projective = Projective::INFINITY;
        Projective::mul_scalar_projective_comb_secret(
            &GENERATOR_COMB,
            &scalar,
            &mut scratch,
            &mut projective,
        );
        let mut actual = Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true };
        Projective::to_affine_secret(&projective, &mut scratch, &mut actual).unwrap();
        assert!(expected.eql(&actual));
        assert_eq!(Fr::decode(&[0xFF; 32]).unwrap_err(), field::DecodeError::NonCanonical);
    }

    #[test]
    fn the_generator_comb_holds_every_four_tooth_subset_sum() {
        let base = Projective::from_affine(&GENERATOR);
        for (index, entry) in GENERATOR_COMB.iter().enumerate() {
            let actual = Point { x: entry.x, y: entry.y, infinity: index == 0 };
            let mut bytes = [0_u8; field::FR_BYTES];
            for tooth in (0..4_u32).filter(|tooth| index.checked_shr(*tooth).unwrap() & 1 == 1) {
                bytes[usize::try_from(tooth * 8).unwrap()] = 1;
            }
            assert!(base.mul_scalar(&bytes).affine().eql(&actual), "entry {index}");
        }
    }

    #[test]
    fn the_generator_is_the_generator_of_the_point_rows() {
        let expected = point_row("generator_rfc_first_nonzero_sgn0_ark_sort_disagreement");
        assert!(GENERATOR.eql(&expected));
    }

    #[test]
    fn the_psi_factors_are_the_inverse_powers_of_the_nonresidue() {
        assert!(PSI_X.eql(&inverse_nonresidue_power(3)));
        assert!(PSI_Y.eql(&inverse_nonresidue_power(2)));
    }

    #[test]
    fn psi_of_the_generator_is_the_psi_generator_row() {
        let image = psi_affine(&GENERATOR);
        assert!(image.eql(&point_row("psi_generator")));
    }

    #[test]
    fn endomorphism_multiplication_accepts_non_unit_z_and_infinity_jacobian_basis() {
        let mut bytes = [0x37_u8; field::FR_BYTES];
        bytes[31] = 0x52;
        let scalar = canonical(&bytes);
        let expected = Projective::from_affine(&GENERATOR).mul_scalar(&bytes).affine();

        let p0 = GENERATOR;
        let p1 = Point { x: psi_affine(&p0).x, y: psi_affine(&p0).y.neg(), infinity: false };
        let p2 = Point { x: psi_affine(&p1).x, y: psi_affine(&p1).y.neg(), infinity: false };
        let p3 = Point { x: psi_affine(&p2).x, y: psi_affine(&p2).y.neg(), infinity: false };
        let scales = [
            Fp2 { c0: Fp::FOUR, c1: Fp::ONE },
            Fp2 { c0: Fp::TWO_INVERSE, c1: Fp::FOUR },
            Fp2 { c0: Fp::ONE, c1: Fp::ONE.neg() },
            Fp2 { c0: Fp::FOUR.neg(), c1: Fp::TWO_INVERSE },
        ];
        let basis = [
            scale_jacobian(&p0, &scales[0]),
            scale_jacobian(&p1, &scales[1]),
            scale_jacobian(&p2, &scales[2]),
            scale_jacobian(&p3, &scales[3]),
        ];
        for point in &basis {
            assert!(!point.z.eql(&Fp2::ONE));
        }
        let mut scratch = ScalarScratch::ZERO;
        let mut actual = Projective::INFINITY;
        Projective::mul_scalar_projective_endomorphism_secret(
            &basis,
            &scalar,
            &mut scratch,
            &mut actual,
        )
        .unwrap();
        assert!(expected.eql(&actual.affine()));

        let inf_basis = [
            Projective::INFINITY,
            Projective::INFINITY,
            Projective::INFINITY,
            Projective::INFINITY,
        ];
        Projective::mul_scalar_projective_endomorphism_secret(
            &inf_basis,
            &scalar,
            &mut scratch,
            &mut actual,
        )
        .unwrap();
        assert!(actual.is_infinity());

        // Verify `Jacobian::mul_scalar` processes bit 255 (high bit of top byte).
        let mut bit255 = [0_u8; field::FR_BYTES];
        bit255[31] = 0x80;
        let by_mul = Projective::from_affine(&GENERATOR).mul_scalar(&bit255);
        let mut by_double = Projective::from_affine(&GENERATOR);
        for _ in 0_u32..255_u32 {
            by_double = by_double.double();
        }
        assert!(by_mul.eql(&by_double));
    }

    /// Scales an affine G2 point into Jacobian coordinates `(x * scale^2, y * scale^3, scale)`.
    fn scale_jacobian(point: &Point, scale: &Fp2) -> Projective {
        let z2 = scale.square();
        let z3 = z2.mul(scale);
        Projective { x: point.x.mul(&z2), y: point.y.mul(&z3), z: *scale }
    }
}
