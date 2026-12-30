//! Host tool: run the pinned probe, render every encoding, measure, and
//! write the artefacts (RESULTS-E5.md and out/contact-sheet.ppm).

use std::path::Path;

use spasim_matrix::encode::{self, Encoding};
use spasim_matrix::field::{self, Field, Labels, CELL_COLS, CELL_ROWS, MAG_CLASSES};
use spasim_matrix::glyph::dir_label;
use spasim_matrix::metrics::{self, Report};
use spasim_matrix::render::{self, Sheet};
use spasim_matrix::simrun;
use spasim_matrix::util::Rng;

fn main() -> std::io::Result<()> {
    let samples = simrun::pinned_probe();
    let bandwidth = field::default_bandwidth(&samples);
    let f = field::build(&samples, bandwidth);

    let mut reports = Vec::new();
    for enc in Encoding::all() {
        reports.push(metrics::evaluate(enc, &f.labels));
    }

    println!("E5 — a real spasim vector field on the 8x13 matrix");
    println!(
        "field: {} ship states from a real spasim run (seed {}), {} cells",
        samples.len(),
        simrun::SEED,
        field::CELL_COUNT
    );
    println!();
    println!(
        "{:<13} {:>6} {:>9} {:>9} {:>9} {:>9} {:>9} {:>9}  verdict",
        "encoding", "frames", "coverage", "bits/frm", "accuracy", "own acc", "contrast", "clean"
    );
    for r in &reports {
        println!(
            "{:<13} {:>6} {:>9.3} {:>9.1} {:>9.3} {:>9.3} {:>9.3} {:>9.3}  {}",
            r.encoding,
            r.frames,
            r.stroke_coverage,
            r.info_bits_per_frame,
            r.accuracy,
            r.accuracy_own,
            r.directional_contrast,
            r.directional_contrast_clean,
            r.verdict
        );
    }

    std::fs::create_dir_all("out")?;
    let sheet = contact_sheet(&f);
    sheet.write_ppm(Path::new("out/contact-sheet.ppm"))?;
    std::fs::write("RESULTS-E5.md", results_md(&f, &reports))?;
    println!();
    println!(
        "wrote out/contact-sheet.ppm ({}x{}) and RESULTS-E5.md",
        sheet.width, sheet.height
    );
    Ok(())
}

/// Build the contact sheet from the real field.
fn contact_sheet(f: &Field) -> Sheet {
    let labels = f.labels;
    let hatch = encode::render(Encoding::Hatch, &labels);
    let threshold = encode::render(Encoding::Threshold, &labels);
    let pulse = encode::render(Encoding::Pulse, &labels);
    let mut rng = Rng::new(metrics::NOISE_SEED);
    let noisy = metrics::apply_noise(&hatch, metrics::NOISE, &mut rng);
    // The direction classes the pulse encoding can actually express.
    let mut quantised = labels;
    for d in quantised.dir.iter_mut() {
        *d = (*d / 2) * 2;
    }
    let pulse_alphabet = encode::render(Encoding::Hatch, &quantised);
    render::contact_sheet(
        &hatch.frames[0],
        &threshold.frames[0],
        &noisy.frames[0],
        &pulse_alphabet.frames[0],
        &pulse.frames,
    )
}

