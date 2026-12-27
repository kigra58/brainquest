//! Independent puzzle engines. Nothing here knows about HTTP or the database.
pub mod crown_grid;
pub mod letter_trail;
pub mod pinpoint;
pub mod quiltwork;
pub mod sol_luna;
pub mod sudoku;
pub mod sumbreak;
pub mod trailline;
mod traits;
pub mod word_rungs;

pub use traits::*;

static ENGINES: [&dyn GameEngine; 9] = [
    &crown_grid::CrownGrid,
    &sol_luna::SolLuna,
    &pinpoint::CommonThread,
    &word_rungs::WordRungs,
    &trailline::Trailline,
    &sudoku::Sixfold,
    &quiltwork::Quiltwork,
    &letter_trail::LetterTrail,
    &sumbreak::Sumbreak,
];

pub fn all() -> &'static [&'static dyn GameEngine] {
    &ENGINES
}

pub fn engine(slug: &str) -> Option<&'static dyn GameEngine> {
    ENGINES.iter().copied().find(|e| e.slug() == slug)
}

#[cfg(test)]
mod tests;
