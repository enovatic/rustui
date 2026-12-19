//! Pertinence d'un texte pour une recherche, calculée comme le fait cmdk (MIT, Paco Coursey).

use std::collections::HashMap;

const CONTINUES: f64 = 1.0;
const STARTS_SPACED_WORD: f64 = 0.9;
const STARTS_MARKED_WORD: f64 = 0.8;
const ELSEWHERE: f64 = 0.17;
const SWAPPED: f64 = 0.1;
const SKIPPED: f64 = 0.999;
const OTHER_CASE: f64 = 0.9999;
const UNFINISHED: f64 = 0.99;

fn is_mark(c: char) -> bool {
    matches!(c, '\\' | '/' | '_' | '+' | '.' | '#' | '"' | '@' | '[' | '(' | '{' | '&')
}

fn is_gap(c: char) -> bool {
    c.is_whitespace() || c == '-'
}

struct Text {
    raw: Vec<char>,
    folded: Vec<char>,
}

impl Text {
    fn new(text: &str) -> Self {
        let raw: Vec<char> = text.chars().collect();
        let fold = |c: &char| if is_gap(*c) { ' ' } else { c.to_lowercase().next().unwrap_or(*c) };
        Self { folded: raw.iter().map(fold).collect(), raw }
    }
}

/// Note entre 0 (aucun rapport) et 1 (texte identique).
pub(crate) fn score(text: &str, query: &str, keywords: &[String]) -> f64 {
    let text = if keywords.is_empty() { text.to_string() } else { format!("{text} {}", keywords.join(" ")) };
    best(&Text::new(&text), &Text::new(query), 0, 0, &mut HashMap::new())
}

fn best(text: &Text, query: &Text, from: usize, typed: usize, seen: &mut HashMap<(usize, usize), f64>) -> f64 {
    if typed == query.raw.len() {
        return if from == text.raw.len() { CONTINUES } else { UNFINISHED };
    }
    if let Some(known) = seen.get(&(from, typed)) {
        return *known;
    }
    let wanted = query.folded[typed];
    let skipped = |range: &[char], counts: fn(char) -> bool| {
        let count = range.iter().filter(|c| counts(**c)).count();
        SKIPPED.powi(i32::try_from(count).unwrap_or(i32::MAX))
    };
    let mut highest = 0.0;
    for at in (from..text.folded.len()).filter(|at| text.folded[*at] == wanted) {
        let mut value = best(text, query, at + 1, typed + 1, seen);
        if value > highest {
            let before = at.checked_sub(1).map(|i| text.raw[i]);
            if at == from {
                value *= CONTINUES;
            } else if before.is_some_and(is_mark) {
                value *= STARTS_MARKED_WORD;
                if from > 0 {
                    value *= skipped(&text.raw[from..at - 1], is_mark);
                }
            } else if before.is_some_and(is_gap) {
                value *= STARTS_SPACED_WORD;
                if from > 0 {
                    value *= skipped(&text.raw[from..at - 1], is_gap);
                }
            } else {
                value *= ELSEWHERE;
                if from > 0 {
                    value *= skipped(&text.raw[from..at], |_| true);
                }
            }
            if text.raw[at] != query.raw[typed] {
                value *= OTHER_CASE;
            }
        }
        // Deux lettres interverties, ou une lettre doublée par erreur.
        let before = at.checked_sub(1).map(|i| text.folded[i]);
        let next = query.folded.get(typed + 1).copied();
        let swapped = value < SWAPPED && before == next;
        if swapped || (next == Some(wanted) && before != Some(wanted)) {
            let other = best(text, query, at + 1, typed + 2, seen) * SWAPPED;
            if other > value {
                value = other;
            }
        }
        if value > highest {
            highest = value;
        }
    }
    seen.insert((from, typed), highest);
    highest
}

#[cfg(test)]
mod tests {
    use super::score;

    /// Notes relevées avec `command-score` de cmdk 1.1.1.
    #[test]
    fn same_scores_as_cmdk() {
        for (text, query, expected) in include!("score_reference.in") {
            let found = score(text, query, &[]);
            assert!((found - expected).abs() < 1e-12, "{text} / {query} : {found} au lieu de {expected}");
        }
    }
}
