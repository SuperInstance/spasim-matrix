//! The legibility metric battery.
//!
//! Every number here is measured on renders of random fields (the trials) and
//! on the real field, at a fixed 5 % per-pixel bit-flip noise level.

use matrix_sim::frame::{HEIGHT, WIDTH};

use crate::encode::{self, Encoding, Render};
use crate::field::{Labels, CELL_COLS, CELL_COUNT, CELL_ROWS};
use crate::glyph::{dir_angle, DIR_COUNT};
use crate::util::Rng;

/// The per-pixel bit-flip probability the battery works at.
pub const NOISE: f64 = crate::NOISE_LEVEL;
/// Random fields used to train the reader.
pub const TRAIN_FIELDS: u32 = 32;
/// Random fields used to test the reader.
pub const TEST_FIELDS: u32 = 64;
/// Seed of the training fields.
pub const TRAIN_SEED: u64 = 0x5eed_0001;
/// Seed of the test fields.
pub const TEST_SEED: u64 = 0x5eed_0002;
/// Seed of the noise applied to the real field.
pub const NOISE_SEED: u64 = 0x5eed_0003;
/// Bits in a per-cell observation (the widest alphabet is the pulse, 12 bits).
pub const OBS_BITS: usize = 15;

/// The measured result for one encoding.
#[derive(Clone, Debug)]
pub struct Report {
    /// The encoding name.
    pub encoding: &'static str,
    /// Frames the encoding renders.
    pub frames: usize,
    /// Fraction of the panel pixels that are lit, averaged over the frames.
    pub stroke_coverage: f64,
    /// Agreement between the true and the decoded adjacent-cell gradients.
    pub directional_contrast: f64,
    /// The same, without the noise: how much of the loss is the encoding
    /// itself and how much is the noise assumption.
    pub directional_contrast_clean: f64,
    /// Bits of field state carried per frame.
    pub info_bits_per_frame: f64,
    /// Directional accuracy of the reader against the eight-class truth.
    pub accuracy: f64,
    /// Directional accuracy against the truth the encoding can express.
    pub accuracy_own: f64,
    /// The confusion matrix: rows are truth, columns are prediction.
    pub confusion: [[u32; DIR_COUNT]; DIR_COUNT],
    /// How many cells were classified.
    pub trials: u32,
    /// The verdict.
    pub verdict: &'static str,
}

/// The reader under test: a nearest-centroid classifier over per-cell bitmaps.
#[derive(Clone, Debug)]
pub struct Reader {
    /// One mean bit vector per direction class the reader knows.
    pub centroids: Vec<(u8, Vec<f64>)>,
}

impl Reader {
    /// Train the reader from (observation, truth class) pairs.
    pub fn train(pairs: &[(u16, u8)]) -> Reader {
        let mut sums = vec![vec![0.0f64; OBS_BITS]; DIR_COUNT];
        let mut counts = [0usize; DIR_COUNT];
        for (obs, class) in pairs {
            let c = *class as usize;
            if c >= DIR_COUNT {
                continue;
            }
            counts[c] += 1;
            for (b, sum) in sums[c].iter_mut().enumerate() {
                *sum += f64::from((obs >> b) & 1);
            }
        }
        let mut centroids = Vec::new();
        for c in 0..DIR_COUNT {
            if counts[c] == 0 {
                continue;
            }
            let n = counts[c] as f64;
            centroids.push((c as u8, sums[c].iter().map(|s| s / n).collect()));
        }
        Reader { centroids }
    }

    /// The class the reader assigns to one observation.
    pub fn classify(&self, obs: u16) -> Option<u8> {
        let mut best_class: Option<u8> = None;
        let mut best_d = f64::INFINITY;
        for (class, centroid) in &self.centroids {
            let mut d = 0.0f64;
            for (b, centre) in centroid.iter().enumerate() {
                let diff = f64::from((obs >> b) & 1) - centre;
                d += diff * diff;
            }
            if d < best_d {
                best_d = d;
                best_class = Some(*class);
            }
        }
        best_class
    }
}

/// The per-cell bitmap the reader sees.
pub fn cell_observation(enc: Encoding, render: &Render, cell: usize) -> u16 {
    let col = cell % CELL_COLS;
    let row = cell / CELL_COLS;
    match enc {
        Encoding::Threshold => u16::from(encode::cell_majority(&render.frames[0], col, row)),
        Encoding::Hatch => u16::from(encode::cell_bits(&render.frames[0], col, row)),
        Encoding::Pulse => {
            let mut bits = 0u16;
            for (f, frame) in render.frames.iter().enumerate().take(encode::PULSE_FRAMES) {
                if encode::cell_majority(frame, col, row) {
                    bits |= 1 << f;
                }
            }
            bits
        }
    }
}

