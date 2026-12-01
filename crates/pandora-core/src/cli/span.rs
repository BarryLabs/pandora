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

        let seconds = match unit.trim() {
            "d" | "" => count * 24 * 60 * 60,
            "w" => count * 7 * 24 * 60 * 60,
            "h" => count * 60 * 60,
            "m" => count * 60,
            "s" => count,
            other => {
                return Err(format!(
                    "'{other}' is not a unit of time Pandora understands"
                ));
            }
        };

        Ok(Self(std::time::Duration::from_secs(seconds)))
    }
}
