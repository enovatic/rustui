//! Mise en forme d'un numéro au fil de la frappe.

use super::leading::begins;
use super::metadata::{
    Length, PlanRef, Shape, by_calling_code, check_length, countries_of, country_among, country_of, matches_entirely,
    regex, replace_first, same,
};
use super::parse::{
    calling_code_without_plus, digit, digits, is_punctuation, split_calling_code, split_prefix, strip_idd,
};
use super::{PhoneNumber, shape_number, space_out};

/// Emplacement d'un chiffre à venir.
const BLANK: char = 'x';

pub(super) struct Typing {
    default: Option<PlanRef>,
    plan: Option<PlanRef>,
    country: Option<PlanRef>,
    calling_code: Option<&'static str>,
    international: bool,
    missing_plus: bool,
    idd_prefix: String,
    digits: String,
    /// Numéro sans indicatif ni préfixe national.
    number: String,
    /// Le numéro n'est pas la fin des chiffres tapés : le pays les réécrit.
    rewritten: bool,
    national_prefix: String,
    /// Ce qui précède le numéro sans être le préfixe national.
    other_prefix: String,
    split: bool,
    shapes: Vec<Shape>,
    chosen: Option<Shape>,
    /// Modèle complet, indicatif compris.
    template: String,
    /// Modèle du numéro national, rempli au fil de la frappe.
    filled: String,
    filled_to: Option<usize>,
    output: String,
}

impl Typing {
    pub fn new(default: Option<PlanRef>) -> Self {
        let mut typing = Self {
            default,
            plan: default,
            country: default,
            calling_code: None,
            international: false,
            missing_plus: false,
            idd_prefix: String::new(),
            digits: String::new(),
            number: String::new(),
            rewritten: false,
            national_prefix: String::new(),
            other_prefix: String::new(),
            split: false,
            shapes: Vec::new(),
            chosen: None,
            template: String::new(),
            filled: String::new(),
            filled_to: None,
            output: String::new(),
        };
        typing.reset_shapes();
        typing
    }

    /// Ajoute du texte, et rend le numéro mis en forme.
    pub fn input(&mut self, text: &str) -> String {
        let (plus, typed) = typed(text);
        if plus && self.digits.is_empty() {
            self.start_international(None, None);
            if typed.is_empty() {
                self.output = "+".to_string();
                return self.output.clone();
            }
        }
        if !typed.is_empty() {
            self.read(&typed);
            self.find_country();
            if !self.number.is_empty() {
                self.narrow();
            }
            let mut shown = self.plan.and_then(|plan| self.format(&typed, plan));
            if shown.is_none() && self.split_again() {
                self.find_country();
                let digits = self.national_digits();
                if let Some(plan) = self.plan.filter(|_| !digits.is_empty()) {
                    shown = self.format(&digits, plan);
                }
            }
            self.output = match shown.filter(|shown| !shown.is_empty()) {
                Some(shown) => self.whole(&shown),
                None => self.unformatted(),
            };
        }
        self.output.clone()
    }

    // -------------------------------------------------------------- lecture

    fn read(&mut self, typed: &str) {
        let third = self.digits.len() < 3 && self.digits.len() + typed.len() >= 3;
        self.digits.push_str(typed);
        if third {
            self.split_idd();
        }
        if self.international && self.calling_code.is_none() {
            if !self.split_calling_code() {
                return;
            }
        } else {
            self.number.push_str(typed);
        }
        if !self.international && !self.split {
            self.split_national();
        }
    }

    fn without_idd(&self) -> &str {
        if self.international { &self.digits[self.idd_prefix.len()..] } else { &self.digits }
    }

    /// Chiffres tapés après l'indicatif.
    fn national_digits(&self) -> String {
        let skipped =
            if self.international { self.idd_prefix.len() + self.calling_code.map_or(0, str::len) } else { 0 };
        self.digits.get(skipped..).unwrap_or_default().to_string()
    }

