//! The full uppercase mapping of Unicode 16, as Python's `str.upper` applies it, for the method
//! line of a btauth/1 payload.

/// First scalar of the Greek block whose uppercase gains a capital iota.
const IOTA_FIRST: u32 = 0x1F80;

/// Last scalar of that block.
const IOTA_LAST: u32 = 0x1FAF;

/// Scalars of that block that share one uppercase start.
const IOTA_ROW: u32 = 16;

/// Scalars of one row that map to distinct uppercase scalars.
const IOTA_COLUMNS: u32 = 8;

/// Uppercase starts of the three rows of that block.
const IOTA_UPPERCASE_STARTS: [u32; 3] = [0x1F08, 0x1F28, 0x1F68];

/// The capital iota those scalars gain.
const CAPITAL_IOTA: char = '\u{399}';

/// Bits of one packed scalar in [`STRIDED_MAPPINGS`].
const SCALAR_BITS: u32 = 21;

/// The low [`SCALAR_BITS`] bits.
const SCALAR_MASK: u64 = (1 << SCALAR_BITS) - 1;

/// Shift of the first uppercase scalar in a [`STRIDED_MAPPINGS`] entry.
const UPPERCASE_SHIFT: u32 = 2 * SCALAR_BITS;

/// Fields of an [`EXPANSION_MAPPINGS`] entry.
const EXPANSION_FIELDS: usize = 4;

/// Bit of a [`STRIDED_MAPPINGS`] entry whose range maps every second scalar; the low 21 bits
/// are the first scalar, the next 21 the last, and the next 21 the first uppercase scalar.
const STRIDE_FLAG: u32 = 63;

/// Most scalars one scalar maps to.
const MAX_UPPERCASE_SCALARS: usize = 3;

/// Ranges of scalars that map to a range of uppercase scalars, packed as described on
/// [`STRIDE_FLAG`].
#[rustfmt::skip]
static STRIDED_MAPPINGS: [u64; 85] = [
    0x3_0000_1EC0_00E0, 0x3_6000_1FC0_00F8, 0x8004_0000_25E0_0101,
    0x8004_C800_26E0_0133, 0x8004_E400_2900_013A, 0x8005_2800_2EE0_014B, 0x8005_E400_2FC0_017A,
    0x8006_0800_30A0_0183, 0x8006_8000_34A0_01A1, 0x8006_CC00_36C0_01B4, 0x8007_3400_3B80_01CE,
    0x8007_7800_3DE0_01DF, 0x8007_E000_43E0_01F9, 0x8008_8800_4660_0223, 0xB1_F800_4800_023F,
    0x8009_1800_49E0_0247, 0x6_2400_4AE0_0256, 0x6_C400_5160_028A, 0x800D_C000_6E60_0371,
    0xF_F400_6FA0_037B, 0xE_2000_75E0_03AD, 0xE_4400_7820_03B1, 0xE_8C00_7960_03C3,
    0xE_3800_79C0_03CD, 0x800F_6000_7DE0_03D9, 0x10_4000_89E0_0430, 0x10_0000_8BE0_0450,
    0x8011_8000_9020_0461, 0x8012_2800_97E0_048B, 0x8013_0400_99C0_04C2, 0x8013_4000_A5E0_04D1,
    0x14_C400_B0C0_0561, 0x72_4002_1F40_10D0, 0x72_F402_1FE0_10FD, 0x4F_C002_7FA0_13F8,
    0x10_8403_9080_1C83, 0x8078_0003_D2A0_1E01, 0x807A_8003_DFE0_1EA1, 0x7C_2003_E0E0_1F00,
    0x7C_6003_E2A0_1F10, 0x7C_A003_E4E0_1F20, 0x7C_E003_E6E0_1F30, 0x7D_2003_E8A0_1F40,
    0x807D_6403_EAE0_1F51, 0x7D_A003_ECE0_1F60, 0x7E_E803_EE20_1F70, 0x7F_2003_EEA0_1F72,
    0x7F_6803_EEE0_1F76, 0x7F_E003_EF20_1F78, 0x7F_A803_EF60_1F7A, 0x7F_E803_EFA0_1F7C,
    0x7E_E003_F620_1FB0, 0x7F_6003_FA20_1FD0, 0x7F_A003_FC20_1FE0, 0x85_8004_2FE0_2170,
    0x92_D804_9D20_24D0, 0xB0_0005_8BE0_2C30, 0x80B1_9C05_8D80_2C68, 0x80B2_0005_9C60_2C81,
    0x80B3_AC05_9DC0_2CEC, 0x42_8005_A4A0_2D00, 0x8299_0014_CDA0_A641, 0x829A_0014_D360_A681,
    0x829C_8814_E5E0_A723, 0x829C_C814_EDE0_A733, 0x829D_E414_EF80_A77A, 0x829D_F814_F0E0_A77F,
    0x829E_4014_F260_A791, 0x829E_5814_F520_A797, 0x829E_D014_F860_A7B5, 0x829F_1C14_F940_A7C8,
    0x829F_5814_FB60_A7D7, 0x4E_8015_77E0_AB70, 0x3FC_841F_EB40_FF41, 0x410_0020_89E1_0428,
    0x412_C020_9F61_04D8, 0x415_C020_B421_0597, 0x415_F020_B621_05A3, 0x416_3020_B721_05B3,
    0x416_5020_B781_05BB, 0x432_0021_9E41_0CC0, 0x435_4021_B0A1_0D70, 0x462_8023_1BE1_18C0,
    0x5B9_002D_CFE1_6E60, 0x7A4_003D_2861_E922,
];

