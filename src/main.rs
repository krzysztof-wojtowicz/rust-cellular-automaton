//! Terminal front-end: parses the command line, builds the starting grid
//! and runs the main loop. All automaton logic lives in the library crate.

use cellular_automaton::cell::Cell;
use cellular_automaton::grid::{EdgeMode, Grid};
use cellular_automaton::rule::Rule;
use cellular_automaton::rules::{
    RuleKind, brians_brain::*, game_of_life::*, langtons_ant::*, wireworld::*,
};
use cellular_automaton::simulation::Simulation;
use clap::{ArgAction, Parser};
use std::process::ExitCode;

mod tui;

// Command-line options.
//
// The automatic `-h` help flag is disabled because `-h` is taken by `--height`;
// help is still available as `--help`.
#[derive(Parser, Debug)]
#[command(disable_help_flag = true)]
struct Args {
    /// List all commands
    #[arg(long, action = ArgAction::Help)]
    help: Option<bool>,

    /// Sets Rule for the simulation: life, brain, ant, wire,
    /// or a Life-like B/S rule string such as B36/S23
    #[arg(short, long, default_value = "life", value_name = "RULE")]
    rule: RuleKind,

    /// Loads the pattern from a text file, if not specified the grid is random
    #[arg(short, long, value_name = "PATH")]
    file: Option<String>,

    /// Width of the whole grid
    #[arg(short, long, default_value_t = 60, value_name = "CELLS")]
    width: usize,

    /// Height of the whole grid
    #[arg(short, long, default_value_t = 30, value_name = "CELLS")]
    height: usize,

    /// What lies beyond the edges of the grid
    #[arg(short, long, value_enum, default_value_t = EdgeMode::Dead, ignore_case = true)]
    edge: EdgeMode,

    /// Number of generations to simulate
    #[arg(short, long, default_value_t = 1000, value_name = "N")]
    steps: usize,

    /// Delay between generations
    #[arg(short, long, default_value_t = 100, value_name = "MS")]
    delay: u64,
}

/// Runs the selected automaton. Library errors are printed to stderr in their
/// readable `Display` form and the process exits with a non-zero code.
fn main() -> ExitCode {
    let args = Args::parse();

    // Each rule has its own cell type, so the choice is made here at runtime

    let result = match args.rule {
        RuleKind::Life => run::<LifeCell, _>(GameOfLife {}, &args),
        RuleKind::Brain => run::<BrainCell, _>(BriansBrain {}, &args),
        RuleKind::Ant => run::<AntCell, _>(LangtonsAnt {}, &args),
        RuleKind::Wire => run::<WireCell, _>(WireWorld {}, &args),
        RuleKind::LifeLike(rule) => run::<LifeCell, _>(rule, &args),
    };

    if let Err(e) = result {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Builds the starting grid for cell type `C` and runs `args.steps` generations of `rule`.
fn run<C: Cell, R: Rule<C>>(rule: R, args: &Args) -> cellular_automaton::Result<()> {
    let grid = build_grid::<C>(args)?;

    // Nothing to show: don't take over the terminal at all.
    if args.steps == 0 {
        return Ok(());
    }

    // `try_init` enters raw mode and the alternate screen; `try_restore` brings
    // the terminal back and must run on every exit path, including errors.
    let mut terminal = ratatui::try_init()?;
    let result = tui::run(&mut terminal, Simulation::new(grid, rule), args);
    let restored = ratatui::try_restore();
    // The loop's error comes first: it is the cause, a failed restore only a follow-up.
    result?;
    restored?;
    Ok(())
}

/// The starting grid: the pattern from `args.file` pasted in the middle of
/// an empty grid, or a random grid if no file is given.
///
/// Fails if the grid size is zero, the pattern file cannot be read or parsed
/// for `C`, or the pattern is larger than the grid.
fn build_grid<C: Cell>(args: &Args) -> cellular_automaton::Result<Grid<C>> {
    match &args.file {
        Some(path) => {
            let pattern = Grid::from_file(path, args.edge)?;
            let mut grid = Grid::new(args.width, args.height, args.edge)?;
            grid.paste_centered(&pattern)?;
            Ok(grid)
        }
        None => Grid::random(args.width, args.height, args.edge, &mut rand::rng()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cellular_automaton::Error;
    use cellular_automaton::rules::game_of_life::LifeCell;

    fn args(options: &[&str]) -> Args {
        Args::try_parse_from(std::iter::once("cellular-automaton").chain(options.iter().copied()))
            .unwrap()
    }

    #[test]
    fn build_grid_centres_pattern_or_fills_randomly() {
        let blinker = format!("{}/data/life_blinker.txt", env!("CARGO_MANIFEST_DIR"));
        let grid = build_grid::<LifeCell>(&args(&["-w", "5", "-h", "5", "-f", &blinker])).unwrap();
        assert_eq!(grid.to_string(), ".....\n.....\n.###.\n.....\n.....\n");
        let random = build_grid::<LifeCell>(&args(&["-w", "7", "-h", "3"])).unwrap();
        assert_eq!((random.width(), random.height()), (7, 3));
        assert!(matches!(
            build_grid::<LifeCell>(&args(&["-w", "2", "-f", &blinker])),
            Err(Error::PatternDoesNotFit { .. })
        ));
    }
}
