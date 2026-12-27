//! Difficulty unlocking rules.
use crate::games::DIFFICULTIES;

/// Completions of a tier needed to open the next one.
pub const REQUIRED: [u32; 4] = [3, 5, 7, 10];
/// Games a visitor can try without an account (Beginner only).
pub const GUEST_GAMES: [&str; 3] = ["crown-grid", "sol-luna", "sixfold"];

pub fn highest_unlocked(completed: [u32; 5]) -> u8 {
    REQUIRED.iter().zip(completed).take_while(|(need, have)| have >= *need).count() as u8
}

pub fn requirement(difficulty: u8) -> String {
    match difficulty.checked_sub(1) {
        Some(prev) => format!(
            "Complete {} {} puzzles to unlock",
            REQUIRED[usize::from(prev)],
            DIFFICULTIES[usize::from(prev)]
        ),
        None => "Always open".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_open_in_order() {
        assert_eq!(highest_unlocked([0; 5]), 0);
        assert_eq!(highest_unlocked([3, 0, 0, 0, 0]), 1);
        assert_eq!(highest_unlocked([2, 9, 9, 9, 0]), 0);
        assert_eq!(highest_unlocked([3, 5, 7, 10, 0]), 4);
    }
}