/// Scalars that map to one uppercase scalar, as `[scalar, uppercase]`, sorted.
#[rustfmt::skip]
static INDIVIDUAL_MAPPINGS: [[u16; 2]; 113] = [
    [0x00B5, 0x039C], [0x00FF, 0x0178], [0x0131, 0x0049], [0x017F, 0x0053],
    [0x0180, 0x0243], [0x0188, 0x0187], [0x018C, 0x018B], [0x0192, 0x0191],
    [0x0195, 0x01F6], [0x0199, 0x0198], [0x019A, 0x023D], [0x019B, 0xA7DC],
    [0x019E, 0x0220], [0x01A8, 0x01A7], [0x01AD, 0x01AC], [0x01B0, 0x01AF],
    [0x01B9, 0x01B8], [0x01BD, 0x01BC], [0x01BF, 0x01F7], [0x01C5, 0x01C4],
    [0x01C6, 0x01C4], [0x01C8, 0x01C7], [0x01C9, 0x01C7], [0x01CB, 0x01CA],
    [0x01CC, 0x01CA], [0x01DD, 0x018E], [0x01F2, 0x01F1], [0x01F3, 0x01F1],
    [0x01F5, 0x01F4], [0x023C, 0x023B], [0x0242, 0x0241], [0x0250, 0x2C6F],
    [0x0251, 0x2C6D], [0x0252, 0x2C70], [0x0253, 0x0181], [0x0254, 0x0186],
    [0x0259, 0x018F], [0x025B, 0x0190], [0x025C, 0xA7AB], [0x0260, 0x0193],
    [0x0261, 0xA7AC], [0x0263, 0x0194], [0x0264, 0xA7CB], [0x0265, 0xA78D],
    [0x0266, 0xA7AA], [0x0268, 0x0197], [0x0269, 0x0196], [0x026A, 0xA7AE],
    [0x026B, 0x2C62], [0x026C, 0xA7AD], [0x026F, 0x019C], [0x0271, 0x2C6E],
    [0x0272, 0x019D], [0x0275, 0x019F], [0x027D, 0x2C64], [0x0280, 0x01A6],
    [0x0282, 0xA7C5], [0x0283, 0x01A9], [0x0287, 0xA7B1], [0x0288, 0x01AE],
    [0x0289, 0x0244], [0x028C, 0x0245], [0x0292, 0x01B7], [0x029D, 0xA7B2],
    [0x029E, 0xA7B0], [0x0345, 0x0399], [0x0377, 0x0376], [0x03AC, 0x0386],
    [0x03C2, 0x03A3], [0x03CC, 0x038C], [0x03D0, 0x0392], [0x03D1, 0x0398],
    [0x03D5, 0x03A6], [0x03D6, 0x03A0], [0x03D7, 0x03CF], [0x03F0, 0x039A],
    [0x03F1, 0x03A1], [0x03F2, 0x03F9], [0x03F3, 0x037F], [0x03F5, 0x0395],
    [0x03F8, 0x03F7], [0x03FB, 0x03FA], [0x04CF, 0x04C0], [0x1C80, 0x0412],
    [0x1C81, 0x0414], [0x1C82, 0x041E], [0x1C85, 0x0422], [0x1C86, 0x042A],
    [0x1C87, 0x0462], [0x1C88, 0xA64A], [0x1C8A, 0x1C89], [0x1D79, 0xA77D],
    [0x1D7D, 0x2C63], [0x1D8E, 0xA7C6], [0x1E9B, 0x1E60], [0x1FBE, 0x0399],
    [0x1FE5, 0x1FEC], [0x214E, 0x2132], [0x2184, 0x2183], [0x2C61, 0x2C60],
    [0x2C65, 0x023A], [0x2C66, 0x023E], [0x2C73, 0x2C72], [0x2C76, 0x2C75],
    [0x2CF3, 0x2CF2], [0x2D27, 0x10C7], [0x2D2D, 0x10CD], [0xA78C, 0xA78B],
    [0xA794, 0xA7C4], [0xA7CD, 0xA7CC], [0xA7D1, 0xA7D0], [0xA7F6, 0xA7F5],
    [0xAB53, 0xA7B3],
];

