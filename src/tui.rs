//! The TUI in The Elm Architecture: a `Model`, the `Message`s that change it,
//! `update` applying them and `view` drawing the model.

use crate::Args;
use cellular_automaton::cell::Cell;
use cellular_automaton::grid::Grid;
use cellular_automaton::rule::Rule;
use cellular_automaton::simulation::Simulation;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Margin, Rect, Size};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Bar, BarChart, Block, Gauge, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
};
use ratatui::{DefaultTerminal, Frame};
use std::time::{Duration, Instant};

/// Runs the simulation in `terminal` until it finishes or the user quits.
pub fn run<C: Cell, R: Rule<C>>(
    terminal: &mut DefaultTerminal,
    sim: Simulation<C, R>,
    args: &Args,
) -> cellular_automaton::Result<()> {
    let mut model = Model {
        sim,
        state: RunningState::default(),
        scroll: Scroll::default(),
        screen: terminal.size()?,
        delay: Duration::from_millis(args.delay),
        args,
    };
    run_loop(terminal, &mut model)
}

/// The TEA main loop: view → wait for a message → update, until the model is done.
///
/// Shows generations 0..steps-1, each for `model.delay`.
fn run_loop<C: Cell, R: Rule<C>>(
    terminal: &mut DefaultTerminal,
    model: &mut Model<'_, C, R>,
) -> cellular_automaton::Result<()> {
    // A fixed deadline, so that key presses do not stretch the delay.
    let mut next_tick = Instant::now() + model.delay;
    while model.state != RunningState::Done {
        terminal.draw(|frame| view(model, frame))?;

        // While paused there is no tick: wait for a key press only.
        let deadline = (model.state == RunningState::Running).then_some(next_tick);
        if let Some(msg) = handle_event(deadline)? {
            // A tick, a resume or a speed change starts a full delay for the
            // next generation, using the delay as it is after the update.
            let restart = matches!(
                msg,
                Message::Next | Message::TogglePause | Message::Faster | Message::Slower
            );
            update(model, msg);
            if restart {
                next_tick = Instant::now() + model.delay;
            }
        }
    }
    Ok(())
}

/// The whole application state.
struct Model<'a, C: Cell, R: Rule<C>> {
    sim: Simulation<C, R>,
    state: RunningState,
    /// How far the grid is scrolled; non-zero only when it does not fit its viewport.
    scroll: Scroll,
    /// Terminal size, needed by `update` to know how far the grid can scroll.
    screen: Size,
    /// Time each generation is shown for; starts at `args.delay`.
    delay: Duration,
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
    /// Halve the delay between generations.
    Faster,
    /// Double the delay between generations.
    Slower,
    /// Scroll the grid one cell in the given direction.
    Scroll(Direction),
    /// The terminal got a new size.
    Resize(Size),
    Quit,
}

/// Waits for an event until `deadline`, or indefinitely if there is none;
/// a timeout means `Message::Next`.
fn handle_event(deadline: Option<Instant>) -> std::io::Result<Option<Message>> {
    if let Some(deadline) = deadline {
        let timeout = deadline.saturating_duration_since(Instant::now());
        if !event::poll(timeout)? {
            return Ok(Some(Message::Next));
        }
    }
    let msg = match event::read()? {
        Event::Key(key) if key.kind == KeyEventKind::Press => key_message(key.code, key.modifiers),
        Event::Resize(width, height) => Some(Message::Resize(Size::new(width, height))),
        _ => None,
    };
    Ok(msg)
}

