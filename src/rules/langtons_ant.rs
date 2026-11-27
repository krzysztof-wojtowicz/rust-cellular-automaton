//! Rule implementing Langton's Ant https://en.wikipedia.org/wiki/Langton%27s_ant

use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use rand::{Rng, RngExt};
use ratatui::style::{Color, Style};

/// State of a Langton's Ant cell: its colour and, optionally, an ant facing
/// one of four directions.
///
/// Symbols: `.` white, `#` black, `^ > v <` ant on a white cell facing
/// up/right/down/left, `U R D L` ant on a black cell facing up/right/down/left.
/// `White` is the default ("empty") state.
#[derive(Clone, PartialEq, Default, Debug)]
pub enum AntCell {
    /// White cell without an ant; also used for cells outside the grid.
    #[default]
    White,
    /// Black cell without an ant.
    Black,
    /// White cell with an ant facing up.
    WhiteAntUp,
    /// White cell with an ant facing right.
    WhiteAntRight,
    /// White cell with an ant facing down.
    WhiteAntDown,
    /// White cell with an ant facing left.
    WhiteAntLeft,
    /// Black cell with an ant facing up.
    BlackAntUp,
    /// Black cell with an ant facing right.
    BlackAntRight,
    /// Black cell with an ant facing down.
    BlackAntDown,
    /// Black cell with an ant facing left.
    BlackAntLeft,
}

impl Cell for AntCell {
    const STATES: &'static [Self] = &[
        AntCell::White,
        AntCell::Black,
        AntCell::WhiteAntUp,
        AntCell::WhiteAntRight,
        AntCell::WhiteAntDown,
        AntCell::WhiteAntLeft,
        AntCell::BlackAntUp,
        AntCell::BlackAntRight,
        AntCell::BlackAntDown,
        AntCell::BlackAntLeft,
    ];

    fn to_char(&self) -> char {
        match self {
            AntCell::White => '.',
            AntCell::Black => '#',
            AntCell::WhiteAntUp => '^',
            AntCell::WhiteAntRight => '>',
            AntCell::WhiteAntDown => 'v',
            AntCell::WhiteAntLeft => '<',
            AntCell::BlackAntUp => 'U',
            AntCell::BlackAntRight => 'R',
            AntCell::BlackAntDown => 'D',
            AntCell::BlackAntLeft => 'L',
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(AntCell::White),
            '#' => Some(AntCell::Black),
            '^' => Some(AntCell::WhiteAntUp),
            '>' => Some(AntCell::WhiteAntRight),
            'v' => Some(AntCell::WhiteAntDown),
            '<' => Some(AntCell::WhiteAntLeft),
            'U' => Some(AntCell::BlackAntUp),
            'R' => Some(AntCell::BlackAntRight),
            'D' => Some(AntCell::BlackAntDown),
            'L' => Some(AntCell::BlackAntLeft),
            _ => None,
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        // White background; on 1% of cells an ant facing a random direction.
        // Ants start only on white cells, like in the classic setup.
        if rng.random_bool(0.01) {
            [
                AntCell::WhiteAntUp,
                AntCell::WhiteAntRight,
                AntCell::WhiteAntDown,
                AntCell::WhiteAntLeft,
            ][rng.random_range(0..4)]
            .clone()
        } else {
            AntCell::White
        }
    }

    fn style(&self) -> Style {
        // Background shows the cell colour; an ant is drawn on top of it.
        match self {
            AntCell::White => Style::new().fg(Color::White).bg(Color::White),
            AntCell::WhiteAntUp
            | AntCell::WhiteAntRight
            | AntCell::WhiteAntDown
            | AntCell::WhiteAntLeft => Style::new().fg(Color::Red).bg(Color::White),
            AntCell::Black => Style::new().fg(Color::Black).bg(Color::Black),
            AntCell::BlackAntUp
            | AntCell::BlackAntRight
            | AntCell::BlackAntDown
            | AntCell::BlackAntLeft => Style::new().fg(Color::Red).bg(Color::Black),
        }
    }
}

/// Langton's Ant on the von Neumann neighbourhood.
///
/// An ant turns right on a white cell and left on a black one, flips the
/// colour of its cell and steps forward. Cells update independently: the cell
/// an ant stands on only flips its colour, and the neighbouring cell the ant
/// moves onto takes the ant over (also when its own ant is leaving it in the
/// same step). An ant leaving the grid in `Dead` edge mode disappears.
pub struct LangtonsAnt {}

impl Rule<AntCell> for LangtonsAnt {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, cell: &AntCell, neighbours: &[AntCell]) -> AntCell {
        // Grouped by the cell's colour in the next generation: unchanged
        // without an ant, flipped if its ant leaves. An arriving ant keeps
        // that colour and faces the way it moved.
        match cell {
            AntCell::White
            | AntCell::BlackAntUp
            | AntCell::BlackAntRight
            | AntCell::BlackAntDown
            | AntCell::BlackAntLeft => {
                arriving_ant(neighbours).map_or(AntCell::White, |(on_white, _)| on_white)
            }
            AntCell::Black
            | AntCell::WhiteAntUp
            | AntCell::WhiteAntRight
            | AntCell::WhiteAntDown
            | AntCell::WhiteAntLeft => {
                arriving_ant(neighbours).map_or(AntCell::Black, |(_, on_black)| on_black)
            }
        }
    }
}

