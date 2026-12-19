//! Saisie d'un numéro avec choix du pays, d'après `react-phone-number-input` (MIT).

use super::{calling_code, country_of_international, e164, known, longest, parse_phone_number, typed_number};

/// Réglages du champ qui comptent pour lire ce qui est tapé.
#[derive(Clone, Copy, Default)]
pub(crate) struct EntryRules<'a> {
    pub default_country: Option<&'static str>,
    /// Impose l'écriture internationale ou nationale ; sans valeur, les deux sont acceptées.
    pub international: Option<bool>,
    /// Pays proposés, tous par défaut.
    pub countries: Option<&'a [&'static str]>,
    /// Ignore les chiffres tapés au-delà du plus long numéro possible.
    pub limit_length: bool,
}

/// Ce que contient le champ.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Entry {
    pub country: Option<&'static str>,
    /// Chiffres tapés, avec un `+` en tête pour un numéro international.
    pub digits: String,
    /// Numéro E.164 correspondant.
    pub value: Option<String>,
    /// Dernier pays choisi dans la liste, gardé tant que le numéro peut en faire partie.
    pub picked: Option<&'static str>,
    /// Un pays a été choisi dans la liste depuis la dernière remise à zéro.
    pub has_picked: bool,
}

fn prefix(country: &str) -> String {
    format!("+{}", calling_code(country))
}

/// Le début du numéro s'accorde-t-il avec l'indicatif du pays ?
fn could_belong(number: &str, country: &str) -> bool {
    number.bytes().zip(prefix(country).bytes()).all(|(a, b)| a == b)
}

fn only_digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// Passe un numéro international à l'écriture nationale du pays.
fn to_national(digits: &str, country: &str) -> String {
    if digits.starts_with(&prefix(country)) {
        typed_number(digits, country).map(|phone| only_digits(&phone.format_national())).unwrap_or_default()
    } else {
        only_digits(digits)
    }
}

fn trimmed(digits: String, country: &str) -> String {
    let typed = typed_number(&digits, country).map_or(0, |phone| phone.national_number().len());
    let extra = longest(country).map_or(0, |longest| typed.saturating_sub(longest));
    digits[..digits.len().saturating_sub(extra)].to_string()
}

impl EntryRules<'_> {
    fn offers(&self, country: &str) -> bool {
        self.countries.is_none_or(|all| all.contains(&country))
    }

    /// Contenu du champ pour un numéro donné.
    pub fn start(&self, value: Option<&str>) -> Entry {
        let found = value.and_then(|value| parse_phone_number(value, None)).and_then(|phone| phone.country());
        let fallback = || self.default_country.filter(|country| value.is_none_or(|value| could_belong(value, country)));
        let country = found.or_else(fallback).filter(|country| self.offers(country));
        Entry { country, digits: self.digits_of(value), value: value.map(String::from), ..Entry::default() }
    }

    fn digits_of(&self, value: Option<&str>) -> String {
        let phone =
            value.filter(|_| self.international == Some(false)).and_then(|value| parse_phone_number(value, None));
        if let Some(phone) = phone.filter(|phone| phone.country().is_some()) {
            return only_digits(&phone.format_national());
        }
        match (value, self.default_country) {
            (None, Some(country)) if self.international == Some(true) => prefix(country),
            _ => value.unwrap_or_default().to_string(),
        }
    }

    /// Pays d'un numéro incomplet, quand rien ne l'empêche d'en faire partie.
    fn country_of(
        &self,
        number: &str,
        country: Option<&'static str>,
        picked: Option<&'static str>,
    ) -> Option<&'static str> {
        if number == "+" {
            return country;
        }
        if let Some(found) = country_of_international(number) {
            return Some(found).filter(|found| self.offers(found));
        }
        country.filter(|country| could_belong(number, country))?;
        let suits = |country: &&str| could_belong(number, country);
        picked.filter(suits).or(self.default_country.filter(suits))
    }

    /// Après la frappe, `digits` étant le texte du champ sans sa mise en forme.
    pub fn typed(&self, before: &Entry, digits: String) -> Entry {
        let (mut digits, mut country) = (digits, before.country);
        let national = self.international == Some(false);
        if let Some(country) = country.filter(|_| national && digits.starts_with('+')) {
            digits = to_national(&digits, country);
        }
        if let Some(country) = country.filter(|_| self.limit_length && !digits.is_empty()) {
            digits = trimmed(digits, country);
        }
        let forced = country.is_none() || self.international == Some(true);
        if forced && !digits.is_empty() && !digits.starts_with('+') {
            digits.insert(0, '+');
        }
        if digits.is_empty() && before.digits.starts_with('+') {
            country = self.default_country.filter(|_| self.international != Some(true));
        }
        if digits == "+" && before.digits.starts_with('+') && before.digits.len() > 1 {
            country = None;
        }
        // Un indicatif seul, même incomplet, n'est pas encore un numéro.
        let bare = digits.starts_with('+') && country.is_some_and(|country| prefix(country).starts_with(&digits));
        let mut value = if bare { None } else { e164(&digits, country) };
        if let Some(number) = &value {
            country = self.country_of(number, country, before.picked);
            if let Some(country) = country.filter(|_| national && digits.starts_with('+')) {
                digits = to_national(&digits, country);
                value = e164(&digits, Some(country));
            }
        }
        let keeps = |picked: &&str| value.as_ref().is_none_or(|value| could_belong(value, picked));
        Entry { picked: before.picked.filter(keeps), has_picked: before.has_picked, country, digits, value }
    }

    /// Après le choix d'un pays dans la liste.
    pub fn picked(&self, before: &Entry, country: &'static str) -> Entry {
        let digits = self.digits_for(before, country);
        Entry {
            value: e164(&digits, Some(country)),
            digits,
            country: Some(country),
            picked: Some(country),
            has_picked: true,
        }
    }

    fn digits_for(&self, before: &Entry, country: &'static str) -> String {
        let (digits, prefix) = (&before.digits, prefix(country));
        if before.country == Some(country) {
            return digits.clone();
        }
        let local = self.international != Some(true);
        if digits.is_empty() {
            return if local { String::new() } else { prefix };
        }
        if !digits.starts_with('+') {
            return digits.clone();
        }
        match digits.strip_prefix(&prefix) {
            Some(rest) if local => rest.to_string(),
            Some(_) => digits.clone(),
            None if local => String::new(),
            None => prefix,
        }
    }

    /// Quand le numéro ou le pays par défaut donnés par l'appelant changent. Aucun résultat : rien ne bouge.
    pub fn follow(
        &self,
        now: &Entry,
        value: Option<&str>,
        (value_before, default_before): (Option<&str>, Option<&'static str>),
    ) -> Option<Entry> {
        if self.default_country != default_before {
            let before = EntryRules { default_country: default_before, ..*self };
            let untouched = match &now.value {
                None => true,
                Some(value) => self.international == Some(true) && *value == before.digits_of(None),
            };
            if !now.has_picked && value.is_none() && untouched {
                let digits = self.digits_of(None);
                return Some(Entry { country: self.default_country, digits, value: None, ..now.clone() });
            }
        }
        if value == value_before || value == now.value.as_deref() {
            return None;
        }
        let digits = self.digits_of(value);
        let Some(number) = value else {
            return Some(Entry { country: self.default_country, digits, ..Entry::default() });
        };
        let found = match parse_phone_number(number, None).and_then(|phone| phone.country()) {
            Some(country) => Some(country).filter(|country| self.offers(country)),
            None => self
                .country_of(number, None, None)
                .or(self.default_country.filter(|country| number.starts_with(&prefix(country)))),
        };
        let picked = now.picked.filter(|picked| match found {
            Some(found) => found == *picked,
            None => could_belong(number, picked),
        });
        Some(Entry {
            country: found.or(picked),
            digits,
            value: Some(number.to_string()),
            picked,
            has_picked: now.has_picked,
        })
    }
}