    fn set_calling_code(&mut self, code: Option<&'static str>) {
        self.calling_code = code;
        self.plan = self.country.or_else(|| code.and_then(by_calling_code));
        self.reset_shapes();
    }

    fn start_international(&mut self, country: Option<PlanRef>, code: Option<&'static str>) {
        self.international = true;
        self.country = country;
        self.set_calling_code(code);
        if !self.number.is_empty() {
            self.number = self.national_digits();
            self.rewritten = false;
            self.national_prefix.clear();
            self.other_prefix.clear();
            self.find_country();
            self.reset_shapes();
            self.split = false;
        }
    }

    fn split_calling_code(&mut self) -> bool {
        let (code, number) = split_calling_code(&format!("+{}", self.without_idd()), self.country.or(self.default));
        if code.is_some() {
            self.set_calling_code(code);
            self.number = number;
        }
        code.is_some()
    }

    fn split_national(&mut self) -> bool {
        let Some(plan) = self.plan else { return false };
        let typed = self.national_digits();
        let split = split_prefix(&typed, plan);
        if split.number == typed {
            return false;
        }
        let prefix = split.prefix.unwrap_or_default();
        self.other_prefix.clear();
        self.rewritten = false;
        match typed.strip_suffix(split.number.as_str()) {
            Some(before) if !before.is_empty() && before != prefix => self.other_prefix = before.to_string(),
            Some(_) => {}
            None => self.rewritten = true,
        }
        self.national_prefix = prefix;
        self.number = split.number;
        self.split = true;
        self.find_country();
        self.reset_shapes();
        true
    }

    /// Relit le numéro quand aucune façon de l'écrire ne convient plus.
    fn split_again(&mut self) -> bool {
        let complex = || {
            let parsing = self.plan.and_then(|plan| plan.prefix_for_parsing);
            parsing.is_some_and(|parsing| parsing.contains(|c: char| !c.is_ascii_digit() && !matches!(c, '[' | ']')))
        };
        if !self.split {
            if self.split_national() {
                return true;
            }
        } else if complex() {
            let typed = self.national_digits();
            let split = self.plan.map(|plan| split_prefix(&typed, plan).number);
            if split.is_some_and(|number| number != self.number) {
                if !self.split_national() {
                    // Le préfixe n'en est plus un : les chiffres tapés sont le numéro.
                    self.number = typed;
                    self.rewritten = false;
                    self.national_prefix.clear();
                    self.other_prefix.clear();
                    self.find_country();
                    self.reset_shapes();
                }
                return true;
            }
        }
        if self.split_idd() || self.add_plus() {
            if self.split_calling_code() {
                self.split_national();
            }
            return true;
        }
        false
    }

    fn split_idd(&mut self) -> bool {
        if self.international || !self.idd_prefix.is_empty() {
            return false;
        }
        let Some(rest) = self.default.and_then(|plan| strip_idd(&self.digits, plan)) else { return false };
        if rest == self.digits {
            return false;
        }
        self.idd_prefix = self.digits[..self.digits.len() - rest.len()].to_string();
        self.start_international(None, None);
        true
    }

    /// Reconnaît un numéro international tapé sans son `+`.
    fn add_plus(&mut self) -> bool {
        let plan = self.country.or(self.default).filter(|_| !self.international);
        let Some((code, _)) = plan.and_then(|plan| calling_code_without_plus(&self.digits, plan)) else { return false };
        self.missing_plus = true;
        self.start_international(self.country, Some(code));
        true
    }

    /// Cherche le pays tant qu'il manque, ou que l'indicatif en compte plusieurs.
    fn find_country(&mut self) {
        let ambiguous = self.calling_code.is_some_and(|code| countries_of(code).len() > 1);
        if self.country.is_some() && !ambiguous {
            return;
        }
        let code = self.calling_code.filter(|_| self.international);
        let country = code.and_then(|code| country_of(code, &self.number));
        if !same(country, self.country) {
            self.country = country;
            if country.is_some() {
                self.plan = country;
            }
        }
    }