/// The message bound to a key, if any.
///
/// Raw mode swallows Ctrl+C, so it has to be turned into `Quit` here, like `q`.
fn key_message(code: KeyCode, modifiers: KeyModifiers) -> Option<Message> {
    match code {
        KeyCode::Char('q') => Some(Message::Quit),
        KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => Some(Message::Quit),
        KeyCode::Char(' ') => Some(Message::TogglePause),
        KeyCode::Char('n') => Some(Message::Step),
        // `=` is `+` without Shift on most keyboards.
        KeyCode::Char('+' | '=') => Some(Message::Faster),
        KeyCode::Char('-') => Some(Message::Slower),
        KeyCode::Left => Some(Message::Scroll(Direction::Left)),
        KeyCode::Right => Some(Message::Scroll(Direction::Right)),
        KeyCode::Up => Some(Message::Scroll(Direction::Up)),
        KeyCode::Down => Some(Message::Scroll(Direction::Down)),
        _ => None,
    }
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
        Message::Faster => model.delay = faster(model.delay),
        Message::Slower => model.delay = slower(model.delay),
        Message::Scroll(direction) => {
            model.scroll = model
                .scroll
                .moved(direction)
                .clamped(model_max_scroll(model));
        }
        Message::Resize(size) => {
            model.screen = size;
            model.scroll = model.scroll.clamped(model_max_scroll(model));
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

/// Shortest delay `Message::Faster` goes down to.
const MIN_DELAY: Duration = Duration::from_millis(10);
/// Longest delay `Message::Slower` goes up to.
const MAX_DELAY: Duration = Duration::from_secs(10);

/// Half of `delay`, but not below `MIN_DELAY`; a delay already shorter
/// (set on the command line) is kept, so speeding up never slows down.
fn faster(delay: Duration) -> Duration {
    (delay / 2).max(MIN_DELAY.min(delay))
}

/// Twice `delay`, from at least `MIN_DELAY` (so that a zero delay can grow),
/// but not above `MAX_DELAY`; a longer delay is kept, so slowing down never speeds up.
fn slower(delay: Duration) -> Duration {
    (delay * 2).max(MIN_DELAY).min(MAX_DELAY.max(delay))
}

/// Grid cells hidden left of and above the viewport.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Scroll {
    x: usize,
    y: usize,
}

/// A direction to scroll the grid in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Scroll {
    /// Moved one cell towards `direction`, not below zero; may go past the
    /// maximum, so it is meant to be followed by `clamped`.
    fn moved(self, direction: Direction) -> Self {
        let Scroll { x, y } = self;
        match direction {
            Direction::Left => Scroll {
                x: x.saturating_sub(1),
                y,
            },
            Direction::Right => Scroll { x: x + 1, y },
            Direction::Up => Scroll {
                x,
                y: y.saturating_sub(1),
            },
            Direction::Down => Scroll { x, y: y + 1 },
        }
    }

    /// Limited to at most `max` on each axis.
    fn clamped(self, max: Scroll) -> Self {
        Scroll {
            x: self.x.min(max.x),
            y: self.y.min(max.y),
        }
    }
}

/// How far the grid can scroll on the current screen.
fn model_max_scroll<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>) -> Scroll {
    let grid = model.sim.grid();
    max_scroll(grid, Areas::new(model.screen.into(), grid).grid_box)
}

/// How far `grid` can scroll inside `grid_box`: the cells that do not fit
/// inside its borders.
fn max_scroll<C: Cell>(grid: &Grid<C>, grid_box: Rect) -> Scroll {
    let viewport = grid_box.inner(Margin::new(1, 1));
    Scroll {
        x: grid.width().saturating_sub(viewport.width.into()),
        y: grid.height().saturating_sub(viewport.height.into()),
    }
}

/// A grid size as terminal columns or rows, saturating at `u16::MAX`.
fn to_u16(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

/// Width of the side panel, in terminal columns (borders included).
const SIDE_PANEL_WIDTH: u16 = 28;

/// The screen split into its parts. Shared by `view` and `update`, which
/// needs the size of the grid box to limit scrolling.
struct Areas {
    /// The bordered simulation view.
    simulation: Rect,
    /// The grid with its border, centred in the simulation view.
    grid_box: Rect,
    /// The progress bar at the bottom of the simulation view.
    progress: Rect,
    info: Rect,
    controls: Rect,
    /// The cell state chart at the bottom of the side panel.
    states: Rect,
}

impl Areas {
    /// Simulation view on the left, a fixed-width side panel on the right with
    /// the info box, the controls box and the cell state chart, top to bottom.
    fn new<C: Cell>(screen: Rect, grid: &Grid<C>) -> Self {
        let [simulation, side] =
            Layout::horizontal([Constraint::Fill(1), Constraint::Length(SIDE_PANEL_WIDTH)])
                .areas(screen);
        // Controls: 5 lines of text, state chart: one line per state; + 2 border lines each.
        let chart_height = to_u16(C::STATES.len()).saturating_add(2);
        let [info, controls, states] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(7),
            Constraint::Length(chart_height),
        ])
        .areas(side);
        let [grid_space, progress] = Layout::vertical([Constraint::Fill(1), Constraint::Length(1)])
            .areas(Block::bordered().inner(simulation));
        // The grid plus its border, shrunk to the available space if too big.
        let grid_box = grid_space.centered(
            Constraint::Length(to_u16(grid.width()).saturating_add(2)),
            Constraint::Length(to_u16(grid.height()).saturating_add(2)),
        );
        Self {
            simulation,
            grid_box,
            progress,
            info,
            controls,
            states,
        }
    }
}

