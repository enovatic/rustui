//! Valeurs lues dans les lignes, et leur ordre : d'après `sortFns` de TanStack Table (MIT).

use crate::date::Date;
use crate::overlay::dom::num;
use std::cmp::Ordering;
use std::fmt;

/// Valeur d'une cellule, telle que la lisent le tri, les filtres et le presse-papiers.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum CellValue {
    #[default]
    Empty,
    Text(String),
    Number(f64),
    Bool(bool),
    Date(Date),
    List(Vec<CellValue>),
}

impl CellValue {
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(*number),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_date(&self) -> Option<Date> {
        match self {
            Self::Date(date) => Some(*date),
            _ => None,
        }
    }

    /// Éléments d'une liste, vide pour une autre valeur.
    pub fn items(&self) -> &[CellValue] {
        match self {
            Self::List(items) => items,
            _ => &[],
        }
    }
}

/// Écriture JavaScript de la valeur ; rien pour une valeur vide.
impl fmt::Display for CellValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => Ok(()),
            Self::Text(text) => f.write_str(text),
            Self::Number(number) => f.write_str(&num(*number)),
            Self::Bool(value) => write!(f, "{value}"),
            Self::Date(date) => f.write_str(&date.format("yyyy-MM-dd")),
            Self::List(items) => {
                for (at, item) in items.iter().enumerate() {
                    if at > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{item}")?;
                }
                Ok(())
            }
        }
    }
}

macro_rules! from_number {
    ($($kind:ty),+) => {
        $(impl From<$kind> for CellValue {
            fn from(value: $kind) -> Self {
                Self::Number(value as f64)
            }
        })+
    };
}
from_number!(f64, f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl From<String> for CellValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for CellValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<bool> for CellValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<Date> for CellValue {
    fn from(value: Date) -> Self {
        Self::Date(value)
    }
}

impl<T: Into<CellValue>> From<Option<T>> for CellValue {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Empty, Into::into)
    }
}

impl<T: Into<CellValue>> From<Vec<T>> for CellValue {
    fn from(value: Vec<T>) -> Self {
        Self::List(value.into_iter().map(Into::into).collect())
    }
}

/// Comparaison employée pour trier une colonne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortBy {
    /// Choisie d'après les premières lignes.
    #[default]
    Auto,
    /// Les nombres contenus dans un texte comptent comme des nombres, sans tenir compte des majuscules.
    Alphanumeric,
    AlphanumericCaseSensitive,
    Text,
    TextCaseSensitive,
    /// Ordre naturel de la valeur.
    Basic,
}

impl SortBy {
    /// Comparaison qui convient aux valeurs données, celles des dix premières lignes.
    pub(super) fn guess<'a>(values: impl Iterator<Item = &'a CellValue>) -> Self {
        let mut is_text = false;
        for value in values {
            match value {
                CellValue::Date(_) => return Self::Basic,
                CellValue::Text(text) if text.bytes().any(|byte| byte.is_ascii_digit()) => return Self::Alphanumeric,
                CellValue::Text(_) => is_text = true,
                _ => {}
            }
        }
        if is_text { Self::Text } else { Self::Basic }
    }

    pub(super) fn compare(self, a: &CellValue, b: &CellValue) -> Ordering {
        match self {
            Self::Auto | Self::Basic => basic(a, b),
            Self::Text => units(&text(a).to_lowercase(), &text(b).to_lowercase()),
            Self::TextCaseSensitive => units(&text(a), &text(b)),
            Self::Alphanumeric => alphanumeric(&text(a).to_lowercase(), &text(b).to_lowercase()),
            Self::AlphanumericCaseSensitive => alphanumeric(&text(a), &text(b)),
        }
    }
}

/// Texte comparé : seuls les textes et les nombres en ont un.
fn text(value: &CellValue) -> String {
    match value {
        CellValue::Text(text) => text.clone(),
        CellValue::Number(number) if number.is_finite() => num(*number),
        _ => String::new(),
    }
}