/// Codes reconnus parmi ceux donnés ; aucun résultat si la liste n'en contient pas.
pub(crate) fn supported(countries: &[String]) -> Option<Vec<&'static str>> {
    let found: Vec<_> = countries.iter().filter_map(|country| known(country)).collect();
    (!found.is_empty()).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_in(rules: EntryRules, mut entry: Entry, keys: &str) -> Entry {
        for key in keys.chars() {
            let digits = format!("{}{key}", entry.digits);
            entry = rules.typed(&entry, digits);
        }
        entry
    }

    #[test]
    fn the_country_follows_the_number() {
        let rules = EntryRules::default();
        let entry = type_in(rules, rules.start(None), "33612345678");
        assert_eq!((entry.country, entry.value.as_deref()), (Some("FR"), Some("+33612345678")));
        let entry = rules.typed(&entry, "+".into());
        assert_eq!((entry.country, entry.value), (None, None));
    }

    #[test]
    fn a_national_number_takes_the_default_country() {
        let rules = EntryRules { default_country: Some("FR"), ..Default::default() };
        let entry = type_in(rules, rules.start(None), "0612345678");
        assert_eq!((entry.digits.as_str(), entry.value.as_deref()), ("0612345678", Some("+33612345678")));
        let entry = rules.picked(&entry, "BE");
        assert_eq!((entry.country, entry.digits.as_str()), (Some("BE"), "0612345678"));
    }

    #[test]
    fn choosing_a_country_drops_the_old_calling_code() {
        let rules = EntryRules::default();
        let entry = rules.picked(&rules.start(Some("+12125551234")), "FR");
        assert_eq!((entry.digits.as_str(), entry.value.as_deref()), ("", None));
        let entry = rules.picked(&rules.start(Some("+12125551234")), "CA");
        assert_eq!((entry.country, entry.digits.as_str()), (Some("CA"), "2125551234"));
    }

    #[test]
    fn a_new_value_replaces_the_text() {
        let rules = EntryRules::default();
        let start = rules.start(Some("+33612345678"));
        assert_eq!(rules.follow(&start, Some("+33612345678"), (Some("+33612345678"), None)), None);
        let entry = rules.follow(&start, Some("+32470123456"), (Some("+33612345678"), None)).unwrap();
        assert_eq!((entry.country, entry.digits.as_str()), (Some("BE"), "+32470123456"));
        assert_eq!(rules.follow(&entry, None, (Some("+32470123456"), None)).unwrap(), Entry::default());
    }
}
