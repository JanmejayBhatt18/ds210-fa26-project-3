//! Your agent. Checkpoint 2 is the search; checkpoint 3 is the heuristic.

use std::time::Duration;

use crate::agent::Agent;
use crate::board::{Board, Cell, Position};
use crate::player::Player;

/// The type of a heuristic: any function that looks at a board and returns a score from
/// X's point of view. `score_only` and `my_heuristic` below both have this type.
pub type Heuristic = fn(&Board) -> i32;

/// What your agent is called in standings. Change this when you enter the tournament:
/// letters, digits and underscores only, up to 20 characters.
pub const AGENT_NAME: &str = "Minimax";

pub struct Minimax {
    /// How many moves ahead to look. `usize::MAX` means all the way to the end.
    max_depth: usize,
    /// What this agent calls itself in standings.
    label: String,
    /// How to guess at a position it didn't finish searching.
    heuristic: Heuristic,
}

impl Minimax {
    /// Searches every line of play to the end of the game. Fine on 3x3, hopeless on 5x5.
    pub fn new() -> Minimax {
        Minimax { max_depth: usize::MAX, label: String::from(AGENT_NAME), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with `my_heuristic`. Depth 1 looks at each
    /// legal move and nothing further, which with `score_only` is exactly what `Greedy` does.
    pub fn with_depth(depth: usize) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{AGENT_NAME}(depth {depth})"), heuristic: my_heuristic }
    }

    /// Looks `depth` moves ahead, then estimates with the function you pass. Give it a
    /// name, so you can tell two versions apart in the standings.
    ///
    /// ```ignore
    /// let agent = Minimax::with_heuristic(4, "score only", score_only);
    /// ```
    pub fn with_heuristic(depth: usize, label: &str, heuristic: Heuristic) -> Minimax {
        assert!(depth >= 1, "an agent has to look at least one move ahead");
        Minimax { max_depth: depth, label: format!("{label}(depth {depth})"), heuristic }
    }

    /// The best score the player to move can force from `board`, looking `depth` moves
    /// ahead. Scores are from X's point of view: X picks the biggest, O the smallest.
    fn search(&self, board: &mut Board, depth: usize) -> i32 {
        // Checkpoint 2. The recursive part.
        //   1. If the game is over, the score is `board.score()`. Nothing to search.
        //   2. If `depth` is 0, you have looked as far as you're allowed. Return the
        //      agent's guess: `(self.heuristic)(board)`. The parentheses around
        //      `self.heuristic` say "the function stored in this field", and the second
        //      pair calls it.
        //   3. Otherwise, for every legal move: apply it, call `search` on the result with
        //      one less depth, and undo it. X keeps the biggest score it sees, O the
        //      smallest. That is the whole algorithm.
        // `board.to_move()` tells you whose turn it is at this point in the search.
        if board.is_over() {
            return board.score();
        }
        if depth == 0 {
            return (self.heuristic)(board);
        }
        let moves = board.moves();
        let mut best_score = 0;
        if board.to_move() == Player::X {
            best_score = i32::MIN;
            for position in moves {
                board.apply_move(position);
                let score = self.search(board, depth - 1);
                board.undo();
                if score > best_score {
                    best_score = score;
                }
            }
        } else {
            best_score = i32::MAX;
            for position in moves {
                board.apply_move(position);
                let score = self.search(board, depth - 1);
                board.undo();
                if score < best_score {
                    best_score = score;
                }
            }
        }
        best_score
    }
}

impl Agent for Minimax {
    fn name(&self) -> String {
        self.label.clone()
    }

    fn choose_move(&self, board: &Board, _time_limit: Duration) -> Position {
        // Checkpoint 2. Same loop as `search`, except you keep the move, not just the score.
        // `board` is borrowed, so clone it first to have one you can apply moves to.
        // Applying a move here is the first level of the search, so call `search` with
        // `self.max_depth - 1`. The constructors make sure `max_depth` is at least 1.
        let mut board = board.clone();
        let moves = board.moves();
        let mut best_move = moves[0];
        let mut best_score = 0;
        if board.to_move() == Player::X {
            best_score = i32::MIN;
            for position in moves {
                board.apply_move(position);
                let score = self.search(&mut board, self.max_depth - 1);
                board.undo();
                if score > best_score {
                    best_score = score;
                    best_move = position;
                }
            }
        } else {
            best_score = i32::MAX;
            for position in moves {
                board.apply_move(position);
                let score = self.search(&mut board, self.max_depth - 1);
                board.undo();
                if score < best_score {
                    best_score = score;
                    best_move = position;
                }
            }
        }
        best_move
    }
}

/// The simplest heuristic: who is ahead right now. Ours, kept so you have something to
/// measure yours against.
pub fn score_only(board: &Board) -> i32 {
    board.score()
}

/// Your heuristic: a guess at how the game will end from a position that isn't finished.
/// Positive favors X, negative favors O, and the units are runs of three, like `score()`.
pub fn my_heuristic(board: &Board) -> i32 {
    // Checkpoint 3. `board.score()` is a reasonable first guess: it says who is ahead.
    // It's also blind to everything that hasn't finished yet. Make it see more.
    let mut score = board.score() * 3;
    let n = board.size();

    let directions = [
        (0, 1),
        (1, 0),
        (1, 1),
        (1, -1),
    ];

    for row in 0..n {
        for col in 0..n {
            for (step_row, step_col) in directions {
                let row2 = row as isize + step_row;
                let col2 = col as isize + step_col;
                let row3 = row as isize + 2 * step_row;
                let col3 = col as isize + 2 * step_col;

                if row2 < 0 || row2 >= n as isize ||
                   col2 < 0 || col2 >= n as isize ||
                   row3 < 0 || row3 >= n as isize ||
                   col3 < 0 || col3 >= n as isize {
                    continue;
                }

                let first = board.cell(row, col);
                let second = board.cell(row2 as usize, col2 as usize);
                let third = board.cell(row3 as usize, col3 as usize);

                let mut x_count = 0;
                let mut o_count = 0;
                let mut empty_count = 0;

                for cell in [first, second, third] {
                    match cell {
                        Cell::X => x_count += 1,
                        Cell::O => o_count += 1,
                        Cell::Empty => empty_count += 1,
                        Cell::Wall => {}
                    }
                }

                if x_count == 2 && empty_count == 1 {
                    score += 1;
                }

                if o_count == 2 && empty_count == 1 {
                    score -= 1;
                }
            }
        }
    }

    score
}
