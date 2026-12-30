//! Text helpers shared by the pages. In a template: `{{ "day streak"|caps }}`.

/// Capitalises the first letter of every word, hyphenated parts included.
/// Other letters are left alone, so "XP" stays "XP".
pub fn title_case(text: &str) -> String {
    let mut start = true;
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if start {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        start = c == ' ' || c == '-';
    }
    out
}

/// The same helper as an Askama filter.
pub fn caps<T: std::fmt::Display>(text: T, _: &dyn askama::Values) -> askama::Result<String> {
    Ok(title_case(&text.to_string()))
}

#[cfg(test)]
mod tests {
    use super::title_case;

    #[test]
    fn capitalises_every_word() {
        assert_eq!(title_case("12-week activity"), "12-Week Activity");
        assert_eq!(title_case("day streak"), "Day Streak");
        assert_eq!(title_case("XP progress"), "XP Progress");
        assert_eq!(title_case(""), "");
    }
}
