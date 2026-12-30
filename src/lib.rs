#![forbid(unsafe_code)]
//! `spasim-matrix` — E5: is a vector field legible on the 8 x 13 matrix?
//!
//! **What this is.** A real [`spasim`] run (path dependency on
//! `../../spasim-rust/work`) flies eight ships around a ring and records every
//! ship's position and velocity. Those velocities are sampled onto the panel as
//! a coarse vector field — 4 columns x 6 rows of 2 x 2-pixel cells — and then
//! rendered with three candidate encodings and *measured*:
//!
//! 1. stroke coverage ratio,
//! 2. directional contrast (adjacent-cell gradient disagreement),
//! 3. information bits per frame at the panel's pixel budget,
//! 4. a glyph confusion matrix from a nearest-centroid reader.
//!
//! **Evidence labels.** The field data is `[real]` — it comes out of the
//! `spasim` crate itself. The rendering and the metric methodology are
//! `[design]`. Whether a *human* can read the panel is `[unverified]`: see
//! `RESULTS-E5.md` and `out/contact-sheet.ppm`.
//!
//! No third-party crates are used, only the two local path dependencies
//! `matrix-sim` (the 8 x 13 panel model) and `spasim` (the simulation).

pub mod encode;
pub mod field;
pub mod glyph;
pub mod metrics;
pub mod render;
pub mod simrun;
pub mod util;

/// Per-pixel bit-flip probability used by the metric battery.
pub const NOISE_LEVEL: f64 = 0.05;

/// A stable digest of the whole experiment: probe -> field -> renders ->
/// metrics. Used by the determinism test.
pub fn pipeline_digest() -> u64 {
    use crate::util::fnv1a64_words;
    let samples = simrun::pinned_probe();
    let bandwidth = field::default_bandwidth(&samples);
    let f = field::build(&samples, bandwidth);
    let mut words: Vec<u64> = Vec::new();
    for d in f.dir {
        words.push(d.to_bits());
    }
    for m in f.magnitude {
        words.push(m.to_bits());
    }
    for enc in encode::Encoding::all() {
        let r = encode::render(enc, &f.labels);
        for frame in &r.frames {
            for row in frame.rows {
                words.push(u64::from(row));
            }
        }
        let rep = metrics::evaluate(enc, &f.labels);
        words.push(rep.stroke_coverage.to_bits());
        words.push(rep.directional_contrast.to_bits());
        words.push(rep.info_bits_per_frame.to_bits());
        words.push(rep.accuracy.to_bits());
        words.push(rep.accuracy_own.to_bits());
    }
    fnv1a64_words(&words)
}
