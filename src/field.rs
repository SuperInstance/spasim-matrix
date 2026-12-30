//! The field sampler: ship velocities -> per-cell mean direction and magnitude.

use crate::glyph::dir_index;
use crate::simrun::Sample;
use crate::util::Rng;

/// Cells across the panel.
pub const CELL_COLS: usize = 4;
/// Cells down the panel.
pub const CELL_ROWS: usize = 6;
/// Panel pixels per cell edge (the matrix model has 2 x 2 sub-cell pixels).
pub const CELL_PIXELS: usize = 2;
/// Cells on the panel.
pub const CELL_COUNT: usize = CELL_COLS * CELL_ROWS;
/// Panel columns used by the field view.
pub const VIEW_W: usize = CELL_COLS * CELL_PIXELS;
/// Panel rows used by the field view (the 13th matrix row stays blank).
pub const VIEW_H: usize = CELL_ROWS * CELL_PIXELS;
/// Sub-samples per cell edge, so the cell integral is an area average.
pub const SUBSAMPLES: usize = 4;
/// Magnitude classes (quartiles of the per-cell mean speed).
pub const MAG_CLASSES: usize = 4;

/// The quantised ground truth of every cell.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Labels {
    /// Direction class, 0..8.
    pub dir: [u8; CELL_COUNT],
    /// Magnitude class, 0..4.
    pub mag: [u8; CELL_COUNT],
}

impl Labels {
    /// The index of the cell at (col, row).
    pub fn index(col: usize, row: usize) -> usize {
        row * CELL_COLS + col
    }
    /// A random labelling, used by the metric trials.
    pub fn random(rng: &mut Rng) -> Labels {
        let mut labels = Labels::default();
        for i in 0..CELL_COUNT {
            labels.dir[i] = (rng.next_u64() % 8) as u8;
            labels.mag[i] = (rng.next_u64() % MAG_CLASSES as u64) as u8;
        }
        labels
    }
}

/// The sampled field: continuous per-cell statistics plus the quantised labels.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    /// Mean direction per cell (radians, counter-clockwise from east).
    pub dir: [f64; CELL_COUNT],
    /// Mean speed per cell.
    pub magnitude: [f64; CELL_COUNT],
    /// The quantised labels the encodings work from.
    pub labels: Labels,
    /// The sampling domain (x0, y0, x1, y1) in world units.
    pub domain: (f64, f64, f64, f64),
}

/// The bounding box of the samples, padded by `margin` of the larger side.
pub fn domain_of(samples: &[Sample], margin: f64) -> (f64, f64, f64, f64) {
    if samples.is_empty() {
        return (-1.0, -1.0, 1.0, 1.0);
    }
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    for s in samples {
        x0 = x0.min(s.x);
        y0 = y0.min(s.y);
        x1 = x1.max(s.x);
        y1 = y1.max(s.y);
    }
    let pad = margin * (x1 - x0).max(y1 - y0).max(1.0);
    (x0 - pad, y0 - pad, x1 + pad, y1 + pad)
}

/// The kernel bandwidth used by the default probe.
pub fn default_bandwidth(samples: &[Sample]) -> f64 {
    let d = domain_of(samples, 0.08);
    0.45 * (d.2 - d.0) / CELL_COLS as f64
}

/// The kernel-weighted mean velocity at a point.
pub fn velocity_at(samples: &[Sample], x: f64, y: f64, bandwidth: f64) -> (f64, f64) {
    let h2 = 2.0 * bandwidth * bandwidth;
    let mut wsum = 0.0;
    let mut vx = 0.0;
    let mut vy = 0.0;
    for s in samples {
        let dx = s.x - x;
        let dy = s.y - y;
        let w = (-(dx * dx + dy * dy) / h2).exp();
        wsum += w;
        vx += w * s.vx;
        vy += w * s.vy;
    }
    if wsum <= 0.0 {
        (0.0, 0.0)
    } else {
        (vx / wsum, vy / wsum)
    }
}