fn view<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>, frame: &mut Frame) {
    let areas = Areas::new(frame.area(), model.sim.grid());
    frame.render_widget(Block::bordered().title("Simulation"), areas.simulation);
    render_grid(model, frame, areas.grid_box);
    frame.render_widget(progress_bar(model), areas.progress);
    frame.render_widget(info_panel(model), areas.info);
    frame.render_widget(controls_panel(), areas.controls);
    frame.render_widget(state_chart(model.sim.grid()), areas.states);
}

/// The grid in an untitled box, scrolled to `model.scroll`, with a scrollbar
/// on the bottom or right border for each direction in which it does not fit.
fn render_grid<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>, frame: &mut Frame, area: Rect) {
    let grid = model.sim.grid();
    let max = max_scroll(grid, area);
    // `update` keeps the scroll in range; this only covers a resize it has not seen yet.
    let scroll = model.scroll.clamped(max);
    let offset = (to_u16(scroll.y), to_u16(scroll.x));
    let paragraph = Paragraph::new(grid_text(grid)).block(Block::bordered());
    frame.render_widget(paragraph.scroll(offset), area);

    let viewport = area.inner(Margin::new(1, 1));
    if max.x > 0 {
        // On the bottom border, between the corners.
        let track = area.inner(Margin::new(1, 0));
        let orientation = ScrollbarOrientation::HorizontalBottom;
        render_scrollbar(frame, orientation, track, scroll.x, max.x, viewport.width);
    }
    if max.y > 0 {
        // On the right border, between the corners.
        let track = area.inner(Margin::new(0, 1));
        let orientation = ScrollbarOrientation::VerticalRight;
        render_scrollbar(frame, orientation, track, scroll.y, max.y, viewport.height);
    }
}

/// A scrollbar with the given orientation in `area`, at `position` out of
/// `0..=max`, for a viewport `viewport` cells long.
fn render_scrollbar(
    frame: &mut Frame,
    orientation: ScrollbarOrientation,
    area: Rect,
    position: usize,
    max: usize,
    viewport: u16,
) {
    // One position per possible scroll offset, so the thumb reaches the end.
    let mut state = ScrollbarState::new(max + 1)
        .position(position)
        .viewport_content_length(viewport.into());
    frame.render_stateful_widget(Scrollbar::new(orientation), area, &mut state);
}

/// One line per row, each cell its symbol in the colours from `Cell::style`.
fn grid_text<C: Cell>(grid: &Grid<C>) -> Text<'static> {
    grid.rows()
        .map(|row| {
            row.iter()
                .map(|cell| Span::styled(cell.to_char().to_string(), cell.style()))
                .collect::<Line>()
        })
        .collect()
}

/// Progress through the `args.steps` generations.
fn progress_bar<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>) -> Gauge<'static> {
    let generation = model.sim.generation();
    let steps = model.args.steps;
    // `max(1)` and `min(1.0)` keep the ratio in the 0..=1 range `Gauge` requires.
    let ratio = (generation as f64 / steps.max(1) as f64).min(1.0);
    Gauge::default()
        .ratio(ratio)
        // The label's own colour is laid over both parts of the bar; without it
        // the text takes the bar's colours, which are hard to read.
        .label(Span::styled(
            format!("Generation {generation}/{steps}"),
            Style::new().fg(Color::White).bold(),
        ))
        .gauge_style(Style::new().fg(Color::Blue).bg(Color::DarkGray))
        .use_unicode(true)
}

/// Share of the grid's cells in each state, one horizontal bar per state.
fn state_chart<C: Cell>(grid: &Grid<C>) -> BarChart<'static> {
    let total = grid.width() * grid.height();
    let bars: Vec<Bar> = grid
        .state_counts()
        .into_iter()
        .map(|(state, count)| state_bar(state, count, total))
        .collect();
    BarChart::horizontal(bars)
        // Bars scaled to the whole grid, so a full bar means 100%.
        .max(to_u64(total))
        .bar_gap(0)
        .bar_style(Style::new().fg(Color::Blue))
        .value_style(Style::new().fg(Color::White).bg(Color::Blue).bold())
        .block(Block::bordered().title("Cell states"))
}