/// Ant that moves onto the cell this step, given its von Neumann neighbours
/// (up, right, down, left).
///
/// Returns the new state as `(if the cell is white, if the cell is black)`,
/// or `None` if no neighbouring ant moves here. An ant on a white cell turns
/// right, on a black cell turns left, then steps forward. If several ants
/// move onto the same cell, the first one in neighbour order wins and the
/// others disappear.
fn arriving_ant(neighbours: &[AntCell]) -> Option<(AntCell, AntCell)> {
    use AntCell::*;
    match neighbours {
        // From above, moving down, neighbours[0] is the top neighbour
        [WhiteAntRight | BlackAntLeft, ..] => Some((WhiteAntDown, BlackAntDown)),
        // From the right, moving left, neighbours[1] is the right neighbour
        [_, WhiteAntDown | BlackAntUp, ..] => Some((WhiteAntLeft, BlackAntLeft)),
        // From below, moving up, neighbours[2] is the down neighbour
        [_, _, WhiteAntLeft | BlackAntRight, ..] => Some((WhiteAntUp, BlackAntUp)),
        // From the left, moving right, neighbours[3] is the left neighbour
        [_, _, _, WhiteAntUp | BlackAntDown, ..] => Some((WhiteAntRight, BlackAntRight)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};
    use AntCell::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    const ALL: [AntCell; 10] = [
        White,
        Black,
        WhiteAntUp,
        WhiteAntRight,
        WhiteAntDown,
        WhiteAntLeft,
        BlackAntUp,
        BlackAntRight,
        BlackAntDown,
        BlackAntLeft,
    ];

    /// Next state of `cell` whose only non-white neighbour is `ant` at `index`
    /// (0 up, 1 right, 2 down, 3 left).
    fn next_with(cell: AntCell, index: usize, ant: AntCell) -> AntCell {
        let mut neighbours = vec![White; 4];
        neighbours[index] = ant;
        LangtonsAnt {}.next_state(&cell, &neighbours)
    }

    fn parse(text: &str, edge: EdgeMode) -> Grid<AntCell> {
        let rows: Vec<&str> = text.lines().collect();
        let mut grid = Grid::new(rows[0].len(), rows.len(), edge).unwrap();
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                grid.set(x, y, AntCell::from_char(c).unwrap()).unwrap();
            }
        }
        grid
    }

    #[test]
    fn uses_von_neumann_neighbourhood() {
        assert_eq!(LangtonsAnt {}.neighbourhood(), Neighbourhood::VonNeumann);
    }

    #[test]
    fn ant_on_white_turns_right_and_moves() {
        // Ant above facing right turns to face down and moves onto the cell.
        assert_eq!(next_with(White, 0, WhiteAntRight), WhiteAntDown);
        assert_eq!(next_with(White, 1, WhiteAntDown), WhiteAntLeft);
        assert_eq!(next_with(White, 2, WhiteAntLeft), WhiteAntUp);
        assert_eq!(next_with(White, 3, WhiteAntUp), WhiteAntRight);
    }

    #[test]
    fn ant_on_black_turns_left_and_moves() {
        // Ant above facing left turns to face down and moves onto the cell.
        assert_eq!(next_with(White, 0, BlackAntLeft), WhiteAntDown);
        assert_eq!(next_with(White, 1, BlackAntUp), WhiteAntLeft);
        assert_eq!(next_with(White, 2, BlackAntRight), WhiteAntUp);
        assert_eq!(next_with(White, 3, BlackAntDown), WhiteAntRight);
    }

    #[test]
    fn arriving_ant_keeps_the_target_cell_colour() {
        assert_eq!(next_with(Black, 0, WhiteAntRight), BlackAntDown);
        assert_eq!(next_with(Black, 1, BlackAntUp), BlackAntLeft);
        assert_eq!(next_with(Black, 2, WhiteAntLeft), BlackAntUp);
        assert_eq!(next_with(Black, 3, BlackAntDown), BlackAntRight);
    }

    #[test]
    fn ant_moving_elsewhere_does_not_arrive() {
        // Ant above facing up (on white) turns right and moves right, not down.
        assert_eq!(next_with(White, 0, WhiteAntUp), White);
        assert_eq!(next_with(Black, 0, BlackAntRight), Black);
    }

    #[test]
    fn cell_without_ant_nearby_is_unchanged() {
        let neighbours = [Black, White, Black, White];
        assert_eq!(LangtonsAnt {}.next_state(&White, &neighbours), White);
        assert_eq!(LangtonsAnt {}.next_state(&Black, &neighbours), Black);
    }

    #[test]
    fn leaving_ant_flips_cell_colour() {
        for cell in [WhiteAntUp, WhiteAntRight, WhiteAntDown, WhiteAntLeft] {
            assert_eq!(LangtonsAnt {}.next_state(&cell, &vec![White; 4]), Black);
        }
        for cell in [BlackAntUp, BlackAntRight, BlackAntDown, BlackAntLeft] {
            assert_eq!(LangtonsAnt {}.next_state(&cell, &vec![White; 4]), White);
        }
    }

    #[test]
    fn ant_arrives_on_cell_its_ant_is_leaving() {
        // The leaving ant flips the colour, the arriving one lands on the new colour.
        assert_eq!(next_with(WhiteAntUp, 0, WhiteAntRight), BlackAntDown);
        assert_eq!(next_with(BlackAntUp, 3, WhiteAntUp), WhiteAntRight);
    }

    #[test]
    fn ants_swapping_cells_both_survive() {
        let grid = parse("^v", EdgeMode::Dead).step(&LangtonsAnt {});
        assert_eq!(grid.to_string(), "LR\n");
    }

    #[test]
    fn ant_follows_another_ant() {
        let grid = parse(">.\n^.", EdgeMode::Dead).step(&LangtonsAnt {});
        assert_eq!(grid.to_string(), "#.\nD>\n");
    }

    #[test]
    fn first_ant_in_neighbour_order_wins_collision() {
        // Ants from above and from the left both move onto the cell.
        let neighbours = [WhiteAntRight, White, White, WhiteAntUp];
        assert_eq!(LangtonsAnt {}.next_state(&White, &neighbours), WhiteAntDown);
    }

    #[test]
    fn ant_walks_on_grid() {
        let rule = LangtonsAnt {};
        let grid = parse("...\n.^.\n...", EdgeMode::Dead);
        let grid = grid.step(&rule);
        assert_eq!(grid.to_string(), "...\n.#>\n...\n");
        let grid = grid.step(&rule);
        assert_eq!(grid.to_string(), "...\n.##\n..v\n");
    }

    #[test]
    fn ant_returns_to_black_cell_and_turns_left() {
        // Four right turns bring the ant back onto the cell it blackened.
        let rule = LangtonsAnt {};
        let mut grid = parse("...\n.^.\n...", EdgeMode::Dead);
        for _ in 0..4 {
            grid = grid.step(&rule);
        }
        assert_eq!(grid.to_string(), "...\n.U#\n.##\n");
        let grid = grid.step(&rule);
        assert_eq!(grid.to_string(), "...\n<.#\n.##\n");
    }

    #[test]
    fn ant_leaving_grid_disappears_in_dead_mode() {
        let grid = parse("^", EdgeMode::Dead).step(&LangtonsAnt {});
        assert_eq!(grid.to_string(), "#\n");
    }

    #[test]
    fn ant_wraps_around_in_wrap_mode() {
        let grid = parse("..^", EdgeMode::Wrap).step(&LangtonsAnt {});
        assert_eq!(grid.to_string(), ">.#\n");
    }

    #[test]
    fn background_follows_cell_colour_with_or_without_ant() {
        for cell in [White, WhiteAntUp, WhiteAntRight, WhiteAntDown, WhiteAntLeft] {
            assert_eq!(cell.style().bg, Some(Color::White), "{cell:?}");
        }
        for cell in [Black, BlackAntUp, BlackAntRight, BlackAntDown, BlackAntLeft] {
            assert_eq!(cell.style().bg, Some(Color::Black), "{cell:?}");
        }
    }

    #[test]
    fn default_is_white() {
        assert_eq!(AntCell::default(), White);
    }

    #[test]
    fn chars_round_trip() {
        for cell in ALL {
            assert_eq!(AntCell::from_char(cell.to_char()), Some(cell));
        }
        let symbols: String = ALL.iter().map(Cell::to_char).collect();
        assert_eq!(symbols, ".#^>v<URDL");
        assert_eq!(AntCell::STATES, ALL);
    }

    #[test]
    fn unknown_char_is_rejected() {
        assert_eq!(AntCell::from_char('x'), None);
        assert_eq!(AntCell::from_char('V'), None);
    }

    /// Fraction of `n` seeded random cells for which `pred` holds.
    fn random_fraction(n: usize, pred: impl Fn(&AntCell) -> bool) -> f64 {
        let mut rng = StdRng::seed_from_u64(42);
        let hits = (0..n).filter(|_| pred(&AntCell::random(&mut rng))).count();
        hits as f64 / n as f64
    }

    #[test]
    fn random_is_white_or_ant_on_white() {
        let allowed = [White, WhiteAntUp, WhiteAntRight, WhiteAntDown, WhiteAntLeft];
        assert_eq!(random_fraction(10_000, |c| allowed.contains(c)), 1.0);
    }

    #[test]
    fn random_puts_ant_on_about_1_percent() {
        let ants = random_fraction(100_000, |c| *c != White);
        assert!((0.008..=0.012).contains(&ants), "{ants}");
    }

    #[test]
    fn random_ants_face_every_direction() {
        for direction in [WhiteAntUp, WhiteAntRight, WhiteAntDown, WhiteAntLeft] {
            assert!(
                random_fraction(100_000, |c| *c == direction) > 0.0,
                "{direction:?}"
            );
        }
    }
}
