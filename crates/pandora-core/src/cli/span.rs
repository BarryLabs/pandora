//! Spans of time such as `30d` or `12h`, as typed on the command line.

use anyhow::Result;

/// A span of time, like `7d`, `12h`, `30m` or `2w`.
///
/// A plain number is read as a number of days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span(pub std::time::Duration);

impl std::str::FromStr for Span {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        if text.is_empty() {
            return Err("a span of time cannot be empty".to_string());
        }

        let (number, unit) = text
            .find(|c: char| !c.is_ascii_digit())
            .map_or((text, "d"), |at| text.split_at(at));

        let count: u64 = number
            .parse()
            .map_err(|_| format!("'{text}' is not a span of time Pandora understands"))?;

        let per_unit: u64 = match unit.trim() {
            "d" | "" => 24 * 60 * 60,
            "w" => 7 * 24 * 60 * 60,
            "h" => 60 * 60,
            "m" => 60,
            "s" => 1,
            other => {
                return Err(format!(
                    "'{other}' is not a unit of time Pandora understands"
                ));
            }
        };

        let seconds = count
            .checked_mul(per_unit)
            .ok_or_else(|| format!("'{text}' is too long a span of time for Pandora to handle"))?;

        Ok(Self(std::time::Duration::from_secs(seconds)))
    }
}

#[cfg(test)]
mod tests {
    use super::Span;

    #[test]
    fn a_huge_span_is_an_error_not_a_panic() {
        for text in [
            "999999999999999999w",
            "18446744073709551615d",
            "99999999999999999999999999999s",
        ] {
            assert!(text.parse::<Span>().is_err(), "{text} should be refused");
        }
    }

    #[test]
    fn ordinary_spans_still_parse() {
        assert_eq!("7d".parse::<Span>().unwrap().0.as_secs(), 7 * 86_400);
        assert_eq!("2w".parse::<Span>().unwrap().0.as_secs(), 14 * 86_400);
        assert_eq!("12h".parse::<Span>().unwrap().0.as_secs(), 43_200);
        assert_eq!("30".parse::<Span>().unwrap().0.as_secs(), 30 * 86_400);
    }
}
