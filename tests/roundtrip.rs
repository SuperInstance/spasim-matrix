//! Round trips: the encodings that are lossless must decode losslessly.

use spasim_matrix::encode::{self, Encoding};
use spasim_matrix::field::{Labels, CELL_COUNT};
use spasim_matrix::util::Rng;

fn labels(seed: u64) -> Labels {
    Labels::random(&mut Rng::new(seed))
}

#[test]
fn the_hatched_encoding_round_trips_the_direction() {
    let l = labels(3);
    let r = encode::render(Encoding::Hatch, &l);
    assert_eq!(encode::decode_hatch(&r.frames).dir, l.dir);
}

#[test]
fn the_pulse_encoding_round_trips_direction_and_magnitude() {
    let mut l = labels(5);
    // The top magnitude class lights every slot and drops the direction, so
    // the lossless part of the round trip covers the other three classes.
    for i in 0..CELL_COUNT {
        l.mag[i] %= 3;
        l.dir[i] = (l.dir[i] / 2) * 2;
    }
    let r = encode::render(Encoding::Pulse, &l);
    let d = encode::decode_pulse(&r.frames);
    assert_eq!(d.dir, l.dir);
    assert_eq!(d.mag, l.mag);
}

#[test]
fn the_threshold_encoding_round_trips_the_magnitude_split() {
    let l = labels(9);
    let r = encode::render(Encoding::Threshold, &l);
    let d = encode::decode_threshold(&r.frames);
    for i in 0..CELL_COUNT {
        let lit = l.mag[i] >= 2;
        assert_eq!(d.mag[i] > 0, lit, "cell {i}");
    }
}
