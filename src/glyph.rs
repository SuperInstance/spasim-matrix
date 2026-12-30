//! Direction alphabets: the eight compass classes and their bit patterns.
//!
//! The matrix model has 2 x 2 sub-cell pixels (`matrix_sim::code::PieceCode`'s
//! `Spatial2x2`), so the hatched encoding uses four bits per cell. The 3 x 5
//! arrow set is kept as the fallback alphabet the brief asks for, together with
//! the note that an 8 x 13 panel cannot host three-wide cells.

/// Number of direction classes (eight compass points).
pub const DIR_COUNT: usize = 8;

/// Class labels, counter-clockwise from east.
pub const DIR_LABELS: [&str; DIR_COUNT] = ["E", "NE", "N", "NW", "W", "SW", "S", "SE"];

/// The 2 x 2 sub-cell hatch patterns, one per direction class.
///
/// Bit order matches `matrix_sim::code::PieceCode::Spatial2x2`: bit0 = top-left,
/// bit1 = top-right, bit2 = bottom-left, bit3 = bottom-right.
///
/// The eight words are the odd-parity code of length four, so the minimum
/// pairwise Hamming distance is 2 — the best eight words in four bits can do.
pub const HATCH: [u8; DIR_COUNT] = [
    0b0001, 0b0010, 0b0100, 0b0111, 0b1000, 0b1011, 0b1101, 0b1110,
];

/// The 3 x 5 fallback glyph set (one 15-bit word per direction class).
/// The minimum pairwise Hamming distance is 5.
pub const GLYPH_3X5: [u16; DIR_COUNT] = [2272, 5412, 1194, 17481, 904, 4692, 10896, 18705];

/// The compass class containing `angle` (radians, counter-clockwise from east).
pub fn dir_index(angle: f64) -> usize {
    let deg = angle.to_degrees().rem_euclid(360.0);
    (((deg + 22.5) / 45.0).floor() as usize) % DIR_COUNT
}

/// The centre angle (radians) of a compass class.
pub fn dir_angle(index: usize) -> f64 {
    (index % DIR_COUNT) as f64 * (core::f64::consts::PI / 4.0)
}

/// The label of a compass class.
pub fn dir_label(index: usize) -> &'static str {
    DIR_LABELS[index % DIR_COUNT]
}

/// Hamming distance between two four-bit words.
pub fn hamming4(a: u8, b: u8) -> u32 {
    (a ^ b).count_ones()
}

/// Hamming distance between two fifteen-bit words.
pub fn hamming15(a: u16, b: u16) -> u32 {
    (a ^ b).count_ones()
}

/// The nearest hatch pattern to `pattern`; ties go to the lowest class index.
pub fn classify_hatch(pattern: u8) -> usize {
    let mut best = 0;
    let mut best_d = u32::MAX;
    for (i, code) in HATCH.iter().enumerate() {
        let d = hamming4(pattern & 0x0f, *code);
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

/// The nearest 3 x 5 glyph to `bits`; ties go to the lowest class index.
pub fn classify_glyph(bits: u16) -> usize {
    let mut best = 0;
    let mut best_d = u32::MAX;
    for (i, code) in GLYPH_3X5.iter().enumerate() {
        let d = hamming15(bits & 0x7fff, *code);
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_indices_round_trip() {
        for i in 0..DIR_COUNT {
            let a = dir_angle(i);
            assert_eq!(dir_index(a), i, "{}", dir_label(i));
            assert_eq!(dir_index(a + 0.2), i);
            assert_eq!(dir_index(a - 0.2), i);
        }
        assert_eq!(dir_index(0.0), 0);
        assert_eq!(dir_index(core::f64::consts::FRAC_PI_2), 2);
        assert_eq!(dir_index(-core::f64::consts::FRAC_PI_2), 6);
        assert_eq!(dir_index(7.0 * core::f64::consts::PI / 4.0), 7);
    }

    #[test]
    fn hatch_code_is_the_odd_parity_code() {
        for (i, code) in HATCH.iter().enumerate() {
            assert_eq!(code.count_ones() % 2, 1, "{}", dir_label(i));
            for (j, other) in HATCH.iter().enumerate() {
                if i < j {
                    assert!(hamming4(*code, *other) >= 2, "{}", dir_label(i));
                }
            }
        }
    }

    #[test]
    fn hatch_patterns_decode_to_their_own_class() {
        for (i, code) in HATCH.iter().enumerate() {
            assert_eq!(classify_hatch(*code), i);
        }
    }

    #[test]
    fn glyph_set_is_decodable() {
        let mut min = u32::MAX;
        for (i, code) in GLYPH_3X5.iter().enumerate() {
            assert_eq!(classify_glyph(*code), i);
            for (j, other) in GLYPH_3X5.iter().enumerate() {
                if i < j {
                    min = min.min(hamming15(*code, *other));
                }
            }
        }
        assert!(min >= 4, "minimum distance {min}");
    }
}
