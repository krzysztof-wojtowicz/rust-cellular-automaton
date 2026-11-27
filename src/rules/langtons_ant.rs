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

    /// Next state of `cell` whose only non-white neighbour is `ant` at `index`
    /// (0 up, 1 right, 2 down, 3 left).
    fn next_with(cell: AntCell, index: usize, ant: AntCell) -> AntCell {
        let mut neighbours = vec![White; 4];
        neighbours[index] = ant;
        LangtonsAnt {}.next_state(&cell, &neighbours)
    }

    fn parse(text: &str, edge: EdgeMode) -> Grid<AntCell> {
        Grid::from_text(text, edge).unwrap()
    }

    /// The grid after one step, as text.
    fn step(text: &str, edge: EdgeMode) -> String {
        parse(text, edge).step(&LangtonsAnt {}).to_string()
    }

    #[test]
    fn ant_turns_right_on_white_and_left_on_black() {
        // E.g. an ant above facing right (on white) or left (on black) moves down here.
        assert_eq!(next_with(White, 0, WhiteAntRight), WhiteAntDown);
        assert_eq!(next_with(White, 0, BlackAntLeft), WhiteAntDown);
        assert_eq!(next_with(White, 1, WhiteAntDown), WhiteAntLeft);
        assert_eq!(next_with(White, 1, BlackAntUp), WhiteAntLeft);
        assert_eq!(next_with(White, 2, WhiteAntLeft), WhiteAntUp);
        assert_eq!(next_with(White, 2, BlackAntRight), WhiteAntUp);
        assert_eq!(next_with(White, 3, WhiteAntUp), WhiteAntRight);
        assert_eq!(next_with(White, 3, BlackAntDown), WhiteAntRight);
        // An ant turning away does not arrive.
        assert_eq!(next_with(White, 0, WhiteAntUp), White);
    }

    #[test]
    fn leaving_ant_flips_colour_and_arriving_ant_keeps_it() {
        assert_eq!(next_with(WhiteAntUp, 0, White), Black);
        assert_eq!(next_with(BlackAntLeft, 0, White), White);
        assert_eq!(next_with(Black, 0, WhiteAntRight), BlackAntDown);
        // The cell's own ant leaves (flipping it) while another one arrives.
        assert_eq!(next_with(WhiteAntUp, 0, WhiteAntRight), BlackAntDown);
    }

    #[test]
    fn ant_walks_on_grid() {
        let rule = LangtonsAnt {};
        let mut grid = parse("...\n.^.\n...", EdgeMode::Dead).step(&rule);
        assert_eq!(grid.to_string(), "...\n.#>\n...\n");
        for _ in 0..3 {
            grid = grid.step(&rule);
        }
        // Four right turns bring the ant back onto the black cell, where it turns left.
        assert_eq!(grid.to_string(), "...\n.U#\n.##\n");
        assert_eq!(grid.step(&rule).to_string(), "...\n<.#\n.##\n");
    }

    #[test]
    fn ant_disappears_in_dead_mode_and_wraps_in_wrap_mode() {
        assert_eq!(step("^", EdgeMode::Dead), "#\n");
        assert_eq!(step("..^", EdgeMode::Wrap), ">.#\n");
    }

    #[test]
    fn many_ants() {
        // Two ants swap cells; one ant follows another.
        assert_eq!(step("^v", EdgeMode::Dead), "LR\n");
        assert_eq!(step(">.\n^.", EdgeMode::Dead), "#.\nD>\n");
        // Ants from above and from the left collide: the first in neighbour order wins.
        let neighbours = [WhiteAntRight, White, White, WhiteAntUp];
        assert_eq!(LangtonsAnt {}.next_state(&White, &neighbours), WhiteAntDown);
    }

    #[test]
    fn symbols_round_trip() {
        assert_eq!(AntCell::default(), White);
        let symbols: String = AntCell::STATES.iter().map(Cell::to_char).collect();
        assert_eq!(symbols, ".#^>v<URDL");
        for cell in AntCell::STATES {
            assert_eq!(AntCell::from_char(cell.to_char()).as_ref(), Some(cell));
        }
    }
}
