use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DIFFICULTIES: [&str; 5] = ["Beginner", "Easy", "Medium", "Hard", "Expert"];

/// Puzzle count reported by engines that generate puzzles procedurally.
pub const UNLIMITED: u32 = 1_000_000;

/// A generated puzzle. `public` may be sent to the browser, `secret` never is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Puzzle {
    pub public: Value,
    pub secret: Value,
}

/// Server-owned facts about an attempt; the browser cannot write to it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub revealed: u32,
    pub found: Vec<String>,
    pub points: i64,
    pub solved: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct Check {
    pub solved: bool,
    pub conflicts: Vec<usize>,
    pub message: String,
    pub mistakes: u32,
}

#[derive(Debug, Default, Serialize)]
pub struct Hint {
    pub message: String,
    pub cells: Vec<usize>,
    /// Game specific data the board may apply.
    pub apply: Value,
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct GameError(pub String);

pub fn invalid<T>(msg: &str) -> Result<T, GameError> {
    Err(GameError(msg.to_string()))
}

pub fn parse<T: serde::de::DeserializeOwned>(value: &Value) -> Result<T, GameError> {
    serde_json::from_value(value.clone()).map_err(|_| GameError("Malformed game data".into()))
}

pub trait GameEngine: Send + Sync {
    fn slug(&self) -> &'static str;
    fn instructions(&self) -> &'static [&'static str];
    /// Number of distinct puzzles available at a difficulty.
    fn count(&self, _difficulty: u8) -> u32 {
        UNLIMITED
    }
    /// Deterministic for a given (difficulty, number).
    fn generate(&self, difficulty: u8, number: u32) -> Puzzle;
    /// Validates a submitted state. `prev` is the last saved state, used to count new mistakes.
    fn check(
        &self,
        puzzle: &Puzzle,
        progress: &mut Progress,
        prev: &Value,
        state: &Value,
    ) -> Result<Check, GameError>;
    fn hint(
        &self,
        puzzle: &Puzzle,
        progress: &mut Progress,
        state: &Value,
    ) -> Result<Hint, GameError>;
    /// Public data that depends on progress (for example revealed clues).
    fn view(&self, puzzle: &Puzzle, _progress: &Progress) -> Value {
        puzzle.public.clone()
    }
    /// Submissions which, applied in order, solve the puzzle.
    fn solution_moves(&self, puzzle: &Puzzle) -> Vec<Value>;
    /// Whether the accepted state should be saved as the board (false for one-off actions).
    fn saves_state(&self) -> bool {
        true
    }
}

pub fn rng(slug: &str, difficulty: u8, number: u32) -> ChaCha8Rng {
    // FNV-1a keeps the seed stable across Rust releases, unlike the std hasher.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in slug.bytes().chain([difficulty]).chain(number.to_le_bytes()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    ChaCha8Rng::seed_from_u64(h)
}

/// Orthogonal neighbours of cell `i` in a `w` by `h` grid.
pub fn neighbours(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (r, c) = ((i / w) as isize, (i % w) as isize);
    [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().filter_map(move |(dr, dc)| {
        let (nr, nc) = (r + dr, c + dc);
        (nr >= 0 && nc >= 0 && nr < h as isize && nc < w as isize)
            .then(|| nr as usize * w + nc as usize)
    })
}