/// Ordre des textes en JavaScript, celui de leurs unités UTF-16.
fn units(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// Les valeurs vides viennent avant les autres. JavaScript, lui, ne leur donne pas d'ordre défini.
fn basic(a: &CellValue, b: &CellValue) -> Ordering {
    let rank = |value: &CellValue| match value {
        CellValue::Empty => 0,
        CellValue::Bool(_) => 1,
        CellValue::Number(_) => 2,
        CellValue::Date(_) => 3,
        CellValue::Text(_) => 4,
        CellValue::List(_) => 5,
    };
    match (a, b) {
        (CellValue::Bool(a), CellValue::Bool(b)) => a.cmp(b),
        (CellValue::Number(a), CellValue::Number(b)) => a.total_cmp(b),
        (CellValue::Date(a), CellValue::Date(b)) => a.cmp(b),
        (CellValue::Text(a), CellValue::Text(b)) => units(a, b),
        (CellValue::List(a), CellValue::List(b)) => {
            a.iter().zip(b).map(|(a, b)| basic(a, b)).find(|order| order.is_ne()).unwrap_or(a.len().cmp(&b.len()))
        }
        _ => rank(a).cmp(&rank(b)),
    }
}

/// Compare deux textes morceau par morceau, chiffres d'un côté et lettres de l'autre.
fn alphanumeric(a: &str, b: &str) -> Ordering {
    let (a, b) = (chunks(a), chunks(b));
    for (a, b) in a.iter().zip(&b) {
        let order = match (a, b) {
            (Chunk::Letters(a), Chunk::Letters(b)) => units(a, b),
            (Chunk::Digits(a), Chunk::Digits(b)) => {
                let (a, b) = (a.trim_start_matches('0'), b.trim_start_matches('0'));
                a.len().cmp(&b.len()).then_with(|| a.cmp(b))
            }
            (Chunk::Digits(_), Chunk::Letters(_)) => Ordering::Greater,
            (Chunk::Letters(_), Chunk::Digits(_)) => Ordering::Less,
        };
        if order.is_ne() {
            return order;
        }
    }
    a.len().cmp(&b.len())
}

enum Chunk<'a> {
    Digits(&'a str),
    Letters(&'a str),
}

fn chunks(text: &str) -> Vec<Chunk<'_>> {
    let mut chunks = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.bytes().next() {
        let digits = first.is_ascii_digit();
        let end = rest.bytes().position(|byte| byte.is_ascii_digit() != digits).unwrap_or(rest.len());
        let (chunk, after) = rest.split_at(end);
        chunks.push(if digits { Chunk::Digits(chunk) } else { Chunk::Letters(chunk) });
        rest = after;
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(by: SortBy, values: &[&str]) -> Vec<String> {
        let mut values: Vec<CellValue> = values.iter().map(|value| CellValue::from(*value)).collect();
        values.sort_by(|a, b| by.compare(a, b));
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn numbers_inside_text_count_as_numbers() {
        assert_eq!(sorted(SortBy::Alphanumeric, &["item 10", "Item 2", "item 02b"]), ["Item 2", "item 02b", "item 10"]);
        assert_eq!(sorted(SortBy::Alphanumeric, &["a1", "a", "1", "ab"]), ["a", "a1", "ab", "1"]);
    }

    #[test]
    fn guess_follows_the_first_values() {
        let guess = |values: &[CellValue]| SortBy::guess(values.iter());
        assert_eq!(guess(&["Nick".into(), "Liam".into()]), SortBy::Text);
        assert_eq!(guess(&["Nick".into(), "Area 51".into()]), SortBy::Alphanumeric);
        assert_eq!(guess(&[3.into(), 4.5.into()]), SortBy::Basic);
        assert_eq!(guess(&[]), SortBy::Basic);
    }

    #[test]
    fn values_print_like_javascript() {
        assert_eq!(CellValue::from(5143.0).to_string(), "5143");
        assert_eq!(CellValue::from(vec!["a", "b"]).to_string(), "a,b");
        assert_eq!(CellValue::from(None::<bool>).to_string(), "");
    }
}