    // -------------------------------------------------------------- mise en forme

    fn reset_shape(&mut self) {
        self.chosen = None;
        self.template.clear();
        self.filled.clear();
        self.filled_to = None;
    }

    fn reset_shapes(&mut self) {
        self.reset_shape();
        self.shapes = self.plan.map(|plan| plan.formats()).unwrap_or_default();
        if !self.number.is_empty() {
            self.narrow();
        }
    }

    /// Écarte les façons d'écrire qui ne conviennent plus aux chiffres tapés.
    fn narrow(&mut self) {
        let suits = |shape: &Shape| {
            let prefixed = !self.national_prefix.is_empty();
            if prefixed && !shape.uses_prefix() && !shape.prefix_optional() {
                return false;
            }
            if !self.international && !prefixed && shape.uses_prefix() && !shape.prefix_optional() {
                return false;
            }
            let patterns = shape.format.leading_digits;
            if patterns.is_empty() {
                return true;
            }
            let pattern = patterns[self.number.len().saturating_sub(3).min(patterns.len() - 1)];
            if self.number.len() < 3 {
                return begins(&self.number, pattern);
            }
            regex(&format!("^({pattern})"), |regex| regex.is_match(&self.number))
        };
        let kept: Vec<Shape> = self.shapes.iter().copied().filter(suits).collect();
        self.shapes = kept;
        if self.chosen.is_some_and(|chosen| !self.shapes.contains(&chosen)) {
            self.reset_shape();
        }
    }

    fn format(&mut self, typed: &str, plan: PlanRef) -> Option<String> {
        if check_length(&self.number, plan) == Length::Possible {
            let complete = self.shapes.iter().find_map(|shape| Some((*shape, self.format_complete(*shape)?)));
            if let Some((shape, text)) = complete {
                self.reset_shape();
                self.chosen = Some(shape);
                self.set_template(text.chars().map(|c| if c.is_ascii_digit() { BLANK } else { c }).collect());
                self.filled = text.clone();
                self.filled_to = self.template.rfind(BLANK);
                return Some(text);
            }
        }
        let before = self.chosen;
        let chosen = self.choose()?;
        if Some(chosen) == before { self.fill(typed) } else { self.fill(&self.national_digits()) }
    }

    fn format_complete(&self, shape: Shape) -> Option<String> {
        if !matches_entirely(&self.number, shape.format.pattern) {
            return None;
        }
        let faithful = |text: &String| digits(text) == self.national_digits();
        let ruled = self
            .tries_prefix_rule(shape)
            .then(|| shape_number(&self.number, shape, self.international, true))
            .filter(faithful);
        ruled.or_else(|| {
            let text = shape_number(&self.number, shape, self.international, false);
            let text = if !self.national_prefix.is_empty() {
                format!("{}{}{text}", self.national_prefix, self.after_prefix(shape))
            } else if !self.other_prefix.is_empty() {
                format!("{} {text}", self.other_prefix)
            } else {
                text
            };
            Some(text).filter(faithful)
        })
    }

    fn tries_prefix_rule(&self, shape: Shape) -> bool {
        shape.prefix_rule().is_some()
            && if shape.uses_prefix() { !self.national_prefix.is_empty() } else { !self.international }
    }

