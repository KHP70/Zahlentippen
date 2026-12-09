//! Core Zahlentippen logic: generation, solving, candidates, hints.

use rand::seq::SliceRandom;
use rand::thread_rng;

pub type Grid = [[u8; 9]; 9];

/// 0 = empty cell, 1..=9 = value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board(pub Grid);

/// A hint: which cell to fill and with what.
#[derive(Clone, Copy)]
pub struct Hint {
    pub row: usize,
    pub col: usize,
    pub value: u8,
    pub technique: &'static str,
}

impl Board {
    pub fn empty() -> Board {
        Board([[0; 9]; 9])
    }

    pub fn get(&self, r: usize, c: usize) -> u8 {
        self.0[r][c]
    }

    pub fn set(&mut self, r: usize, c: usize, v: u8) {
        self.0[r][c] = v;
    }

    /// Would placing value v at (r, c) conflict with any peer?
    pub fn is_valid(&self, r: usize, c: usize, v: u8) -> bool {
        if v == 0 {
            return true;
        }
        for i in 0..9 {
            if i != c && self.0[r][i] == v {
                return false;
            }
            if i != r && self.0[i][c] == v {
                return false;
            }
        }
        let (br, bc) = (r - r % 3, c - c % 3);
        for dr in 0..3 {
            for dc in 0..3 {
                let (rr, cc) = (br + dr, bc + dc);
                if (rr, cc) != (r, c) && self.0[rr][cc] == v {
                    return false;
                }
            }
        }
        true
    }

    pub fn is_full(&self) -> bool {
        self.0.iter().all(|row| row.iter().all(|&v| v != 0))
    }

    pub fn is_solved(&self) -> bool {
        self.is_full() && self.is_consistent()
    }

    /// True if no cell contains a value that conflicts with its peers.
    pub fn is_consistent(&self) -> bool {
        for r in 0..9 {
            for c in 0..9 {
                let v = self.0[r][c];
                if v != 0 && !self.is_valid(r, c, v) {
                    return false;
                }
            }
        }
        true
    }

    /// Count filled cells.
    #[allow(dead_code)]
    pub fn filled_count(&self) -> usize {
        self.0.iter().flat_map(|row| row.iter()).filter(|&&v| v != 0).count()
    }
}

// ---------------------------------------------------------------------------
// Solver (backtracking with MRV heuristic)
// ---------------------------------------------------------------------------

/// Solve in place. Returns true if solved.
pub fn solve(board: &mut Board) -> bool {
    let mut best: Option<(usize, usize, Vec<u8>)> = None;
    for r in 0..9 {
        for c in 0..9 {
            if board.0[r][c] == 0 {
                let cands: Vec<u8> =
                    (1..=9u8).filter(|&v| board.is_valid(r, c, v)).collect();
                if cands.is_empty() {
                    return false; // dead end
                }
                match &best {
                    None => best = Some((r, c, cands)),
                    Some((_, _, cur)) if cands.len() < cur.len() => {
                        best = Some((r, c, cands))
                    }
                    _ => {}
                }
            }
        }
    }

    let Some((r, c, cands)) = best else {
        return true; // no empty cells => solved
    };

    for v in cands {
        board.set(r, c, v);
        if solve(board) {
            return true;
        }
        board.set(r, c, 0);
    }
    false
}

/// Number of solutions, stopping early at `limit`.
fn count_solutions(board: &mut Board, limit: u32) -> u32 {
    fn rec(board: &mut Board, count: &mut u32, limit: u32) {
        if *count >= limit {
            return;
        }
        let mut best: Option<(usize, usize, Vec<u8>)> = None;
        for r in 0..9 {
            for c in 0..9 {
                if board.0[r][c] == 0 {
                    let cands: Vec<u8> =
                        (1..=9u8).filter(|&v| board.is_valid(r, c, v)).collect();
                    if cands.is_empty() {
                        return;
                    }
                    match &best {
                        None => best = Some((r, c, cands)),
                        Some((_, _, cur)) if cands.len() < cur.len() => {
                            best = Some((r, c, cands))
                        }
                        _ => {}
                    }
                }
            }
        }
        let Some((r, c, cands)) = best else {
            *count += 1;
            return;
        };
        for v in cands {
            board.set(r, c, v);
            rec(board, count, limit);
            board.set(r, c, 0);
            if *count >= limit {
                return;
            }
        }
    }

    let mut count = 0;
    rec(board, &mut count, limit);
    count
}