/// A noisy copy of a render: every panel pixel flips with probability `p`.
pub fn apply_noise(render: &Render, p: f64, rng: &mut Rng) -> Render {
    let mut frames = render.frames.clone();
    for frame in frames.iter_mut() {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                if rng.next_f64() < p {
                    frame.set(x, y, !frame.get(x, y));
                }
            }
        }
    }
    Render { frames }
}

/// Per-cell observations and truth classes for a batch of random fields.
pub fn trial_pairs(enc: Encoding, fields: u32, seed: u64, noise: f64) -> Vec<(u16, u8)> {
    let mut rng = Rng::new(seed);
    let mut pairs = Vec::new();
    for _ in 0..fields {
        let labels = Labels::random(&mut rng);
        let render = encode::render(enc, &labels);
        let render = if noise > 0.0 {
            apply_noise(&render, noise, &mut rng)
        } else {
            render
        };
        for (cell, &dir) in labels.dir.iter().enumerate() {
            pairs.push((cell_observation(enc, &render, cell), dir));
        }
    }
    pairs
}

/// The adjacent cell pairs (right and below) of the grid.
pub fn adjacent_pairs() -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for row in 0..CELL_ROWS {
        for col in 0..CELL_COLS {
            let a = Labels::index(col, row);
            if col + 1 < CELL_COLS {
                pairs.push((a, Labels::index(col + 1, row)));
            }
            if row + 1 < CELL_ROWS {
                pairs.push((a, Labels::index(col, row + 1)));
            }
        }
    }
    pairs
}

/// The signed angular difference between two direction classes, in degrees.
pub fn signed_angle(a: u8, b: u8) -> f64 {
    let mut d = (dir_angle(a as usize) - dir_angle(b as usize)).to_degrees();
    while d > 180.0 {
        d -= 360.0;
    }
    while d < -180.0 {
        d += 360.0;
    }
    d
}

/// Agreement between the true and the decoded adjacent-cell gradients.
///
/// Signed differences are used, so a global inversion of the field is penalised
/// instead of being hidden by the gradient.
pub fn directional_contrast(truth: &[u8; CELL_COUNT], predicted: &[Option<u8>; CELL_COUNT]) -> f64 {
    let mut total = 0.0;
    let mut n = 0usize;
    for (a, b) in adjacent_pairs() {
        let (Some(pa), Some(pb)) = (predicted[a], predicted[b]) else {
            continue;
        };
        let err = (signed_angle(truth[a], truth[b]) - signed_angle(pa, pb)).abs();
        total += (1.0 - err / 45.0).max(0.0);
        n += 1;
    }
    if n == 0 {
        0.0
    } else {
        total / n as f64
    }
}

/// The direction classes an encoding can actually express.
pub fn quantised_truth(enc: Encoding, labels: &Labels) -> Labels {
    let mut out = *labels;
    if enc.dir_classes() < DIR_COUNT {
        for d in out.dir.iter_mut() {
            *d = (*d / 2) * 2;
        }
    }
    out
}

/// The verdict rule `[design]`: legible needs both a readable direction and a
/// matching gradient; partially legible needs one of them.
pub fn verdict(accuracy: f64, contrast: f64) -> &'static str {
    if accuracy >= 0.70 && contrast >= 0.60 {
        "legible"
    } else if accuracy >= 0.70 || contrast >= 0.60 {
        "partially legible"
    } else {
        "decorative"
    }
}

/// The fraction of panel pixels that are lit, averaged over the frames.
pub fn stroke_coverage(render: &Render) -> f64 {
    let mut on = 0u32;
    for frame in &render.frames {
        on += frame.count_on();
    }
    let budget = (render.frames.len() * WIDTH * HEIGHT) as f64;
    if budget == 0.0 {
        0.0
    } else {
        f64::from(on) / budget
    }
}