/// Scalars that map to two or three uppercase scalars, as `[scalar, first, second, third]`
/// with a zero third for two, sorted.
#[rustfmt::skip]
static EXPANSION_MAPPINGS: [[u16; EXPANSION_FIELDS]; 54] = [
    [0x00DF, 0x0053, 0x0053, 0x0000], [0x0149, 0x02BC, 0x004E, 0x0000], [0x01F0, 0x004A, 0x030C, 0x0000],
    [0x0390, 0x0399, 0x0308, 0x0301], [0x03B0, 0x03A5, 0x0308, 0x0301], [0x0587, 0x0535, 0x0552, 0x0000],
    [0x1E96, 0x0048, 0x0331, 0x0000], [0x1E97, 0x0054, 0x0308, 0x0000], [0x1E98, 0x0057, 0x030A, 0x0000],
    [0x1E99, 0x0059, 0x030A, 0x0000], [0x1E9A, 0x0041, 0x02BE, 0x0000], [0x1F50, 0x03A5, 0x0313, 0x0000],
    [0x1F52, 0x03A5, 0x0313, 0x0300], [0x1F54, 0x03A5, 0x0313, 0x0301], [0x1F56, 0x03A5, 0x0313, 0x0342],
    [0x1FB2, 0x1FBA, 0x0399, 0x0000], [0x1FB3, 0x0391, 0x0399, 0x0000], [0x1FB4, 0x0386, 0x0399, 0x0000],
    [0x1FB6, 0x0391, 0x0342, 0x0000], [0x1FB7, 0x0391, 0x0342, 0x0399], [0x1FBC, 0x0391, 0x0399, 0x0000],
    [0x1FC2, 0x1FCA, 0x0399, 0x0000], [0x1FC3, 0x0397, 0x0399, 0x0000], [0x1FC4, 0x0389, 0x0399, 0x0000],
    [0x1FC6, 0x0397, 0x0342, 0x0000], [0x1FC7, 0x0397, 0x0342, 0x0399], [0x1FCC, 0x0397, 0x0399, 0x0000],
    [0x1FD2, 0x0399, 0x0308, 0x0300], [0x1FD3, 0x0399, 0x0308, 0x0301], [0x1FD6, 0x0399, 0x0342, 0x0000],
    [0x1FD7, 0x0399, 0x0308, 0x0342], [0x1FE2, 0x03A5, 0x0308, 0x0300], [0x1FE3, 0x03A5, 0x0308, 0x0301],
    [0x1FE4, 0x03A1, 0x0313, 0x0000], [0x1FE6, 0x03A5, 0x0342, 0x0000], [0x1FE7, 0x03A5, 0x0308, 0x0342],
    [0x1FF2, 0x1FFA, 0x0399, 0x0000], [0x1FF3, 0x03A9, 0x0399, 0x0000], [0x1FF4, 0x038F, 0x0399, 0x0000],
    [0x1FF6, 0x03A9, 0x0342, 0x0000], [0x1FF7, 0x03A9, 0x0342, 0x0399], [0x1FFC, 0x03A9, 0x0399, 0x0000],
    [0xFB00, 0x0046, 0x0046, 0x0000], [0xFB01, 0x0046, 0x0049, 0x0000], [0xFB02, 0x0046, 0x004C, 0x0000],
    [0xFB03, 0x0046, 0x0046, 0x0049], [0xFB04, 0x0046, 0x0046, 0x004C], [0xFB05, 0x0053, 0x0054, 0x0000],
    [0xFB06, 0x0053, 0x0054, 0x0000], [0xFB13, 0x0544, 0x0546, 0x0000], [0xFB14, 0x0544, 0x0535, 0x0000],
    [0xFB15, 0x0544, 0x053B, 0x0000], [0xFB16, 0x054E, 0x0546, 0x0000], [0xFB17, 0x0544, 0x053D, 0x0000],
];

