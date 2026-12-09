//! Zahlentippen with a modern egui GUI.
//!
//! Features: pencil marks, hint system (naked/hidden singles), 4 difficulties,
//! mistake highlighting, timer, same-number highlighting.

use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};

use crate::zahlentippen::{Board, Difficulty, Hint};

// ---------------------------------------------------------------------------
// Palette (dark, modern)
// ---------------------------------------------------------------------------

const BG: Color32 = Color32::from_rgb(24, 26, 32);
const CELL: Color32 = Color32::from_rgb(42, 46, 58);
const CELL_ALT: Color32 = Color32::from_rgb(48, 53, 66);
const CELL_HOVER: Color32 = Color32::from_rgb(58, 64, 80);
const CELL_SELECTED: Color32 = Color32::from_rgb(72, 96, 160);
const CELL_SAME: Color32 = Color32::from_rgb(56, 74, 120);
const CELL_HINT: Color32 = Color32::from_rgb(150, 120, 40);
const BOX_LINE: Color32 = Color32::from_rgb(100, 110, 140);
const TEXT: Color32 = Color32::from_rgb(230, 232, 240);
const TEXT_GIVEN: Color32 = Color32::from_rgb(150, 200, 255);
const TEXT_USER: Color32 = Color32::from_rgb(120, 230, 160);
const TEXT_ERROR: Color32 = Color32::from_rgb(255, 100, 100);
const TEXT_PENCIL: Color32 = Color32::from_rgb(160, 165, 185);
const ACCENT: Color32 = Color32::from_rgb(90, 140, 255);

fn is_conflict(board: &Board, r: usize, c: usize) -> bool {
    let v = board.get(r, c);
    v != 0 && !board.is_valid(r, c, v)
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

#[derive(PartialEq)]
enum Mode {
    Play,
    Pencil,
}

struct App {
    puzzle: Board,         // original givens
    solution: Board,       // full solution
    current: Board,        // user's working board
    pencil: [[u16; 9]; 9], // bitmask of pencil marks per cell
    selected: Option<(usize, usize)>,
    hint: Option<Hint>,
    hint_message: String,
    difficulty: Difficulty,
    mode: Mode,
    mistakes: usize,
    seconds: u32,
    last_tick: std::time::Instant,
    finished: bool,
}

impl Default for App {
    fn default() -> Self {
        Self::new_game(Difficulty::default())
    }
}

impl App {
    fn new_game(difficulty: Difficulty) -> Self {
        let (puzzle, solution) = crate::zahlentippen::generate(difficulty);
        App {
            puzzle,
            solution,
            current: puzzle,
            pencil: [[0; 9]; 9],
            selected: None,
            hint: None,
            hint_message: String::new(),
            difficulty,
            mode: Mode::Play,
            mistakes: 0,
            seconds: 0,
            last_tick: std::time::Instant::now(),
            finished: false,
        }
    }

    fn is_given(&self, r: usize, c: usize) -> bool {
        self.puzzle.get(r, c) != 0
    }

    fn enter_value(&mut self, v: u8) {
        let Some((r, c)) = self.selected else { return };
        if self.finished || self.is_given(r, c) {
            return;
        }
        self.hint = None;

        match self.mode {
            Mode::Play => {
                if self.current.get(r, c) != v {
                    self.current.set(r, c, v);
                    if v == self.solution.get(r, c) {
                        self.clear_peer_pencils(r, c, v);
                    } else {
                        self.mistakes += 1;
                    }
                } else {
                    self.current.set(r, c, 0); // toggle off
                }
            }
            Mode::Pencil => {
                if self.current.get(r, c) == 0 {
                    self.pencil[r][c] ^= 1u16 << v;
                }
            }
        }

        if self.current.is_solved() {
            self.finished = true;
            self.selected = None;
        }
    }

    fn clear_peer_pencils(&mut self, r: usize, c: usize, v: u8) {
        let mask = !(1u16 << v);
        for i in 0..9 {
            self.pencil[r][i] &= mask;
            self.pencil[i][c] &= mask;
        }
        let (br, bc) = (r - r % 3, c - c % 3);
        for dr in 0..3 {
            for dc in 0..3 {
                self.pencil[br + dr][bc + dc] &= mask;
            }
        }
    }

    fn erase_cell(&mut self) {
        if let Some((r, c)) = self.selected {
            if !self.is_given(r, c) {
                self.current.set(r, c, 0);
                self.pencil[r][c] = 0;
                self.hint = None;
            }
        }
    }

    fn show_hint(&mut self) {
        if self.finished {
            return;
        }
        if let Some(h) = crate::zahlentippen::find_hint(&self.current) {
            self.hint_message = format!(
                "{}: cell R{}C{} → {}",
                h.technique,
                h.row + 1,
                h.col + 1,
                h.value
            );
            self.hint = Some(h);
            self.selected = Some((h.row, h.col));
        }
    }

    fn auto_pencil(&mut self) {
        for r in 0..9 {
            for c in 0..9 {
                if self.current.get(r, c) == 0 {
                    let mut mask = 0u16;
                    for v in crate::zahlentippen::candidates(&self.current, r, c) {
                        mask |= 1u16 << v;
                    }
                    self.pencil[r][c] = mask;
                }
            }
        }
    }

    fn move_selection(&mut self, dr: i32, dc: i32) {
        let (r, c) = self.selected.unwrap_or((0, 0));
        let nr = (r as i32 + dr).clamp(0, 8) as usize;
        let nc = (c as i32 + dc).clamp(0, 8) as usize;
        self.selected = Some((nr, nc));
    }
}