//! A dependency-free contact sheet: binary PPM (P6) written by hand.
//!
//! The sheet is the artefact a human needs in order to judge the panel; the
//! metrics only say what a machine reader can recover.

use std::path::Path;

use matrix_sim::frame::{Frame, HEIGHT, WIDTH};

/// How many sheet pixels one matrix pixel is worth.
pub const SCALE: usize = 6;
/// Gap between panels, in sheet pixels.
pub const GAP: usize = 6;
/// Sheet margin, in sheet pixels.
pub const MARGIN: usize = 6;
/// Panels across the sheet.
pub const SHEET_COLS: usize = 4;
/// Panels down the sheet.
pub const SHEET_ROWS: usize = 4;
/// The size of one panel on the sheet.
pub const PANEL_W: usize = WIDTH * SCALE;
pub const PANEL_H: usize = HEIGHT * SCALE;

/// An RGB image.
#[derive(Clone, Debug)]
pub struct Sheet {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// The RGB bytes, three per pixel.
    pub rgb: Vec<u8>,
}

impl Sheet {
    /// A blank sheet.
    pub fn new(width: usize, height: usize) -> Sheet {
        Sheet {
            width,
            height,
            rgb: vec![0u8; width * height * 3],
        }
    }
    /// Paint one pixel.
    pub fn set(&mut self, x: usize, y: usize, c: (u8, u8, u8)) {
        if x >= self.width || y >= self.height {
            return;
        }
        let i = (y * self.width + x) * 3;
        self.rgb[i] = c.0;
        self.rgb[i + 1] = c.1;
        self.rgb[i + 2] = c.2;
    }
    /// Write the sheet as a binary PPM (P6).
    pub fn write_ppm(&self, path: &Path) -> std::io::Result<()> {
        let mut out = Vec::with_capacity(self.rgb.len() + 32);
        out.extend_from_slice(format!("P6\n{} {}\n255\n", self.width, self.height).as_bytes());
        out.extend_from_slice(&self.rgb);
        std::fs::write(path, out)
    }
}

/// Draw one 8 x 13 panel into the sheet.
pub fn draw_panel(sheet: &mut Sheet, x0: usize, y0: usize, frame: &Frame) {
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let c = if frame.get(x, y) {
                (255, 255, 255)
            } else {
                (0, 0, 0)
            };
            for dy in 0..SCALE {
                for dx in 0..SCALE {
                    sheet.set(x0 + x * SCALE + dx, y0 + y * SCALE + dy, c);
                }
            }
        }
    }
    // A hairline border so the panel edges are visible on a dark sheet.
    for x in 0..PANEL_W {
        sheet.set(x0 + x, y0.saturating_sub(1), (70, 70, 70));
        sheet.set(x0 + x, y0 + PANEL_H, (70, 70, 70));
    }
    for y in 0..PANEL_H {
        sheet.set(x0.saturating_sub(1), y0 + y, (70, 70, 70));
        sheet.set(x0 + PANEL_W, y0 + y, (70, 70, 70));
    }
}

/// Build the contact sheet.
///
/// Row 0 holds, left to right: the hatched reference (which is the ground
/// truth direction), the threshold panel, the hatched panel at the noise
/// level the reader actually sees, and the pulse alphabet (the direction
/// classes the pulse encoding can express). Rows 1 to 3 hold the twelve pulse
/// frames in time order.
pub fn contact_sheet(
    reference: &Frame,
    threshold: &Frame,
    hatched_noisy: &Frame,
    pulse_alphabet: &Frame,
    pulse_frames: &[Frame],
) -> Sheet {
    let slot_w = PANEL_W + GAP;
    let slot_h = PANEL_H + GAP;
    let width = MARGIN * 2 + SHEET_COLS * slot_w;
    let height = MARGIN * 2 + SHEET_ROWS * slot_h;
    let mut sheet = Sheet::new(width, height);
    for y in 0..height {
        for x in 0..width {
            sheet.set(x, y, (24, 24, 28));
        }
    }
    let top = [
        Some(reference),
        Some(threshold),
        Some(hatched_noisy),
        Some(pulse_alphabet),
    ];
    for (i, panel) in top.iter().enumerate() {
        if let Some(frame) = panel {
            let x = MARGIN + i * slot_w;
            let y = MARGIN;
            draw_panel(&mut sheet, x, y, frame);
        }
    }
    for (i, frame) in pulse_frames.iter().enumerate() {
        let col = i % SHEET_COLS;
        let row = 1 + i / SHEET_COLS;
        let x = MARGIN + col * slot_w;
        let y = MARGIN + row * slot_h;
        draw_panel(&mut sheet, x, y, frame);
    }
    sheet
}