fn is_unique(puzzle: &Board) -> bool {
    let mut b = *puzzle;
    count_solutions(&mut b, 2) == 1
}

// ---------------------------------------------------------------------------
// Generation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Difficulty {
    pub const ALL: [Difficulty; 4] = [
        Difficulty::Easy,
        Difficulty::Medium,
        Difficulty::Hard,
        Difficulty::Expert,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
            Difficulty::Expert => "Expert",
        }
    }

    /// How many cells to remove (clues = 81 - removed).
    fn removals(&self) -> usize {
        match self {
            Difficulty::Easy => 40,
            Difficulty::Medium => 48,
            Difficulty::Hard => 54,
            Difficulty::Expert => 58,
        }
    }
}

/// Generate a fresh puzzle: returns (puzzle with givens, full solution).
pub fn generate(difficulty: Difficulty) -> (Board, Board) {
    let mut full = Board::empty();
    let mut rng = thread_rng();
    fill_diagonal_boxes(&mut full, &mut rng);
    solve(&mut full);

    let mut puzzle = full;
    let mut cells: Vec<(usize, usize)> =
        (0..9).flat_map(|r| (0..9).map(move |c| (r, c))).collect();
    cells.shuffle(&mut rng);

    let mut removed = 0;
    let target = difficulty.removals();
    for &(r, c) in &cells {
        if removed >= target {
            break;
        }
        if puzzle.0[r][c] == 0 {
            continue;
        }
        let backup = puzzle.0[r][c];
        puzzle.set(r, c, 0);

        // Mirror cell for visual symmetry.
        let (mr, mc) = (8 - r, 8 - c);
        let mirrored = mr != r || mc != c;
        let mirror_backup = puzzle.0[mr][mc];
        if mirrored {
            puzzle.set(mr, mc, 0);
        }

        if is_unique(&puzzle) {
            removed += if mirrored { 2 } else { 1 };
        } else {
            puzzle.set(r, c, backup);
            if mirrored {
                puzzle.set(mr, mc, mirror_backup);
            }
        }
    }

    (puzzle, full)
}

