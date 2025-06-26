//! The command line.

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::check;
use crate::export::{Format, Schedule};
use crate::pitch::Note;
use crate::rank::Tuning;
use crate::report;
use crate::spec::{Division, Organ};
use crate::temperament::Temperament;

/// The command ran.
pub const OK: i32 = 0;
/// The command could not do what was asked: a bad specification, a stop
/// that is not there, a rank that cannot be made.
pub const FAILED: i32 = 1;
/// The command line itself was wrong.
pub const USAGE: i32 = 2;

#[derive(Parser)]
#[command(
    name = "fluewright",
    version,
    about = "Scaling, tuning and pipe schedules for organ flue work"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List the stops of an organ with their pipe counts
    Stoplist {
        /// The organ specification, a TOML file
        spec: PathBuf,
    },
    /// Print the pipe schedule of one stop
    Schedule {
        spec: PathBuf,
        /// The division, such as Great or Pedal
        division: String,
        /// The stop, as named in the specification
        stop: String,
        #[arg(long, short, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// List the temperaments known by name, with their deviations
    Temperaments,
    /// Warn about pipes that will not speak well or cannot be made
    Check { spec: PathBuf },
    /// Estimate the sheet and weight of pipe metal for every stop
    Metal { spec: PathBuf },
    /// Show how far the flues go out of tune as the building warms
    Drift {
        spec: PathBuf,
        /// The coldest temperature to show, in degrees
        #[arg(long, allow_negative_numbers = true)]
        low: Option<f64>,
        /// The warmest temperature to show
        #[arg(long, allow_negative_numbers = true)]
        high: Option<f64>,
        /// Degrees between lines
        #[arg(long, default_value_t = 2.0)]
        step: f64,
    },
    /// Work out the wind each stop uses and size the blower
    Wind {
        spec: PathBuf,
        /// Notes held on each manual
        #[arg(long, default_value_t = 10)]
        notes: usize,
        /// Notes held in the pedal
        #[arg(long, default_value_t = 2)]
        pedal_notes: usize,
    },
    /// Print a tuning card: the bearing, its beats and the check thirds
    Tune {
        /// Take the temperament and pitch from this specification
        #[arg(long)]
        spec: Option<PathBuf>,
        /// A temperament by name, overriding the specification
        #[arg(long, short)]
        temperament: Option<String>,
        /// The pitch of a' in hertz, overriding the specification
        #[arg(long, short)]
        pitch: Option<f64>,
        /// The bottom note of the bearing octave
        #[arg(long, default_value = "f")]
        from: String,
    },
}

/// Something the command could not do.
struct Failure(String);

impl<E: std::fmt::Display> From<E> for Failure {
    fn from(e: E) -> Failure {
        Failure(e.to_string())
    }
}

/// Runs the command line `args` (the program name first) and returns the
/// exit status.
pub fn run<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(e) => {
            let code = e.exit_code();
            let text = e.render().to_string();
            if code == 0 {
                let _ = write!(out, "{text}");
                return OK;
            }
            let _ = write!(err, "{text}");
            return USAGE;
        }
    };
    match execute(cli.command, out) {
        Ok(()) => OK,
        Err(Failure(message)) => {
            let _ = writeln!(err, "fluewright: {message}");
            FAILED
        }
    }
}

