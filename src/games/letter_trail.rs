//! Letter Trail: trace words through neighbouring letters.
use super::*;
use rand::{seq::SliceRandom, Rng};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

pub struct LetterTrail;

const DATA: &str = include_str!("data/words.txt");

struct Lexicon {
    words: Vec<String>,
    set: HashSet<String>,
    prefixes: HashSet<String>,
}

static LEXICON: LazyLock<Lexicon> = LazyLock::new(|| {
    let mut words: Vec<String> = DATA
        .split_whitespace()
        .chain(include_str!("data/rungs.txt").lines().filter_map(|l| l.split(':').next()))
        .map(str::to_uppercase)
        .filter(|w| w.len() >= 3)
        .collect();
    words.sort();
    words.dedup();
    let prefixes = words.iter().flat_map(|w| (1..=w.len()).map(|n| w[..n].to_string())).collect();
    Lexicon { set: words.iter().cloned().collect(), words, prefixes }
});

#[derive(Deserialize)]
struct Board {
    size: usize,
    letters: Vec<String>,
    goal: usize,
}

#[derive(Deserialize)]
struct Trace {
    path: Vec<usize>,
}

fn touching(a: usize, b: usize, n: usize) -> bool {
    a != b && (a / n).abs_diff(b / n) <= 1 && (a % n).abs_diff(b % n) <= 1
}

/// Every dictionary word that can be traced, with one path each.
fn find_all(letters: &[u8], n: usize) -> BTreeMap<String, Vec<usize>> {
    fn go(
        letters: &[u8],
        n: usize,
        path: &mut Vec<usize>,
        word: &mut String,
        out: &mut BTreeMap<String, Vec<usize>>,
    ) {
        if !LEXICON.prefixes.contains(word) {
            return;
        }
        if word.len() >= 3 && LEXICON.set.contains(word) {
            out.entry(word.clone()).or_insert_with(|| path.clone());
        }
        let last = *path.last().expect("non-empty");
        for i in 0..letters.len() {
            if touching(last, i, n) && !path.contains(&i) {
                path.push(i);
                word.push(letters[i] as char);
                go(letters, n, path, word, out);
                word.pop();
                path.pop();
            }
        }
    }
    let mut out = BTreeMap::new();
    for i in 0..letters.len() {
        go(letters, n, &mut vec![i], &mut (letters[i] as char).to_string(), &mut out);
    }
    out
}

/// Lays a word along a random walk, reusing matching letters.
fn plant(grid: &mut [u8], n: usize, word: &[u8], rng: &mut ChaCha8Rng) {
    let mut path: Vec<usize> = Vec::new();
    for &ch in word {
        let options: Vec<usize> = (0..grid.len())
            .filter(|&i| path.last().is_none_or(|&l| touching(l, i, n)) && !path.contains(&i))
            .filter(|&i| grid[i] == 0 || grid[i] == ch)
            .collect();
        let Some(&i) = options.choose(rng) else { return };
        path.push(i);
        grid[i] = ch;
    }
}

fn letters_of(b: &Board) -> Vec<u8> {
    b.letters.iter().filter_map(|s| s.bytes().next()).collect()
}

impl GameEngine for LetterTrail {
    fn slug(&self) -> &'static str {
        "letter-trail"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Trace words of three or more letters through touching squares, diagonals included.",
            "A square can be used once per word, and each word scores once.",
            "Drag across letters, or select them one by one and press Enter.",
            "Longer words and harder tiers score more.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let d = usize::from(difficulty);
        let n = [4, 4, 5, 5, 6][d];
        let goal = [4, 6, 9, 12, 16][d];
        let mut rng = rng(self.slug(), difficulty, number);
        let long: Vec<&String> = LEXICON.words.iter().filter(|w| w.len() >= 5).collect();
        const FILLER: &[u8] = b"EEEEAAAAIIIOOOUURRRSSSTTTLLNNNDDGMHPCBFWKY";
        loop {
            let mut grid = vec![0u8; n * n];
            for _ in 0..n {
                let word = long[rng.gen_range(0..long.len())];
                plant(&mut grid, n, word.as_bytes(), &mut rng);
            }
            for cell in grid.iter_mut().filter(|c| **c == 0) {
                *cell = FILLER[rng.gen_range(0..FILLER.len())];
            }
            let found = find_all(&grid, n);
            if found.len() >= goal * 2 {
                let letters: Vec<String> = grid.iter().map(|&c| (c as char).to_string()).collect();
                return Puzzle {
                    public: json!({"size": n, "letters": letters, "goal": goal,
                                   "multiplier": d + 1}),
                    secret: json!(found),
                };
            }
        }
    }

    fn view(&self, p: &Puzzle, progress: &Progress) -> Value {
        let mut v = p.public.clone();
        v["found"] = json!(progress.found);
        v["points"] = json!(progress.points);
        v
    }

    fn check(
        &self,
        p: &Puzzle,
        progress: &mut Progress,
        _: &Value,
        state: &Value,
    ) -> Result<Check, GameError> {
        let b: Board = parse(&p.public)?;
        let t: Trace = parse(state)?;
        let letters = letters_of(&b);
        let mut seen = HashSet::new();
        let legal = t.path.iter().all(|&i| i < letters.len() && seen.insert(i))
            && t.path.windows(2).all(|w| touching(w[0], w[1], b.size));
        if !legal || t.path.is_empty() {
            return invalid("Letters must touch and be used once");
        }
        let word: String = t.path.iter().map(|&i| letters[i] as char).collect();
        let message = if word.len() < 3 {
            "Words need at least three letters".to_string()
        } else if progress.found.contains(&word) {
            format!("{word} was already found")
        } else if !LEXICON.set.contains(&word) {
            format!("{word} is not in the word list")
        } else {
            let tier = p.public["multiplier"].as_i64().unwrap_or(1);
            let points = (word.len() as i64 - 2) * tier;
            progress.points += points;
            progress.found.push(word.clone());
            format!("{word} +{points}")
        };
        progress.solved = progress.found.len() >= b.goal;
        Ok(Check { solved: progress.solved, message, ..Check::default() })
    }

    fn hint(&self, p: &Puzzle, progress: &mut Progress, _: &Value) -> Result<Hint, GameError> {
        let all: BTreeMap<String, Vec<usize>> = parse(&p.secret)?;
        let (word, path) = all
            .iter()
            .filter(|(w, _)| !progress.found.contains(w))
            .max_by_key(|(w, _)| w.len())
            .ok_or_else(|| GameError("You found every word".into()))?;
        Ok(Hint {
            message: format!("A {} letter word starts at the highlighted square.", word.len()),
            cells: vec![path[0]],
            apply: Value::Null,
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        let all: BTreeMap<String, Vec<usize>> = parse(&p.secret).unwrap_or_default();
        let goal = p.public["goal"].as_u64().unwrap_or(0) as usize;
        all.values().take(goal).map(|path| json!({ "path": path })).collect()
    }

    fn saves_state(&self) -> bool {
        false
    }
}
