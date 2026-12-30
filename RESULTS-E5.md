# E5 — a spasim vector field on the 8 x 13 matrix

## What was run

**The field is real.** `spasim-matrix` drives the `spasim` crate (`../../spasim-rust/work`) itself: eight ships sign on, form a ring of radius 4000 world units and fly it for 120 ticks, and every ship position and velocity is recorded (`simrun::probe`, seed 19740301). The velocities are `Heading::forward() * r` read back out of the simulation — no equation was re-derived to stand in for the sim. `[real]`

**The sampling, the encodings and the metrics are design.** The recorded velocities are integrated over a 4 x 6 grid of 2 x 2-pixel cells (the matrix model's own `Spatial2x2` sub-cell size) with 4 x 4 sub-samples per cell and a Gaussian kernel, then reduced to one direction class (of eight) and one magnitude class (of four) per cell. `[design]`

**Human legibility is unverified.** Every number below is a machine measurement. No human has judged the contact sheet, so whether a person can read the panel is `[unverified]`.

## The sampled field

Sampling domain x [-4641, 4652], y [-4651, 4791] world units; kernel bandwidth 1045; 24 cells.

Each cell below reads `direction/magnitude-class` (row 0 is the top of the panel):

| | col 0 | col 1 | col 2 | col 3 |
|---|---|---|---|---|
| row 0 | SW / 0 | W / 2 | NW / 2 | NW / 3 |
| row 1 | SW / 0 | W / 1 | NW / 2 | NW / 2 |
| row 2 | S / 1 | SW / 0 | NW / 1 | N / 0 |
| row 3 | S / 3 | SE / 2 | NE / 1 | NE / 0 |
| row 4 | SE / 3 | SE / 2 | NE / 1 | NE / 3 |
| row 5 | SE / 3 | SE / 1 | NE / 0 | NE / 3 |

Cell-class counts — direction: E 0; NE 6; N 1; NW 5; W 2; SW 3; S 2; SE 5; — magnitude: q0 6; q1 6; q2 6; q3 6; 

## The metric battery

All three encodings are measured at a 5 % per-pixel bit-flip noise level. *Coverage* is the fraction of the 104 panel pixels that are lit. *Bits/frame* is the field state the encoding can carry per frame (the panel's raw budget is 104 bits per frame). *Contrast* is the agreement between the true and the decoded adjacent-cell gradients (1.0 = identical, and signed so that a global inversion is penalised). *Accuracy* is the directional accuracy of a nearest-centroid reader trained on 32 clean random fields and tested on 64 noisy ones; *own acc* is the same against the direction classes the encoding can actually express; *clean contrast* is the same measurement with the noise switched off, which separates the encoding's own loss from the noise assumption. `[design]`

| encoding | frames | coverage | bits/frame | accuracy | own acc | contrast | clean contrast | trials | verdict |
|---|---|---|---|---|---|---|---|---|---|
| threshold | 1 | 0.462 | 24.0 | 0.000 | 0.000 | 0.000 | 0.000 | 0 | decorative |
| hatched-2x2 | 1 | 0.519 | 72.0 | 0.865 | 0.865 | 0.579 | 1.000 | 1536 | partially legible |
| pulse12 | 12 | 0.577 | 8.0 | 0.407 | 0.818 | 0.763 | 0.763 | 1536 | legible |

## Verdicts

The rule is [design]: an encoding is **legible** when a reader recovers at least 70 % of the direction classes the encoding can express and the decoded field reproduces the true adjacent-cell gradients with at least 0.60 agreement; **partially legible** when only one of the two holds; **decorative** otherwise. The accuracy is measured against the classes the encoding can actually express, because a four-class encoding cannot be asked to resolve eight — the eight-class figure sits beside it in the table.

**threshold — decorative**.

It carries no direction at all: the reader has nothing to classify and the battery scores it zero by construction. It is a magnitude map, and a coarse one — one bit per cell for a four-level quantity. Its 0.462 coverage says how much of the panel it lights, not what it says.

**hatched-2x2 — partially legible**.

The direction survives the noise: the odd-parity code has minimum Hamming distance 2, so a single flipped sub-pixel still leaves a unique nearest pattern, and the reader recovers 0.865 of the direction classes. But one cell in seven is misread, and a misread cell corrupts the gradient of every neighbour it shares, so the adjacent-cell agreement falls to 0.579 — just under the 0.60 cut. The encoding itself is lossless: with no noise the same reader recovers the field exactly (clean contrast 1.000). The partial verdict is a statement about the noise assumption, not about the alphabet.

**pulse12 — legible**.

The pulse encoding buys a graded magnitude — the duty cycle — but spends angular resolution on it: twelve frames hold four direction slots, not eight. Against its own four classes the reader reaches 0.818 and the gradients agree at 0.763; against the field's eight classes it reaches 0.407, because the panel says *this quadrant*, not *this direction*. The fastest cells light every slot and lose their direction entirely, which is why the contrast does not improve when the noise is removed. Read it as a rotation map, not a vector field.

## The hatched confusion matrix

Rows are the true direction class, columns the class the reader assigned. Trained on clean renders, tested at 5 % per-pixel noise:

| truth \ read | E | NE | N | NW | W | SW | S | SE |
|---|---|---|---|---|---|---|---|---|
| E | 195 | 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| NE | 19 | 178 | 1 | 0 | 2 | 0 | 0 | 0 |
| N | 21 | 9 | 156 | 2 | 0 | 0 | 0 | 0 |
| NW | 12 | 9 | 0 | 172 | 0 | 0 | 0 | 0 |
| W | 22 | 8 | 5 | 0 | 146 | 2 | 0 | 0 |
| SW | 14 | 6 | 0 | 8 | 0 | 163 | 0 | 0 |
| S | 20 | 0 | 4 | 6 | 0 | 0 | 148 | 0 |
| SE | 0 | 12 | 8 | 13 | 1 | 1 | 1 | 170 |

## The contact sheet

`out/contact-sheet.ppm` (binary PPM, no dependencies). Row 0 holds, left to right: the hatched reference — which is the ground-truth direction, since the hatching is lossless — the threshold panel, the hatched panel at the 5 % noise the reader actually sees, and the pulse alphabet (the four direction classes the pulse encoding can express). Rows 1 to 3 hold the twelve pulse frames in time order: the panel sweeps, a quarter of the cells lit at a time, each lit for as many frames as its magnitude class.

What the metrics predict: the reference and the noisy hatched panels must look like the same swirl to anyone who can read a 2 x 2 pattern; the threshold panel must look like a blotchy blob with no directional structure; the pulse frames must look like a rotating sweep whose lit quadrant steps round the compass. What the sheet actually shows is a human judgement that has not been made: `[unverified]`.

Cell-class counts for that judgement: 12 of 24 cells are in the fast half (magnitude classes 2 and 3) and 12 are in the slow half; the panel takes 7 distinct direction classes out of the eight the field contains.

## Caveats

1. **Human legibility is `[unverified]`.** The metrics say what a machine reader recovers from the cell bits. They say nothing about whether a person looking at the sheet sees the swirl. A contact sheet makes that judgement possible; it does not make it.
2. **The 2 x 2 sub-cell is the binding constraint, and it is information-theoretic.** Eight direction classes in four bits cannot be separated by more than Hamming distance 2, so every encoding of direction at this cell size has at least one neighbouring class pair a single flip apart. The 3 x 5 fallback alphabet can reach distance 5, but an 8 x 13 panel cannot host three-wide cells — the geometry, not the classifier, is what limits the hatched encoding.
3. **The noise model is a model.** 5 % per-pixel flips stands in for LED ageing and PWM artefacts; no measurement of this matrix exists (`[unverified]`). A different noise level moves the accuracies.
4. **The field is one snapshot of one probe.** The swirl comes from eight ships on a ring — a friendly test pattern, not a battle. It is a real `spasim` run, but it is not a worst case.
