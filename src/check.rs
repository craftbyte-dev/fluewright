//! Warnings about a specification that will still produce a schedule but
//! not, as it stands, a good organ: pipes that will overblow or speak
//! slowly on their wind, pipes too small to make, scale tables that
//! lurch, mixtures that climb at a break and wolves in the temperament.

use std::fmt;

use crate::mixture::Mixture;
use crate::pitch::Note;
use crate::rank::PipeSpec;
use crate::scale::Scale;
use crate::spec::{Division, Organ, Stop};
use crate::voicing::{cut_up_for, Speech, NORMAL_ISING};

/// The shortest speaking length a pipe maker can form and voice, in mm.
pub const SHORTEST: f64 = 12.0;
/// A wolf narrower than this many cents from pure is tolerable.
pub const WOLF: f64 = 10.0;
/// The halving rates a scale table should stay within.
pub const HALVING_RANGE: (f64, f64) = (12.0, 26.0);

/// One thing worth looking at again.
#[derive(Debug, Clone, PartialEq)]
pub struct Warning {
    /// The division and stop, or `temperament`.
    pub place: String,
    pub message: String,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.place, self.message)
    }
}

/// Runs of consecutive keys written as ranges: `C-F#, c, a'-c''`.
pub fn ranges(keys: &[Note]) -> String {
    let mut parts = Vec::new();
    let mut i = 0;
    while i < keys.len() {
        let mut j = i;
        while j + 1 < keys.len() && keys[j + 1].interval_from(keys[j]) == 1 {
            j += 1;
        }
        if i == j {
            parts.push(keys[i].to_string());
        } else {
            parts.push(format!("{}-{}", keys[i], keys[j]));
        }
        i = j + 1;
    }
    parts.join(", ")
}

/// Everything worth warning about in `organ`, in the order of the
/// specification.
pub fn check(organ: &Organ) -> Vec<Warning> {
    let mut out = Vec::new();
    temperament(organ, &mut out);
    for d in &organ.divisions {
        for s in d.stops.iter().filter(|s| !s.is_borrowed()) {
            let place = format!("{}, {}", d.name, s.name);
            match organ.pipes(d, s) {
                Ok(pipes) => {
                    speech(&place, &pipes, d, organ, &mut out);
                    short(&place, &pipes, &mut out);
                }
                Err(e) => out.push(Warning {
                    place: place.clone(),
                    message: e.to_string(),
                }),
            }
            table(&place, s, &mut out);
        }
        for m in &d.mixtures {
            let place = format!("{}, {}", d.name, m.name);
            match m.pipes(&d.compass, &organ.tuning, d.wind) {
                Ok(pipes) => {
                    let pipes: Vec<PipeSpec> = pipes.into_iter().map(|p| p.pipe).collect();
                    speech(&place, &pipes, d, organ, &mut out);
                    short(&place, &pipes, &mut out);
                }
                Err(e) => out.push(Warning {
                    place: place.clone(),
                    message: e.to_string(),
                }),
            }
            climbing(&place, m, &mut out);
        }
    }
    out
}

fn temperament(organ: &Organ, out: &mut Vec<Warning>) {
    let t = &organ.tuning.temperament;
    for i in 0..12 {
        let wide = -t.narrowing(i);
        if wide > WOLF {
            let from = crate::temperament::CIRCLE[i];
            let to = crate::temperament::CIRCLE[(i + 1) % 12];
            out.push(Warning {
                place: "temperament".to_string(),
                message: format!(
                    "the fifth {}-{} is a wolf, {wide:.1} cents wide; keys that use it are unplayable",
                    crate::pitch::PITCH_CLASSES[from],
                    crate::pitch::PITCH_CLASSES[to]
                ),
            });
        }
    }
}

fn speech(
    place: &str,
    pipes: &[PipeSpec],
    division: &Division,
    organ: &Organ,
    out: &mut Vec<Warning>,
) {
    for (kind, worst) in [(Speech::Overblowing, true), (Speech::Slow, false)] {
        let bad: Vec<&PipeSpec> = pipes.iter().filter(|p| p.speech() == kind).collect();
        let Some(first) =
            bad.iter()
                .copied()
                .reduce(|a, b| if (b.ising > a.ising) == worst { b } else { a })
        else {
            continue;
        };
        let mut keys: Vec<Note> = bad.iter().map(|p| p.key).collect();
        keys.dedup();
        let h = cut_up_for(
            first.hz,
            division.wind,
            first.flue,
            NORMAL_ISING,
            organ.tuning.celsius,
        );
        let part = h / first.mouth_width;
        out.push(Warning {
            place: place.to_string(),
            message: format!(
                "{} {kind} (Ising {:.2} at {}); a cut-up of {part:.2} of the mouth there would give {NORMAL_ISING:.1}",
                ranges(&keys),
                first.ising,
                first.key
            ),
        });
    }
}

fn short(place: &str, pipes: &[PipeSpec], out: &mut Vec<Warning>) {
    let mut keys: Vec<Note> = pipes
        .iter()
        .filter(|p| p.length < SHORTEST)
        .map(|p| p.key)
        .collect();
    keys.dedup();
    if !keys.is_empty() {
        out.push(Warning {
            place: place.to_string(),
            message: format!(
                "{} shorter than {SHORTEST}mm, too small to make and voice",
                ranges(&keys)
            ),
        });
    }
}

fn table(place: &str, stop: &Stop, out: &mut Vec<Warning>) {
    let Scale::Table(points) = &stop.rank.scale else {
        return;
    };
    let (low, high) = HALVING_RANGE;
    for w in points.windows(2) {
        let (k0, k1) = (w[0].0, w[1].0);
        let halving = stop.rank.scale.local_halving(stop.rank.footage, k0);
        if halving < low || halving > high {
            let c = crate::pitch::KEYBOARD_C;
            let from = c.transpose(k0).expect("table keys are notes");
            let to = c.transpose(k1).expect("table keys are notes");
            out.push(Warning {
                place: place.to_string(),
                message: format!(
                    "the scale halves on the {halving:.1}th pipe from {from} to {to}, outside {low} to {high}"
                ),
            });
        }
    }
}

fn climbing(place: &str, mixture: &Mixture, out: &mut Vec<Warning>) {
    for b in mixture.breaks() {
        for c in &b.changes {
            if c.semitones().is_some_and(|s| s > 0.0) {
                out.push(Warning {
                    place: place.to_string(),
                    message: format!(
                        "row {} climbs from {} to {} at {}; mixtures break back, not up",
                        c.row + 1,
                        c.before.expect("a climb has a footage before"),
                        c.after.expect("a climb has a footage after"),
                        b.at
                    ),
                });
            }
        }
    }
}
