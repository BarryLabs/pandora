//! Exclude patterns: which save files are left out of a backup.

use super::Path;

/// Match `text` against a glob. `*` matches any run of characters, `?` matches
/// exactly one, and the whole text has to be consumed.
pub(super) fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();

    // Greedy matching with one backtrack point: the most recent `*`. Each
    // mismatch rewinds to just after that `*` and lets it absorb one more
    // character. This is O(pattern * text) worst case, with no allocation.
    let (mut p, mut t) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;

    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some((p, t));
            p += 1;
        } else if let Some((star_p, star_t)) = star {
            p = star_p + 1;
            t = star_t + 1;
            star = Some((star_p, star_t + 1));
        } else {
            return false;
        }
    }

    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}

/// Check whether a path matches any of the exclude patterns.
///
/// The path is matched relative to the backup root, so a pattern never matches
/// a parent folder. A pattern without wildcards is a substring match; one with
/// `*` or `?` is a glob.
#[must_use]
pub fn should_exclude(relative: &Path, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return false;
    }

    let rel = relative.to_string_lossy().replace('\\', "/");
    let components: Vec<&str> = rel.split('/').filter(|c| !c.is_empty()).collect();

    patterns.iter().any(|pattern| {
        let pattern = pattern.trim();
        if pattern.is_empty() {
            return false;
        }

        if pattern.contains('*') || pattern.contains('?') {
            glob_match(pattern, &rel) || components.iter().any(|c| glob_match(pattern, c))
        } else {
            rel.contains(pattern)
        }
    })
}
