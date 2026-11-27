//! Rule implementing Conway's Game of Life https://en.wikipedia.org/wiki/Conway%27s_Game_of_Life

use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use rand::{Rng, RngExt};
use ratatui::style::{Color, Style};

/// State of a Game of Life cell.
///
/// Symbols: `#` alive, `.` dead. `Dead` is the default ("empty") state.
#[derive(Clone, PartialEq, Default, Debug)]
pub enum LifeCell {
    /// Dead cell; also used for cells outside the grid.
    #[default]
    Dead,
    /// Living cell.
    Alive,
}

impl Cell for LifeCell {
    const STATES: &'static [Self] = &[LifeCell::Dead, LifeCell::Alive];

    fn to_char(&self) -> char {
        match self {
            LifeCell::Dead => '.',
            LifeCell::Alive => '#',
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(LifeCell::Dead),
            '#' => Some(LifeCell::Alive),
            _ => None,
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        // Alive with probability 30%: dense enough for activity,
        // sparse enough not to die out of overcrowding at once.
        match rng.random_bool(0.3) {
            true => LifeCell::Alive,
            false => LifeCell::Dead,
        }
    }

    fn style(&self) -> Style {
        match self {
            LifeCell::Dead => Style::new().fg(Color::Black).bg(Color::Black),
            LifeCell::Alive => Style::new().fg(Color::White).bg(Color::White),
        }
    }
}

/// Conway's Game of Life (B3/S23) on the Moore neighbourhood.
///
/// A dead cell with exactly 3 alive neighbours becomes alive, an alive cell
/// with 2 or 3 alive neighbours stays alive, every other cell is dead in the
/// next generation. Neighbour order does not matter, only the alive count.
pub struct GameOfLife {}

impl Rule<LifeCell> for GameOfLife {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        match (
            neighbours.iter().filter(|n| **n == LifeCell::Alive).count(),
            cell,
        ) {
            (3, _) | (2, LifeCell::Alive) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    /// Eight Moore neighbours, the first `alive` of which are alive.
    fn neighbours(alive: usize) -> Vec<LifeCell> {
        (0..8)
            .map(|i| {
                if i < alive {
                    LifeCell::Alive
                } else {
                    LifeCell::Dead
                }
            })
            .collect()
    }

    fn next(cell: LifeCell, alive: usize) -> LifeCell {
        GameOfLife {}.next_state(&cell, &neighbours(alive))
    }

    #[test]
    fn uses_moore_neighbourhood() {
        assert_eq!(GameOfLife {}.neighbourhood(), Neighbourhood::Moore);
    }

    #[test]
    fn dead_cell_is_born_only_with_three_neighbours() {
        for alive in 0..=8 {
            let expected = if alive == 3 {
                LifeCell::Alive
            } else {
                LifeCell::Dead
            };
            assert_eq!(next(LifeCell::Dead, alive), expected, "{alive} neighbours");
        }
    }

    #[test]
    fn alive_cell_survives_only_with_two_or_three_neighbours() {
        for alive in 0..=8 {
            let expected = if alive == 2 || alive == 3 {
                LifeCell::Alive
            } else {
                LifeCell::Dead
            };
            assert_eq!(next(LifeCell::Alive, alive), expected, "{alive} neighbours");
        }
    }

    #[test]
    fn neighbour_order_does_not_matter() {
        let mut n = neighbours(3);
        n.reverse();
        assert_eq!(
            GameOfLife {}.next_state(&LifeCell::Dead, &n),
            LifeCell::Alive
        );
    }

    #[test]
    fn dead_is_black_alive_is_white() {
        assert_eq!(LifeCell::Dead.style().bg, Some(Color::Black));
        assert_eq!(LifeCell::Alive.style().bg, Some(Color::White));
    }

    #[test]
    fn default_is_dead() {
        assert_eq!(LifeCell::default(), LifeCell::Dead);
    }

    #[test]
    fn chars_round_trip() {
        for cell in LifeCell::STATES {
            assert_eq!(LifeCell::from_char(cell.to_char()).as_ref(), Some(cell));
        }
        let symbols: String = LifeCell::STATES.iter().map(Cell::to_char).collect();
        assert_eq!(symbols, ".#");
    }

    #[test]
    fn unknown_char_is_rejected() {
        assert_eq!(LifeCell::from_char('x'), None);
        assert_eq!(LifeCell::from_char('o'), None);
    }

    /// Fraction of `n` seeded random cells for which `pred` holds.
    fn random_fraction(n: usize, pred: impl Fn(&LifeCell) -> bool) -> f64 {
        let mut rng = StdRng::seed_from_u64(42);
        let hits = (0..n).filter(|_| pred(&LifeCell::random(&mut rng))).count();
        hits as f64 / n as f64
    }

    #[test]
    fn random_is_alive_about_30_percent() {
        let alive = random_fraction(10_000, |c| *c == LifeCell::Alive);
        assert!((0.27..=0.33).contains(&alive), "{alive}");
    }
}
