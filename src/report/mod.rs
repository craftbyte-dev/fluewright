//! Plain text reports: the stop list, the pipe schedules a workshop
//! works from, the tuning card, the wind and the metal.

use std::fmt::{self, Write};

mod metal;
mod schedule;
mod stoplist;
mod tuning;
mod wind;

pub use metal::metal;
pub use schedule::{mixture_schedule, rank_schedule};
pub use stoplist::{scale_label, stoplist, tuning_line};
pub use tuning::{drift, temperaments, tuning_card};
pub use wind::{wind, Chord, BLOWER_MARGIN};

/// A report being written. Writing into a `String` cannot fail, so the
/// `fmt::Result` every `write!` returns is dropped here, once, rather
/// than unwrapped on every line.
#[derive(Debug, Default)]
pub(crate) struct Out(String);

impl Out {
    /// Writes a line.
    pub(crate) fn line(&mut self, args: fmt::Arguments<'_>) {
        self.text(args);
        self.0.push('\n');
    }

    /// Writes without ending the line.
    pub(crate) fn text(&mut self, args: fmt::Arguments<'_>) {
        let _ = self.0.write_fmt(args);
    }

    /// Writes an empty line.
    pub(crate) fn blank(&mut self) {
        self.0.push('\n');
    }

    pub(crate) fn finish(self) -> String {
        self.0
    }
}
