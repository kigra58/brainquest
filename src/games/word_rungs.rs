//! Word Rungs: a ladder of four letter words, each one letter away from the last.
use super::*;
use rand::{seq::SliceRandom, Rng};
use serde::Deserialize;
use serde_json::{json, Value};

pub struct WordRungs;

const DATA: &str = include_str!("data/rungs.txt");

#[derive(Deserialize)]
struct State {
    words: Vec<String>,
}

fn words() -> Vec<(&'static str, &'static str)> {
    DATA.lines().filter_map(|l| l.split_once(':')).collect()
}

fn one_apart(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).filter(|(x, y)| x != y).count() == 1
}

fn entered(state: &Value, len: usize) -> Vec<String> {
    let mut words = parse::<State>(state).map(|s| s.words).unwrap_or_default();
    words.resize(len, String::new());
    words.iter().map(|w| w.trim().to_uppercase()).collect()
}

impl GameEngine for WordRungs {
    fn slug(&self) -> &'static str {
        "word-rungs"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "Answer each clue with a four letter word.",
            "Every rung differs from the one above by exactly one letter.",
            "The first and last words are given.",
        ]
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let list = words();
        let rungs = 4 + usize::from(difficulty);
        let mut rng = rng(self.slug(), difficulty, number);
        let ladder = loop {
            let mut path = vec![rng.gen_range(0..list.len())];
            while path.len() < rungs {
                let tail = list[*path.last().expect("non-empty")].0;
                // Avoid shortcuts so the ladder keeps moving forward.
                let options: Vec<usize> = (0..list.len())
                    .filter(|&i| !path.contains(&i) && one_apart(tail, list[i].0))
                    .filter(|&i| {
                        path[..path.len() - 1].iter().all(|&p| !one_apart(list[p].0, list[i].0))
                    })
                    .collect();
                let Some(&next) = options.choose(&mut rng) else { break };
                path.push(next);
            }
            if path.len() == rungs {
                break path;
            }
        };
        let answers: Vec<&str> = ladder.iter().map(|&i| list[i].0).collect();
        let clues: Vec<&str> = ladder.iter().map(|&i| list[i].1).collect();
        Puzzle {
            public: json!({"first": answers[0], "last": answers[rungs - 1], "clues": clues}),
            secret: json!(answers),
        }
    }

    fn check(
        &self,
        p: &Puzzle,
        _: &mut Progress,
        prev: &Value,
        state: &Value,
    ) -> Result<Check, GameError> {
        let answers: Vec<String> = parse(&p.secret)?;
        let s: State = parse(state)?;
        if s.words.len() != answers.len() || s.words.iter().any(|w| w.len() > 8) {
            return invalid("Ladder does not match the puzzle");
        }
        let now = entered(state, answers.len());
        let before = entered(prev, answers.len());
        let bad: Vec<usize> =
            (0..answers.len()).filter(|&i| !now[i].is_empty() && now[i] != answers[i]).collect();
        let mistakes = bad.iter().filter(|&&i| now[i] != before[i]).count() as u32;
        let solved = now == answers;
        let dictionary = words();
        let message = if solved {
            "You reached the top of the ladder.".into()
        } else if let Some(&i) = bad.first() {
            if !dictionary.iter().any(|w| w.0 == now[i]) {
                format!("{} is not in the word list", now[i])
            } else {
                format!("{} does not answer clue {}", now[i], i + 1)
            }
        } else {
            format!("{} rungs to fill", now.iter().filter(|w| w.is_empty()).count())
        };
        Ok(Check { solved, conflicts: bad, message, mistakes })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, state: &Value) -> Result<Hint, GameError> {
        let answers: Vec<String> = parse(&p.secret)?;
        let now = entered(state, answers.len());
        let i = (1..answers.len() - 1)
            .find(|&i| now[i] != answers[i])
            .ok_or_else(|| GameError("Every rung is filled".into()))?;
        Ok(Hint {
            message: format!("Rung {} starts with {}.", i + 1, &answers[i][..2]),
            cells: vec![i],
            apply: Value::Null,
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        vec![json!({ "words": p.secret })]
    }
}
