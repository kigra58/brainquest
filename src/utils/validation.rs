use crate::errors::{AppError, AppResult};

pub fn username(value: &str) -> AppResult<&str> {
    let v = value.trim();
    let ok = (3..=24).contains(&v.len())
        && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    ok.then_some(v).ok_or_else(|| {
        AppError::bad("Display name must be 3 to 24 letters, digits, hyphens or underscores")
    })
}

pub fn email(value: &str) -> AppResult<String> {
    let v = value.trim().to_lowercase();
    let ok = v.len() <= 254
        && !v.chars().any(char::is_whitespace)
        && v.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.contains('@')
                && domain.split('.').count() >= 2
                && domain.split('.').all(|part| !part.is_empty())
        });
    ok.then_some(v).ok_or_else(|| AppError::bad("Enter a valid email address"))
}

pub fn password(value: &str) -> AppResult<()> {
    let ok = (10..=128).contains(&value.len())
        && value.chars().any(char::is_alphabetic)
        && value.chars().any(|c| !c.is_alphabetic());
    ok.then_some(()).ok_or_else(|| {
        AppError::bad("Password needs 10 to 128 characters with letters and a number or symbol")
    })
}

pub fn timezone(value: &str) -> AppResult<&str> {
    value.parse::<chrono_tz::Tz>().map(|_| value).map_err(|_| AppError::bad("Unknown timezone"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn validates_input() {
        assert!(super::email("a@b.co").is_ok());
        for bad in ["a", "a@b", "a b@c.de", "@c.de", "a@.de"] {
            assert!(super::email(bad).is_err(), "{bad}");
        }
        assert!(super::password("longenough1").is_ok());
        assert!(super::password("short1").is_err());
        assert!(super::username("me@x.com").is_err());
    }
}
