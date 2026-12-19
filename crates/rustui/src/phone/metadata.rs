//! Plans de numérotation des pays.

use super::data::{CALLING_CODES, COUNTRIES, SHARED};
use regex_lite::Regex;
use std::cell::RefCell;
use std::collections::HashMap;

/// Façon d'écrire un numéro.
pub(super) struct Format {
    pub pattern: &'static str,
    pub shape: &'static str,
    /// Premiers chiffres concernés, de plus en plus précis.
    pub leading_digits: &'static [&'static str],
    pub prefix_rule: Option<&'static str>,
    pub prefix_optional: bool,
    pub international: Option<&'static str>,
}

/// Numéros d'un type : fixe, mobile, gratuit…
pub(super) struct Kind {
    pub pattern: &'static str,
    pub lengths: Option<&'static [usize]>,
}

/// Plan de numérotation d'un pays, ou d'un indicatif sans pays.
pub(super) struct Plan {
    pub country: &'static str,
    pub name: &'static str,
    pub calling_code: &'static str,
    pub idd_prefix: Option<&'static str>,
    pub pattern: &'static str,
    pub lengths: &'static [usize],
    pub formats: Option<&'static [Format]>,
    pub national_prefix: Option<&'static str>,
    pub prefix_rule: Option<&'static str>,
    pub prefix_for_parsing: Option<&'static str>,
    pub prefix_transform: Option<&'static str>,
    pub prefix_optional: bool,
    pub leading_digits: Option<&'static str>,
    pub kinds: Option<&'static [Option<Kind>]>,
}

/// Un plan par pays : deux références au même plan désignent le même pays.
pub(super) type PlanRef = &'static Plan;

pub(super) fn same(a: Option<PlanRef>, b: Option<PlanRef>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

pub(super) fn by_country(code: &str) -> Option<PlanRef> {
    COUNTRIES.iter().find(|plan| plan.country == code)
}

/// Pays d'un indicatif. Vide s'il est inconnu ou sans pays.
pub(super) fn countries_of(calling_code: &str) -> &'static [&'static str] {
    CALLING_CODES.iter().find(|(code, _)| *code == calling_code).map_or(&[], |(_, countries)| countries)
}

/// Plan principal d'un indicatif.
pub(super) fn by_calling_code(code: &str) -> Option<PlanRef> {
    let main = countries_of(code).first().and_then(|country| by_country(country));
    main.or_else(|| SHARED.iter().find(|plan| plan.calling_code == code))
}

impl Plan {
    /// Plan du pays principal de l'indicatif, qui fournit ce que celui-ci ne précise pas.
    fn main(&self) -> Option<PlanRef> {
        by_calling_code(self.calling_code)
    }

    pub fn formats(&'static self) -> Vec<Shape> {
        let formats = self.formats.or_else(|| self.main().and_then(|main| main.formats)).unwrap_or_default();
        formats.iter().map(|format| Shape { format, plan: self }).collect()
    }

    pub fn prefix_for_parsing(&self) -> Option<&'static str> {
        self.prefix_for_parsing.or(self.national_prefix)
    }

    fn prefix_rule(&self) -> Option<&'static str> {
        self.prefix_rule.or_else(|| self.main().and_then(|main| main.prefix_rule))
    }
}

/// Façon d'écrire un numéro, dans le plan qui l'utilise.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub format: &'static Format,
    plan: PlanRef,
}

impl PartialEq for Shape {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.format, other.format)
    }
}

impl Shape {
    pub fn prefix_rule(self) -> Option<&'static str> {
        self.format.prefix_rule.or_else(|| self.plan.prefix_rule())
    }

    pub fn prefix_optional(self) -> bool {
        self.format.prefix_optional || self.plan.prefix_optional
    }

    pub fn uses_prefix(self) -> bool {
        self.prefix_rule().is_some_and(|rule| !matches!(rule, "$1" | "($1" | "$1)" | "($1)"))
    }

    pub fn shape(self, international: bool) -> &'static str {
        self.format.international.filter(|_| international).unwrap_or(self.format.shape)
    }
}

