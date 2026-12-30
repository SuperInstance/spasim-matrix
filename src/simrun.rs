//! The real `spasim` run: eight ships fly a ring and every ship state is
//! recorded. Nothing here is reconstructed from the equations — the positions
//! and velocities come out of the `spasim` universe itself.

use spasim::commands::Action;
use spasim::math3::{Heading, Vec3};
use spasim::model::{EntityRef, Team};
use spasim::sim::Universe;

/// Number of ships in the probe.
pub const AGENTS: usize = 8;
/// Ring radius in world units.
pub const RING_RADIUS: f64 = 4000.0;
/// Ticks recorded.
pub const TICKS: u32 = 120;
/// The pinned seed of the reproducible probe.
pub const SEED: u64 = 19_740_301;

/// One recorded ship state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// World x.
    pub x: f64,
    /// World y.
    pub y: f64,
    /// Velocity x, in world units per tick.
    pub vx: f64,
    /// Velocity y, in world units per tick.
    pub vy: f64,
}

/// Run the probe and return every recorded ship state.
///
/// The ships are steered along the tangent of the ring each tick, so the
/// sampled field is a swirl with a magnitude that varies around it.
pub fn probe(seed: u64) -> Vec<Sample> {
    let mut u = Universe::new(seed);
    let mut slots = Vec::new();
    for i in 0..AGENTS {
        let team = if i % 2 == 0 {
            Team::Aggstroms
        } else {
            Team::Fouriers
        };
        let id = u
            .sign_on(team, &format!("probe-{i}"), i as u64)
            .expect("sign-on");
        slots.push(id);
    }
    for (i, &id) in slots.iter().enumerate() {
        let phi = 2.0 * core::f64::consts::PI * (i as f64) / AGENTS as f64;
        let p = Vec3::new(RING_RADIUS * phi.cos(), RING_RADIUS * phi.sin(), 0.0);
        u.common
            .set_position(EntityRef::ship(id), Some(p.to_array()));
        u.common
            .set_position(EntityRef::base(id), Some([p.x + 5000.0, p.y, p.z]));
    }
    let mut samples = Vec::with_capacity(AGENTS * TICKS as usize);
    for t in 0..TICKS {
        for (i, &id) in slots.iter().enumerate() {
            // Ships 0, 3 and 6 cruise at r = 1; the others accelerate once to
            // r = 10, so the field has two real speed populations.
            let want: u32 = if i % 3 == 0 { 0 } else { 1 };
            let level: i8 = if t < want { 1 } else { 0 };
            u.apply(id, &Action::Accelerate { kind: None, level })
                .expect("accelerate");
            let pos = u
                .common
                .position(EntityRef::ship(id))
                .expect("ship position");
            let phi = pos[1].atan2(pos[0]);
            let thta = phi.to_degrees() + 90.0;
            u.apply(
                id,
                &Action::SetHeading {
                    ro: Some(90.0),
                    thta: Some(thta),
                },
            )
            .expect("set heading");
        }
        u.tick();
        for &id in &slots {
            let obs = u.observe(id, false);
            if let Some(p) = obs.position {
                let h = Heading {
                    ro: obs.heading.0,
                    thta: obs.heading.1,
                };
                let r = obs.motion.1;
                let f = h.forward();
                samples.push(Sample {
                    x: p.x,
                    y: p.y,
                    vx: f.x * r,
                    vy: f.y * r,
                });
            }
        }
    }
    samples
}

/// The pinned probe every artefact of this experiment is built from.
pub fn pinned_probe() -> Vec<Sample> {
    probe(SEED)
}
