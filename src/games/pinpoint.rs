//! Common Thread: guess the category behind clues that are revealed one at a time.
use super::*;
use serde::Deserialize;
use serde_json::{json, Value};

pub struct CommonThread;

const DATA: &str = include_str!("data/threads.txt");

#[derive(Deserialize)]
struct Secret {
    clues: Vec<String>,
    answers: Vec<String>,
    explanation: String,
}

#[derive(Deserialize)]
struct Guess {
    #[serde(default)]
    guess: String,
    #[serde(default)]
    reveal: bool,
}

/// Lines are `tier|answers;separated|five,clues|explanation`.
fn entries(difficulty: u8) -> impl Iterator<Item = Vec<&'static str>> {
    DATA.lines()
        .map(|l| l.split('|').collect::<Vec<_>>())
        .filter(move |f| f.len() == 4 && f[0].parse() == Ok(difficulty))
}

fn normalise(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !["a", "an", "the", "of", "things", "types"].contains(w))
        .map(|w| w.strip_suffix('s').unwrap_or(w))
        .collect::<Vec<_>>()
        .join(" ")
}

impl GameEngine for CommonThread {
    fn slug(&self) -> &'static str {
        "common-thread"
    }

    fn instructions(&self) -> &'static [&'static str] {
        &[
            "All five clues share one category. Name it.",
            "Each wrong guess (or Reveal) shows the next clue.",
            "The fewer clues you need, the higher your score.",
        ]
    }

    fn count(&self, difficulty: u8) -> u32 {
        entries(difficulty).count() as u32
    }

    fn generate(&self, difficulty: u8, number: u32) -> Puzzle {
        let list: Vec<_> = entries(difficulty).collect();
        let f = &list[(number as usize - 1) % list.len()];
        Puzzle {
            public: json!({"total": 5}),
            secret: json!({
                "answers": f[1].split(';').collect::<Vec<_>>(),
                "clues": f[2].split(',').collect::<Vec<_>>(),
                "explanation": f[3],
            }),
        }
    }

    fn view(&self, p: &Puzzle, progress: &Progress) -> Value {
        let Ok(s) = parse::<Secret>(&p.secret) else { return p.public.clone() };
        let shown = if progress.solved { 5 } else { (progress.revealed as usize + 1).min(5) };
        json!({
            "total": 5,
            "clues": &s.clues[..shown],
            "answer": progress.solved.then(|| s.answers[0].clone()),
            "explanation": progress.solved.then(|| s.explanation.clone()),
        })
    }

    fn check(
        &self,
        p: &Puzzle,
        progress: &mut Progress,
        _: &Value,
        state: &Value,
    ) -> Result<Check, GameError> {
        let s: Secret = parse(&p.secret)?;
        let g: Guess = parse(state)?;
        if progress.solved {
            return Ok(Check {
                solved: true,
                message: "Already solved.".into(),
                ..Check::default()
            });
        }
        let guess = normalise(&g.guess);
        if g.reveal && guess.is_empty() {
            progress.revealed = (progress.revealed + 1).min(4);
            return Ok(Check { message: "Next clue revealed.".into(), ..Check::default() });
        }
        if guess.is_empty() || g.guess.len() > 80 {
            return invalid("Type a guess first");
        }
        if s.answers.iter().any(|a| normalise(a) == guess) {
            progress.points = 100 - 20 * i64::from(progress.revealed);
            progress.solved = true;
            return Ok(Check { solved: true, message: s.explanation, ..Check::default() });
        }
        progress.revealed = (progress.revealed + 1).min(4);
        Ok(Check { message: "Not quite. Try again.".into(), mistakes: 1, ..Check::default() })
    }

    fn hint(&self, p: &Puzzle, _: &mut Progress, _: &Value) -> Result<Hint, GameError> {
        let s: Secret = parse(&p.secret)?;
        let words: Vec<String> = s.answers[0]
            .split_whitespace()
            .map(|w| format!("{}{}", &w[..1], "·".repeat(w.len() - 1)))
            .collect();
        Ok(Hint {
            message: format!("The answer looks like: {}", words.join("  ")),
            ..Hint::default()
        })
    }

    fn solution_moves(&self, p: &Puzzle) -> Vec<Value> {
        let answer = p.secret["answers"][0].clone();
        vec![json!({ "guess": answer })]
    }

    fn saves_state(&self) -> bool {
        false
    }
}
