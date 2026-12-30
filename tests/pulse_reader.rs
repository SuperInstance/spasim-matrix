//! The pulse reader: what it can and cannot recover.

use spasim_matrix::encode::{self, Encoding};
use spasim_matrix::field::Labels;
use spasim_matrix::metrics::{self, Reader};

/// A clean reader trained on the pulse encoding.
fn reader() -> Reader {
    let train = metrics::trial_pairs(
        Encoding::Pulse,
        metrics::TRAIN_FIELDS,
        metrics::TRAIN_SEED,
        0.0,
    );
    Reader::train(&train)
}

#[test]
fn the_pulse_reader_finds_the_compass_slot() {
    let reader = reader();
    // A cell in slot 0 (direction east) with the shortest duty.
    let mut labels = Labels::default();
    labels.dir[0] = 0;
    labels.mag[0] = 0;
    let r = encode::render(Encoding::Pulse, &labels);
    let obs = metrics::cell_observation(Encoding::Pulse, &r, 0);
    let pred = reader.classify(obs).expect("a prediction");
    // The slot must be right; which of the two classes in the slot is not
    // something the twelve-frame budget can carry.
    assert_eq!(pred / 2, 0, "slot wrong: {pred}");
}

#[test]
fn the_top_magnitude_class_loses_its_slot() {
    // Duty twelve lights every slot, so the reader cannot place the cell.
    let mut labels = Labels::default();
    labels.dir[0] = 0;
    labels.mag[0] = 3;
    let r = encode::render(Encoding::Pulse, &labels);
    let (slots, lit) = encode::pulse_signature(&r.frames, 0, 0);
    assert_eq!(lit, encode::PULSE_FRAMES);
    assert_eq!(encode::pulse_start_slot(slots), None);
}
