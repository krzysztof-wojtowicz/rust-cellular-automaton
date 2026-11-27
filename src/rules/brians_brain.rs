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
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    /// Eight Moore neighbours: `on` cells `On`, then `dying` cells `Dying`, rest `Off`.
    fn neighbours(on: usize, dying: usize) -> Vec<BrainCell> {
        (0..8)
            .map(|i| match i {
                i if i < on => BrainCell::On,
                i if i < on + dying => BrainCell::Dying,
                _ => BrainCell::Off,
            })
            .collect()
    }

    fn next(cell: BrainCell, on: usize, dying: usize) -> BrainCell {
        BriansBrain {}.next_state(&cell, &neighbours(on, dying))
    }

    #[test]
    fn uses_moore_neighbourhood() {
        assert_eq!(BriansBrain {}.neighbourhood(), Neighbourhood::Moore);
    }

    #[test]
    fn off_cell_turns_on_only_with_two_on_neighbours() {
        for on in 0..=8 {
            let expected = if on == 2 {
                BrainCell::On
            } else {
                BrainCell::Off
            };
            assert_eq!(next(BrainCell::Off, on, 0), expected, "{on} on neighbours");
        }
    }

    #[test]
    fn dying_neighbours_are_not_counted_as_on() {
        assert_eq!(next(BrainCell::Off, 0, 2), BrainCell::Off);
        assert_eq!(next(BrainCell::Off, 1, 1), BrainCell::Off);
        assert_eq!(next(BrainCell::Off, 2, 3), BrainCell::On);
    }

    #[test]
    fn on_cell_always_becomes_dying() {
        for on in 0..=8 {
            assert_eq!(
                next(BrainCell::On, on, 0),
                BrainCell::Dying,
                "{on} on neighbours"
            );
        }
    }

    #[test]
    fn dying_cell_always_turns_off() {
        for on in 0..=8 {
            assert_eq!(
                next(BrainCell::Dying, on, 0),
                BrainCell::Off,
                "{on} on neighbours"
            );
        }
    }

    #[test]
    fn neighbour_order_does_not_matter() {
        let mut n = neighbours(2, 1);
        n.reverse();
        assert_eq!(
            BriansBrain {}.next_state(&BrainCell::Off, &n),
            BrainCell::On
        );
    }

    #[test]
    fn off_is_black_on_is_white_dying_is_blue() {
        assert_eq!(BrainCell::Off.style().bg, Some(Color::Black));
        assert_eq!(BrainCell::On.style().bg, Some(Color::White));
        assert_eq!(BrainCell::Dying.style().bg, Some(Color::Blue));
    }

    #[test]
    fn default_is_off() {
        assert_eq!(BrainCell::default(), BrainCell::Off);
    }

    #[test]
    fn chars_round_trip() {
        for cell in BrainCell::STATES {
            assert_eq!(BrainCell::from_char(cell.to_char()).as_ref(), Some(cell));
        }
        let symbols: String = BrainCell::STATES.iter().map(Cell::to_char).collect();
        assert_eq!(symbols, ".#o");
    }

    #[test]
    fn unknown_char_is_rejected() {
        assert_eq!(BrainCell::from_char('x'), None);
        assert_eq!(BrainCell::from_char('O'), None);
    }

    /// Fraction of `n` seeded random cells for which `pred` holds.
    fn random_fraction(n: usize, pred: impl Fn(&BrainCell) -> bool) -> f64 {
        let mut rng = StdRng::seed_from_u64(42);
        let hits = (0..n)
            .filter(|_| pred(&BrainCell::random(&mut rng)))
            .count();
        hits as f64 / n as f64
    }

    #[test]
    fn random_follows_70_20_10_split() {
        let off = random_fraction(10_000, |c| *c == BrainCell::Off);
        let on = random_fraction(10_000, |c| *c == BrainCell::On);
        let dying = random_fraction(10_000, |c| *c == BrainCell::Dying);
        assert!((0.67..=0.73).contains(&off), "off {off}");
        assert!((0.17..=0.23).contains(&on), "on {on}");
        assert!((0.08..=0.12).contains(&dying), "dying {dying}");
    }
}
