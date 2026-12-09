# Zahlentippen (Rust + egui)

A modern Zahlentippen game with pencil marks, an intelligent hint system, and four
difficulty levels, built with [eframe/egui](https://github.com/emilk/egui).

## Run

```powershell
cargo run --release
```

## Features

- **4 difficulties** — Easy / Medium / Hard / Expert (40–58 clues removed,
  always with a *unique* solution and visually symmetric givens).
- **Pencil marks** — toggle Pencil mode (`P`) and press digits to mark
  candidates in a 3×3 mini-grid. Pencil marks are auto-computed at game start,
  auto-cleared in peers when you place a value, and can be auto-filled or
  cleared from the *Pencils* menu.
- **Hint system** — press `H` or the *Hint* button. Uses real solving
  techniques in order of difficulty:
  1. Naked single (cell with one candidate)
  2. Hidden single in row / column / box
  3. Best-guess fallback (cell with fewest candidates)
  The hinted cell is highlighted in yellow with the technique explained.
- **Quality of life** — conflict highlighting (red), same-number highlighting,
  incorrect-entry counter, timer, keypad with "done" digits greyed out,
  win detection.

## Controls

| Input | Action |
|-------|--------|
| Click / arrow keys | Select cell / move selection |
| 1–9 | Place value (or toggle pencil mark in pencil mode) |
| `P` | Toggle pencil mode |
| `H` | Hint |
| `N` | New game |
| Backspace / Delete / 0 | Erase cell |

## Architecture

| File | Purpose |
|------|---------|
| `src/zahlentippen.rs` | Pure game logic: generation (unique-solution puzzles), MRV backtracking solver, candidates, hint techniques. Unit tested. |
| `src/app.rs` | Game state: board + pencil marks, input handling, win checking. Unit tested. |
| `src/main.rs` | egui front-end: board rendering, toolbar, keypad, keyboard shortcuts. |

## Tests

```powershell
cargo test
```