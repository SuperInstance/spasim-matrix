//! The three candidate encodings and their noise-free decoders.
//!
//! * `threshold` — the cell block is lit when the cell is in the fast half.
//! * `hatched-2x2` — the four sub-cell pixels carry one of eight direction
//!   patterns (the odd-parity code: minimum Hamming distance 2).
//! * `pulse12` — a twelve-frame duty cycle, the timing of
//!   `matrix_sim::code::PieceCode::Pulse12`: the pulse slot carries the
//!   direction, the pulse length the magnitude.

use matrix_sim::frame::Frame;

use crate::field::{Labels, CELL_COLS, CELL_PIXELS, CELL_ROWS, MAG_CLASSES};
use crate::glyph::{classify_hatch, HATCH};

/// Frames in the pulse encoding: the period of `PieceCode::Pulse12`.
pub const PULSE_FRAMES: usize = 12;
/// Compass slots in the pulse encoding (four slots of three frames).
pub const PULSE_SLOTS: usize = 4;
/// Frames per pulse slot.
pub const PULSE_SLOT_FRAMES: usize = PULSE_FRAMES / PULSE_SLOTS;
/// Frames lit per magnitude class.
pub const PULSE_DUTY: [usize; MAG_CLASSES] = [3, 6, 9, 12];

/// The three candidate encodings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Encoding {
    /// Binary magnitude: the cell block is lit or dark.
    Threshold,
    /// Direction inside the cell, as a 2 x 2 sub-pixel pattern.
    Hatch,
    /// Direction as the pulse slot, magnitude as the duty cycle.
    Pulse,
}

impl Encoding {
    /// Every encoding, in report order.
    pub fn all() -> [Encoding; 3] {
        [Encoding::Threshold, Encoding::Hatch, Encoding::Pulse]
    }
    /// The name used in the report.
    pub fn name(self) -> &'static str {
        match self {
            Encoding::Threshold => "threshold",
            Encoding::Hatch => "hatched-2x2",
            Encoding::Pulse => "pulse12",
        }
    }
    /// Bits of cell state the encoding can convey.
    pub fn bits_per_cell(self) -> f64 {
        match self {
            Encoding::Threshold => 1.0,
            Encoding::Hatch => 3.0,
            Encoding::Pulse => 4.0,
        }
    }
    /// How many direction classes the encoding can express (0 = none).
    pub fn dir_classes(self) -> usize {
        match self {
            Encoding::Threshold => 0,
            Encoding::Hatch => 8,
            Encoding::Pulse => 4,
        }
    }
}

/// A rendered encoding: the 8 x 13 panels, in time order.
#[derive(Clone, Debug)]
pub struct Render {
    /// The frames.
    pub frames: Vec<Frame>,
}

/// Light every pixel of one cell.
pub fn fill_cell(frame: &mut Frame, col: usize, row: usize) {
    for b in 0..4 {
        let x = col * CELL_PIXELS + (b & 1);
        let y = row * CELL_PIXELS + (b >> 1);
        frame.set(x, y, true);
    }
}

/// Write a 2 x 2 pattern into one cell (bit0 = top-left, as Spatial2x2).
pub fn set_cell_pattern(frame: &mut Frame, col: usize, row: usize, pattern: u8) {
    for b in 0..4 {
        let x = col * CELL_PIXELS + (b & 1);
        let y = row * CELL_PIXELS + (b >> 1);
        frame.set(x, y, pattern & (1 << b) != 0);
    }
}

/// The four bits of one cell (bit0 = top-left).
pub fn cell_bits(frame: &Frame, col: usize, row: usize) -> u8 {
    let mut bits = 0u8;
    for b in 0..4 {
        let x = col * CELL_PIXELS + (b & 1);
        let y = row * CELL_PIXELS + (b >> 1);
        if frame.get(x, y) {
            bits |= 1 << b;
        }
    }
    bits
}

/// Is the cell lit by a majority of its pixels?
pub fn cell_majority(frame: &Frame, col: usize, row: usize) -> bool {
    cell_bits(frame, col, row).count_ones() >= 2
}

/// Render the labelled field with one encoding.
pub fn render(enc: Encoding, labels: &Labels) -> Render {
    match enc {
        Encoding::Threshold => {
            let mut frame = Frame::EMPTY;
            for row in 0..CELL_ROWS {
                for col in 0..CELL_COLS {
                    let idx = Labels::index(col, row);
                    if labels.mag[idx] >= (MAG_CLASSES / 2) as u8 {
                        fill_cell(&mut frame, col, row);
                    }
                }
            }
            Render {
                frames: vec![frame],
            }
        }
        Encoding::Hatch => {
            let mut frame = Frame::EMPTY;
            for row in 0..CELL_ROWS {
                for col in 0..CELL_COLS {
                    let idx = Labels::index(col, row);
                    set_cell_pattern(&mut frame, col, row, HATCH[labels.dir[idx] as usize]);
                }
            }
            Render {
                frames: vec![frame],
            }
        }
        Encoding::Pulse => {
            let mut frames = vec![Frame::EMPTY; PULSE_FRAMES];
            for row in 0..CELL_ROWS {
                for col in 0..CELL_COLS {
                    let idx = Labels::index(col, row);
                    let slot = (labels.dir[idx] as usize) / 2;
                    let duty = PULSE_DUTY[labels.mag[idx] as usize];
                    let start = slot * PULSE_SLOT_FRAMES;
                    for (f, frame) in frames.iter_mut().enumerate() {
                        let rel = (f + PULSE_FRAMES - start) % PULSE_FRAMES;
                        if rel < duty {
                            fill_cell(frame, col, row);
                        }
                    }
                }
            }
            Render { frames }
        }
    }
}

