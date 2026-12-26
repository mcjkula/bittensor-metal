//! Split-radix FFT, inverse FFT, and polynomial operations over [`Fpr`].

use crate::falcon::fpr::Fpr;

/// Complex multiplication `(x_re + i * x_im) * (y_re + i * y_im)`.
#[inline]
pub(crate) fn flc_mul(x_re: Fpr, x_im: Fpr, y_re: Fpr, y_im: Fpr) -> (Fpr, Fpr) {
    (x_re.mul(y_re).sub(x_im.mul(y_im)), x_re.mul(y_im).add(x_im.mul(y_re)))
}

/// Returns `(re, im)` for split-radix twiddle `(blocks, block)` (`blocks = 2^level` in
/// `2..=512`, `0 <= block < blocks / 2`) using quarter-turn symmetry for odd `block`.
#[inline]
pub(crate) fn gm_fft_root(blocks: usize, block: usize) -> (Fpr, Fpr) {
    let flat = (blocks >> 2_u32).wrapping_add(block >> 1_u32);
    let [re, im] = GM_FFT.get(flat).copied().unwrap_or([Fpr::ZERO, Fpr::ZERO]);
    if (block & 1) == 0 { (re, im) } else { (im.neg(), re) }
}

/// Applies one forward FFT butterfly layer over `blocks` blocks of size `span`.
fn layer(re_all: &mut [Fpr], im_all: &mut [Fpr], blocks: usize, span: usize) {
    let half_blocks = blocks >> 1_u32;
    let half_span = span >> 1_u32;
    if half_span == 1 {
        let (re_pairs, _) = re_all.as_chunks_mut::<2>();
        let (im_pairs, _) = im_all.as_chunks_mut::<2>();
        let mut block: usize = 0;
        // reason: `re_pairs` and `im_pairs` both have length `half_blocks`.
        for ([x_re, y_re], [x_im, y_im]) in re_pairs.iter_mut().zip(im_pairs) {
            let (root_re, root_im) = gm_fft_root(blocks, block);
            let (z_re, z_im) = flc_mul(*y_re, *y_im, root_re, root_im);
            let orig_re = *x_re;
            let orig_im = *x_im;
            *x_re = orig_re.add(z_re);
            *x_im = orig_im.add(z_im);
            *y_re = orig_re.sub(z_re);
            *y_im = orig_im.sub(z_im);
            block = block.wrapping_add(1);
        }
        return;
    }
    for block in 0..half_blocks {
        let (root_re, root_im) = gm_fft_root(blocks, block);
        let base = block.wrapping_mul(span);
        let end = base.wrapping_add(span);
        let Some(re_slice) = re_all.get_mut(base..end) else { return };
        let Some(im_slice) = im_all.get_mut(base..end) else { return };
        let Some((re_lo, re_hi)) = re_slice.split_at_mut_checked(half_span) else { return };
        let Some((im_lo, im_hi)) = im_slice.split_at_mut_checked(half_span) else { return };
        // reason: all four slices have length `half_span`.
        for ((x_re, x_im), (y_re, y_im)) in
            re_lo.iter_mut().zip(im_lo).zip(re_hi.iter_mut().zip(im_hi))
        {
            let (z_re, z_im) = flc_mul(*y_re, *y_im, root_re, root_im);
            let orig_re = *x_re;
            let orig_im = *x_im;
            *x_re = orig_re.add(z_re);
            *x_im = orig_im.add(z_im);
            *y_re = orig_re.sub(z_re);
            *y_im = orig_im.sub(z_im);
        }
    }
}

/// Applies one inverse FFT butterfly layer over `blocks` blocks with stride `half_span`.
fn ifft_layer(re_all: &mut [Fpr], im_all: &mut [Fpr], blocks: usize, half_span: usize) {
    let half_blocks = blocks >> 1_u32;
    let span = half_span.wrapping_shl(1);
    if half_span == 1 {
        let (re_pairs, _) = re_all.as_chunks_mut::<2>();
        let (im_pairs, _) = im_all.as_chunks_mut::<2>();
        let mut block: usize = 0;
        // reason: `re_pairs` and `im_pairs` both have length `half_blocks`.
        for ([x_re, y_re], [x_im, y_im]) in re_pairs.iter_mut().zip(im_pairs) {
            let (root_re, root_im) = gm_fft_root(blocks, block);
            let orig_re = *x_re;
            let orig_im = *x_im;
            let second_re = *y_re;
            let second_im = *y_im;
            *x_re = orig_re.add(second_re);
            *x_im = orig_im.add(second_im);
            let (z_re, z_im) =
                flc_mul(orig_re.sub(second_re), orig_im.sub(second_im), root_re, root_im.neg());
            *y_re = z_re;
            *y_im = z_im;
            block = block.wrapping_add(1);
        }
        return;
    }
    for block in 0..half_blocks {
        let (root_re, raw_im) = gm_fft_root(blocks, block);
        let root_im = raw_im.neg();
        let base = block.wrapping_mul(span);
        let end = base.wrapping_add(span);
        let Some(re_slice) = re_all.get_mut(base..end) else { return };
        let Some(im_slice) = im_all.get_mut(base..end) else { return };
        let Some((re_lo, re_hi)) = re_slice.split_at_mut_checked(half_span) else { return };
        let Some((im_lo, im_hi)) = im_slice.split_at_mut_checked(half_span) else { return };
        // reason: all four slices have length `half_span`.
        for ((x_re, x_im), (y_re, y_im)) in
            re_lo.iter_mut().zip(im_lo).zip(re_hi.iter_mut().zip(im_hi))
        {
            let orig_re = *x_re;
            let orig_im = *x_im;
            let second_re = *y_re;
            let second_im = *y_im;
            *x_re = orig_re.add(second_re);
            *x_im = orig_im.add(second_im);
            let (z_re, z_im) =
                flc_mul(orig_re.sub(second_re), orig_im.sub(second_im), root_re, root_im);
            *y_re = z_re;
            *y_im = z_im;
        }
    }
}

