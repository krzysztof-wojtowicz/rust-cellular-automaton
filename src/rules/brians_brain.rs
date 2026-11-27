//! Rule implementing Brian's Brain https://en.wikipedia.org/wiki/Brian%27s_Brain

use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use rand::{Rng, RngExt};
use ratatui::style::{Color, Style};

/// State of a Brian's Brain cell.
///
/// Symbols: `#` on, `.` off, `o` dying. `Off` is the default ("empty") state.
#[derive(Clone, PartialEq, Default, Debug)]
pub enum BrainCell {
    /// Inactive cell; also used for cells outside the grid.
    #[default]
    Off,
    /// Firing cell; the only state counted as an "on" neighbour.
    On,
    /// Cell that fired in the previous generation; turns off next.
    Dying,
}

impl Cell for BrainCell {
    const STATES: &'static [Self] = &[BrainCell::Off, BrainCell::On, BrainCell::Dying];

    fn to_char(&self) -> char {
        match self {
            BrainCell::Off => '.',
            BrainCell::On => '#',
            BrainCell::Dying => 'o',
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(BrainCell::Off),
            '#' => Some(BrainCell::On),
            'o' => Some(BrainCell::Dying),
            _ => None,
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        // 70% off, 20% on, 10% dying.
        match rng.random_range(0..10) {
            0..=6 => BrainCell::Off,
            7..=8 => BrainCell::On,
            _ => BrainCell::Dying,
        }
    }

    fn style(&self) -> Style {
        match self {
            BrainCell::Off => Style::new().fg(Color::Black).bg(Color::Black),
            BrainCell::On => Style::new().fg(Color::White).bg(Color::White),
            BrainCell::Dying => Style::new().fg(Color::Blue).bg(Color::Blue),
        }
    }
}

/// Brian's Brain on the Moore neighbourhood.
///
/// An `Off` cell with exactly 2 `On` neighbours turns `On`, an `On` cell
/// becomes `Dying`, a `Dying` cell turns `Off`. `Dying` neighbours are not
/// counted as on. Neighbour order does not matter, only the `On` count.
pub struct BriansBrain {}

impl Rule<BrainCell> for BriansBrain {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &BrainCell, neighbours: &[BrainCell]) -> BrainCell {
        match cell {
            BrainCell::On => BrainCell::Dying,
            BrainCell::Dying => BrainCell::Off,
            BrainCell::Off => {
                if neighbours.iter().filter(|n| **n == BrainCell::On).count() == 2 {
                    BrainCell::On
                } else {
                    BrainCell::Off
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BrainCell::*;

    /// Next state of `cell` whose Moore neighbours are `on` cells `On`,
    /// then `dying` cells `Dying`, the rest `Off`.
    fn next(cell: BrainCell, on: usize, dying: usize) -> BrainCell {
        let neighbours: Vec<BrainCell> = (0..8)
            .map(|i| match i {
                i if i < on => On,
                i if i < on + dying => Dying,
                _ => Off,
            })
            .collect();
        BriansBrain {}.next_state(&cell, &neighbours)
    }

    #[test]
    fn transitions() {
        for on in 0..=8 {
            let expected = if on == 2 { On } else { Off };
            assert_eq!(next(Off, on, 0), expected, "{on} on neighbours");
            assert_eq!(next(On, on, 0), Dying);
            assert_eq!(next(Dying, on, 0), Off);
        }
        // Dying neighbours are not counted as on.
        assert_eq!(next(Off, 1, 1), Off);
        assert_eq!(next(Off, 2, 3), On);
    }

    #[test]
    fn symbols_round_trip() {
        assert_eq!(BrainCell::default(), Off);
        let symbols: String = BrainCell::STATES.iter().map(Cell::to_char).collect();
        assert_eq!(symbols, ".#o");
        for cell in BrainCell::STATES {
            assert_eq!(BrainCell::from_char(cell.to_char()).as_ref(), Some(cell));
        }
    }
}
