//! The reader under test: can a trivial classifier recover direction?

use spasim_matrix::encode::Encoding;
use spasim_matrix::field;
use spasim_matrix::metrics;

fn real_labels() -> field::Labels {
    let samples = spasim_matrix::simrun::pinned_probe();
    field::build(&samples, field::default_bandwidth(&samples)).labels
}

#[test]
fn the_hatched_classifier_reaches_the_gate() {
    let rep = metrics::evaluate(Encoding::Hatch, &real_labels());
    println!(
        "hatched-2x2: directional accuracy {:.3} (own {:.3}) at {} per-pixel noise",
        rep.accuracy,
        rep.accuracy_own,
        metrics::NOISE
    );
    assert!(
        rep.accuracy >= 0.70,
        "hatched directional accuracy {:.3} is below the 0.70 gate",
        rep.accuracy
    );
}

#[test]
fn the_pulse_classifier_is_reported() {
    let rep = metrics::evaluate(Encoding::Pulse, &real_labels());
    println!(
        "pulse12: directional accuracy {:.3} against eight classes, {:.3} against its own four",
        rep.accuracy, rep.accuracy_own
    );
    // The pulse alphabet is four classes wide, so it can never reach 0.70
    // against an eight-class truth; the honest number is the own-alphabet one.
    assert!(
        rep.accuracy <= 0.5,
        "the pulse cannot exceed four of eight classes"
    );
}

#[test]
fn the_threshold_encoding_has_no_direction_channel() {
    let rep = metrics::evaluate(Encoding::Threshold, &real_labels());
    println!(
        "threshold: coverage {:.3}, no direction channel, accuracy {:.3}",
        rep.stroke_coverage, rep.accuracy
    );
    assert_eq!(rep.accuracy, 0.0);
}
