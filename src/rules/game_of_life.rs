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
    use crate::grid::{EdgeMode, Grid};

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

    #[test]
    fn born_with_three_survives_with_two_or_three() {
        for n in 0..=8 {
            let born = GameOfLife {}.next_state(&LifeCell::Dead, &neighbours(n));
            let survives = GameOfLife {}.next_state(&LifeCell::Alive, &neighbours(n));
            assert_eq!(born == LifeCell::Alive, n == 3, "dead, {n} neighbours");
            assert_eq!(
                survives == LifeCell::Alive,
                n == 2 || n == 3,
                "alive, {n} neighbours"
            );
        }
    }

    #[test]
    fn blinker_oscillates() {
        let blinker: Grid<LifeCell> =
            Grid::from_text(".....\n..#..\n..#..\n..#..\n.....", EdgeMode::Dead).unwrap();
        let next = blinker.step(&GameOfLife {});
        assert_eq!(next.to_string(), ".....\n.....\n.###.\n.....\n.....\n");
        assert_eq!(next.step(&GameOfLife {}), blinker);
    }

    #[test]
    fn symbols_round_trip() {
        assert_eq!(LifeCell::default(), LifeCell::Dead);
        let symbols: String = LifeCell::STATES.iter().map(Cell::to_char).collect();
        assert_eq!(symbols, ".#");
        for cell in LifeCell::STATES {
            assert_eq!(LifeCell::from_char(cell.to_char()).as_ref(), Some(cell));
        }
    }
}