/// Run the whole battery for one encoding against the real field.
pub fn evaluate(enc: Encoding, truth: &Labels) -> Report {
    let clean = encode::render(enc, truth);
    let frames = clean.frames.len();
    let coverage = stroke_coverage(&clean);
    let mut report = Report {
        encoding: enc.name(),
        frames,
        stroke_coverage: coverage,
        directional_contrast: 0.0,
        directional_contrast_clean: 0.0,
        info_bits_per_frame: enc.bits_per_cell() * CELL_COUNT as f64 / frames as f64,
        accuracy: 0.0,
        accuracy_own: 0.0,
        confusion: [[0; DIR_COUNT]; DIR_COUNT],
        trials: 0,
        verdict: "decorative",
    };
    if enc.dir_classes() == 0 {
        // No direction channel at all: there is nothing for a reader to recover.
        report.verdict = verdict(0.0, 0.0);
        return report;
    }
    let train = trial_pairs(enc, TRAIN_FIELDS, TRAIN_SEED, 0.0);
    let test = trial_pairs(enc, TEST_FIELDS, TEST_SEED, NOISE);
    let reader = Reader::train(&train);
    let mut correct = 0u32;
    let mut correct_own = 0u32;
    let mut total = 0u32;
    for (obs, class) in &test {
        let pred = reader.classify(*obs).unwrap_or(0);
        report.confusion[*class as usize][pred as usize] += 1;
        total += 1;
        if quantised_class(enc, pred) == *class {
            correct += 1;
        }
        if quantised_class(enc, pred) == quantised_class(enc, *class) {
            correct_own += 1;
        }
    }
    report.trials = total;
    report.accuracy = if total == 0 {
        0.0
    } else {
        f64::from(correct) / total as f64
    };
    report.accuracy_own = if total == 0 {
        0.0
    } else {
        f64::from(correct_own) / total as f64
    };
    // The real field, read back through the same reader. A prediction is
    // read at the resolution the encoding can express: the pulse alphabet
    // cannot tell E from NE, so its answer is the compass slot it landed in.
    let mut rng = Rng::new(NOISE_SEED);
    let noisy = apply_noise(&clean, NOISE, &mut rng);
    let mut predicted = [None; CELL_COUNT];
    for (cell, slot) in predicted.iter_mut().enumerate() {
        *slot = reader
            .classify(cell_observation(enc, &noisy, cell))
            .map(|c| quantised_class(enc, c));
    }
    let mut predicted_clean = [None; CELL_COUNT];
    for (cell, slot) in predicted_clean.iter_mut().enumerate() {
        *slot = reader
            .classify(cell_observation(enc, &clean, cell))
            .map(|c| quantised_class(enc, c));
    }
    let qtruth = quantised_truth(enc, truth);
    report.directional_contrast = directional_contrast(&qtruth.dir, &predicted);
    report.directional_contrast_clean = directional_contrast(&qtruth.dir, &predicted_clean);
    report.verdict = verdict(report.accuracy_own, report.directional_contrast);
    report
}

/// The direction class an encoding can express for a truth class.
pub fn quantised_class(enc: Encoding, class: u8) -> u8 {
    if enc.dir_classes() >= DIR_COUNT {
        class
    } else {
        (class / 2) * 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_pairs_cover_the_grid() {
        assert_eq!(
            adjacent_pairs().len(),
            CELL_ROWS * (CELL_COLS - 1) + CELL_COLS * (CELL_ROWS - 1)
        );
    }

    #[test]
    fn noise_changes_the_render_but_not_its_shape() {
        let labels = Labels::random(&mut Rng::new(7));
        let r = encode::render(Encoding::Hatch, &labels);
        let mut rng = Rng::new(11);
        let noisy = apply_noise(&r, 0.5, &mut rng);
        assert_eq!(noisy.frames.len(), r.frames.len());
        assert_ne!(noisy.frames[0].count_on(), 0);
    }

    #[test]
    fn a_perfect_prediction_gives_full_contrast() {
        let labels = Labels::random(&mut Rng::new(3));
        let mut predicted = [None; CELL_COUNT];
        for (i, slot) in predicted.iter_mut().enumerate() {
            *slot = Some(labels.dir[i]);
        }
        assert!((directional_contrast(&labels.dir, &predicted) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn an_inverted_field_is_penalised() {
        let labels = Labels::random(&mut Rng::new(5));
        let mut predicted = [None; CELL_COUNT];
        for (i, slot) in predicted.iter_mut().enumerate() {
            *slot = Some((labels.dir[i] + 4) % 8);
        }
        assert!(directional_contrast(&labels.dir, &predicted) < 1.0);
    }
}
