//! Numéros de téléphone : lecture, vérification et mise en forme, d'après `libphonenumber-js` (MIT).

mod data;
mod entry;
mod flags;
mod leading;
mod metadata;
mod parse;
mod typing;

pub(crate) use entry::{Entry, EntryRules, supported};
use metadata::{
    Length, PlanRef, Shape, by_country, check_length, is_valid, matches_entirely, replace_first, starts_with,
};
pub(crate) use parse::incomplete;
use parse::is_punctuation;
use typing::{Typing, with_rule};

/// Numéro de téléphone reconnu par [`parse_phone_number`].
#[derive(Clone)]
pub struct PhoneNumber {
    plan: PlanRef,
    country: Option<PlanRef>,
    number: String,
}

/// Lit un numéro au format international, ou au format du pays `default_country`.
///
/// ```
/// # use rustui::parse_phone_number;
/// let phone = parse_phone_number("+33 6 12 34 56 78", None).unwrap();
/// assert_eq!(phone.country(), Some("FR"));
/// assert_eq!(phone.format_national(), "06 12 34 56 78");
/// assert!(phone.is_valid());
/// assert!(parse_phone_number("bonjour", None).is_none());
/// ```
pub fn parse_phone_number(text: &str, default_country: Option<&str>) -> Option<PhoneNumber> {
    let (plan, country, number) = parse::parse(text, default_country)?;
    Some(PhoneNumber { plan: country.unwrap_or(plan), country, number })
}

/// Vrai si le numéro existe : sa longueur et ses chiffres conviennent à son pays.
pub fn is_valid_phone_number(text: &str, default_country: Option<&str>) -> bool {
    parse_phone_number(text, default_country).is_some_and(|phone| phone.is_valid())
}

impl PhoneNumber {
    /// Code du pays, `FR` par exemple. Aucun pour un indicatif international comme le +800.
    pub fn country(&self) -> Option<&'static str> {
        self.country.map(|plan| plan.country)
    }

    /// Indicatif, sans le `+`.
    pub fn calling_code(&self) -> &'static str {
        self.plan.calling_code
    }

    /// Numéro sans indicatif ni préfixe national.
    pub fn national_number(&self) -> &str {
        &self.number
    }

    /// Numéro au format E.164, à enregistrer : `+33612345678`.
    pub fn e164(&self) -> String {
        format!("+{}{}", self.plan.calling_code, self.number)
    }

    /// Numéro tel qu'on l'écrit dans son pays : `06 12 34 56 78`.
    pub fn format_national(&self) -> String {
        self.format(false)
    }

    /// Numéro avec son indicatif : `+33 6 12 34 56 78`.
    pub fn format_international(&self) -> String {
        format!("+{} {}", self.plan.calling_code, self.format(true))
    }

    /// Vrai si sa longueur convient à son pays. Plus souple que [`PhoneNumber::is_valid`].
    pub fn is_possible(&self) -> bool {
        check_length(&self.number, self.plan) == Length::Possible
    }

    /// Vrai si sa longueur et ses chiffres conviennent à son pays.
    pub fn is_valid(&self) -> bool {
        is_valid(&self.number, self.plan)
    }

    fn format(&self, international: bool) -> String {
        let suits = |shape: &Shape| {
            shape.format.leading_digits.last().is_none_or(|pattern| starts_with(&self.number, pattern))
                && matches_entirely(&self.number, shape.format.pattern)
        };
        match self.plan.formats().into_iter().find(suits) {
            Some(shape) => shape_number(&self.number, shape, international, true),
            None => self.number.clone(),
        }
    }
}

/// Écrit un numéro selon un format, avec ou sans la règle du préfixe national.
fn shape_number(number: &str, shape: Shape, international: bool, with_prefix: bool) -> String {
    let mut format = shape.shape(international).to_string();
    if international {
        return space_out(&replace_first(number, shape.format.pattern, &format));
    }
    if let Some(rule) = shape.prefix_rule().filter(|_| with_prefix) {
        format = with_rule(&format, rule);
    }
    replace_first(number, shape.format.pattern, &format)
}

/// Réduit chaque suite de signes à une espace, comme dans un numéro international.
fn space_out(text: &str) -> String {
    text.split(is_punctuation).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ")
}

// ------------------------------------------------------------------ champ de saisie

/// Pays proposés, dans l'ordre de leur nom anglais.
pub(crate) fn countries() -> &'static [&'static str] {
    data::BY_NAME
}

pub(crate) fn known(country: &str) -> Option<&'static str> {
    by_country(country).map(|plan| plan.country)
}

/// Nom anglais d'un pays.
pub(crate) fn name(country: &str) -> &'static str {
    by_country(country).map_or("", |plan| plan.name)
}

/// Indicatif d'un pays, sans le `+`.
pub(crate) fn calling_code(country: &str) -> &'static str {
    by_country(country).map_or("", |plan| plan.calling_code)
}

/// Cadre et dessin du drapeau d'un pays.
pub(crate) fn flag(country: &str) -> Option<(&'static str, &'static str)> {
    flags::FLAGS.iter().find(|(code, ..)| *code == country).map(|(_, frame, drawing)| (*frame, *drawing))
}

fn typing(country: Option<&str>, text: &str) -> (Typing, String) {
    let mut typing = Typing::new(country.and_then(by_country));
    let shown = typing.input(text);
    (typing, shown)
}

/// Met en forme un numéro en cours de frappe.
pub(crate) fn format_incomplete(text: &str, country: Option<&str>) -> String {
    typing(country, text).1
}

/// Numéro E.164 d'une saisie, même incomplète.
pub(crate) fn e164(digits: &str, country: Option<&str>) -> Option<String> {
    if matches!(digits, "" | "+") {
        return None;
    }
    if digits.starts_with('+') {
        return typing(country, digits).0.value();
    }
    let country = country?;
    let number = typed_number(digits, country).map(|phone| phone.number).unwrap_or_default();
    Some(format!("+{}{number}", calling_code(country)))
}

pub(crate) fn typed_number(digits: &str, country: &str) -> Option<PhoneNumber> {
    typing(Some(country), digits).0.phone()
}

/// Pays d'un numéro international, même incomplet.
pub(crate) fn country_of_international(digits: &str) -> Option<&'static str> {
    typing(None, digits).0.country().map(|plan| plan.country)
}

/// Plus grand nombre de chiffres d'un numéro du pays, sans indicatif.
pub(crate) fn longest(country: &str) -> Option<usize> {
    by_country(country).and_then(|plan| plan.lengths.last().copied())
}

#[cfg(test)]
mod tests;
