# spasim-matrix (E5)

Host-only experiment: render a **real** `spasim` vector field on the 8 x 13
monochrome matrix and measure whether the result is legible or merely
decorative.

## What it does

1. `simrun::probe` drives the real `spasim` universe (the published `spasim` crate):
   eight ships sign on, form a ring and fly it, and every ship position and
   velocity is recorded. `[real]`
2. `field::build` samples those velocities onto a 4 x 6 grid of 2 x 2-pixel
   cells (the matrix model's own sub-cell size) and reduces each cell to a mean
   direction and a mean magnitude. `[design]`
3. `encode::render` draws the field with three candidate encodings:
   * `threshold` — the cell block is lit when the cell is above the median speed,
   * `hatched-2x2` — the four sub-cell pixels carry one of eight direction
     patterns (the odd-parity code, minimum Hamming distance 2),
   * `pulse12` — a twelve-frame duty cycle (`matrix_sim::code::PieceCode::Pulse12`
     timing): the pulse slot carries the direction, the pulse length the magnitude.
4. `metrics` measures stroke coverage, directional contrast, information bits per
   frame and a nearest-centroid confusion matrix at a 5 % per-pixel noise level.
5. `render::write_ppm` writes `out/contact-sheet.ppm` so a human can judge.

## Running

```sh
cargo run --release --bin spasim-matrix
```

writes `RESULTS-E5.md` and `out/contact-sheet.ppm`.

## Evidence labels

* `[real]` — the field data, produced by the `spasim` crate.
* `[design]` — the sampling, the encodings and the metrics.
* `[unverified]` — human legibility. No human has judged the contact sheet yet.