/// The uppercase scalars of one scalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Uppercase {
    /// The scalars, of which the first `len` are in use.
    scalars: [char; MAX_UPPERCASE_SCALARS],
    /// Scalars in use, from one to three.
    len: u8,
}

impl Uppercase {
    // laws: unverified -- slices fixed scalar array with runtime length
    /// The uppercase scalars.
    pub(crate) fn scalars(&self) -> &[char] {
        self.scalars.get(..usize::from(self.len)).unwrap_or(&[])
    }

    /// One uppercase scalar.
    const fn one(scalar: char) -> Self {
        Self { scalars: [scalar, '\0', '\0'], len: 1 }
    }
}

// laws: unverified -- searches sorted Unicode uppercase tables via binary search
/// The full uppercase mapping of `scalar`.
pub(crate) fn full_mapping(scalar: char) -> Uppercase {
    if scalar.is_ascii() {
        return Uppercase::one(scalar.to_ascii_uppercase());
    }
    let value = u32::from(scalar);
    if (IOTA_FIRST..=IOTA_LAST).contains(&value) {
        let offset = value.wrapping_sub(IOTA_FIRST);
        let row = usize::try_from(offset / IOTA_ROW).unwrap_or(0);
        let start = IOTA_UPPERCASE_STARTS.get(row).copied().unwrap_or(0);
        let uppercase = table_scalar(start.wrapping_add(value % IOTA_COLUMNS), scalar);
        return Uppercase { scalars: [uppercase, CAPITAL_IOTA, '\0'], len: 2 };
    }
    if let Some(&[_, first, second, third]) = find_expansion(value) {
        let len = if third == 0 { 2 } else { 3 };
        let scalars = [first, second, third].map(|part| table_scalar(u32::from(part), scalar));
        return Uppercase { scalars, len };
    }
    match find_scalar(value) {
        Some(uppercase) => Uppercase::one(table_scalar(uppercase, scalar)),
        None => Uppercase::one(scalar),
    }
}

/// The single uppercase scalar of `value`, from the strided and then the individual table.
fn find_scalar(value: u32) -> Option<u32> {
    let after = STRIDED_MAPPINGS.partition_point(|&encoded| mapping_start(encoded) <= value);
    if let Some(&encoded) = after.checked_sub(1).and_then(|index| STRIDED_MAPPINGS.get(index)) {
        let start = mapping_start(encoded);
        let stride = if encoded >> STRIDE_FLAG == 0 { 1 } else { 2 };
        let offset = value.wrapping_sub(start);
        if value <= mapping_end(encoded) && offset.is_multiple_of(stride) {
            return Some(mapping_uppercase_start(encoded).wrapping_add(offset));
        }
    }
    let bmp = u16::try_from(value).ok()?;
    let index = INDIVIDUAL_MAPPINGS.binary_search_by_key(&bmp, |&[source, _]| source).ok()?;
    INDIVIDUAL_MAPPINGS.get(index).map(|&[_, uppercase]| u32::from(uppercase))
}

