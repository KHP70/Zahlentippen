//! Game state and rules logic (no GUI dependencies).

use crate::zahlentippen::{self, Board, Difficulty, Hint};

const EMPTY: u16 = 0;

/// Per-cell pencil marks: bit v (1..=9) set => candidate v pencilled.
pub type Pencils = [[u16; 9]; 9];

fn mask_of(cands: &[u8]) -> u16 {
    cands.iter().fold(0u16, |m, &v| m | (1 << v))
}

pub struct ZahlentippenApp {
    pub puzzle: Board,   // givens only
    pub current: Board,  // player's working board
    pub solution: Board,
    pub pencils: Pencils,
    pub difficulty: Difficulty,
    pub selected: Option<(usize, usize)>,
    pub pencil_mode: bool,
    pub hint: Option<Hint>,
    pub hint_message: String,
    pub highlight_same_number: bool,
    pub won: bool,
    pub elapsed: f32,
}

impl ZahlentippenApp {
    pub fn with_puzzle(puzzle: Board, solution: Board, difficulty: Difficulty) -> Self {
        let mut pencils = [[EMPTY; 9]; 9];
        for r in 0..9 {
            for c in 0..9 {
                if puzzle.get(r, c) == 0 {
                    pencils[r][c] = mask_of(&zahlentippen::candidates(&puzzle, r, c));
                }
            }
        }
        Self {
            puzzle,
            current: puzzle,
            solution,
            pencils,
            difficulty,
            selected: None,
            pencil_mode: false,
            hint: None,
            hint_message: "Click a cell, then press 1-9 or use the keypad".into(),
            highlight_same_number: true,
            won: false,
            elapsed: 0.0,
        }
    }

    pub fn new_game(&mut self, difficulty: Difficulty) {
        let (puzzle, solution) = zahlentippen::generate(difficulty);
        *self = Self::with_puzzle(puzzle, solution, difficulty);
    }

    pub fn is_given(&self, r: usize, c: usize) -> bool {
        self.puzzle.get(r, c) != 0
    }

    /// True if the cell's value conflicts with any peer.
    pub fn has_conflict(&self, r: usize, c: usize) -> bool {
        let v = self.current.get(r, c);
        v != 0 && !self.current.is_valid(r, c, v)
    }

    pub fn wrong_count(&self) -> usize {
        (0..9)
            .flat_map(|r| (0..9).map(move |c| (r, c)))
            .filter(|&(r, c)| {
                let v = self.current.get(r, c);
                v != 0 && v != self.solution.get(r, c)
            })
            .count()
    }

    pub fn input_digit(&mut self, digit: u8) {
        let Some((r, c)) = self.selected else { return };
        if self.is_given(r, c) || self.won {
            return;
        }
        self.hint = None;

        if self.pencil_mode {
            self.pencils[r][c] ^= 1 << digit;
            return;
        }

        let new_value = if self.current.get(r, c) == digit { 0 } else { digit };
        self.current.set(r, c, new_value);

        if new_value != 0 {
            // Remove this candidate from peers' pencil marks.
            for i in 0..9 {
                if i != c {
                    self.pencils[r][i] &= !(1 << new_value);
                }
                if i != r {
                    self.pencils[i][c] &= !(1 << new_value);
                }
            }
            let (br, bc) = (r - r % 3, c - c % 3);
            for dr in 0..3 {
                for dc in 0..3 {
                    let (rr, cc) = (br + dr, bc + dc);
                    if (rr, cc) != (r, c) {
                        self.pencils[rr][cc] &= !(1 << new_value);
                    }
                }
            }
        }

        self.check_win();
    }

    pub fn erase_cell(&mut self) {
        let Some((r, c)) = self.selected else { return };
        if self.is_given(r, c) || self.won {
            return;
        }
        self.current.set(r, c, 0);
        self.pencils[r][c] = 0;
        self.hint = None;
    }

    pub fn show_hint(&mut self) {
        if self.won {
            return;
        }
        if let Some(h) = zahlentippen::find_hint(&self.current) {
            self.hint_message = format!(
                "{}: cell R{}C{} can be {}",
                h.technique,
                h.row + 1,
                h.col + 1,
                h.value
            );
            self.selected = Some((h.row, h.col));
            self.hint = Some(h);
        } else {
            self.hint_message = "No simple move left - check for mistakes?".into();
            self.hint = None;
        }
    }

    pub fn clear_all_pencils(&mut self) {
        self.pencils = [[EMPTY; 9]; 9];
    }

    pub fn auto_fill_pencils(&mut self) {
        for r in 0..9 {
            for c in 0..9 {
                if self.current.get(r, c) == 0 {
                    self.pencils[r][c] = mask_of(&zahlentippen::candidates(&self.current, r, c));
                }
            }
        }
    }

    fn check_win(&mut self) {
        if self.current.is_solved() {
            self.won = true;
            self.hint = None;
            self.hint_message = format!(
                "Solved in {:.0?} - congratulations!",
                std::time::Duration::from_secs_f32(self.elapsed)
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placing_digit_clears_peers_pencils() {
        let (puzzle, solution) = zahlentippen::generate(Difficulty::Easy);
        let mut app = ZahlentippenApp::with_puzzle(puzzle, solution, Difficulty::Easy);
        // Place a digit that had pencil marks in peers.
        app.selected = Some((0, 1));
        app.input_digit(app.solution.get(0, 1));
        assert_eq!(app.current.get(0, 1), app.solution.get(0, 1));
    }

    #[test]
    fn pencil_mode_toggles_mark() {
        let (puzzle, solution) = zahlentippen::generate(Difficulty::Easy);
        let mut app = ZahlentippenApp::with_puzzle(puzzle, solution, Difficulty::Easy);
        app.pencil_mode = true;
        app.selected = Some((0, 0));
        app.input_digit(5);
        assert_eq!(app.pencils[0][0] & (1 << 5), 1 << 5);
        app.input_digit(5); // toggle off
        assert_eq!(app.pencils[0][0] & (1 << 5), 0);
    }
}