/// The report written to RESULTS-E5.md.
fn results_md(f: &Field, reports: &[Report]) -> String {
    let labels = f.labels;
    let mut dir_counts = [0usize; 8];
    let mut mag_counts = [0usize; MAG_CLASSES];
    for i in 0..field::CELL_COUNT {
        dir_counts[labels.dir[i] as usize] += 1;
        mag_counts[labels.mag[i] as usize] += 1;
    }
    let mut s = String::new();
    s.push_str("# E5 — a spasim vector field on the 8 x 13 matrix\n\n");
    s.push_str("## What was run\n\n");
    s.push_str(
        "**The field is real.** `spasim-matrix` drives the `spasim` crate \
(`../../spasim-rust/work`) itself: eight ships sign on, form a ring of radius \
4000 world units and fly it for 120 ticks, and every ship position and velocity \
is recorded (`simrun::probe`, seed 19740301). The velocities are \
`Heading::forward() * r` read back out of the simulation — no equation was \
re-derived to stand in for the sim. `[real]`\n\n",
    );
    s.push_str(
        "**The sampling, the encodings and the metrics are design.** The recorded \
velocities are integrated over a 4 x 6 grid of 2 x 2-pixel cells (the matrix \
model's own `Spatial2x2` sub-cell size) with 4 x 4 sub-samples per cell and a \
Gaussian kernel, then reduced to one direction class (of eight) and one \
magnitude class (of four) per cell. `[design]`\n\n",
    );
    s.push_str(
        "**Human legibility is unverified.** Every number below is a machine \
measurement. No human has judged the contact sheet, so whether a person can \
read the panel is `[unverified]`.\n\n",
    );
    s.push_str("## The sampled field\n\n");
    s.push_str(&format!(
        "Sampling domain x [{:.0}, {:.0}], y [{:.0}, {:.0}] world units; kernel \
bandwidth {:.0}; {} cells.\n\n",
        f.domain.0,
        f.domain.2,
        f.domain.1,
        f.domain.3,
        field::default_bandwidth(&simrun::pinned_probe()),
        field::CELL_COUNT
    ));
    s.push_str(
        "Each cell below reads `direction/magnitude-class` (row 0 is the top of the \
panel):\n\n",
    );
    s.push_str("| | col 0 | col 1 | col 2 | col 3 |\n|---|---|---|---|---|\n");
    for row in 0..CELL_ROWS {
        s.push_str("| row ");
        s.push_str(&row.to_string());
        s.push_str(" |");
        for col in 0..CELL_COLS {
            let idx = Labels::index(col, row);
            s.push_str(&format!(
                " {} / {} |",
                dir_label(labels.dir[idx] as usize),
                labels.mag[idx]
            ));
        }
        s.push('\n');
    }
    s.push('\n');
    s.push_str("Cell-class counts — direction: ");
    for (i, c) in dir_counts.iter().enumerate() {
        s.push_str(&format!("{} {}; ", dir_label(i), c));
    }
    s.push_str("— magnitude: ");
    for (i, c) in mag_counts.iter().enumerate() {
        s.push_str(&format!("q{} {}; ", i, c));
    }
    s.push_str("\n\n");

    s.push_str("## The metric battery\n\n");
    s.push_str(
        "All three encodings are measured at a 5 % per-pixel bit-flip noise \
level. *Coverage* is the fraction of the 104 panel pixels that are lit. \
*Bits/frame* is the field state the encoding can carry per frame (the panel's \
raw budget is 104 bits per frame). *Contrast* is the agreement between the \
true and the decoded adjacent-cell gradients (1.0 = identical, and signed so \
that a global inversion is penalised). *Accuracy* is the directional \
accuracy of a nearest-centroid reader trained on 32 clean random fields and \
tested on 64 noisy ones; *own acc* is the same against the direction classes \
the encoding can actually express; *clean contrast* is the same measurement with the noise switched off, which separates the encoding's own loss from the noise assumption. `[design]`\n\n",
    );
    s.push_str(
        "| encoding | frames | coverage | bits/frame | accuracy | own acc | contrast | clean contrast | trials | verdict |\n",
    );
    s.push_str("|---|---|---|---|---|---|---|---|---|---|\n");
    for r in reports {
        s.push_str(&format!(
            "| {} | {} | {:.3} | {:.1} | {:.3} | {:.3} | {:.3} | {:.3} | {} | {} |\n",
            r.encoding,
            r.frames,
            r.stroke_coverage,
            r.info_bits_per_frame,
            r.accuracy,
            r.accuracy_own,
            r.directional_contrast,
            r.directional_contrast_clean,
            r.trials,
            r.verdict
        ));
    }
    s.push('\n');

    s.push_str("## Verdicts\n\n");
    s.push_str(
        "The rule is [design]: an encoding is **legible** when a reader \
recovers at least 70 % of the direction classes the encoding can express and \
the decoded field reproduces the true adjacent-cell gradients with at least \
0.60 agreement; **partially legible** when only one of the two holds; \
**decorative** otherwise. The accuracy is measured against the classes the \
encoding can actually express, because a four-class encoding cannot be asked \
to resolve eight — the eight-class figure sits beside it in the table.\n\n",
    );
    for r in reports {
        let reason = match r.encoding {
            "threshold" => format!(
                "It carries no direction at all: the reader has nothing to classify \
and the battery scores it zero by construction. It is a magnitude map, and a \
coarse one — one bit per cell for a four-level quantity. Its {:.3} coverage \
says how much of the panel it lights, not what it says.",
                r.stroke_coverage
            ),
            "hatched-2x2" => format!(
                "The direction survives the noise: the odd-parity code has minimum \
Hamming distance 2, so a single flipped sub-pixel still leaves a unique nearest \
pattern, and the reader recovers {:.3} of the direction classes. But one cell \
in seven is misread, and a misread cell corrupts the gradient of every \
neighbour it shares, so the adjacent-cell agreement falls to {:.3} — just under \
the 0.60 cut. The encoding itself is lossless: with no noise the same reader \
recovers the field exactly (clean contrast {:.3}). The partial verdict is a \
statement about the noise assumption, not about the alphabet.",
                r.accuracy, r.directional_contrast, r.directional_contrast_clean
            ),
            _ => format!(
                "The pulse encoding buys a graded magnitude — the duty cycle — but \
spends angular resolution on it: twelve frames hold four direction slots, not \
eight. Against its own four classes the reader reaches {:.3} and the gradients \
agree at {:.3}; against the field's eight classes it reaches {:.3}, because the \
panel says *this quadrant*, not *this direction*. The fastest cells light every \
slot and lose their direction entirely, which is why the contrast does not \
improve when the noise is removed. Read it as a rotation map, not a vector \
field.",
                r.accuracy_own, r.directional_contrast, r.accuracy
            ),
        };
        s.push_str(&format!(
            "**{} — {}**.\n\n{}\n\n",
            r.encoding, r.verdict, reason
        ));
    }

    s.push_str("## The hatched confusion matrix\n\n");
    s.push_str(
        "Rows are the true direction class, columns the class the reader \
assigned. Trained on clean renders, tested at 5 % per-pixel noise:\n\n",
    );
    let hatch = reports
        .iter()
        .find(|r| r.encoding == "hatched-2x2")
        .expect("hatch report");
    s.push_str(
        "| truth \\ read | E | NE | N | NW | W | SW | S | SE |\n|---|---|---|---|---|---|---|---|---|\n",
    );
    for (t, row) in hatch.confusion.iter().enumerate() {
        s.push_str(&format!("| {} |", dir_label(t)));
        for c in row {
            s.push_str(&format!(" {} |", c));
        }
        s.push('\n');
    }
    s.push('\n');

    s.push_str("## The contact sheet\n\n");
    s.push_str(
        "`out/contact-sheet.ppm` (binary PPM, no dependencies). Row 0 holds, \
left to right: the hatched reference — which is the ground-truth direction, \
since the hatching is lossless — the threshold panel, the hatched panel at \
the 5 % noise the reader actually sees, and the pulse alphabet (the four \
direction classes the pulse encoding can express). Rows 1 to 3 hold the \
twelve pulse frames in time order: the panel sweeps, a quarter of the cells \
lit at a time, each lit for as many frames as its magnitude class.\n\n",
    );
    s.push_str(
        "What the metrics predict: the reference and the noisy hatched panels \
must look like the same swirl to anyone who can read a 2 x 2 pattern; the \
threshold panel must look like a blotchy blob with no directional structure; \
the pulse frames must look like a rotating sweep whose lit quadrant steps \
round the compass. What the sheet actually shows is a human judgement that \
has not been made: `[unverified]`.\n\n",
    );
    s.push_str(&format!(
        "Cell-class counts for that judgement: {} of {} cells are in the fast \
half (magnitude classes 2 and 3) and {} are in the slow half; the panel takes \
{} distinct direction classes out of the eight the field contains.\n\n",
        mag_counts[2] + mag_counts[3],
        field::CELL_COUNT,
        mag_counts[0] + mag_counts[1],
        dir_counts.iter().filter(|c| **c > 0).count()
    ));

    s.push_str("## Caveats\n\n");
    s.push_str(
        "1. **Human legibility is `[unverified]`.** The metrics say what a \
machine reader recovers from the cell bits. They say nothing about whether a \
person looking at the sheet sees the swirl. A contact sheet makes that \
judgement possible; it does not make it.\n",
    );
    s.push_str(
        "2. **The 2 x 2 sub-cell is the binding constraint, and it is \
information-theoretic.** Eight direction classes in four bits cannot be \
separated by more than Hamming distance 2, so every encoding of direction at \
this cell size has at least one neighbouring class pair a single flip apart. \
The 3 x 5 fallback alphabet can reach distance 5, but an 8 x 13 panel cannot \
host three-wide cells — the geometry, not the classifier, is what limits the \
hatched encoding.\n",
    );
    s.push_str(
        "3. **The noise model is a model.** 5 % per-pixel flips stands in for \
LED ageing and PWM artefacts; no measurement of this matrix exists \
(`[unverified]`). A different noise level moves the accuracies.\n",
    );
    s.push_str(
        "4. **The field is one snapshot of one probe.** The swirl comes from \
eight ships on a ring — a friendly test pattern, not a battle. It is a real \
`spasim` run, but it is not a worst case.\n",
    );
    s
}