    fn after_prefix(&self, shape: Shape) -> &'static str {
        let shared = self.plan.is_some_and(|plan| plan.calling_code == "1");
        if shared || shape.prefix_rule().is_some_and(|rule| rule.contains(['-', ' '])) { " " } else { "" }
    }

    fn choose(&mut self) -> Option<Shape> {
        for shape in self.shapes.clone() {
            if self.chosen == Some(shape) {
                break;
            }
            if !keeps_order(shape.shape(self.international)) {
                continue;
            }
            match self.template_of(shape) {
                Some(template) => {
                    self.set_template(template);
                    self.chosen = Some(shape);
                    break;
                }
                None => self.shapes.retain(|other| *other != shape),
            }
        }
        if self.chosen.is_none() {
            self.reset_shape();
        }
        self.chosen
    }

    fn template_of(&self, shape: Shape) -> Option<String> {
        if shape.format.pattern.contains('|') {
            return None;
        }
        let pattern = any_digits(shape.format.pattern);
        let dummy = "9".repeat(15);
        let longest = regex(&pattern, |regex| regex.find(&dummy).map(|found| found.as_str().to_string()))?;
        if self.number.len() > longest.len() {
            return None;
        }
        let typed = "9".repeat(self.number.len());
        let exact = regex(&format!("^{pattern}$"), |regex| regex.is_match(&typed));
        let dummy = if exact { typed } else { longest };
        let mut format = shape.shape(self.international).to_string();
        let mut prefixed = false;
        if let Some(rule) = shape.prefix_rule().filter(|_| self.tries_prefix_rule(shape)) {
            if digits(rule) == format!("{}1", self.national_prefix) {
                format = with_rule(&format, rule);
                prefixed = true;
                for _ in 0..self.national_prefix.len() {
                    if let Some(at) = format.find(|c: char| c.is_ascii_digit()) {
                        format.replace_range(at..=at, "x");
                    }
                }
            }
        }
        let blank = |count: usize| BLANK.to_string().repeat(count);
        let mut template = replace_first(&dummy, &pattern, &format).replace('9', "x");
        if !prefixed {
            if !self.other_prefix.is_empty() {
                template = format!("{} {template}", blank(self.other_prefix.len()));
            } else if !self.national_prefix.is_empty() {
                template = format!("{}{}{template}", blank(self.national_prefix.len()), self.after_prefix(shape));
            }
        }
        Some(if self.international { space_out(&template) } else { template })
    }

    fn set_template(&mut self, template: String) {
        self.filled = template.clone();
        self.filled_to = None;
        self.template = template;
        if self.international {
            let before: String =
                self.before_calling_code(true).chars().map(|c| if c == ' ' { c } else { BLANK }).collect();
            let code = BLANK.to_string().repeat(self.calling_code.map_or(0, str::len));
            self.template = format!("{before}{code} {}", self.template);
        }
    }

    /// Place les chiffres dans le modèle. Rend `None` s'il n'y a plus de place.
    fn fill(&mut self, typed: &str) -> Option<String> {
        for digit in typed.chars() {
            let after = self.filled_to.map_or(0, |at| at + 1);
            if !self.filled.get(after..).is_some_and(|rest| rest.contains(BLANK)) {
                self.reset_shape();
                return None;
            }
            let at = self.filled.find(BLANK)?;
            self.filled.replace_range(at..=at, digit.encode_utf8(&mut [0; 4]));
            self.filled_to = Some(at);
        }
        let end = self.filled_to.map_or(0, |at| at + 1);
        let end = if self.filled[end..].starts_with(')') { end + 1 } else { end };
        Some(without_open_parens(&self.filled[..end]))
    }

    fn before_calling_code(&self, spaced: bool) -> String {
        match (self.idd_prefix.is_empty(), self.missing_plus) {
            (false, _) => format!("{}{}", self.idd_prefix, if spaced { " " } else { "" }),
            (true, true) => String::new(),
            (true, false) => "+".to_string(),
        }
    }

    /// Numéro précédé de son indicatif, s'il a été tapé.
    fn whole(&self, number: &str) -> String {
        if !self.international {
            return number.to_string();
        }
        let text = match self.calling_code {
            None => self.without_idd().to_string(),
            Some(code) if number.is_empty() => code.to_string(),
            Some(code) => format!("{code} {number}"),
        };
        format!("{}{text}", self.before_calling_code(!text.is_empty()))
    }

    fn unformatted(&self) -> String {
        if self.rewritten {
            return self.whole(&self.national_digits());
        }
        let prefix = if self.other_prefix.is_empty() { &self.national_prefix } else { &self.other_prefix };
        self.whole(&format!("{prefix}{}", self.number))
    }

    // -------------------------------------------------------------- résultat

    /// Pays du numéro, une fois un chiffre tapé.
    pub fn country(&self) -> Option<PlanRef> {
        self.country.filter(|_| !self.digits.is_empty())
    }

    /// Numéro au format E.164, même incomplet.
    pub fn value(&self) -> Option<String> {
        if self.digits.is_empty() {
            return None;
        }
        if self.international {
            return Some(match self.calling_code {
                Some(code) => format!("+{code}{}", self.number),
                None => format!("+{}", self.digits),
            });
        }
        let plan = self.country.and(self.plan)?;
        Some(format!("+{}{}", plan.calling_code, self.number))
    }

    pub fn phone(&self) -> Option<PhoneNumber> {
        if self.number.is_empty() {
            return None;
        }
        let mut country = self.country;
        if let Some(plan) = country.filter(|_| same(country, self.default)) {
            let shared = countries_of(plan.calling_code);
            if shared.len() > 1 {
                country = country_among(&self.number, shared).or(country);
            }
        }
        let plan = country.or_else(|| self.calling_code.and_then(by_calling_code))?;
        Some(PhoneNumber { plan, country, number: self.number.clone() })
    }
}

