//! Shared helpers for unit tests (compiled only with `cargo test`).

use crate::cell::Cell;
use crate::grid::{EdgeMode, Grid};
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use rand::{Rng, RngExt};
use ratatui::style::Style;

/// Simple two-state cell: `.` off, `#` on.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Bit {
    #[default]
    Off,
    On,
}

impl Cell for Bit {
    const STATES: &'static [Self] = &[Bit::Off, Bit::On];

    fn to_char(&self) -> char {
        match self {
            Bit::Off => '.',
            Bit::On => '#',
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(Bit::Off),
            '#' => Some(Bit::On),
            _ => None,
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        match rng.random_bool(0.3) {
            true => Bit::On,
            false => Bit::Off,
        }
    }

    fn style(&self) -> Style {
        Style::new()
    }
}

/// Turns on if any Moore neighbour is on.
pub struct AnyNeighbourOn;

impl Rule<Bit> for AnyNeighbourOn {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, _cell: &Bit, neighbours: &[Bit]) -> Bit {
        if neighbours.contains(&Bit::On) {
            Bit::On
        } else {
            Bit::Off
        }
    }
}

/// Copies the state of the upper neighbour (VonNeumann index 0).
pub struct CopyFromAbove;

impl Rule<Bit> for CopyFromAbove {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, _cell: &Bit, neighbours: &[Bit]) -> Bit {
        neighbours.first().cloned().unwrap_or_default()
    }
}

/// Copies the state of the left neighbour (VonNeumann index 3).
pub struct CopyFromLeft;

impl Rule<Bit> for CopyFromLeft {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, _cell: &Bit, neighbours: &[Bit]) -> Bit {
        neighbours.get(3).cloned().unwrap_or_default()
    }
}

/// Builds a grid of `Bit`s from lines of `.` and `#`, e.g. `grid("#..\n..#", EdgeMode::Dead)`.
pub fn grid(text: &str, edge: EdgeMode) -> Grid<Bit> {
    Grid::from_text(text, edge).unwrap()
}