fn execute(command: Command, out: &mut dyn Write) -> Result<(), Failure> {
    match command {
        Command::Stoplist { spec } => {
            let organ = Organ::load(&spec)?;
            write!(out, "{}", report::stoplist(&organ))?;
        }
        Command::Schedule {
            spec,
            division,
            stop,
            format,
        } => {
            let organ = Organ::load(&spec)?;
            let d = find_division(&organ, &division)?;
            let text = if let Some(s) = d.stop(&stop) {
                match format {
                    Format::Text => report::rank_schedule(&organ, d, s)?,
                    Format::Csv => Schedule::rank(&organ, d, s)?.to_csv(),
                    Format::Json => Schedule::rank(&organ, d, s)?.to_json(),
                }
            } else if let Some(m) = d
                .mixtures
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(&stop))
            {
                match format {
                    Format::Text => report::mixture_schedule(d, m, &organ.tuning)?,
                    Format::Csv => Schedule::mixture(&organ, d, m)?.to_csv(),
                    Format::Json => Schedule::mixture(&organ, d, m)?.to_json(),
                }
            } else {
                let names: Vec<&str> = d
                    .stops
                    .iter()
                    .map(|s| s.name.as_str())
                    .chain(d.mixtures.iter().map(|m| m.name.as_str()))
                    .collect();
                return Err(Failure(format!(
                    "the {} has no stop called {stop:?}; it has {}",
                    d.name,
                    names.join(", ")
                )));
            };
            write!(out, "{text}")?;
        }
        Command::Temperaments => write!(out, "{}", report::temperaments())?,
        Command::Drift {
            spec,
            low,
            high,
            step,
        } => {
            let organ = Organ::load(&spec)?;
            let t = organ.tuning.celsius;
            let (low, high) = (low.unwrap_or(t - 8.0), high.unwrap_or(t + 10.0));
            if !(-20.0..=45.0).contains(&low) || !(-20.0..=45.0).contains(&high) {
                return Err(Failure(
                    "temperatures must be within -20 to 45 degrees".into(),
                ));
            }
            if high < low {
                return Err(Failure(format!("{high} degrees is colder than {low}")));
            }
            if !(step > 0.0 && step <= 20.0) {
                return Err(Failure(format!(
                    "a step of {step} degrees is not between 0 and 20"
                )));
            }
            write!(
                out,
                "{}",
                report::drift(&organ.name, &organ.tuning, low, high, step)
            )?;
        }
        Command::Metal { spec } => {
            let organ = Organ::load(&spec)?;
            write!(out, "{}", report::metal(&organ)?)?;
        }
        Command::Check { spec } => {
            let organ = Organ::load(&spec)?;
            let warnings = check::check(&organ);
            for w in &warnings {
                writeln!(out, "{w}")?;
            }
            match warnings.len() {
                0 => writeln!(out, "no warnings")?,
                1 => return Err(Failure("1 warning".into())),
                n => return Err(Failure(format!("{n} warnings"))),
            }
        }
        Command::Wind {
            spec,
            notes,
            pedal_notes,
        } => {
            let organ = Organ::load(&spec)?;
            let chord = report::Chord {
                manual: notes,
                pedal: pedal_notes,
            };
            write!(out, "{}", report::wind(&organ, chord)?)?;
        }
        Command::Tune {
            spec,
            temperament,
            pitch,
            from,
        } => {
            let mut tuning = match spec {
                Some(path) => Organ::load(&path)?.tuning,
                None => Tuning::default(),
            };
            if let Some(name) = temperament {
                tuning.temperament = Temperament::named(&name)
                    .ok_or_else(|| Failure(format!("no temperament is called {name:?}")))?;
            }
            if let Some(a4) = pitch {
                if !(380.0..=480.0).contains(&a4) {
                    return Err(Failure(format!("a' = {a4} is outside 380 to 480 hertz")));
                }
                tuning.a4 = a4;
            }
            let low: Note = from.parse()?;
            if low.transpose(19).is_none() {
                return Err(Failure(format!("a bearing cannot start as high as {low}")));
            }
            write!(
                out,
                "{}",
                report::tuning_card(&tuning.temperament, tuning.a4, low)
            )?;
        }
    }
    Ok(())
}

fn find_division<'a>(organ: &'a Organ, name: &str) -> Result<&'a Division, Failure> {
    organ.division(name).ok_or_else(|| {
        let names: Vec<&str> = organ.divisions.iter().map(|d| d.name.as_str()).collect();
        Failure(format!(
            "the organ has no division called {name:?}; it has {}",
            names.join(", ")
        ))
    })
}
