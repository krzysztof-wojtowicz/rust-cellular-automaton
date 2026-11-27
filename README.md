# Cellular Automaton

The goal of this project is to create a framework and a terminal application for running Cellular Automaton simulations. Project is a homework assignment for a Programming in Rust course @ WUT.

[Instructions (ENG)](./lab_6_EN.pdf) <br>
[Instructions (PL)](./lab_6_PL.pdf)

The project deadline is 03.12.2026

## Project structure

```
src/
├── main.rs               # terminal application: CLI arguments (clap), terminal setup
├── tui.rs                # TUI (ratatui, The Elm Architecture): main loop, key handling, drawing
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
```

The library (`lib.rs` and its modules) contains all simulation logic;
the application (`main.rs`) only parses arguments, runs the main loop and prints to the terminal.
Each module contains its own unit tests (`cargo test`).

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
symbol with the style its cell returns. The background marks the state and
the foreground keeps the symbol readable on it:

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

<!-- TODO (end of project): "Features not described in the assignment" section -->
<!-- TODO (end of project): "Favourite module" section with justification -->

---

**Author:** Krzysztof Wójtowicz<br>
**Course:** Programming in Rust (Programowanie w języku Rust) @ MiNI WUT