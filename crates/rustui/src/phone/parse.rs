//! Lecture d'un numéro : indicatif, préfixe national, numéro du pays.

use super::metadata::{
    Length, PlanRef, by_calling_code, by_country, check_length, country_of, matches_entirely, regex, replace_first,
};

/// Chiffre latin d'un chiffre latin, pleine chasse ou arabe.
pub(super) fn digit(c: char) -> Option<char> {
    let zero = match c {
        '0'..='9' => return Some(c),
        '\u{ff10}'..='\u{ff19}' => 0xff10,
        '\u{660}'..='\u{669}' => 0x660,
        '\u{6f0}'..='\u{6f9}' => 0x6f0,
        _ => return None,
    };
    char::from_digit(c as u32 - zero, 10)
}

pub(super) fn digits(text: &str) -> String {
    text.chars().filter_map(digit).collect()
}

/// Signe admis entre les chiffres d'un numéro.
pub(super) fn is_punctuation(c: char) -> bool {
    matches!(
        c,
        '-' | '\u{2010}'
            ..='\u{2015}'
                | '\u{2212}'
                | '\u{30fc}'
                | '\u{ff0d}'
                | '\u{ff0f}'
                | '/'
                | '\u{ff0e}'
                | '.'
                | ' '
                | '\u{a0}'
                | '\u{ad}'
                | '\u{200b}'
                | '\u{2060}'
                | '\u{3000}'
                | '('
                | ')'
                | '\u{ff08}'
                | '\u{ff09}'
                | '\u{ff3b}'
                | '\u{ff3d}'
                | '['
                | ']'
                | '~'
                | '\u{2053}'
                | '\u{223c}'
                | '\u{ff5e}'
    )
}

/// Chiffres d'une saisie en cours, précédés d'un `+` s'il vient en premier.
pub(crate) fn incomplete(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '+' if out.is_empty() => out.push('+'),
            _ => out.extend(digit(c)),
        }
    }
    out
}

/// Numéro sans son préfixe national.
#[derive(Default)]
pub(super) struct National {
    pub number: String,
    pub prefix: Option<String>,
}

/// Retire le préfixe national d'un numéro peut-être incomplet.
pub(super) fn split_prefix(number: &str, plan: PlanRef) -> National {
    let whole = || National { number: number.to_string(), ..National::default() };
    let Some(parsing) = plan.prefix_for_parsing().filter(|_| !number.is_empty()) else { return whole() };
    let pattern = format!("^(?:{parsing})");
    regex(&pattern, |regex| {
        let Some(found) = regex.captures(number) else { return whole() };
        let groups = found.len() - 1;
        let text = |group: usize| found.get(group).map_or("", |group| group.as_str());
        let captured = groups > 0 && !text(groups).is_empty();
        let rest = match plan.prefix_transform.filter(|_| captured) {
            Some(transform) => replace_first(number, &pattern, transform),
            None => number[text(0).len()..].to_string(),
        };
        let prefix = if captured {
            // Un premier groupe sans correspondance se cherche en JavaScript comme le texte « undefined ».
            let before = match found.get(1) {
                Some(first) => &number[..number.find(first.as_str()).unwrap_or(0)],
                None => &number[..number.len() - 1],
            };
            plan.national_prefix.filter(|prefix| *prefix == before).map(str::to_string)
        } else {
            Some(text(0).to_string())
        };
        National { number: rest, prefix }
    })
}

/// Retire le préfixe national d'un numéro complet, si ce qui reste tient debout.
pub(super) fn national(number: &str, plan: PlanRef) -> String {
    let split = split_prefix(number, plan).number;
    if split == number {
        return split;
    }
    if matches_entirely(number, plan.pattern) && !matches_entirely(&split, plan.pattern) {
        return number.to_string();
    }
    let country = country_of(plan.calling_code, &split).unwrap_or(plan);
    match check_length(&split, country) {
        Length::TooShort | Length::Invalid => number.to_string(),
        _ => split,
    }
}

/// Retire le préfixe de sortie du pays (`00` en Europe), s'il est là.
pub(super) fn strip_idd(number: &str, plan: PlanRef) -> Option<String> {
    let rest = regex(plan.idd_prefix?, |regex| {
        let found = regex.find(number).filter(|found| found.start() == 0)?;
        Some(number[found.end()..].to_string())
    })?;
    // Aucun indicatif ne commence par zéro.
    (!rest.starts_with('0')).then_some(rest)
}

/// Sépare un indicatif saisi sans son `+`, pour un numéro du pays donné.
pub(super) fn calling_code_without_plus(number: &str, plan: PlanRef) -> Option<(&'static str, String)> {
    let shorter = number.strip_prefix(plan.calling_code)?;
    let (short, long) = (national(shorter, plan), national(number, plan));
    let better = !matches_entirely(&long, plan.pattern) && matches_entirely(&short, plan.pattern);
    (better || check_length(&long, plan) == Length::TooLong).then(|| (plan.calling_code, shorter.to_string()))
}

/// Sépare l'indicatif du reste du numéro.
pub(super) fn split_calling_code(number: &str, default: Option<PlanRef>) -> (Option<&'static str>, String) {
    let international = if number.starts_with('+') {
        number.to_string()
    } else {
        match default.and_then(|plan| strip_idd(number, plan)).filter(|rest| !rest.is_empty() && rest != number) {
            Some(rest) => format!("+{rest}"),
            None => {
                return match default.and_then(|plan| calling_code_without_plus(number, plan)) {
                    Some((code, rest)) => (Some(code), rest),
                    None => (None, number.to_string()),
                };
            }
        }
    };
    let digits = &international[1..];
    if digits.starts_with('0') {
        return (None, String::new());
    }
    (1..=digits.len().min(3))
        .find_map(|length| {
            let plan = by_calling_code(&digits[..length])?;
            Some((Some(plan.calling_code), digits[length..].to_string()))
        })
        .unwrap_or_default()
}

/// Pays et numéro national d'un texte. Le pays manque quand l'indicatif n'en a pas, ou en a plusieurs.
pub(super) fn parse(text: &str, default: Option<&str>) -> Option<(PlanRef, Option<PlanRef>, String)> {
    let start = text.find(|c| matches!(c, '+' | '\u{ff0b}') || digit(c).is_some())?;
    let text = text[start..].trim_end_matches(|c| digit(c).is_none());
    let body = text.strip_prefix(['+', '\u{ff0b}']).unwrap_or(text);
    if text.chars().count() > 250 || !body.chars().all(|c| is_punctuation(c) || digit(c).is_some()) {
        return None;
    }
    let default = default.and_then(by_country);
    let (code, rest) = split_calling_code(&incomplete(text), default);
    let plan = match code {
        Some(code) => by_calling_code(code)?,
        None => default.filter(|_| !rest.is_empty())?,
    };
    let number = national(&rest, plan);
    let country = country_of(plan.calling_code, &number).or(default.filter(|_| code.is_none()));
    (2..=17).contains(&number.len()).then_some((plan, country, number))
}
