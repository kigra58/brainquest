use serde::Serialize;
use sqlx::SqlitePool;

/// Level thresholds: the table from the database, then a growing gap per level.
pub struct Levels {
    table: Vec<i64>,
    growth: i64,
}

#[derive(Debug, Serialize)]
pub struct LevelProgress {
    pub level: i64,
    pub total_xp: i64,
    pub into_level: i64,
    pub level_span: i64,
    pub to_next: i64,
    pub percent: i64,
}

impl Levels {
    pub fn new(table: Vec<i64>, growth: i64) -> Self {
        Self { table, growth: growth.max(0) }
    }

    pub async fn load(pool: &SqlitePool, growth: i64) -> sqlx::Result<Self> {
        let table = sqlx::query_scalar("SELECT total_xp FROM levels ORDER BY level")
            .fetch_all(pool)
            .await?;
        Ok(Self::new(table, growth))
    }

    pub fn progress(&self, xp: i64) -> LevelProgress {
        let mut level = 1;
        let mut floor = 0;
        let mut gap = 100;
        let ceiling = loop {
            let next = match self.table.get(level) {
                Some(&t) => t,
                None => floor + gap + self.growth,
            };
            if xp < next {
                break next;
            }
            gap = next - floor;
            floor = next;
            level += 1;
        };
        LevelProgress {
            level: level as i64,
            total_xp: xp,
            into_level: xp - floor,
            level_span: ceiling - floor,
            to_next: ceiling - xp,
            percent: (xp - floor) * 100 / (ceiling - floor).max(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_table_then_the_formula() {
        let l = Levels::new(vec![0, 100, 250, 450, 700, 1000, 1400, 1900, 2500, 3200], 100);
        for (xp, level) in [(0, 1), (99, 1), (100, 2), (249, 2), (3199, 9), (3200, 10)] {
            assert_eq!(l.progress(xp).level, level, "{xp}");
        }
        assert_eq!(l.progress(3200).to_next, 800);
        assert_eq!(l.progress(4000).level, 11);
        assert_eq!(l.progress(4000).to_next, 900);
    }
}