/// Converts a polynomial of length `2^logn` from coefficient form to FFT representation in place.
pub(crate) fn fft(logn: u32, poly: &mut [Fpr]) {
    if logn < 2 {
        return;
    }
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let Some((re_all, im_all)) = poly.split_at_mut_checked(half_degree) else { return };
    let Some(im_all) = im_all.get_mut(..half_degree) else { return };
    let mut span = half_degree;
    for level in 1..logn {
        let blocks = 1_usize.wrapping_shl(level);
        layer(re_all, im_all, blocks, span);
        span >>= 1_u32;
    }
}

/// Converts a polynomial of length `2^logn` from FFT representation back to coefficient form.
pub(crate) fn ifft(logn: u32, poly: &mut [Fpr]) {
    if logn < 2 {
        return;
    }
    let degree = 1_usize.wrapping_shl(logn);
    let half_degree = degree >> 1_u32;
    let Some(active) = poly.get_mut(..degree) else { return };
    {
        let Some((re_all, im_all)) = active.split_at_mut_checked(half_degree) else { return };
        let mut half_span: usize = 1;
        for level in 1..logn {
            let blocks = 1_usize.wrapping_shl(logn.wrapping_sub(level));
            ifft_layer(re_all, im_all, blocks, half_span);
            half_span = half_span.wrapping_shl(1);
        }
    }
    Fpr::slice_div2e(active, logn.wrapping_sub(1));
}

/// Loads small signed coefficients into `target` as exact [`Fpr`] values.
pub(crate) fn poly_set_small(target: &mut [Fpr], source: &[i8]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &coeff) in target.iter_mut().zip(source) {
        *slot = Fpr::from_i32(i32::from(coeff));
    }
}

/// Adds `right` into `left` coefficient-wise.
pub(crate) fn poly_add(left: &mut [Fpr], right: &[Fpr]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &other) in left.iter_mut().zip(right) {
        *slot = slot.add(other);
    }
}

/// Subtracts `right` from `left` coefficient-wise.
pub(crate) fn poly_sub(left: &mut [Fpr], right: &[Fpr]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &other) in left.iter_mut().zip(right) {
        *slot = slot.sub(other);
    }
}

/// Negates every coefficient of `poly`.
pub(crate) fn poly_neg(poly: &mut [Fpr]) {
    for slot in poly.iter_mut() {
        *slot = slot.neg();
    }
}

/// Multiplies `left` by `right` pointwise in FFT representation.
pub(crate) fn poly_mul(logn: u32, left: &mut [Fpr], right: &[Fpr]) {
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let Some((left_re, left_im)) = left.split_at_mut_checked(half_degree) else { return };
    let Some((right_re, right_im)) = right.split_at_checked(half_degree) else { return };
    let Some(left_im) = left_im.get_mut(..half_degree) else { return };
    let Some(right_im) = right_im.get(..half_degree) else { return };
    // reason: all four half-slices have length `half_degree`.
    for ((a_re, a_im), (&b_re, &b_im)) in
        left_re.iter_mut().zip(left_im).zip(right_re.iter().zip(right_im))
    {
        let (re, im) = flc_mul(*a_re, *a_im, b_re, b_im);
        *a_re = re;
        *a_im = im;
    }
}

/// Splits FFT polynomial `source` (`2^logn`) into half-degree polynomials `even` and `odd`.
pub(crate) fn poly_split(logn: u32, even: &mut [Fpr], odd: &mut [Fpr], source: &[Fpr]) {
    if logn == 1 {
        if let Some(even0) = even.first_mut()
            && let Some(odd0) = odd.first_mut()
            && let Some([first, second]) = source.first_chunk::<2>()
        {
            *even0 = *first;
            *odd0 = *second;
        }
        return;
    }
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let quarter = half_degree >> 1_u32;
    let Some((source_re, source_im)) = source.split_at_checked(half_degree) else { return };
    let Some(source_im) = source_im.get(..half_degree) else { return };
    let Some((even_re, even_im)) = even.split_at_mut_checked(quarter) else { return };
    let Some(even_im) = even_im.get_mut(..quarter) else { return };
    let Some((odd_re, odd_im)) = odd.split_at_mut_checked(quarter) else { return };
    let Some(odd_im) = odd_im.get_mut(..quarter) else { return };
    let (src_re_pairs, _) = source_re.as_chunks::<2>();
    let (src_im_pairs, _) = source_im.as_chunks::<2>();
    let mut index: usize = 0;
    // reason: all six iterators have length `quarter`.
    for ((&[a_re, b_re], &[a_im, b_im]), ((even_real, even_imag), (odd_real, odd_imag))) in
        src_re_pairs
            .iter()
            .zip(src_im_pairs)
            .zip(even_re.iter_mut().zip(even_im).zip(odd_re.iter_mut().zip(odd_im)))
    {
        *even_real = a_re.add(b_re).half();
        *even_imag = a_im.add(b_im).half();
        let (root_re, root_im) = gm_fft_root(half_degree, index);
        let (prod_re, prod_im) = flc_mul(a_re.sub(b_re), a_im.sub(b_im), root_re, root_im.neg());
        *odd_real = prod_re.half();
        *odd_imag = prod_im.half();
        index = index.wrapping_add(1);
    }
}

/// Splits a self-adjoint FFT polynomial `source` (`2^logn`) into `even` (self-adjoint) and `odd`.
pub(crate) fn poly_split_selfadj(logn: u32, even: &mut [Fpr], odd: &mut [Fpr], source: &[Fpr]) {
    if logn == 1 {
        if let (Some(even0), Some(odd0), Some(&first)) =
            (even.first_mut(), odd.first_mut(), source.first())
        {
            *even0 = first;
            *odd0 = Fpr::ZERO;
        }
        return;
    }
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let quarter = half_degree >> 1_u32;
    let Some(source_re) = source.get(..half_degree) else { return };
    let Some((even_re, even_im)) = even.split_at_mut_checked(quarter) else { return };
    let Some(even_im) = even_im.get_mut(..quarter) else { return };
    let Some((odd_re, odd_im)) = odd.split_at_mut_checked(quarter) else { return };
    let Some(odd_im) = odd_im.get_mut(..quarter) else { return };
    let (src_re_pairs, _) = source_re.as_chunks::<2>();
    let mut index: usize = 0;
    // reason: all five iterators have length `quarter`.
    for (&[a_re, b_re], ((even_real, even_imag), (odd_real, odd_imag))) in
        src_re_pairs.iter().zip(even_re.iter_mut().zip(even_im).zip(odd_re.iter_mut().zip(odd_im)))
    {
        *even_real = a_re.add(b_re).half();
        *even_imag = Fpr::ZERO;
        let half_diff = a_re.sub(b_re).half();
        let (root_re, root_im) = gm_fft_root(half_degree, index);
        *odd_real = half_diff.mul(root_re);
        *odd_imag = half_diff.mul(root_im.neg());
        index = index.wrapping_add(1);
    }
}