/// Exécute `read` avec l'expression compilée, gardée pour les appels suivants.
pub(super) fn regex<R>(pattern: &str, read: impl FnOnce(&Regex) -> R) -> R {
    thread_local! {
        static COMPILED: RefCell<HashMap<String, Regex>> = RefCell::default();
    }
    let compiled = COMPILED.with_borrow_mut(|known| {
        known
            .entry(pattern.to_string())
            .or_insert_with(|| Regex::new(pattern).expect("les expressions des métadonnées sont valides"))
            .clone()
    });
    read(&compiled)
}

/// Vrai si tout le texte suit `pattern`.
pub(super) fn matches_entirely(text: &str, pattern: &str) -> bool {
    regex(&format!("^(?:{pattern})$"), |regex| regex.is_match(text))
}

/// Vrai si la première occurrence de `pattern` est au début du texte.
pub(super) fn starts_with(text: &str, pattern: &str) -> bool {
    regex(pattern, |regex| regex.find(text).is_some_and(|found| found.start() == 0))
}

/// Remplace la première occurrence de `pattern`. `$1` désigne son premier groupe.
pub(super) fn replace_first(text: &str, pattern: &str, shape: &str) -> String {
    regex(pattern, |regex| {
        let Some(found) = regex.captures(text) else { return text.to_string() };
        let whole = found.get(0).expect("le groupe 0 est toujours là");
        let mut out = text[..whole.start()].to_string();
        let mut chars = shape.chars().peekable();
        while let Some(c) = chars.next() {
            let group = chars.peek().and_then(|c| c.to_digit(10)).filter(|_| c == '$');
            match group {
                Some(group) => {
                    chars.next();
                    out.push_str(found.get(group as usize).map_or("", |group| group.as_str()));
                }
                None => out.push(c),
            }
        }
        out.push_str(&text[whole.end()..]);
        out
    })
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Length {
    Possible,
    TooShort,
    TooLong,
    Invalid,
}

pub(super) fn check_length(number: &str, plan: PlanRef) -> Length {
    let (length, lengths) = (number.len(), plan.lengths);
    let (Some(&shortest), Some(&longest)) = (lengths.first(), lengths.last()) else { return Length::Possible };
    if lengths.contains(&length) {
        Length::Possible
    } else if length < shortest {
        Length::TooShort
    } else if length > longest {
        Length::TooLong
    } else {
        Length::Invalid
    }
}

/// Vrai si le numéro est d'un type connu du pays.
fn has_kind(number: &str, plan: PlanRef) -> bool {
    matches_entirely(number, plan.pattern)
        && plan.kinds.unwrap_or_default().iter().flatten().any(|kind| {
            !kind.pattern.is_empty()
                && kind.lengths.unwrap_or(plan.lengths).contains(&number.len())
                && matches_entirely(number, kind.pattern)
        })
}

/// Vrai si le numéro existe dans ce plan.
pub(super) fn is_valid(number: &str, plan: PlanRef) -> bool {
    match plan.kinds {
        Some(kinds) if !kinds.is_empty() => has_kind(number, plan),
        _ => matches_entirely(number, plan.pattern),
    }
}

/// Pays d'un numéro, quand son indicatif est partagé par plusieurs.
pub(super) fn country_among(number: &str, countries: &[&str]) -> Option<PlanRef> {
    countries.iter().filter_map(|country| by_country(country)).find(|plan| match plan.leading_digits {
        Some(digits) => !number.is_empty() && starts_with(number, digits),
        None => has_kind(number, plan),
    })
}

pub(super) fn country_of(calling_code: &str, number: &str) -> Option<PlanRef> {
    match countries_of(calling_code) {
        [only] => by_country(only),
        countries => country_among(number, countries),
    }
}
