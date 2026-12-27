//! Server-authoritative rules for turn based games. The browser never decides a result.
use super::{checkers, chess, dots, grid, ludo, reversi};
use serde_json::Value;

pub trait BoardGame: Send + Sync {
    fn slug(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn min_seats(&self) -> u8 {
        2
    }
    fn max_seats(&self) -> u8 {
        2
    }
    fn new_state(&self, seats: u8) -> Value;
    /// Moves open to the seat whose turn it is; empty once the game is over.
    fn legal(&self, state: &Value) -> Vec<Value>;
    /// Applies `mv` for `seat`, or explains why it is not allowed.
    fn apply(&self, state: &Value, seat: u8, mv: &Value) -> Result<Value, &'static str>;
}

static GAMES: [&dyn BoardGame; 8] = [
    &chess::Chess,
    &ludo::Ludo,
    &checkers::Checkers,
    &reversi::Reversi,
    &dots::Dots,
    &grid::Gomoku,
    &grid::Four,
    &grid::TicTacToe,
];

pub fn all() -> &'static [&'static dyn BoardGame] {
    &GAMES
}

pub fn game(slug: &str) -> Option<&'static dyn BoardGame> {
    GAMES.iter().copied().find(|g| g.slug() == slug)
}