/// Merges half-degree FFT polynomials `even` and `odd` into `target` (`2^logn`).
pub(crate) fn poly_merge(logn: u32, target: &mut [Fpr], even: &[Fpr], odd: &[Fpr]) {
    if logn == 1 {
        if let (Some([target0, target1]), Some(&even0), Some(&odd0)) =
            (target.first_chunk_mut::<2>(), even.first(), odd.first())
        {
            *target0 = even0;
            *target1 = odd0;
        }
        return;
    }
    let half_degree = 1_usize.wrapping_shl(logn.wrapping_sub(1));
    let quarter = half_degree >> 1_u32;
    let Some((target_re, target_im)) = target.split_at_mut_checked(half_degree) else { return };
    let Some(target_im) = target_im.get_mut(..half_degree) else { return };
    let Some((even_re, even_im)) = even.split_at_checked(quarter) else { return };
    let Some(even_im) = even_im.get(..quarter) else { return };
    let Some((odd_re, odd_im)) = odd.split_at_checked(quarter) else { return };
    let Some(odd_im) = odd_im.get(..quarter) else { return };
    let (re_pairs, _) = target_re.as_chunks_mut::<2>();
    let (im_pairs, _) = target_im.as_chunks_mut::<2>();
    let mut index: usize = 0;
    // reason: all six iterators have length `quarter`.
    for (([real0, real1], [imag0, imag1]), ((&a_re, &a_im), (&o_re, &o_im))) in re_pairs
        .iter_mut()
        .zip(im_pairs)
        .zip(even_re.iter().zip(even_im).zip(odd_re.iter().zip(odd_im)))
    {
        let (root_re, root_im) = gm_fft_root(half_degree, index);
        let (b_re, b_im) = flc_mul(o_re, o_im, root_re, root_im);
        *real0 = a_re.add(b_re);
        *imag0 = a_im.add(b_im);
        *real1 = a_re.sub(b_re);
        *imag1 = a_im.sub(b_im);
        index = index.wrapping_add(1);
    }
}

const _: () = assert!(size_of::<[[Fpr; 2]; 256]>() == 4_096, "compacted GM_FFT is 4 KiB");

