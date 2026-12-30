//! Determinism: a fixed seed must give a pinned digest.

use spasim_matrix::{simrun, util};

fn sample_digest(samples: &[simrun::Sample]) -> u64 {
    let mut words = Vec::new();
    for s in samples {
        words.push(s.x.to_bits());
        words.push(s.y.to_bits());
        words.push(s.vx.to_bits());
        words.push(s.vy.to_bits());
    }
    util::fnv1a64_words(&words)
}

#[test]
fn the_pinned_probe_repeats_exactly() {
    let a = simrun::pinned_probe();
    let b = simrun::pinned_probe();
    assert_eq!(a.len(), b.len());
    assert_eq!(sample_digest(&a), sample_digest(&b));
}

#[test]
fn the_probe_digest_is_pinned() {
    // FNV-1a over the pinned probe's positions and velocities.
    assert_eq!(
        sample_digest(&simrun::pinned_probe()),
        17_618_570_294_035_220_309
    );
}

#[test]
fn the_pipeline_digest_is_pinned() {
    // FNV-1a over the whole experiment: probe, field, renders and metrics.
    assert_eq!(spasim_matrix::pipeline_digest(), 3_047_420_992_808_920_868);
}
