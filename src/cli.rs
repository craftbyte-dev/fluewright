//! The command line.

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::report;
use crate::spec::{Division, Organ};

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
    },
    /// List the temperaments known by name, with their deviations
    Temperaments,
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
        } => {
            let organ = Organ::load(&spec)?;
            let d = find_division(&organ, &division)?;
            if let Some(s) = d.stop(&stop) {
                write!(out, "{}", report::rank_schedule(d, s, &organ.tuning)?)?;
            } else if let Some(m) = d
                .mixtures
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(&stop))
            {
                write!(out, "{}", report::mixture_schedule(d, m, &organ.tuning)?)?;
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
            }
        }
        Command::Temperaments => write!(out, "{}", report::temperaments())?,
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