/// The bar of `count` cells in `state`, out of `total`: labelled with the
/// state's name and showing its share in percent.
fn state_bar<C: Cell>(state: &C, count: usize, total: usize) -> Bar<'static> {
    let percent = 100.0 * count as f64 / total.max(1) as f64;
    Bar::new(to_u64(count))
        .label(format!("{state:?}"))
        .text_value(format!("{percent:.1}%"))
}

/// A cell count as a bar value, saturating at `u64::MAX`.
fn to_u64(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// Run state and the options the simulation was started with.
fn info_panel<C: Cell, R: Rule<C>>(model: &Model<'_, C, R>) -> Paragraph<'static> {
    let args = model.args;
    let text = format!(
        "State: {:?}\n\
         Rule: {}\n\
         Delay: {} ms\n\
         Grid: {} x {}\n\
         Edge mode: {:?}",
        model.state,
        args.rule,
        model.delay.as_millis(),
        args.width,
        args.height,
        args.edge,
    );
    Paragraph::new(text).block(Block::bordered().title("Info"))
}

/// Key bindings, as handled by `key_message`.
fn controls_panel() -> Paragraph<'static> {
    Paragraph::new(
        "Space   pause / resume\n\
         n       next step\n\
         + / -   faster / slower\n\
         arrows  scroll the grid\n\
         q       quit",
    )
    .block(Block::bordered().title("Controls"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cellular_automaton::rules::game_of_life::LifeCell;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn faster_halves_down_to_minimum() {
        assert_eq!(faster(ms(1000)), ms(500));
        assert_eq!(faster(ms(15)), MIN_DELAY);
        assert_eq!(faster(MIN_DELAY), MIN_DELAY);
    }

    #[test]
    fn faster_keeps_delay_below_minimum() {
        assert_eq!(faster(ms(0)), ms(0));
        assert_eq!(faster(ms(5)), ms(5));
    }

    #[test]
    fn slower_doubles_up_to_maximum() {
        assert_eq!(slower(ms(500)), ms(1000));
        assert_eq!(slower(ms(0)), MIN_DELAY);
        assert_eq!(slower(ms(8000)), MAX_DELAY);
        assert_eq!(slower(ms(20_000)), ms(20_000));
    }

    #[test]
    fn keys_map_to_messages() {
        let none = KeyModifiers::NONE;
        assert_eq!(key_message(KeyCode::Char('+'), none), Some(Message::Faster));
        assert_eq!(key_message(KeyCode::Char('='), none), Some(Message::Faster));
        assert_eq!(key_message(KeyCode::Char('-'), none), Some(Message::Slower));
        assert_eq!(key_message(KeyCode::Char('n'), none), Some(Message::Step));
        let up = Some(Message::Scroll(Direction::Up));
        assert_eq!(key_message(KeyCode::Up, none), up);
        let quit = key_message(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(quit, Some(Message::Quit));
        assert_eq!(key_message(KeyCode::Char('c'), none), None);
    }

    #[test]
    fn scroll_moves_and_stays_in_range() {
        let max = Scroll { x: 2, y: 0 };
        let start = Scroll::default();
        assert_eq!(start.moved(Direction::Left), start);
        assert_eq!(
            start.moved(Direction::Right).clamped(max),
            Scroll { x: 1, y: 0 }
        );
        assert_eq!(start.moved(Direction::Down).clamped(max), start);
        assert_eq!(Scroll { x: 5, y: 5 }.clamped(max), max);
    }

    #[test]
    fn max_scroll_is_what_does_not_fit_inside_borders() {
        let grid: Grid<LifeCell> =
            Grid::new(10, 4, cellular_automaton::grid::EdgeMode::Dead).unwrap();
        let fits = Rect::new(0, 0, 12, 6);
        assert_eq!(max_scroll(&grid, fits), Scroll::default());
        let narrow = Rect::new(0, 0, 7, 6);
        assert_eq!(max_scroll(&grid, narrow), Scroll { x: 5, y: 0 });
    }
}
