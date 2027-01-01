/// The exam: ask about every square and every action, and count correct answers.
///
/// Rolling accuracy only covers what the agent chooses to do, so an agent that
/// sits in a corner can score 100%. The exam covers the whole board. It assumes
/// the plain physics (no drift); with action noise it checks the intended move.

use crate::grid::Grid;
use crate::world::{ACTION_DOWN, ACTION_LEFT, ACTION_RIGHT, ACTION_UP, N_ACTIONS};

pub fn marker_at(size: usize, row: usize, col: usize) -> Grid {
    let mut g = Grid::filled(size, size, 0);
    g.set(row, col, 1);
    g
}

pub fn true_move(size: usize, row: usize, col: usize, action: u8) -> (usize, usize) {
    match action {
        ACTION_UP => (row.saturating_sub(1), col),
        ACTION_DOWN => ((row + 1).min(size - 1), col),
        ACTION_LEFT => (row, col.saturating_sub(1)),
        ACTION_RIGHT => (row, (col + 1).min(size - 1)),
        _ => (row, col),
    }
}

/// Fraction of all (square, action) pairs whose resulting marker position is predicted.
pub fn exam(size: usize, mut predict: impl FnMut(u8, &Grid) -> Option<Grid>) -> f64 {
    let mut right = 0usize;
    for row in 0..size {
        for col in 0..size {
            let state = marker_at(size, row, col);
            for action in 0..N_ACTIONS as u8 {
                let got = predict(action, &state).and_then(|g| g.find_marker());
                right += (got == Some(true_move(size, row, col, action))) as usize;
            }
        }
    }
    right as f64 / (size * size * N_ACTIONS) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perfect_and_empty() {
        let perfect = exam(5, |a, s| {
            let (r, c) = s.find_marker().unwrap();
            let (nr, nc) = true_move(5, r, c, a);
            Some(marker_at(5, nr, nc))
        });
        assert_eq!(perfect, 1.0);
        assert_eq!(exam(5, |_, _| None), 0.0);
    }

    #[test]
    fn test_standing_still_only_right_at_edges() {
        // 5 squares per edge x 4 edges = 20 of 100.
        assert_eq!(exam(5, |_, s| Some(s.clone())), 0.20);
    }
}
