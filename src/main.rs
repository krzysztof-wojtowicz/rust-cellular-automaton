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
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use std::process::ExitCode;
use std::time::{Duration, Instant};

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
        args,
    };

    // `try_init` enters raw mode and the alternate screen; `try_restore` brings
    // the terminal back and must run on every exit path, including errors.
    let mut terminal = ratatui::try_init()?;
    let result = run_loop(&mut terminal, &mut model, Duration::from_millis(args.delay));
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

/// The TEA main loop: view → wait for a message → update, until the model is done.
///
/// Shows generations 0..steps-1, each for `delay`.
fn run_loop<C: Cell, R: Rule<C>>(
    terminal: &mut DefaultTerminal,
    model: &mut Model<'_, C, R>,
    delay: Duration,
) -> cellular_automaton::Result<()> {
    // A fixed deadline, so that key presses do not stretch the delay.
    let mut next_tick = Instant::now() + delay;
    while model.state != RunningState::Done {
        terminal.draw(|frame| view(model, frame))?;

        // While paused there is no tick: wait for a key press only.
        let deadline = (model.state == RunningState::Running).then_some(next_tick);
        if let Some(msg) = handle_event(deadline)? {
            // A tick or a resume starts a full delay for the next generation.
            if matches!(msg, Message::Next | Message::TogglePause) {
                next_tick = Instant::now() + delay;
            }
            update(model, msg);
        }
    }
    Ok(())
}

/// The whole application state.
struct Model<'a, C: Cell, R: Rule<C>> {
    sim: Simulation<C, R>,
    state: RunningState,
    /// Command-line options, shown in the side panel; `args.steps` is the
    /// number of generations to show before finishing.
    args: &'a Args,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum RunningState {
    #[default]
    Running,
    /// No automatic ticks; generations advance only with `Message::Step`.
    Paused,
    Done,
}

/// Everything that can change the model.
#[derive(Debug, PartialEq, Eq)]
enum Message {
    /// Time for the next generation.
    Next,
    /// Pause a running simulation or resume a paused one.
    TogglePause,
    /// Advance one generation by hand; only while paused.
    Step,
    Quit,
}

/// Waits for an event until `deadline`, or indefinitely if there is none;
/// a timeout means `Message::Next`.
///
/// Raw mode swallows Ctrl+C, so it has to be turned into `Quit` here, like `q`.
fn handle_event(deadline: Option<Instant>) -> std::io::Result<Option<Message>> {
    if let Some(deadline) = deadline {
        let timeout = deadline.saturating_duration_since(Instant::now());
        if !event::poll(timeout)? {
            return Ok(Some(Message::Next));
        }
    }
    let msg = match event::read()? {
        // Only presses: some terminals also report key releases.
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Char('q') => Some(Message::Quit),
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                Some(Message::Quit)
            }
            KeyCode::Char(' ') => Some(Message::TogglePause),
            KeyCode::Char('n') | KeyCode::Right => Some(Message::Step),
            _ => None,
        },
        // Other events (including resize) just cause a redraw.
        _ => None,
    };
    Ok(msg)
}

fn update<C: Cell, R: Rule<C>>(model: &mut Model<'_, C, R>, msg: Message) {
    match msg {
        Message::Next => advance(model),
        Message::Step if model.state == RunningState::Paused => advance(model),
        Message::Step => {}
        Message::TogglePause => {
            model.state = match model.state {
                RunningState::Running => RunningState::Paused,
                RunningState::Paused => RunningState::Running,
                RunningState::Done => RunningState::Done,
            }
        }
        Message::Quit => model.state = RunningState::Done,
    }
}

/// Computes the next generation; finishes once `args.steps` generations are reached.
fn advance<C: Cell, R: Rule<C>>(model: &mut Model<'_, C, R>) {
    model.sim.step();
    if model.sim.generation() >= model.args.steps {
        model.state = RunningState::Done;
    }
}

/// Width of the side panel, in terminal columns (borders included).
const SIDE_PANEL_WIDTH: u16 = 28;

/// Layout: the simulation viewport on the left, a fixed-width side panel on the
/// right with the info box above the controls box.
fn view<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>, frame: &mut Frame) {
    let [sim_area, side_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(SIDE_PANEL_WIDTH)])
            .areas(frame.area());
    // Controls: 3 lines of text + 2 border lines.
    let [info_area, controls_area] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(5)]).areas(side_area);

    frame.render_widget(simulation_view(model), sim_area);
    frame.render_widget(info_panel(model), info_area);
    frame.render_widget(controls_panel(), controls_area);
}

/// The grid: one line per row, each cell its symbol in the colours from `Cell::style`.
fn simulation_view<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>) -> Paragraph<'static> {
    let lines: Vec<Line> = model
        .sim
        .grid()
        .rows()
        .map(|row| {
            row.iter()
                .map(|cell| Span::styled(cell.to_char().to_string(), cell.style()))
                .collect()
        })
        .collect();
    Paragraph::new(Text::from(lines)).block(Block::bordered().title("Simulation"))
}

/// Run state, generation counter and the options the simulation was started with.
fn info_panel<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>) -> Paragraph<'static> {
    let args = model.args;
    let text = format!(
        "State: {:?}\n\
         Generation: {}/{}\n\
         Rule: {}\n\
         Delay: {} ms\n\
         Grid: {} x {}\n\
         Edge mode: {:?}",
        model.state,
        model.sim.generation(),
        args.steps,
        args.rule,
        args.delay,
        args.width,
        args.height,
        args.edge,
    );
    Paragraph::new(text).block(Block::bordered().title("Info"))
}

/// Key bindings, as handled by `handle_event`.
fn controls_panel() -> Paragraph<'static> {
    Paragraph::new(
        "Space   pause / resume\n\
         n / →   next step\n\
         q       quit",
    )
    .block(Block::bordered().title("Controls"))
}