/// Chiffres d'un texte, et présence d'un `+` devant.
fn typed(text: &str) -> (bool, String) {
    let accepted = |c: char| is_punctuation(c) || digit(c).is_some();
    let Some(start) = text.find(|c| accepted(c) || matches!(c, '+' | '\u{ff0b}')) else { return Default::default() };
    let text = &text[start..];
    let rest = text.strip_prefix('+');
    let body = rest.unwrap_or(text);
    let end = body.find(|c| !accepted(c)).unwrap_or(body.len());
    (rest.is_some(), digits(&body[..end]))
}

/// Vrai si le format garde les groupes dans l'ordre de la frappe, à partir du premier.
fn keeps_order(shape: &str) -> bool {
    let Some(first) = shape.rfind("$1") else { return false };
    let mut rest = shape[first + 2..].trim_start_matches(is_punctuation);
    while let Some(next) = rest.strip_prefix('$') {
        let Some(after) = next.strip_prefix(|c: char| c.is_ascii_digit()) else { return false };
        rest = after.trim_start_matches(is_punctuation);
    }
    rest.is_empty()
}

/// Remplace les chiffres imposés d'un motif par des chiffres quelconques.
fn any_digits(pattern: &str) -> String {
    let mut open = String::new();
    let mut rest = pattern;
    while let Some(start) = rest.find('[') {
        let Some(length) = rest[start..].find(']') else { break };
        open.push_str(&rest[..start]);
        open.push_str("\\d");
        rest = &rest[start + length + 1..];
    }
    open.push_str(rest);
    let chars: Vec<char> = open.chars().collect();
    let free = |at: usize| chars.get(at).is_some_and(|c| !matches!(c, ',' | '}'));
    let mut out = String::new();
    for (at, c) in chars.iter().enumerate() {
        if c.is_ascii_digit() && free(at + 1) && free(at + 2) { out.push_str("\\d") } else { out.push(*c) }
    }
    out
}

/// Applique la règle du préfixe national au premier groupe du format.
pub(super) fn with_rule(shape: &str, rule: &str) -> String {
    replace_first(shape, r"(\$\d)", rule)
}

/// Retire les parenthèses ouvertes qui ne sont pas encore fermées.
fn without_open_parens(text: &str) -> String {
    let mut open = Vec::new();
    for (at, c) in text.char_indices() {
        match c {
            '(' => open.push(at),
            ')' => drop(open.pop()),
            _ => {}
        }
    }
    text.char_indices().filter(|(at, _)| !open.contains(at)).map(|(_, c)| c).collect()
}
