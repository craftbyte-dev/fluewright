//! Pipe schedules as CSV for a spreadsheet and JSON for other programs.

use std::fmt::Write;

use serde::Serialize;

use crate::mixture::{Mixture, MixtureError, MixturePipe};
use crate::rank::{Mutations, PipeSpec, RankError, Tuning};
use crate::spec::{Division, Organ, Stop, Voice};

/// How a schedule is written out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum Format {
    /// Aligned columns for reading and printing
    #[default]
    Text,
    /// One line a pipe, for a spreadsheet
    Csv,
    /// A document with the stop and every pipe
    Json,
}

/// One pipe as it is exported.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub key: String,
    pub midi: i32,
    pub hz: f64,
    pub length_mm: f64,
    pub diameter_mm: f64,
    pub mouth_mm: f64,
    pub cut_up_mm: f64,
    pub flue_mm: f64,
    pub ising: f64,
    /// Litres a minute while the pipe speaks.
    pub flow_lpm: f64,
    pub half_tones: f64,
    /// The mixture row, counted from 1; absent for a single rank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footage: Option<String>,
}

/// Rounds to `places` decimals so that exported numbers carry the
/// precision they are good to and no floating point dust.
fn round(value: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    (value * scale).round() / scale + 0.0
}

impl Row {
    fn of(p: &PipeSpec) -> Row {
        Row {
            key: p.key.to_string(),
            midi: p.key.midi(),
            hz: round(p.hz, 3),
            length_mm: round(p.length, 1),
            diameter_mm: round(p.diameter, 1),
            mouth_mm: round(p.mouth_width, 1),
            cut_up_mm: round(p.cut_up, 1),
            flue_mm: round(p.flue, 2),
            ising: round(p.ising, 2),
            flow_lpm: round(p.flow, 1),
            half_tones: round(p.half_tones, 2),
            row: None,
            footage: None,
        }
    }

    fn of_mixture(p: &MixturePipe) -> Row {
        Row {
            row: Some(p.row + 1),
            footage: Some(p.footage.to_string()),
            ..Row::of(&p.pipe)
        }
    }
}

/// The tuning a schedule was worked out for.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TuningInfo {
    pub temperament: String,
    pub a4: f64,
    pub celsius: f64,
    pub mutations: &'static str,
}

impl TuningInfo {
    fn of(t: &Tuning) -> TuningInfo {
        TuningInfo {
            temperament: t.temperament.name().to_string(),
            a4: t.a4,
            celsius: t.celsius,
            mutations: match t.mutations {
                Mutations::Pure => "pure",
                Mutations::Tempered => "tempered",
            },
        }
    }
}

/// A whole schedule as one JSON document.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Schedule {
    pub organ: String,
    pub division: String,
    pub stop: String,
    /// The footage of a rank, or the rank count of a mixture.
    pub size: String,
    pub construction: String,
    pub scale: String,
    pub compass: String,
    pub wind_mm: f64,
    pub tuning: TuningInfo,
    pub pipes: Vec<Row>,
}

impl Schedule {
    /// The schedule of a rank stop.
    pub fn rank(organ: &Organ, division: &Division, stop: &Stop) -> Result<Schedule, RankError> {
        let pipes = organ.pipes(division, stop)?;
        Ok(Schedule {
            organ: organ.name.clone(),
            division: division.name.clone(),
            stop: stop.name.clone(),
            size: stop.rank.footage.to_string(),
            construction: stop.rank.construction.to_string(),
            scale: stop.rank.scale.to_string(),
            compass: organ.extent(division, stop).to_string(),
            wind_mm: round(division.wind.mm_water(), 1),
            tuning: TuningInfo::of(&organ.tuning),
            pipes: pipes.iter().map(Row::of).collect(),
        })
    }

    /// The schedule of a mixture.
    pub fn mixture(
        organ: &Organ,
        division: &Division,
        mixture: &Mixture,
    ) -> Result<Schedule, MixtureError> {
        let pipes = mixture.pipes(&division.compass, &organ.tuning, division.wind)?;
        Ok(Schedule {
            organ: organ.name.clone(),
            division: division.name.clone(),
            stop: mixture.name.clone(),
            size: mixture.ranks_label(),
            construction: "open".to_string(),
            scale: mixture.scale.to_string(),
            compass: division.compass.to_string(),
            wind_mm: round(division.wind.mm_water(), 1),
            tuning: TuningInfo::of(&organ.tuning),
            pipes: pipes.iter().map(Row::of_mixture).collect(),
        })
    }