fn fill_diagonal_boxes(board: &mut Board, rng: &mut impl rand::Rng) {
    for box_idx in 0..3 {
        let (start_r, start_c) = (box_idx * 3, box_idx * 3);
        let mut vals = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
        vals.shuffle(rng);
        let mut i = 0;
        for r in 0..3 {
            for c in 0..3 {
                board.0[start_r + r][start_c + c] = vals[i];
                i += 1;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Candidates & hints
// ---------------------------------------------------------------------------

/// Pencil-mark candidates for a cell.
pub fn candidates(board: &Board, r: usize, c: usize) -> Vec<u8> {
    if board.0[r][c] != 0 {
        return Vec::new();
    }
    (1..=9u8).filter(|&v| board.is_valid(r, c, v)).collect()
}

/// Find the next helpful move.
///
/// Strategy (classic techniques, easiest first):
/// 1. Naked single   — a cell with exactly one candidate.
/// 2. Hidden single  — a value that fits in only one cell of a unit.
/// 3. Fallback       — cell with fewest candidates ("best guess").
pub fn find_hint(board: &Board) -> Option<Hint> {
    // 1. Naked singles.
    for r in 0..9 {
        for c in 0..9 {
            if board.0[r][c] == 0 {
                let cands = candidates(board, r, c);
                if cands.len() == 1 {
                    return Some(Hint {
                        row: r,
                        col: c,
                        value: cands[0],
                        technique: "Naked single",
                    });
                }
            }
        }
    }

    // 2. Hidden singles.
    if let Some(h) = find_hidden_single(board, cells_in_row, "Hidden single in row") {
        return Some(h);
    }
    if let Some(h) = find_hidden_single(board, cells_in_col, "Hidden single in column") {
        return Some(h);
    }
    if let Some(h) = find_hidden_single(board, cells_in_box, "Hidden single in box") {
        return Some(h);
    }

    // 3. Fallback: fewest candidates.
    let mut best: Option<(usize, usize, Vec<u8>)> = None;
    for r in 0..9 {
        for c in 0..9 {
            if board.0[r][c] == 0 {
                let cands = candidates(board, r, c);
                match &best {
                    None => best = Some((r, c, cands)),
                    Some((_, _, cur)) if cands.len() < cur.len() => {
                        best = Some((r, c, cands))
                    }
                    _ => {}
                }
            }
        }
    }
    best.and_then(|(r, c, cands)| {
        cands.first().map(|&v| Hint {
            row: r,
            col: c,
            value: v,
            technique: "Best guess (no simple technique applies)",
        })
    })
}

fn cells_in_row(r: usize) -> Vec<(usize, usize)> {
    (0..9).map(|c| (r, c)).collect()
}

fn cells_in_col(c: usize) -> Vec<(usize, usize)> {
    (0..9).map(|r| (r, c)).collect()
}

fn cells_in_box(i: usize) -> Vec<(usize, usize)> {
    let (br, bc) = (i / 3 * 3, i % 3 * 3);
    (0..3)
        .flat_map(|dr| (0..3).map(move |dc| (br + dr, bc + dc)))
        .collect()
}

fn find_hidden_single(
    board: &Board,
    unit_cells: impl Fn(usize) -> Vec<(usize, usize)>,
    technique: &'static str,
) -> Option<Hint> {
    for unit in 0..9 {
        let cells = unit_cells(unit);
        for v in 1..=9u8 {
            let placements: Vec<(usize, usize)> = cells
                .iter()
                .filter(|(r, c)| board.0[*r][*c] == 0 && board.is_valid(*r, *c, v))
                .copied()
                .collect();
            if placements.len() == 1 {
                let (r, c) = placements[0];
                return Some(Hint {
                    row: r,
                    col: c,
                    value: v,
                    technique,
                });
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_puzzles_have_unique_solutions() {
        for diff in Difficulty::ALL {
            let (puzzle, solution) = generate(diff);
            assert!(solution.is_solved(), "full board must be solved");
            let mut copy = puzzle;
            assert!(solve(&mut copy), "puzzle must be solvable");
            assert_eq!(copy, solution, "unique solution expected");
        }
    }

    #[test]
    fn conflict_detection() {
        let mut b = Board::empty();
        b.set(0, 0, 5);
        assert!(!b.is_valid(0, 4, 5)); // same row
        assert!(!b.is_valid(4, 0, 5)); // same column
        assert!(!b.is_valid(1, 1, 5)); // same box
        assert!(b.is_valid(4, 4, 5)); // unrelated
    }

    #[test]
    fn candidates_exclude_used_values() {
        let mut b = Board::empty();
        b.set(0, 0, 1);
        b.set(0, 1, 2);
        let c = candidates(&b, 0, 2);
        assert!(!c.contains(&1));
        assert!(!c.contains(&2));
        assert!(c.contains(&3));
    }

    #[test]
    fn hint_on_trivial_puzzle() {
        let mut b = Board::empty();
        b.set(0, 0, 1);
        b.set(0, 1, 2);
        let h = find_hint(&b).unwrap();
        assert_eq!((h.row, h.col, h.value), (0, 2, 3));
    }

    #[test]
    fn solve_random_puzzle() {
        let (puzzle, solution) = generate(Difficulty::Medium);
        let mut b = puzzle;
        assert!(solve(&mut b));
        assert_eq!(b, solution);
    }
}