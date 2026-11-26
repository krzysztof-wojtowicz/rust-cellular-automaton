//! Terminal front-end: parses the command line, builds the starting grid
//! and runs the main loop. All automaton logic lives in the library crate.

use clap::{ArgAction, Parser};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::widgets::Paragraph;
use ratatui::{DefaultTerminal, Frame};
use std::process::ExitCode;
use std::time::{Duration, Instant};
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

    let mut model = Model {
        sim: Simulation::new(grid, rule),
        state: RunningState::default(),
        steps: args.steps,
    };

    // `try_init` enters raw mode and the alternate screen; `restore` brings the
    // terminal back and must run on every exit path, including errors.
    let mut terminal = ratatui::try_init()?;
    let result = run_loop(&mut terminal, &mut model, Duration::from_millis(args.delay));
    ratatui::restore();
    result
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

/// The TEA main loop: view → wait for a message → update, until the model is done.
///
/// Shows generations 0..steps-1, each for `delay`.
fn run_loop<C: Cell, R: Rule<C>>(
    terminal: &mut DefaultTerminal,
    model: &mut Model<C, R>,
    delay: Duration,
) -> cellular_automaton::Result<()> {
    // A fixed deadline, so that key presses do not stretch the delay.
    let mut next_tick = Instant::now() + delay;
    while model.state == RunningState::Running {
        terminal.draw(|frame| view(model, frame))?;

        if let Some(msg) = handle_event(next_tick)? {
            if msg == Message::Next {
                next_tick = Instant::now() + delay;
            }
            update(model, msg);
        }
    }
    Ok(())
}

/// The whole application state.
struct Model<C: Cell, R: Rule<C>> {
    sim: Simulation<C, R>,
    state: RunningState,
    /// Number of generations to show before finishing.
    steps: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum RunningState {
    #[default]
    Running,
    Done,
}

/// Everything that can change the model.
#[derive(Debug, PartialEq, Eq)]
enum Message {
    /// Time for the next generation.
    Next,
    Quit,
}

/// Waits for an event until `deadline`; a timeout means `Message::Next`.
///
/// Raw mode swallows Ctrl+C, so it has to be turned into `Quit` here, like `q`.
fn handle_event(deadline: Instant) -> std::io::Result<Option<Message>> {
    let timeout = deadline.saturating_duration_since(Instant::now());
    if !event::poll(timeout)? {
        return Ok(Some(Message::Next));
    }
    let msg = match event::read()? {
        Event::Key(key) if key.code == KeyCode::Char('q') => Some(Message::Quit),
        Event::Key(key)
            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            Some(Message::Quit)
        }
        // Other events (including resize) just cause a redraw.
        _ => None,
    };
    Ok(msg)
}

fn update<C: Cell, R: Rule<C>>(model: &mut Model<C, R>, msg: Message) {
    match msg {
        Message::Next => {
            model.sim.step();
            if model.sim.generation() >= model.steps {
                model.state = RunningState::Done;
            }
        }
        Message::Quit => model.state = RunningState::Done,
    }
}

fn view<C: Cell, R: Rule<C>>(model: &Model<C, R>, frame: &mut Frame) {
    let text = format!("Generation: {}\n{}", model.sim.generation(), model.sim.grid());
    frame.render_widget(Paragraph::new(text), frame.area());
}
