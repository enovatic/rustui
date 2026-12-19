//! Recherche d'emojis par nom, mot-clé ou code court.

use super::data::EmojiPickerEmoji;
use std::cmp::Reverse;
use std::sync::Arc;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Textes d'un emoji, prêts à être comparés.
#[derive(Clone, Debug)]
pub(super) struct SearchIndex {
    label: String,
    words: Vec<String>,
    tags: Vec<String>,
    shortcodes: Vec<String>,
}

/// Sans accents ni majuscules, les hiraganas écrits en katakanas : ねこ trouve ネコ.
fn fold(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    let plain: String = text.nfkd().filter(|c| !is_combining_mark(*c)).collect();
    let katakana = |c: char| match c {
        '\u{3041}'..='\u{3096}' => char::from_u32(u32::from(c) + 0x60).unwrap_or(c),
        _ => c,
    };
    plain.to_lowercase().chars().map(katakana).collect()
}

/// Espaces au sens de `\s` en JavaScript.
fn is_space(c: char) -> bool {
    c != '\u{85}' && c.is_whitespace() || c == '\u{feff}'
}

impl SearchIndex {
    fn of(emoji: &EmojiPickerEmoji) -> &Self {
        emoji.index.get_or_init(|| {
            let label = fold(&emoji.label);
            let words = label.split(|c| is_space(c) || matches!(c, ':' | ',' | '-'));
            Self {
                words: words.filter(|word| !word.is_empty()).map(String::from).collect(),
                tags: emoji.tags.iter().map(|tag| fold(tag)).collect(),
                shortcodes: emoji.shortcodes.iter().map(|code| fold(code)).collect(),
                label,
            }
        })
    }

    /// Meilleure correspondance d'un mot : exacte, puis au début, puis au milieu ; un nom ou un code avant un mot-clé.
    fn score(&self, term: &str) -> u32 {
        let code = |code: &String| match code {
            code if code == term => 100,
            code if code.starts_with(term) => 80,
            code if code.contains(term) => 30,
            _ => 0,
        };
        let tag = |tag: &String| match tag {
            tag if tag == term => 60,
            tag if tag.starts_with(term) => 50,
            tag if tag.contains(term) => 20,
            _ => 0,
        };
        let name = match &self.label {
            label if label == term => 100,
            label if label.starts_with(term) => 75,
            _ if self.words.iter().any(|word| word.starts_with(term)) => 70,
            _ => 0,
        };
        let best = self.shortcodes.iter().map(code).chain(self.tags.iter().map(tag)).fold(name, u32::max);
        if best == 0 && self.label.contains(term) { 35 } else { best }
    }
}

/// Classe les emojis selon une recherche.
///
/// Chaque mot doit figurer dans le nom, un mot-clé ou un code. Les deux-points autour d'un code sont ignorés :
/// `:thumbsup:` fonctionne. À égalité, l'ordre de départ est gardé.
pub fn search_emojis(emojis: &[Arc<EmojiPickerEmoji>], query: &str) -> Vec<Arc<EmojiPickerEmoji>> {
    let folded = fold(query).replace(':', " ");
    let terms: Vec<_> = folded.split(is_space).filter(|term| !term.is_empty()).collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let exact = query.trim_matches(is_space);
    let score = |emoji: &Arc<EmojiPickerEmoji>| {
        if emoji.matches(exact) {
            return Some(1000);
        }
        let index = SearchIndex::of(emoji);
        terms.iter().map(|term| Some(index.score(term)).filter(|score| *score > 0)).sum::<Option<u32>>()
    };
    let mut scored: Vec<_> = emojis.iter().filter_map(|emoji| Some((score(emoji)?, emoji))).collect();
    scored.sort_by_key(|(score, _)| Reverse(*score));
    scored.into_iter().map(|(_, emoji)| Arc::clone(emoji)).collect()
}

#[cfg(test)]
mod tests {
    use super::super::data::EmojiPickerData;
    use super::search_emojis;
    use serde_json::{Value, json};

    /// Lecture et recherches de l'original, relevées par `tools/parity/emoji-reference.mjs`. `EMOJI_REFERENCE` donne
    /// un relevé complet à la place du jeu versionné.
    #[test]
    fn reads_and_finds_like_the_original() {
        let full = std::env::var("EMOJI_REFERENCE").ok().map(|path| std::fs::read_to_string(path).unwrap());
        let cases: Vec<Value> = serde_json::from_str(full.as_deref().unwrap_or(include_str!("fixtures.json"))).unwrap();
        for case in &cases {
            let locale = case["locale"].as_str().unwrap();
            let codes: Vec<&str> = case["codes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            let messages = case["messages"].as_str();
            let data =
                EmojiPickerData::from_emojibase(locale, case["data"].as_str().unwrap(), messages, &codes).unwrap();
            assert_eq!(json!(data.categories), case["categories"], "{locale}");
            let wanted = case["emojis"].as_array().unwrap();
            assert_eq!(data.emojis.len(), wanted.len(), "{locale}");
            for (emoji, wanted) in data.emojis.iter().zip(wanted) {
                assert_eq!(
                    json!([emoji.id, emoji.emoji, emoji.label, emoji.tags, emoji.shortcodes, emoji.category]),
                    { json!(wanted.as_array().unwrap()[..6]) }
                );
                assert_eq!(Some(emoji.version), wanted[6].as_f64(), "{}", emoji.id);
                assert_eq!(json!(emoji.skins), wanted[7], "{}", emoji.id);
                assert_eq!(emoji.skin_version, wanted[8].as_f64(), "{}", emoji.id);
            }
            for search in case["searches"].as_array().unwrap() {
                let query = search[0].as_str().unwrap();
                let found: Vec<_> = search_emojis(&data.emojis, query).iter().map(|emoji| emoji.id.clone()).collect();
                assert_eq!(json!(found), search[1], "{locale} : {query}");
            }
        }
    }
}