/// Compacted even-indexed split-radix FFT twiddle factors `[cos, sin]` (`4 KiB`).
static GM_FFT: [[Fpr; 2]; 256] = [
    [Fpr::scaled(6_369_051_672_525_773, -53), Fpr::scaled(6_369_051_672_525_773, -53)],
    [Fpr::scaled(8_321_567_036_706_118, -53), Fpr::scaled(6_893_811_853_601_123, -54)],
    [Fpr::scaled(8_834_128_446_708_912, -53), Fpr::scaled(7_028_869_612_283_403, -55)],
    [Fpr::scaled(5_004_131_788_810_440, -53), Fpr::scaled(7_489_212_472_271_267, -53)],
    [Fpr::scaled(8_963_827_128_411_430, -53), Fpr::scaled(7_062_879_306_626_092, -56)],
    [Fpr::scaled(5_714_106_716_331_478, -53), Fpr::scaled(6_962_659_179_435_841, -53)],
    [Fpr::scaled(7_943_640_554_978_737, -53), Fpr::scaled(8_491_928_673_252_923, -54)],
    [Fpr::scaled(5_229_303_857_258_246, -54), Fpr::scaled(8_619_352_278_838_746, -53)],
    [Fpr::scaled(8_996_349_688_769_918, -53), Fpr::scaled(7_071_397_114_140_692, -57)],
    [Fpr::scaled(6_048_865_317_612_704, -53), Fpr::scaled(6_673_894_424_096_687, -53)],
    [Fpr::scaled(8_142_411_687_315_315, -53), Fpr::scaled(7_702_147_837_811_904, -54)],
    [Fpr::scaled(6_068_868_072_808_413, -54), Fpr::scaled(8_480_675_002_222_309, -53)],
    [Fpr::scaled(8_737_264_780_849_367, -53), Fpr::scaled(8_754_283_581_366_043, -55)],
    [Fpr::scaled(4_630_625_854_357_486, -53), Fpr::scaled(7_725_732_496_764_478, -53)],
    [Fpr::scaled(7_234_650_278_954_817, -53), Fpr::scaled(5_365_582_331_473_973, -53)],
    [Fpr::scaled(5_286_522_480_648_506, -55), Fpr::scaled(8_909_709_923_362_071, -53)],
    [Fpr::scaled(9_004_486_454_725_901, -53), Fpr::scaled(7_073_527_528_384_126, -58)],
    [Fpr::scaled(6_210_829_080_669_407, -53), Fpr::scaled(6_523_437_785_808_790, -53)],
    [Fpr::scaled(8_234_469_430_249_786, -53), Fpr::scaled(7_300_178_522_992_010, -54)],
    [Fpr::scaled(6_483_292_609_725_855, -54), Fpr::scaled(8_403_652_042_342_972, -53)],
    [Fpr::scaled(8_788_343_498_532_233, -53), Fpr::scaled(7_893_954_108_215_139, -55)],
    [Fpr::scaled(4_818_830_163_135_267, -53), Fpr::scaled(7_609_764_403_282_432, -53)],
    [Fpr::scaled(7_364_149_319_706_498, -53), Fpr::scaled(5_186_419_112_612_575, -53)],
    [Fpr::scaled(6_159_551_188_123_590, -55), Fpr::scaled(8_874_592_046_238_633, -53)],
    [Fpr::scaled(8_939_460_924_383_187, -53), Fpr::scaled(8_820_618_739_413_774, -56)],
    [Fpr::scaled(5_541_513_524_170_937, -53), Fpr::scaled(7_100_793_355_396_091, -53)],
    [Fpr::scaled(7_837_046_897_874_218, -53), Fpr::scaled(8_879_264_459_430_586, -54)],
    [Fpr::scaled(4_804_669_900_715_639, -54), Fpr::scaled(8_680_923_061_569_891, -53)],
    [Fpr::scaled(8_552_589_520_593_170, -53), Fpr::scaled(5_650_787_876_693_505, -54)],
    [Fpr::scaled(8_099_477_666_776_158, -54), Fpr::scaled(8_045_449_260_044_789, -53)],
    [Fpr::scaled(6_820_330_957_936_494, -53), Fpr::scaled(5_883_257_944_270_313, -53)],
    [Fpr::scaled(5_300_885_459_442_166, -56), Fpr::scaled(8_982_793_858_156_602, -53)],
    [Fpr::scaled(9_006_521_029_202_651, -53), Fpr::scaled(7_074_060_192_106_372, -59)],
    [Fpr::scaled(6_290_414_033_205_309, -53), Fpr::scaled(6_446_730_156_091_567, -53)],
    [Fpr::scaled(8_278_641_599_964_811, -53), Fpr::scaled(7_097_529_619_223_511, -54)],
    [Fpr::scaled(6_689_055_905_271_015, -54), Fpr::scaled(8_363_239_276_060_827, -53)],
    [Fpr::scaled(8_811_899_492_445_997, -53), Fpr::scaled(7_461_973_733_147_729, -55)],
    [Fpr::scaled(4_911_850_829_306_697, -53), Fpr::scaled(7_550_056_943_179_025, -53)],
    [Fpr::scaled(7_427_240_153_512_674, -53), Fpr::scaled(5_095_659_144_473_433, -53)],
    [Fpr::scaled(6_594_706_969_509_681, -55), Fpr::scaled(8_855_027_013_722_231, -53)],
    [Fpr::scaled(8_952_318_119_487_099, -53), Fpr::scaled(7_942_347_067_146_965, -56)],
    [Fpr::scaled(5_628_233_915_913_940, -53), Fpr::scaled(7_032_255_783_343_117, -53)],
    [Fpr::scaled(7_890_937_899_537_737, -53), Fpr::scaled(8_686_250_625_038_550, -54)],
    [Fpr::scaled(5_017_364_677_319_486, -54), Fpr::scaled(8_650_789_058_710_388, -53)],
    [Fpr::scaled(8_586_617_456_218_381, -53), Fpr::scaled(5_440_455_523_270_994, -54)],
    [Fpr::scaled(8_296_327_868_244_873, -54), Fpr::scaled(7_995_146_927_371_163, -53)],
    [Fpr::scaled(6_892_014_024_666_815, -53), Fpr::scaled(5_799_118_993_295_673, -53)],
    [Fpr::scaled(6_182_347_902_460_953, -56), Fpr::scaled(8_973_986_217_941_769, -53)],
    [Fpr::scaled(8_990_248_722_657_709, -53), Fpr::scaled(8_837_249_445_142_752, -57)],
    [Fpr::scaled(5_966_510_898_238_870, -53), Fpr::scaled(6_747_620_774_451_057, -53)],
    [Fpr::scaled(8_094_539_977_653_340, -53), Fpr::scaled(7_901_407_713_763_047, -54)],
    [Fpr::scaled(5_860_269_242_247_018, -54), Fpr::scaled(8_517_273_596_445_054, -53)],
    [Fpr::scaled(8_709_749_749_347_266, -53), Fpr::scaled(4_591_251_558_497_710, -54)],
    [Fpr::scaled(4_535_470_554_627_767, -53), Fpr::scaled(7_781_975_665_774_802, -53)],
    [Fpr::scaled(7_168_261_574_088_514, -53), Fpr::scaled(5_453_958_600_874_483, -53)],
    [Fpr::scaled(4_848_781_029_471_607, -55), Fpr::scaled(8_925_257_479_345_985, -53)],
    [Fpr::scaled(8_892_820_597_836_187, -53), Fpr::scaled(5_723_467_800_985_178, -55)],
    [Fpr::scaled(5_276_398_025_110_506, -53), Fpr::scaled(7_299_949_472_100_244, -53)],
    [Fpr::scaled(7_668_325_860_857_618, -53), Fpr::scaled(4_725_083_798_866_319, -53)],
    [Fpr::scaled(8_324_745_682_830_097, -55), Fpr::scaled(8_763_464_012_413_658, -53)],
    [Fpr::scaled(8_442_799_249_538_603, -53), Fpr::scaled(6_276_552_954_161_094, -54)],
    [Fpr::scaled(7_501_728_046_727_114, -54), Fpr::scaled(8_189_057_179_727_324, -53)],
    [Fpr::scaled(6_599_163_009_790_561, -53), Fpr::scaled(6_130_308_800_119_180, -53)],
    [Fpr::scaled(5_304_479_856_743_885, -57), Fpr::scaled(9_001_095_837_710_173, -53)],
    [Fpr::scaled(9_007_029_696_760_466, -53), Fpr::scaled(7_074_193_361_797_233, -60)],
    [Fpr::scaled(6_329_852_010_540_816, -53), Fpr::scaled(6_408_011_543_315_061, -53)],
    [Fpr::scaled(8_300_260_568_395_001, -53), Fpr::scaled(6_995_802_430_416_048, -54)],
    [Fpr::scaled(6_791_561_728_666_308, -54), Fpr::scaled(8_342_560_202_721_672, -53)],
    [Fpr::scaled(8_823_180_063_448_708, -53), Fpr::scaled(7_245_558_068_298_598, -55)],
    [Fpr::scaled(4_958_084_643_600_824, -53), Fpr::scaled(7_519_776_265_388_244, -53)],
    [Fpr::scaled(7_458_366_714_537_629, -53), Fpr::scaled(5_049_990_531_286_555, -53)],
    [Fpr::scaled(6_811_916_523_300_038, -55), Fpr::scaled(8_844_744_230_026_167, -53)],
    [Fpr::scaled(8_958_241_260_309_380, -53), Fpr::scaled(7_502_754_424_118_275, -56)],
    [Fpr::scaled(5_671_277_076_310_961, -53), Fpr::scaled(6_997_589_209_028_812, -53)],
    [Fpr::scaled(7_917_438_270_796_208, -53), Fpr::scaled(8_589_251_339_374_868, -54)],
    [Fpr::scaled(5_123_430_714_424_177, -54), Fpr::scaled(8_635_233_224_599_694, -53)],
    [Fpr::scaled(8_603_146_819_336_178, -53), Fpr::scaled(5_334_980_119_757_703, -54)],
    [Fpr::scaled(8_394_286_290_816_088, -54), Fpr::scaled(7_969_543_765_584_135, -53)],
    [Fpr::scaled(6_927_467_009_660_074, -53), Fpr::scaled(5_756_721_223_463_751, -53)],
    [Fpr::scaled(6_622_738_275_719_969, -56), Fpr::scaled(8_969_075_513_488_470, -53)],
    [Fpr::scaled(8_993_468_505_216_860, -53), Fpr::scaled(7_954_473_020_348_387, -57)],
    [Fpr::scaled(6_007_801_203_085_623, -53), Fpr::scaled(6_710_883_929_767_346, -53)],
    [Fpr::scaled(8_118_628_663_374_582, -53), Fpr::scaled(7_801_924_644_814_081, -54)],
    [Fpr::scaled(5_964_680_940_960_804, -54), Fpr::scaled(8_499_134_293_134_885, -53)],
    [Fpr::scaled(8_723_671_485_748_716, -53), Fpr::scaled(8_968_562_179_829_241, -55)],
    [Fpr::scaled(4_583_134_480_704_026, -53), Fpr::scaled(7_754_000_048_129_257, -53)],
    [Fpr::scaled(7_201_591_494_446_370, -53), Fpr::scaled(5_409_872_305_491_543, -53)],
    [Fpr::scaled(5_067_747_153_968_079, -55), Fpr::scaled(8_917_651_573_624_763, -53)],
    [Fpr::scaled(8_901_432_827_556_552, -53), Fpr::scaled(5_505_098_772_745_492, -55)],
    [Fpr::scaled(5_321_090_346_314_263, -53), Fpr::scaled(7_267_436_682_969_301, -53)],
    [Fpr::scaled(7_697_174_075_937_797, -53), Fpr::scaled(4_677_942_887_564_769, -53)],
    [Fpr::scaled(8_539_675_389_073_947, -55), Fpr::scaled(8_750_529_122_869_341, -53)],
    [Fpr::scaled(8_461_896_418_689_196, -53), Fpr::scaled(6_172_826_715_203_219, -54)],
    [Fpr::scaled(7_602_081_049_296_905, -54), Fpr::scaled(8_165_888_154_058_130, -53)],
    [Fpr::scaled(6_636_653_650_073_061, -53), Fpr::scaled(6_089_701_695_779_408, -53)],
    [Fpr::scaled(6_188_054_973_828_419, -57), Fpr::scaled(8_998_892_164_841_951, -53)],
    [Fpr::scaled(9_002_960_624_407_544, -53), Fpr::scaled(8_841_410_057_981_697, -58)],
    [Fpr::scaled(6_170_685_101_797_492, -53), Fpr::scaled(6_561_423_914_750_605, -53)],
    [Fpr::scaled(8_211_917_892_022_175, -53), Fpr::scaled(7_401_092_608_336_357, -54)],
    [Fpr::scaled(6_380_042_884_447_767, -54), Fpr::scaled(8_423_384_213_768_154, -53)],
    [Fpr::scaled(8_776_068_962_491_037, -53), Fpr::scaled(8_109_502_554_616_454, -55)],
    [Fpr::scaled(4_772_046_813_433_470, -53), Fpr::scaled(7_639_188_937_642_932, -53)],
    [Fpr::scaled(7_332_187_422_259_511, -53), Fpr::scaled(5_231_507_050_503_336, -53)],
    [Fpr::scaled(5_941_621_343_897_074, -55), Fpr::scaled(8_883_873_558_446_555, -53)],
    [Fpr::scaled(8_932_527_354_167_686, -53), Fpr::scaled(4_629_632_351_109_917, -55)],
    [Fpr::scaled(5_497_839_557_798_690, -53), Fpr::scaled(7_134_661_772_733_911, -53)],
    [Fpr::scaled(7_809_658_296_434_922, -53), Fpr::scaled(8_975_271_741_297_168, -54)],
    [Fpr::scaled(4_698_049_169_054_608, -54), Fpr::scaled(8_695_500_095_790_524, -53)],
    [Fpr::scaled(8_535_092_229_218_300, -53), Fpr::scaled(5_755_636_907_708_500, -54)],
    [Fpr::scaled(8_000_593_299_177_483, -54), Fpr::scaled(8_070_146_537_076_992, -53)],
    [Fpr::scaled(6_784_103_575_026_380, -53), Fpr::scaled(5_924_995_957_629_083, -53)],
    [Fpr::scaled(4_859_846_576_245_171, -56), Fpr::scaled(8_986_690_462_315_460, -53)],
    [Fpr::scaled(8_978_559_056_886_080, -53), Fpr::scaled(5_741_724_767_297_686, -56)],
    [Fpr::scaled(5_841_298_429_575_172, -53), Fpr::scaled(6_856_301_559_240_908, -53)],
    [Fpr::scaled(8_020_449_076_395_251, -53), Fpr::scaled(8_198_057_093_618_523, -54)],
    [Fpr::scaled(5_545_726_096_708_791, -54), Fpr::scaled(8_569_764_811_806_532, -53)],
    [Fpr::scaled(8_666_019_195_502_468, -53), Fpr::scaled(4_911_109_739_270_519, -54)],
    [Fpr::scaled(8_782_922_878_275_687, -54), Fpr::scaled(7_864_140_438_927_325, -53)],
    [Fpr::scaled(7_066_657_597_201_826, -53), Fpr::scaled(5_584_978_855_691_076, -53)],
    [Fpr::scaled(8_381_640_685_297_609, -56), Fpr::scaled(8_946_057_928_947_489, -53)],
    [Fpr::scaled(8_864_976_410_656_110, -53), Fpr::scaled(6_377_249_128_729_266, -55)],
    [Fpr::scaled(5_141_135_908_973_599, -53), Fpr::scaled(7_395_833_961_093_832, -53)],
    [Fpr::scaled(7_580_053_365_593_204, -53), Fpr::scaled(4_865_432_086_605_035, -53)],
    [Fpr::scaled(7_678_108_458_903_330, -55), Fpr::scaled(8_800_287_158_407_901, -53)],
    [Fpr::scaled(8_383_603_478_168_160, -53), Fpr::scaled(6_586_298_242_701_558, -54)],
    [Fpr::scaled(7_198_989_590_052_351, -54), Fpr::scaled(8_256_710_945_357_489, -53)],
    [Fpr::scaled(6_485_206_053_121_402, -53), Fpr::scaled(6_250_739_225_336_809, -53)],
    [Fpr::scaled(5_305_378_684_473_085, -58), Fpr::scaled(9_005_673_271_218_593, -53)],
    [Fpr::scaled(9_007_156_865_146_114, -53), Fpr::scaled(7_074_226_654_454_970, -61)],
    [Fpr::scaled(6_349_481_723_403_377, -53), Fpr::scaled(6_388_561_673_708_188, -53)],
    [Fpr::scaled(8_310_952_915_477_583, -53), Fpr::scaled(6_944_839_825_747_268, -54)],
    [Fpr::scaled(6_842_718_994_272_319, -54), Fpr::scaled(8_332_102_832_176_454, -53)],
    [Fpr::scaled(8_828_695_804_602_461, -53), Fpr::scaled(7_137_247_429_536_506, -55)],
    [Fpr::scaled(4_981_131_658_359_743, -53), Fpr::scaled(7_504_529_686_575_502, -53)],
    [Fpr::scaled(7_473_824_766_646_994, -53), Fpr::scaled(5_027_084_818_466_930, -53)],
    [Fpr::scaled(6_920_425_636_632_580, -55), Fpr::scaled(8_839_477_938_633_966, -53)],
    [Fpr::scaled(8_961_076_366_892_190, -53), Fpr::scaled(7_282_851_139_856_476, -56)],
    [Fpr::scaled(5_692_718_687_339_392, -53), Fpr::scaled(6_980_157_044_180_565, -53)],
    [Fpr::scaled(7_930_576_735_691_761, -53), Fpr::scaled(8_540_630_200_145_957, -54)],
    [Fpr::scaled(5_176_391_646_926_010, -54), Fpr::scaled(8_627_333_353_592_832, -53)],
    [Fpr::scaled(8_611_290_075_458_352, -53), Fpr::scaled(5_282_166_847_391_008, -54)],
    [Fpr::scaled(8_443_147_217_093_086, -54), Fpr::scaled(7_956_629_605_695_492, -53)],
    [Fpr::scaled(6_945_095_779_491_208, -53), Fpr::scaled(5_735_440_961_974_946, -53)],
    [Fpr::scaled(6_842_840_994_885_793, -56), Fpr::scaled(8_966_493_518_975_884, -53)],
    [Fpr::scaled(8_994_951_428_947_667, -53), Fpr::scaled(7_512_970_424_714_007, -57)],
    [Fpr::scaled(6_028_361_630_966_943, -53), Fpr::scaled(6_692_420_672_738_099, -53)],
    [Fpr::scaled(8_130_558_439_301_216, -53), Fpr::scaled(7_752_072_724_043_411, -54)],
    [Fpr::scaled(6_016_802_823_104_436, -54), Fpr::scaled(8_489_944_602_974_586, -53)],
    [Fpr::scaled(8_730_509_220_737_932, -53), Fpr::scaled(8_861_464_584_337_410, -55)],
    [Fpr::scaled(4_606_901_848_488_119, -53), Fpr::scaled(7_739_902_697_902_825, -53)],
    [Fpr::scaled(7_218_154_856_711_858, -53), Fpr::scaled(5_387_752_674_272_799, -53)],
    [Fpr::scaled(5_177_159_182_005_257, -55), Fpr::scaled(8_913_722_698_169_820, -53)],
    [Fpr::scaled(8_905_613_286_971_281, -53), Fpr::scaled(5_395_836_020_528_807, -55)],
    [Fpr::scaled(5_343_361_485_770_773, -53), Fpr::scaled(7_251_077_605_914_050, -53)],
    [Fpr::scaled(7_711_489_578_089_543, -53), Fpr::scaled(4_654_306_275_012_748, -53)],
    [Fpr::scaled(8_647_020_179_743_560, -55), Fpr::scaled(8_743_938_102_497_119, -53)],
    [Fpr::scaled(8_471_325_578_127_065, -53), Fpr::scaled(6_120_876_200_014_774, -54)],
    [Fpr::scaled(7_652_150_456_031_602, -54), Fpr::scaled(8_154_188_295_849_595, -53)],
    [Fpr::scaled(6_655_305_358_219_218, -53), Fpr::scaled(6_069_312_070_034_399, -53)],
    [Fpr::scaled(6_629_757_244_884_614, -57), Fpr::scaled(8_997_663_271_522_660, -53)],
    [Fpr::scaled(9_003_765_913_003_641, -53), Fpr::scaled(7_957_506_242_722_589, -58)],
    [Fpr::scaled(6_190_786_226_252_304, -53), Fpr::scaled(6_542_461_640_350_018, -53)],
    [Fpr::scaled(8_223_232_361_233_372, -53), Fpr::scaled(7_350_670_159_317_696, -54)],
    [Fpr::scaled(6_431_698_015_882_422, -54), Fpr::scaled(8_413_557_723_860_353, -53)],
    [Fpr::scaled(8_782_247_561_441_008, -53), Fpr::scaled(8_001_765_989_250_269, -55)],
    [Fpr::scaled(4_795_461_056_637_271, -53), Fpr::scaled(7_624_512_552_870_645, -53)],
    [Fpr::scaled(7_348_202_953_025_374, -53), Fpr::scaled(5_208_987_596_045_498, -53)],
    [Fpr::scaled(6_050_614_741_355_486, -55), Fpr::scaled(8_879_274_589_899_640, -53)],
    [Fpr::scaled(8_936_036_193_963_400, -53), Fpr::scaled(4_519_992_132_352_091, -55)],
    [Fpr::scaled(5_519_702_517_755_945, -53), Fpr::scaled(7_117_761_061_603_948, -53)],
    [Fpr::scaled(7_823_389_415_514_919, -53), Fpr::scaled(8_927_310_113_985_246, -54)],
    [Fpr::scaled(4_751_381_895_793_102, -54), Fpr::scaled(8_688_252_467_250_769, -53)],
    [Fpr::scaled(8_543_881_084_037_075, -53), Fpr::scaled(5_703_239_232_730_864, -54)],
    [Fpr::scaled(8_050_073_368_155_017, -54), Fpr::scaled(8_057_835_820_270_665, -53)],
    [Fpr::scaled(6_802_249_279_161_855, -53), Fpr::scaled(5_904_154_737_026_182, -53)],
    [Fpr::scaled(5_080_389_927_126_093, -56), Fpr::scaled(8_984_784_444_342_543, -53)],
    [Fpr::scaled(8_980_718_722_493_792, -53), Fpr::scaled(5_521_331_097_805_465, -56)],
    [Fpr::scaled(5_862_305_776_050_047, -53), Fpr::scaled(6_838_348_441_158_650, -53)],
    [Fpr::scaled(8_032_986_972_986_387, -53), Fpr::scaled(8_148_805_730_028_833, -54)],
    [Fpr::scaled(5_598_283_333_288_561, -54), Fpr::scaled(8_561_217_456_919_463, -53)],
    [Fpr::scaled(8_673_511_947_735_049, -53), Fpr::scaled(4_857_912_682_255_224, -54)],
    [Fpr::scaled(8_831_135_229_857_187, -54), Fpr::scaled(7_850_630_614_963_393, -53)],
    [Fpr::scaled(7_083_758_813_816_853, -53), Fpr::scaled(5_563_272_371_750_168, -53)],
    [Fpr::scaled(8_601_170_191_100_479, -56), Fpr::scaled(8_942_801_513_192_182, -53)],
    [Fpr::scaled(8_869_825_971_537_420, -53), Fpr::scaled(6_268_429_658_850_061, -55)],
    [Fpr::scaled(5_163_801_812_627_728, -53), Fpr::scaled(7_380_026_372_209_606, -53)],
    [Fpr::scaled(7_594_944_627_693_494, -53), Fpr::scaled(4_842_153_912_968_527, -53)],
    [Fpr::scaled(7_786_067_926_277_549, -55), Fpr::scaled(8_794_356_716_387_429, -53)],
    [Fpr::scaled(8_393_667_262_452_058, -53), Fpr::scaled(6_534_826_180_350_098, -54)],
    [Fpr::scaled(7_249_618_174_605_810, -54), Fpr::scaled(8_245_628_993_303_844, -53)],
    [Fpr::scaled(6_504_352_530_186_687, -53), Fpr::scaled(6_230_813_476_397_823, -53)],
    [Fpr::scaled(6_189_482_235_310_630, -58), Fpr::scaled(9_005_122_242_792_311, -53)],
    [Fpr::scaled(9_006_139_534_818_257, -53), Fpr::scaled(8_842_450_394_781_643, -59)],
    [Fpr::scaled(6_270_606_139_937_627, -53), Fpr::scaled(6_465_998_534_826_869, -53)],
    [Fpr::scaled(8_267_715_182_103_167, -53), Fpr::scaled(7_148_293_245_867_151, -54)],
    [Fpr::scaled(6_637_708_312_305_582, -54), Fpr::scaled(8_373_460_784_215_450, -53)],
    [Fpr::scaled(8_806_134_768_774_068, -53), Fpr::scaled(7_570_076_722_248_107, -55)],
    [Fpr::scaled(4_888_664_464_941_756, -53), Fpr::scaled(7_565_090_757_143_791, -53)],
    [Fpr::scaled(7_411_571_937_572_131, -53), Fpr::scaled(5_118_421_614_990_306, -53)],
    [Fpr::scaled(6_486_008_573_510_911, -55), Fpr::scaled(8_860_043_409_240_618, -53)],
    [Fpr::scaled(8_949_230_140_998_484, -53), Fpr::scaled(8_162_032_288_300_481, -56)],
    [Fpr::scaled(5_606_632_771_683_968, -53), Fpr::scaled(7_049_489_866_514_174, -53)],
    [Fpr::scaled(7_877_576_242_606_407, -53), Fpr::scaled(8_734_627_858_479_102, -54)],
    [Fpr::scaled(4_964_260_571_050_563, -54), Fpr::scaled(8_658_444_875_396_786, -53)],
    [Fpr::scaled(8_578_231_504_803_418, -53), Fpr::scaled(5_493_116_661_642_923, -54)],
    [Fpr::scaled(8_247_231_293_972_637, -54), Fpr::scaled(8_007_835_688_282_839, -53)],
    [Fpr::scaled(6_874_190_143_201_685, -53), Fpr::scaled(5_820_236_102_574_833, -53)],
    [Fpr::scaled(5_962_064_393_489_674, -56), Fpr::scaled(8_976_314_881_661_062, -53)],
    [Fpr::scaled(8_988_511_894_135_185, -53), Fpr::scaled(4_639_257_482_637_412, -56)],
    [Fpr::scaled(5_945_781_409_913_510, -53), Fpr::scaled(6_765_894_016_324_346, -53)],
    [Fpr::scaled(8_082_381_294_590_617, -53), Fpr::scaled(7_951_037_925_568_809, -54)],
    [Fpr::scaled(5_807_980_408_439_539, -54), Fpr::scaled(8_526_223_038_860_894, -53)],
    [Fpr::scaled(8_702_665_878_971_716, -53), Fpr::scaled(4_644_672_222_488_094, -54)],
    [Fpr::scaled(4_511_574_444_966_625, -53), Fpr::scaled(7_795_853_669_876_749, -53)],
    [Fpr::scaled(7_151_495_329_710_049, -53), Fpr::scaled(5_475_924_850_081_677, -53)],
    [Fpr::scaled(4_739_228_994_004_870, -55), Fpr::scaled(8_928_934_438_022_583, -53)],
    [Fpr::scaled(8_888_388_908_592_136, -53), Fpr::scaled(5_832_572_021_635_720, -55)],
    [Fpr::scaled(5_253_977_264_024_408, -53), Fpr::scaled(7_316_102_878_153_182, -53)],
    [Fpr::scaled(7_653_793_419_459_571, -53), Fpr::scaled(4_748_587_653_907_638, -53)],
    [Fpr::scaled(8_217_162_790_256_110, -55), Fpr::scaled(8_769_807_759_837_646, -53)],
    [Fpr::scaled(8_433_131_419_575_708, -53), Fpr::scaled(6_328_327_701_619_659, -54)],
    [Fpr::scaled(7_451_445_395_452_699, -54), Fpr::scaled(8_200_526_129_112_289, -53)],
    [Fpr::scaled(6_580_324_430_530_404, -53), Fpr::scaled(6_150_525_896_504_412, -53)],
    [Fpr::scaled(4_862_615_327_261_055, -57), Fpr::scaled(9_002_070_596_517_294, -53)],
    [Fpr::scaled(9_000_036_357_160_980, -53), Fpr::scaled(5_746_294_458_442_105, -57)],
    [Fpr::scaled(6_110_034_002_932_808, -53), Fpr::scaled(6_617_939_475_215_195, -53)],
    [Fpr::scaled(8_177_511_151_817_401, -53), Fpr::scaled(7_551_940_088_880_137, -54)],
    [Fpr::scaled(6_224_719_129_395_714, -54), Fpr::scaled(8_452_387_612_659_540, -53)],
    [Fpr::scaled(8_757_037_779_928_840, -53), Fpr::scaled(8_432_250_219_727_258, -55)],
    [Fpr::scaled(4_701_535_469_536_748, -53), Fpr::scaled(7_682_786_125_052_197, -53)],
    [Fpr::scaled(7_283_727_356_142_706, -53), Fpr::scaled(5_298_769_122_728_888, -53)],
    [Fpr::scaled(5_614_309_708_875_923, -55), Fpr::scaled(8_897_168_584_465_961, -53)],
    [Fpr::scaled(8_921_496_512_746_829, -53), Fpr::scaled(4_958_287_426_364_647, -55)],
    [Fpr::scaled(5_431_941_016_931_809, -53), Fpr::scaled(7_184_960_348_059_028, -53)],
    [Fpr::scaled(7_768_024_414_754_142, -53), Fpr::scaled(4_559_323_974_712_726, -53)],
    [Fpr::scaled(4_537_787_679_899_090, -54), Fpr::scaled(8_716_751_640_241_088, -53)],
    [Fpr::scaled(8_508_243_986_206_341, -53), Fpr::scaled(5_912_502_916_968_520, -54)],
    [Fpr::scaled(7_851_703_130_898_649, -54), Fpr::scaled(8_106_622_471_823_008, -53)],
    [Fpr::scaled(6_729_284_021_401_222, -53), Fpr::scaled(5_987_184_227_491_324, -53)],
    [Fpr::scaled(8_395_900_745_453_257, -57), Fpr::scaled(8_991_900_931_535_341, -53)],
    [Fpr::scaled(8_971_573_087_646_471, -53), Fpr::scaled(6_402_573_220_819_241, -56)],
    [Fpr::scaled(5_777_947_300_499_967, -53), Fpr::scaled(6_909_773_035_871_137, -53)],
    [Fpr::scaled(7_982_382_913_091_674, -53), Fpr::scaled(8_345_346_354_319_577, -54)],
    [Fpr::scaled(5_387_743_177_259_695, -54), Fpr::scaled(8_594_922_587_119_653, -53)],
    [Fpr::scaled(8_643_051_817_502_737, -53), Fpr::scaled(5_070_421_558_241_214, -54)],
    [Fpr::scaled(8_637_791_633_298_976, -54), Fpr::scaled(7_904_225_283_956_311, -53)],
    [Fpr::scaled(7_014_955_509_902_409, -53), Fpr::scaled(5_649_782_085_062_796, -53)],
    [Fpr::scaled(7_722_587_089_598_028, -56), Fpr::scaled(8_955_321_835_348_103, -53)],
    [Fpr::scaled(8_849_927_271_317_175, -53), Fpr::scaled(6_703_343_293_614_876, -55)],
    [Fpr::scaled(5_072_848_711_672_022, -53), Fpr::scaled(7_442_838_461_440_245, -53)],
    [Fpr::scaled(7_534_952_065_202_888, -53), Fpr::scaled(4_934_990_961_460_965, -53)],
    [Fpr::scaled(7_353_800_509_108_698, -55), Fpr::scaled(8_817_581_275_163_911, -53)],
    [Fpr::scaled(8_352_939_049_913_017, -53), Fpr::scaled(6_740_340_538_294_756, -54)],
    [Fpr::scaled(7_046_699_187_928_017, -54), Fpr::scaled(8_289_490_096_098_815, -53)],
    [Fpr::scaled(6_427_401_098_276_813, -53), Fpr::scaled(6_310_162_718_700_422, -53)],
    [Fpr::scaled(5_305_603_405_682_435, -59), Fpr::scaled(9_006_817_750_781_007, -53)],
];