    /// The schedule of either kind of stop.
    pub fn of(organ: &Organ, division: &Division, voice: Voice<'_>) -> Result<Schedule, String> {
        match voice {
            Voice::Rank(s) => Schedule::rank(organ, division, s).map_err(|e| e.to_string()),
            Voice::Mixture(m) => Schedule::mixture(organ, division, m).map_err(|e| e.to_string()),
        }
    }

    pub fn to_json(&self) -> String {
        pretty(self)
    }

    /// One header line and one line a pipe. Mixtures get the row and
    /// footage columns as well.
    pub fn to_csv(&self) -> String {
        let mixture = self.pipes.iter().any(|r| r.row.is_some());
        let mut out =
            String::from("key,midi,hz,length_mm,diameter_mm,mouth_mm,cut_up_mm,flue_mm,ising,flow_lpm,half_tones");
        if mixture {
            out.push_str(",row,footage");
        }
        out.push('\n');
        for r in &self.pipes {
            write!(
                out,
                "{},{},{:.3},{:.1},{:.1},{:.1},{:.1},{:.2},{:.2},{:.1},{:.2}",
                csv_field(&r.key),
                r.midi,
                r.hz,
                r.length_mm,
                r.diameter_mm,
                r.mouth_mm,
                r.cut_up_mm,
                r.flue_mm,
                r.ising,
                r.flow_lpm,
                r.half_tones
            )
            .unwrap();
            if let (Some(row), Some(footage)) = (r.row, &r.footage) {
                write!(out, ",{row},{}", csv_field(footage)).unwrap();
            }
            out.push('\n');
        }
        out
    }
}

/// A CSV field, quoted when it holds a comma, a quote or a line break.
pub fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

fn pretty(value: &impl Serialize) -> String {
    let mut text = serde_json::to_string_pretty(value).expect("plain data always serialises");
    text.push('\n');
    text
}

/// One line of the stop list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StopLine {
    pub division: String,
    pub name: String,
    /// The footage, or the rank count of a mixture.
    pub size: String,
    /// `rank`, `mixture` or `borrowed`.
    pub kind: &'static str,
    pub construction: String,
    /// Empty for a borrowed stop, which has no scale of its own.
    pub scale: String,
    /// The pipes the stop has of its own.
    pub pipes: usize,
    pub compass: String,
    /// Where a borrowed stop takes its pipes from, as `Division, Stop`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// The whole stop list as data.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StopList {
    pub organ: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builder: Option<String>,
    pub tuning: TuningInfo,
    pub stops: Vec<StopLine>,
    pub pipes: usize,
}

impl StopList {
    pub fn of(organ: &Organ) -> StopList {
        let mut stops = Vec::new();
        for d in &organ.divisions {
            for voice in d.voices() {
                stops.push(match voice {
                    Voice::Rank(s) => {
                        let source = organ.source(s);
                        StopLine {
                            division: d.name.clone(),
                            name: s.name.clone(),
                            size: s.rank.footage.to_string(),
                            kind: if source.is_some() { "borrowed" } else { "rank" },
                            construction: source
                                .map_or(s.rank.construction, |(_, x)| x.rank.construction)
                                .to_string(),
                            scale: if source.is_some() {
                                String::new()
                            } else {
                                s.rank.scale.to_string()
                            },
                            pipes: organ.pipe_count(d, s),
                            compass: organ.extent(d, s).to_string(),
                            from: source.map(|(fd, fs)| format!("{}, {}", fd.name, fs.name)),
                        }
                    }
                    Voice::Mixture(m) => StopLine {
                        division: d.name.clone(),
                        name: m.name.clone(),
                        size: m.ranks_label(),
                        kind: "mixture",
                        construction: "open".to_string(),
                        scale: m.scale.to_string(),
                        pipes: m.pipe_count(&d.compass),
                        compass: d.compass.to_string(),
                        from: None,
                    },
                });
            }
        }
        let pipes = stops.iter().map(|s| s.pipes).sum();
        StopList {
            organ: organ.name.clone(),
            builder: organ.builder.clone(),
            tuning: TuningInfo::of(&organ.tuning),
            stops,
            pipes,
        }
    }

    pub fn to_json(&self) -> String {
        pretty(self)
    }

    /// One header line and a line a stop.
    pub fn to_csv(&self) -> String {
        let mut out =
            String::from("division,stop,size,kind,construction,scale,pipes,compass,from\n");
        for s in &self.stops {
            let fields = [
                csv_field(&s.division),
                csv_field(&s.name),
                csv_field(&s.size),
                s.kind.to_string(),
                s.construction.clone(),
                csv_field(&s.scale),
                s.pipes.to_string(),
                csv_field(&s.compass),
                csv_field(s.from.as_deref().unwrap_or("")),
            ];
            out.push_str(&fields.join(","));
            out.push('\n');
        }
        out
    }
}
