# Cellular Automaton

The goal of this project is to create a framework and a terminal application for running Cellular Automaton simulations. Project is a homework assignment for a Programming in Rust course @ WUT.

[Instructions (ENG)](./lab_6_EN.pdf) <br>
[Instructions (PL)](./lab_6_PL.pdf)

The project deadline is 03.12.2026

## Project structure

```
src/
├── main.rs               # terminal application: CLI arguments (clap), building the starting
│                         #   grid, terminal setup/restore, printing errors and the exit code
├── tui.rs                # TUI (ratatui + crossterm, The Elm Architecture): main loop,
│                         #   key handling, drawing (grid, progress bar, side panel, chart)
├── lib.rs                # library root: module declarations and re-exports
├── error.rs              # Error enum (thiserror) and Result alias
├── cell.rs               # Cell trait: state of a single cell, char conversion, random state, colours
├── neighbourhood.rs      # Neighbourhood enum (Moore, VonNeumann) and neighbour offsets
├── rule.rs               # Rule trait: next state of a cell from its neighbours
├── grid.rs               # Grid<C> and EdgeMode (Dead, Wrap): create, get/set, step, Display,
│                         #   parsing patterns from text/files, pasting, random filling
├── simulation.rs         # Simulation<C, R>: grid, rule and generation counter
├── rules.rs              # RuleKind enum (rule selection from the CLI) and rule submodules
├── rules/
│   ├── game_of_life.rs   # LifeCell + GameOfLife (Moore, B3/S23)
│   ├── brians_brain.rs   # BrainCell + BriansBrain (Moore, off/on/dying)
│   ├── langtons_ant.rs   # AntCell + LangtonsAnt (von Neumann, ant with 4 directions)
│   ├── wireworld.rs      # WireCell + WireWorld (Moore, empty/conductor/head/tail)
│   └── life_like.rs      # LifeLike: Life-like rule parsed from a B/S string (uses LifeCell)
└── test_utils.rs         # helpers shared by unit tests (compiled only for tests)
data/                     # sample patterns: life_blinker, life_glider, life_gosper_gun,
                          #   brain_block, ant_single, wire_example
ADDITIONS                 # identifiers of the implemented extra features
```

The library (`lib.rs` and its modules) contains all simulation logic;
the application (`main.rs` and its `tui` module) only parses arguments, runs the main loop
and draws to the terminal. Each module contains its own unit tests (`cargo test`).

### Neighbour order

Rules receive neighbour states in the order of `Neighbourhood::neighbours()`:

- `Moore`: row by row, top-left to bottom-right, skipping the cell itself,
- `VonNeumann`: clockwise from the top: up, right, down, left.

### Pattern symbols

| Automaton       | Symbols                                                                                   |
|-----------------|-------------------------------------------------------------------------------------------|
| Game of Life    | `.` dead, `#` alive                                                                       |
| Brian's Brain   | `.` off, `#` on, `o` dying                                                                |
| Langton's Ant   | `.` white, `#` black, `^ > v <` ant on white cell, `U R D L` ant on black cell (up/right/down/left) |
| WireWorld       | `.` empty, `#` conductor, `@` electron head, `&` electron tail                            |

### Colours

Every cell type defines its colours in the library through the required
`Cell::style` method (a ratatui `Style`); the application only draws each
symbol with the style its cell returns. The background marks the state:

| Automaton             | Background                                                         |
|-----------------------|--------------------------------------------------------------------|
| Game of Life, B/S     | black dead, white alive                                            |
| Brian's Brain         | black off, white on, blue dying                                    |
| Langton's Ant         | cell colour (black / white), the ant symbol is drawn on top of it  |
| WireWorld             | black empty, yellow conductor, blue head, red tail                 |

## Usage

```
cargo run -- --rule life --file data/life_glider.txt --width 20 --height 20 --edge wrap --steps 50 --delay 200
```

| Option            | Description                                   | Default |
|-------------------|-----------------------------------------------|---------|
| `-r, --rule`      | `life`, `brain`, `ant`, `wire` (case ignored) or a B/S rule string, e.g. `B36/S23` | `life`  |
| `-f, --file`      | pattern file, pasted in the middle of the grid; random grid if omitted | — |
| `-w, --width`     | grid width                                    | `5`     |
| `-h, --height`    | grid height                                   | `5`     |
| `-e, --edge`      | `dead` or `wrap`                              | `dead`  |
| `-s, --steps`     | number of generations                         | `10`    |
| `-d, --delay`     | delay between generations in ms               | `1000`  |
| `--help`          | show help                                     |         |

`-h` is taken by `--height`, so help is available only as `--help`.
Library errors (unreadable file, unknown symbol, pattern larger than the grid, invalid rule, …)
are printed as `error: <message>` and the program exits with a non-zero code.

## TUI

The simulation runs in a full-screen terminal interface built with `ratatui` and `crossterm`.
The screen is split into the simulation view on the left and a side panel on the right:

- **Simulation** – the grid in a box centred in the view, and a progress bar with the
  current generation (`Generation n/steps`) below it,
- **Info** – run state (`Running` in green / `Paused` in red), rule, current delay,
  grid size, edge mode, and the cursor position with the state of the cell under it,
- **Controls** – the key bindings,
- **Cell states** – the cell state distribution chart (see below).