/// The expansion entry of `value`, when it has one.
fn find_expansion(value: u32) -> Option<&'static [u16; EXPANSION_FIELDS]> {
    let bmp = u16::try_from(value).ok()?;
    let index = EXPANSION_MAPPINGS.binary_search_by_key(&bmp, |&[source, ..]| source).ok()?;
    EXPANSION_MAPPINGS.get(index)
}

/// The first scalar of a strided entry.
const fn mapping_start(encoded: u64) -> u32 {
    low_scalar(encoded)
}

/// The last scalar of a strided entry.
const fn mapping_end(encoded: u64) -> u32 {
    low_scalar(encoded >> SCALAR_BITS)
}

/// The first uppercase scalar of a strided entry.
const fn mapping_uppercase_start(encoded: u64) -> u32 {
    low_scalar(encoded >> UPPERCASE_SHIFT)
}

/// The low 21 bits of `encoded`.
const fn low_scalar(encoded: u64) -> u32 {
    let [first, second, third, ..] = (encoded & SCALAR_MASK).to_le_bytes();
    u32::from_le_bytes([first, second, third, 0])
}

/// The scalar the tables name by `value`, or `fallback` when `value` names none, which the test
/// of every scalar's mapping shows never happens.
fn table_scalar(value: u32, fallback: char) -> char {
    char::from_u32(value).unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_crypto::hash;

    use super::*;

    /// Uppercase of `scalar` as a fixed triple padded with NUL.
    fn triple(scalar: u32) -> ([char; MAX_UPPERCASE_SCALARS], usize) {
        let uppercase = full_mapping(char::from_u32(scalar).unwrap());
        (uppercase.scalars, uppercase.scalars().len())
    }

    #[test]
    fn mappings_cover_the_python_expansion_classes() {
        assert_eq!(triple(0xDF), (['S', 'S', '\0'], 2));
        assert_eq!(triple(0x149), ([char::from_u32(0x2BC).unwrap(), 'N', '\0'], 2));
        let iota_expansion = [0x399, 0x308, 0x301].map(|value| char::from_u32(value).unwrap());
        assert_eq!(triple(0x390), (iota_expansion, 3));
        assert_eq!(triple(0x10428), ([char::from_u32(0x10400).unwrap(), '\0', '\0'], 1));
        assert_eq!(triple(0x1F80), ([char::from_u32(0x1F08).unwrap(), CAPITAL_IOTA, '\0'], 2));
        assert_eq!(triple(0x1FAF), ([char::from_u32(0x1F6F).unwrap(), CAPITAL_IOTA, '\0'], 2));
        assert_eq!(triple(0x1F7F), (['\u{1F7F}', '\0', '\0'], 1));
        assert_eq!(triple(u32::from('a')), (['A', '\0', '\0'], 1));
    }

    #[test]
    fn mappings_match_the_python_unicode_16_full_scalar_corpus() {
        let mut corpus = Vec::new();
        for scalar in (0..=0x10_FFFF_u32).filter_map(char::from_u32) {
            corpus.extend_from_slice(&u32::from(scalar).to_le_bytes());
            let mut encoded = [0_u8; 12];
            let mut written = 0_usize;
            for part in full_mapping(scalar).scalars() {
                written += part.encode_utf8(&mut encoded[written..]).len();
            }
            corpus.push(u8::try_from(written).unwrap());
            corpus.extend_from_slice(&encoded[..written]);
        }
        let mut digest = [0_u8; 32];
        hash::sha2_256(&corpus, &mut digest);
        let expected = *b"\xf4\x2a\x3c\x50\x7c\x61\x1d\x81\x3e\x63\x68\x33\xe4\x73\x75\x74\x94\x0d\x99\x47\xa5\x96\x70\x34\xe9\xfa\x74\xf7\x56\x4a\xae\x36";
        assert_eq!(digest, expected);
    }
}