/// Sample the field onto the cell grid.
///
/// Row 0 of the panel is its top row, so world +y runs downwards through the
/// rows: the view is not mirrored.
pub fn build(samples: &[Sample], bandwidth: f64) -> Field {
    let domain = domain_of(samples, 0.08);
    let (x0, y0, x1, y1) = domain;
    let cw = (x1 - x0) / CELL_COLS as f64;
    let ch = (y1 - y0) / CELL_ROWS as f64;
    let mut dir = [0.0f64; CELL_COUNT];
    let mut magnitude = [0.0f64; CELL_COUNT];
    for row in 0..CELL_ROWS {
        for col in 0..CELL_COLS {
            let mut ax = 0.0;
            let mut ay = 0.0;
            for sy in 0..SUBSAMPLES {
                for sx in 0..SUBSAMPLES {
                    let px = x0 + (col as f64 + (sx as f64 + 0.5) / SUBSAMPLES as f64) * cw;
                    let py = y1 - (row as f64 + (sy as f64 + 0.5) / SUBSAMPLES as f64) * ch;
                    let (vx, vy) = velocity_at(samples, px, py, bandwidth);
                    ax += vx;
                    ay += vy;
                }
            }
            let n = (SUBSAMPLES * SUBSAMPLES) as f64;
            let idx = Labels::index(col, row);
            let (mx, my) = (ax / n, ay / n);
            dir[idx] = my.atan2(mx);
            magnitude[idx] = (mx * mx + my * my).sqrt();
        }
    }
    let labels = quantise(&dir, &magnitude);
    Field {
        dir,
        magnitude,
        labels,
        domain,
    }
}

/// Quantise continuous per-cell statistics into direction and magnitude classes.
pub fn quantise(dir: &[f64; CELL_COUNT], magnitude: &[f64; CELL_COUNT]) -> Labels {
    let mut labels = Labels::default();
    let mut sorted = *magnitude;
    sorted.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    let mut thresholds = [0.0f64; MAG_CLASSES - 1];
    for (k, t) in thresholds.iter_mut().enumerate() {
        let idx = ((k + 1) * CELL_COUNT / MAG_CLASSES) - 1;
        *t = sorted[idx.min(CELL_COUNT - 1)];
    }
    for i in 0..CELL_COUNT {
        labels.dir[i] = dir_index(dir[i]) as u8;
        let mut c = 0u8;
        for t in thresholds.iter() {
            if magnitude[i] > *t {
                c += 1;
            }
        }
        labels.mag[i] = c.min((MAG_CLASSES - 1) as u8);
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(x: f64, y: f64, vx: f64, vy: f64) -> Sample {
        Sample { x, y, vx, vy }
    }

    #[test]
    fn quartiles_split_into_four_classes() {
        let mut mag = [0.0f64; CELL_COUNT];
        for (i, m) in mag.iter_mut().enumerate() {
            *m = i as f64;
        }
        let dir = [0.0f64; CELL_COUNT];
        let labels = quantise(&dir, &mag);
        assert_eq!(labels.mag[0], 0);
        assert_eq!(labels.mag[CELL_COUNT - 1], (MAG_CLASSES - 1) as u8);
        let mut seen = [false; MAG_CLASSES];
        for c in labels.mag {
            seen[c as usize] = true;
        }
        assert!(seen.iter().all(|s| *s), "every magnitude class must occur");
    }

    #[test]
    fn kernel_average_is_exact_for_one_sample() {
        let samples = [sample(0.0, 0.0, 3.0, 4.0)];
        let (vx, vy) = velocity_at(&samples, 1.0, 1.0, 100.0);
        assert!((vx - 3.0).abs() < 1e-9 && (vy - 4.0).abs() < 1e-9);
    }

    #[test]
    fn domain_covers_every_sample() {
        let samples = [sample(-1.0, 2.0, 0.0, 0.0), sample(3.0, -4.0, 0.0, 0.0)];
        let d = domain_of(&samples, 0.1);
        assert!(d.0 < -1.0 && d.1 < 2.0 && d.2 > 3.0 && d.3 > -4.0);
    }
}