| Key                 | Action                                                         |
|---------------------|----------------------------------------------------------------|
| `Space`             | pause / resume                                                 |
| `n`                 | compute one generation (while paused)                          |
| `+` (or `=`) / `-`  | faster / slower: halve / double the delay (10 ms – 10 s)       |
| arrows              | move the cursor (highlighted in magenta)                       |
| `Enter`             | switch the cell under the cursor to its next state             |
| `q`, `Ctrl+C`       | quit                                                           |

The cell under the cursor cycles through the states of its automaton in the order of
`Cell::STATES` (e.g. off → on → dying → off in Brian's Brain); toggling a cell does not
change the generation counter. Generations `0` to `--steps` are shown, each for the current
delay; the simulation ends after the last one has been shown, or on `q`. While paused,
`n` stops at the last generation, which stays on screen until the simulation is resumed.

## Life-like rules (B/S notation)

`--rule` also accepts a Life-like rule string `B<digits>/S<digits>`, implemented in
`src/rules/life_like.rs` as the `LifeLike` rule (Moore neighbourhood, Game of Life cells and symbols).
Digits after `B` are the alive-neighbour counts at which a dead cell is born, digits after `S`
the counts at which an alive cell survives. Each digit must be 0–8 and appear at most once;
either list may be empty and the letters may be lowercase. Anything else is reported as an
`InvalidRule` error.

```
cargo run -- --rule B36/S23 --width 40 --height 20 --edge wrap --steps 100 --delay 100   # HighLife
cargo run -- --rule B2/S --width 40 --height 20 --steps 50 --delay 100                   # Seeds
```

## Additional automaton: WireWorld

[WireWorld](https://en.wikipedia.org/wiki/Wireworld) is a four-state automaton that simulates
electronic circuits: electrons travel along wires and can form clocks, diodes and logic gates.
It is implemented in `src/rules/wireworld.rs` as the `WireCell` enum and the `WireWorld` rule,
selected with `--rule wire`.

| State     | Symbol | Next state                                                       |
|-----------|--------|------------------------------------------------------------------|
| Empty     | `.`    | always stays empty                                               |
| Head      | `@`    | becomes a tail                                                   |
| Tail      | `&`    | becomes a conductor                                              |
| Conductor | `#`    | becomes a head if exactly 1 or 2 of its neighbours are heads, otherwise stays a conductor |

The rule uses the Moore neighbourhood. Empty (the default state) is also the value of cells
outside the grid in `dead` edge mode.

### Example pattern

`data/wire_example.txt` contains two clock loops with circulating electrons. Their signals run
along wires into a gate on the right, whose output is the wire leading off to the right edge.

```
cargo run -- --rule wire --file data/wire_example.txt --width 30 --height 15 --steps 60 --delay 200
```

## Features not described in the assignment

### Cell state distribution chart

The bottom of the side panel holds the **Cell states** box: a horizontal bar chart showing
what share of the grid is in each state of the running automaton. There is one bar per state,
labelled with the state's name (e.g. `Off`, `On`, `Dying`) and showing its share of all
cells in percent with one decimal place (e.g. `12.5%`). The bars are scaled to the size of
the whole grid, so a bar across the whole width means 100% of the cells.

- The chart is redrawn on every frame, so it follows each generation as well as cells
  changed by hand with the cursor.
- Every state is listed, also those with no cells at the moment (shown with `0.0%`),
  so the bars keep their places from frame to frame.
- The box grows with the number of states: 2 bars for Game of Life and B/S rules,
  3 for Brian's Brain, 4 for WireWorld and 10 for Langton's Ant.
- Like the colours, the data comes from the library: every cell type lists its states in
  `Cell::STATES` (in the order they are shown), and `Grid::state_counts` returns how many
  cells are in each of them. The application only turns the counts into bars.

The chart makes it easy to see how an automaton behaves over time, for example the
population of Game of Life settling down, the constant ratio of on and dying cells in
Brian's Brain, or the black area left behind by Langton's ant growing.

### Other additions

- **Scrollable grid view** – a grid larger than the terminal is shown in a viewport with
  scrollbars on the box border; the view scrolls to follow the cursor and adapts when the
  terminal is resized.
- **Progress bar** with the current generation out of `--steps`.
- **Info panel** showing the run state, the options the simulation was started with,
  the current delay and the state of the cell under the cursor.
- **Random grids per automaton** – each cell type picks its own distribution for random
  grids (`Cell::random`), so that random grids are interesting to watch: Game of Life
  and B/S rules 30% alive; Brian's Brain 70% off, 20% on, 10% dying; WireWorld 50% empty,
  40% conductor, 5% heads, 5% tails; Langton's Ant white cells with an ant facing a random
  direction on 1% of them.
- **Many Langton's ants** – any number of ants can walk on the grid at once. An ant may
  move onto a cell whose own ant is leaving it in the same step (e.g. two ants swapping
  places, or one ant following another): the cell flips its colour and takes over the
  arriving ant. When several ants move onto the same cell in one step, the first one in
  neighbour order (up, right, down, left) takes the cell and the others disappear.
- **Rule names ignore case** (`--rule Life`, `--rule BRAIN`), and so does `--edge`.
- **Extra error** `InvalidSize` for a grid with zero width or height.
- Pattern files with Windows (`CRLF`) line endings are accepted.

<!-- TODO (end of project): "Favourite module" section with justification -->

---

**Author:** Krzysztof Wójtowicz<br>
**Course:** Programming in Rust (Programowanie w języku Rust) @ MiNI WUT