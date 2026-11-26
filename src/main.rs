//! Terminal front-end: parses the command line, builds the starting grid
//! and runs the main loop. All automaton logic lives in the library crate.

use clap::{ArgAction, Parser};
use crossterm::{
    cursor::MoveTo,
    execute,
    terminal::{Clear, ClearType},
};
use std::process::ExitCode;

use cellular_automaton::cell::Cell;
use cellular_automaton::grid::{EdgeMode, Grid};
use cellular_automaton::rule::Rule;
use cellular_automaton::rules::{
    RuleKind, brians_brain::*, game_of_life::*, langtons_ant::*, wireworld::*,
};
use cellular_automaton::simulation::Simulation;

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
    #[arg(short, long, default_value_t = 5, value_name = "CELLS")]
    width: usize,

    /// Height of the whole grid
    #[arg(short, long, default_value_t = 5, value_name = "CELLS")]
    height: usize,

    /// What lies beyond the edges of the grid
    #[arg(short, long, value_enum, default_value_t = EdgeMode::Dead, ignore_case = true)]
    edge: EdgeMode,

    /// Number of generations to simulate
    #[arg(short, long, default_value_t = 10, value_name = "N")]
    steps: usize,

    /// Delay between generations
    #[arg(short, long, default_value_t = 1000, value_name = "MS")]
    delay: u64,
}

/// Runs the selected automaton. Library errors are printed to stderr in their
/// readable `Display` form and the process exits with a non-zero code.
fn main() -> ExitCode {
    let args = Args::parse();

    // Each rule has its own cell type, so the choice is made here at runtime
    // and `run` is monomorphised for the matching (cell, rule) pair.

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
///
/// Fails if the grid size is zero, the pattern file cannot be read or parsed
/// for `C`, or the pattern is larger than the grid.
fn run<C: Cell, R: Rule<C>>(rule: R, args: &Args) -> cellular_automaton::Result<()> {
    let grid = match &args.file {
        // If pattern specified, paste it in the middle of a grid (width x height)
        Some(path) => {
            // The pattern's own edge mode is never used: only its cells are copied.
            let pattern = Grid::from_file(path, args.edge)?;
            let mut g = Grid::<C>::new(args.width, args.height, args.edge)?;
            g.paste_centered(&pattern)?;
            g
        }
        // If pattern not specified, random grid (width x height)
        None => Grid::random(args.width, args.height, args.edge, &mut rand::rng())?,
    };

    let mut sim = Simulation::new(grid, rule);

    // Prints generations 0..steps-1: the grid after the last step is computed
    // but never shown, and the loop sleeps once more after it.
    for _ in 0..args.steps {
        execute!(std::io::stdout(), Clear(ClearType::All), MoveTo(0, 0))?;
        println!("Generation: {}", sim.generation());
        println!("{}", sim.grid());
        sim.step();
        std::thread::sleep(std::time::Duration::from_millis(args.delay));
    }
    Ok(())
}