/// Decode the hatched encoding (noise free): the nearest hatch pattern.
pub fn decode_hatch(frames: &[Frame]) -> Labels {
    let mut labels = Labels::default();
    for row in 0..CELL_ROWS {
        for col in 0..CELL_COLS {
            let idx = Labels::index(col, row);
            labels.dir[idx] = classify_hatch(cell_bits(&frames[0], col, row)) as u8;
        }
    }
    labels
}

/// Decode the threshold encoding (noise free): lit cells are the fast half.
pub fn decode_threshold(frames: &[Frame]) -> Labels {
    let mut labels = Labels::default();
    for row in 0..CELL_ROWS {
        for col in 0..CELL_COLS {
            let idx = Labels::index(col, row);
            if cell_majority(&frames[0], col, row) {
                labels.mag[idx] = (MAG_CLASSES - 1) as u8;
            }
        }
    }
    labels
}

/// The pulse signature of one cell: the lit slots and the lit frame count.
pub fn pulse_signature(frames: &[Frame], col: usize, row: usize) -> (u32, usize) {
    let mut slots = 0u32;
    let mut lit = 0usize;
    for (f, frame) in frames.iter().enumerate().take(PULSE_FRAMES) {
        if cell_majority(frame, col, row) {
            lit += 1;
            slots |= 1 << (f / PULSE_SLOT_FRAMES);
        }
    }
    (slots, lit)
}

/// The slot a lit run starts in, if it is unambiguous.
pub fn pulse_start_slot(slots: u32) -> Option<usize> {
    let full = (1u32 << PULSE_SLOTS) - 1;
    if slots == 0 || slots == full {
        return None;
    }
    for s in 0..PULSE_SLOTS {
        let here = slots & (1 << s) != 0;
        let before = slots & (1 << ((s + PULSE_SLOTS - 1) % PULSE_SLOTS)) != 0;
        if here && !before {
            return Some(s);
        }
    }
    None
}

/// The magnitude class a lit-frame count belongs to.
pub fn magnitude_class(lit: usize) -> u8 {
    let mut c = 0u8;
    for t in [3usize, 6, 9, 12] {
        if lit >= t {
            c += 1;
        }
    }
    c.saturating_sub(1)
}

/// Decode the pulse encoding (noise free): the run start is the direction
/// slot, the run length the magnitude class.
pub fn decode_pulse(frames: &[Frame]) -> Labels {
    let mut labels = Labels::default();
    for row in 0..CELL_ROWS {
        for col in 0..CELL_COLS {
            let idx = Labels::index(col, row);
            let (slots, lit) = pulse_signature(frames, col, row);
            labels.mag[idx] = magnitude_class(lit);
            if let Some(slot) = pulse_start_slot(slots) {
                labels.dir[idx] = (slot * 2) as u8;
            }
        }
    }
    labels
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::CELL_COUNT;

    #[test]
    fn pulse_period_matches_the_matrix_model() {
        assert_eq!(
            PULSE_FRAMES as u32,
            matrix_sim::code::PieceCode::Pulse12.period()
        );
    }

    #[test]
    fn pulse_slots_and_duty_cover_the_period() {
        assert_eq!(PULSE_SLOT_FRAMES * PULSE_SLOTS, PULSE_FRAMES);
        for duty in PULSE_DUTY {
            assert!(duty <= PULSE_FRAMES);
            assert_eq!(duty % PULSE_SLOT_FRAMES, 0);
        }
    }

    #[test]
    fn hatched_render_round_trips() {
        let mut labels = Labels::default();
        for (i, slot) in labels.dir.iter_mut().enumerate() {
            *slot = (i % 8) as u8;
        }
        let r = render(Encoding::Hatch, &labels);
        assert_eq!(decode_hatch(&r.frames).dir, labels.dir);
    }

    #[test]
    fn pulse_render_round_trips_direction_and_magnitude() {
        let mut labels = Labels::default();
        for i in 0..CELL_COUNT {
            labels.dir[i] = ((i % 4) * 2) as u8;
            labels.mag[i] = (i % 3) as u8;
        }
        let r = render(Encoding::Pulse, &labels);
        let d = decode_pulse(&r.frames);
        assert_eq!(d.dir, labels.dir);
        assert_eq!(d.mag, labels.mag);
    }

    #[test]
    fn the_top_magnitude_class_saturates_the_pulse() {
        // Duty 12 lights every slot, so the direction of the fastest cells is
        // not recoverable: the encoding trades it away.
        let mut labels = Labels::default();
        labels.mag[0] = 3;
        labels.dir[0] = 2;
        let r = render(Encoding::Pulse, &labels);
        let (slots, lit) = pulse_signature(&r.frames, 0, 0);
        assert_eq!(lit, PULSE_FRAMES);
        assert_eq!(pulse_start_slot(slots), None);
    }
}
