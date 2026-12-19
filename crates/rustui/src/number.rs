//! Nombres écrits et lus selon la langue : d'après `formatNumber`, `parse` et `validate` de Base UI (MIT).
//!
//! Dans le navigateur, c'est `Intl.NumberFormat` qui écrit. Le HTML du serveur est écrit à l'américaine, puis
//! repris dans la langue du visiteur à l'affichage.

/// Présentation d'un nombre, comme les options d'`Intl.NumberFormat`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NumberFormat {
    pub style: NumberStyle,
    pub minimum_fraction_digits: Option<u8>,
    pub maximum_fraction_digits: Option<u8>,
    /// Vrai pour écrire 12500 au lieu de 12,500.
    pub ungrouped: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NumberStyle {
    #[default]
    Decimal,
    /// 0.25 s'écrit 25 %.
    Percent,
    /// Code de la monnaie, par exemple `"EUR"`.
    Currency(String),
    /// Unité connue d'`Intl`, par exemple `"kilogram"` ou `"kilometer-per-hour"`.
    Unit(String),
}

impl NumberFormat {
    pub fn percent() -> Self {
        Self { style: NumberStyle::Percent, ..Self::default() }
    }

    pub fn currency(code: impl Into<String>) -> Self {
        Self { style: NumberStyle::Currency(code.into()), ..Self::default() }
    }

    pub fn unit(name: impl Into<String>) -> Self {
        Self { style: NumberStyle::Unit(name.into()), ..Self::default() }
    }

    /// Nombre fixe de décimales.
    pub fn digits(self, digits: u8) -> Self {
        Self { minimum_fraction_digits: Some(digits), maximum_fraction_digits: Some(digits), ..self }
    }

    pub(crate) fn is_precise(&self) -> bool {
        self.minimum_fraction_digits.is_some() || self.maximum_fraction_digits.is_some()
    }

    /// Sans arrondi d'affichage, sauf si le nombre de décimales est demandé.
    pub(crate) fn unrounded(&self) -> Self {
        if self.is_precise() { self.clone() } else { Self { maximum_fraction_digits: Some(20), ..self.clone() } }
    }

    /// Nombre écrit dans la langue donnée.
    ///
    /// ```
    /// # use rustui::NumberFormat;
    /// assert_eq!(NumberFormat::currency("USD").format(1290.5, "en-US"), "$1,290.50");
    /// ```
    pub fn format(&self, value: f64, locale: &str) -> String {
        self.write(Some(value), Some(locale))
    }

    pub(crate) fn write(&self, value: Option<f64>, locale: Option<&str>) -> String {
        value.map(|value| platform::write(self, value, locale)).unwrap_or_default()
    }

    /// Signes propres à la langue.
    pub(crate) fn marks(&self, locale: Option<&str>) -> Marks {
        platform::marks(self, locale)
    }

    /// Nombre lu dans un texte, dans la langue donnée ou celle des chiffres employés.
    pub(crate) fn read(&self, text: &str, locale: Option<&str>) -> Option<f64> {
        parse(text, self, locale, |locale| self.marks(locale))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    pub decimal: Option<String>,
    pub group: Option<String>,
    pub currency: Option<String>,
    pub literal: Option<String>,
    pub percent: Option<String>,
    pub units: Vec<String>,
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::{Marks, NumberFormat, NumberStyle};
    use js_sys::{Array, Intl, Object, Reflect};
    use leptos::wasm_bindgen::JsValue;

    fn formatter(format: Option<&NumberFormat>, locale: Option<&str>) -> Intl::NumberFormat {
        let options = Object::new();
        let set = |name: &str, value: JsValue| {
            let _ = Reflect::set(&options, &name.into(), &value);
        };
        if let Some(format) = format {
            match &format.style {
                NumberStyle::Decimal => {}
                NumberStyle::Percent => set("style", "percent".into()),
                NumberStyle::Currency(code) => {
                    set("style", "currency".into());
                    set("currency", code.as_str().into());
                }
                NumberStyle::Unit(unit) => {
                    set("style", "unit".into());
                    set("unit", unit.as_str().into());
                }
            }
            for (name, digits) in [
                ("minimumFractionDigits", format.minimum_fraction_digits),
                ("maximumFractionDigits", format.maximum_fraction_digits),
            ] {
                if let Some(digits) = digits {
                    set(name, digits.into());
                }
            }
            if format.ungrouped {
                set("useGrouping", false.into());
            }
        }
        let locales = locale.map_or_else(Array::new, |locale| Array::of1(&locale.into()));
        Intl::NumberFormat::new(&locales, &options)
    }

    fn parts(formatter: &Intl::NumberFormat, value: f64) -> Vec<(String, String)> {
        let text = |part: &JsValue, name: &str| {
            Reflect::get(part, &name.into()).ok().and_then(|value| value.as_string()).unwrap_or_default()
        };
        formatter.format_to_parts(value).iter().map(|part| (text(&part, "type"), text(&part, "value"))).collect()
    }

    pub fn write(format: &NumberFormat, value: f64, locale: Option<&str>) -> String {
        let write = formatter(Some(format), locale).format();
        write.call1(&JsValue::UNDEFINED, &value.into()).ok().and_then(|text| text.as_string()).unwrap_or_default()
    }

    pub fn marks(format: &NumberFormat, locale: Option<&str>) -> Marks {
        let own = formatter(Some(format), locale);
        let mut marks = Marks::default();
        for (kind, value) in parts(&own, 11111.1) {
            match kind.as_str() {
                "decimal" => marks.decimal = Some(value),
                "group" => marks.group = Some(value),
                "currency" => marks.currency = Some(value),
                "literal" => marks.literal = Some(value),
                "percentSign" => marks.percent = Some(value),
                _ => {}
            }
        }
        // Un format sans décimales ne montre pas leur séparateur.
        if let Some((_, value)) = parts(&formatter(None, locale), 0.1).into_iter().find(|(kind, _)| kind == "decimal") {
            marks.decimal = Some(value);
        }
        marks.units = parts(&own, 1.0).into_iter().filter(|(kind, _)| kind == "unit").map(|(_, value)| value).collect();
        marks
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod platform {
    use super::{Marks, NumberFormat, NumberStyle, rounded};

    /// Monnaies dont le signe américain n'est pas le code lui-même.
    const SIGNS: [(&str, &str); 9] = [
        ("USD", "$"),
        ("EUR", "€"),
        ("GBP", "£"),
        ("JPY", "¥"),
        ("CAD", "CA$"),
        ("AUD", "A$"),
        ("INR", "₹"),
        ("CNY", "CN¥"),
        ("KRW", "₩"),
    ];
    const UNITS: [(&str, &str); 12] = [
        ("percent", "%"),
        ("kilogram", " kg"),
        ("gram", " g"),
        ("kilometer", " km"),
        ("meter", " m"),
        ("centimeter", " cm"),
        ("liter", " L"),
        ("celsius", "°C"),
        ("second", " sec"),
        ("kilobyte", " kB"),
        ("megabyte", " MB"),
        ("kilometer-per-hour", " km/h"),
    ];

    fn find<'a>(table: &[(&str, &'a str)], name: &str) -> Option<&'a str> {
        table.iter().find(|(key, _)| *key == name).map(|(_, value)| *value)
    }

    pub fn write(format: &NumberFormat, value: f64, _: Option<&str>) -> String {
        let (least, most): (usize, usize) = match &format.style {
            NumberStyle::Percent => (0, 0),
            NumberStyle::Currency(code) if matches!(code.as_str(), "JPY" | "KRW") => (0, 0),
            NumberStyle::Currency(_) => (2, 2),
            _ => (0, 3),
        };
        let least = format.minimum_fraction_digits.map(usize::from).unwrap_or(match format.maximum_fraction_digits {
            Some(most) => least.min(most.into()),
            None => least,
        });
        let most = format.maximum_fraction_digits.map_or(most, usize::from).max(least);
        let value = if format.style == NumberStyle::Percent { value * 100.0 } else { value };
        // `Intl` arrondit l'écriture la plus courte du nombre, et non sa valeur binaire exacte.
        let text = rounded(&value.abs().to_string(), most);
        let (whole, part) = text.split_once('.').unwrap_or((&text, ""));
        let mut part = part.to_string();
        while part.len() > least && part.ends_with('0') {
            part.pop();
        }
        while part.len() < least {
            part.push('0');
        }
        let mut out = String::new();
        for (i, digit) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i).is_multiple_of(3) && !format.ungrouped {
                out.push(',');
            }
            out.push(digit);
        }
        if !part.is_empty() {
            out.push('.');
            out.push_str(&part);
        }
        let sign = if value < 0.0 { "-" } else { "" };
        match &format.style {
            NumberStyle::Decimal => format!("{sign}{out}"),
            NumberStyle::Percent => format!("{sign}{out}%"),
            NumberStyle::Currency(code) => match find(&SIGNS, code) {
                Some(mark) => format!("{sign}{mark}{out}"),
                None => format!("{sign}{code}\u{a0}{out}"),
            },
            NumberStyle::Unit(unit) => match find(&UNITS, unit) {
                Some(mark) => format!("{sign}{out}{mark}"),
                None => format!("{sign}{out} {unit}"),
            },
        }
    }

    pub fn marks(_: &NumberFormat, _: Option<&str>) -> Marks {
        Marks { decimal: Some(".".into()), group: Some(",".into()), ..Marks::default() }
    }
}

// -------------------------------------------------------------------- lecture

const ARABIC: &str = "٠١٢٣٤٥٦٧٨٩";
const PERSIAN: &str = "۰۱۲۳۴۵۶۷۸۹";
const FULLWIDTH: &str = "０１２３４５６７８９";
const HAN: &str = "零一二三四五六七八九";
const PERCENTS: &str = "%٪％﹪";
const PERMILLES: &str = "‰؉";

pub(crate) fn is_minus(c: char) -> bool {
    "-−－‒–—﹣".contains(c)
}

pub(crate) fn is_plus(c: char) -> bool {
    "+＋﹢".contains(c)
}

/// Chiffre de n'importe laquelle des écritures acceptées.
pub(crate) fn digit(c: char) -> Option<char> {
    if c.is_ascii_digit() {
        return Some(c);
    }
    let of = |digits: &str| digits.chars().position(|digit| digit == c);
    let value = if c == '〇' { Some(0) } else { of(ARABIC).or(of(PERSIAN)).or(of(FULLWIDTH)).or(of(HAN)) };
    value.and_then(|value| char::from_digit(value as u32, 10))
}

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

/// Caractères invisibles, comme les marques de sens d'écriture.
fn is_format(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}' | '\u{70f}' | '\u{890}'..='\u{891}' | '\u{8e2}'
        | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2064}'
        | '\u{2066}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0001}' | '\u{e0020}'..='\u{e007f}')
}

/// Caractère non numérique que l'on peut saisir.
pub(crate) fn is_accepted(key: &str, format: &NumberFormat, marks: &Marks, negative: bool) -> bool {
    let mut chars = key.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        // Un signe de monnaie peut faire plusieurs lettres : la touche doit alors le donner en entier.
        return marks.currency.as_deref() == Some(key) || marks.group.as_deref() == Some(key);
    };
    let is = |mark: &Option<String>| mark.as_deref() == Some(key);
    let spaced = |mark: &Option<String>| c == ' ' && mark.as_deref().is_some_and(|mark| mark.contains(is_space));
    let unit = match &format.style {
        NumberStyle::Unit(unit) => unit.as_str(),
        _ => "",
    };
    let percent = format.style == NumberStyle::Percent;
    ".,．，٫٬".contains(c)
        || is(&marks.decimal)
        || is(&marks.group)
        || spaced(&marks.group)
        || (percent || unit == "percent") && PERCENTS.contains(c)
        || (percent || unit == "permille") && PERMILLES.contains(c)
        || matches!(format.style, NumberStyle::Currency(_)) && is(&marks.currency)
        || marks.literal.as_deref().is_some_and(|literal| literal.contains(c))
        || spaced(&marks.literal)
        || is_plus(c)
        || negative && is_minus(c)
}

fn parse(
    text: &str,
    format: &NumberFormat,
    locale: Option<&str>,
    marks: impl Fn(Option<&str>) -> Marks,
) -> Option<f64> {
    let mut input: String = text.chars().filter(|c| !is_format(*c)).collect();
    input = input
        .trim()
        .chars()
        .map(|c| {
            if is_minus(c) {
                '-'
            } else if is_plus(c) {
                '+'
            } else {
                c
            }
        })
        .collect();
    let mut negative = false;
    if let Some(sign) = input.chars().last().filter(|c| matches!(c, '+' | '-')) {
        negative |= sign == '-';
        input.pop();
    }
    if let Some(sign) = input.trim_start().chars().next().filter(|c| matches!(c, '+' | '-')) {
        negative |= sign == '-';
        input = input.trim_start()[1..].to_string();
    }
    let guessed = if input.contains(|c| ARABIC.contains(c) || PERSIAN.contains(c)) {
        Some("ar")
    } else if input.contains(|c| c == '〇' || HAN.contains(c)) {
        Some("zh")
    } else {
        None
    };
    let marks = marks(locale.or(guessed));
    let mut out = input.clone();
    if let Some(group) = &marks.group {
        out = match group.as_str() {
            group if group.contains(is_space) => out.replace(is_space, ""),
            "'" | "’" => out.replace(['\'', '’'], ""),
            group => out.replace(group, ""),
        };
    }
    if let Some(decimal) = &marks.decimal {
        out = out.replace(decimal.as_str(), ".");
    }
    out = out.replace(['．', '٫'], ".").replace(['，', '٬'], "");
    if let Some(currency) = &marks.currency {
        out = out.replace(currency.as_str(), "");
    }
    for unit in &marks.units {
        out = out.replace(unit.as_str(), "");
    }
    out = out.chars().map(|c| digit(c).unwrap_or(c)).collect();
    // Seul le dernier point sépare les décimales.
    if let Some(last) = out.rfind('.') {
        out = format!("{}.{}", out[..last].replace('.', ""), &out[last + 1..]);
    }
    let bare = input.strip_prefix(['+', '-']).unwrap_or(&input);
    if bare.eq_ignore_ascii_case("infinity") || input.contains('∞') {
        return None;
    }
    // Un moins séparé du nombre ne se lit pas.
    if negative && out.starts_with(is_space) {
        return None;
    }
    let value = leading_number(&out)? * if negative { -1.0 } else { 1.0 };
    let percent = text.contains(|c| PERCENTS.contains(c)) || format.style == NumberStyle::Percent;
    let unit_percent = format.style == NumberStyle::Unit("percent".into());
    Some(if text.contains(|c| PERMILLES.contains(c)) {
        value / 1000.0
    } else if percent && !unit_percent {
        value / 100.0
    } else {
        value
    })
}

/// `parseFloat` de JavaScript : le nombre en tête du texte, quoi qu'il y ait après.
fn leading_number(text: &str) -> Option<f64> {
    let text = text.trim_start();
    if text.starts_with("Infinity") {
        return Some(f64::INFINITY);
    }
    let bytes = text.as_bytes();
    let digits = |from: usize| bytes[from..].iter().take_while(|byte| byte.is_ascii_digit()).count();
    let whole = digits(0);
    let mut end = whole;
    let mut part = 0;
    if bytes.get(end) == Some(&b'.') {
        part = digits(end + 1);
        end += 1 + part;
    }
    if whole + part == 0 {
        return None;
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let power = digits((end + 1 + sign).min(bytes.len()));
        if power > 0 {
            end += 1 + sign + power;
        }
    }
    text[..end].trim_end_matches('.').parse().ok()
}

// ----------------------------------------------------------------- validation

/// Bornes des entiers exacts, employées quand le champ n'en a pas.
pub(crate) const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

#[derive(Clone, Copy)]
pub(crate) struct Rules {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub clamp: bool,
    /// Pas signé du geste, s'il faut tomber sur un multiple.
    pub snap: Option<f64>,
    /// Vrai pour le petit pas, qui va au multiple le plus proche.
    pub small: bool,
}

pub(crate) fn validated(value: f64, rules: Rules, format: &NumberFormat) -> f64 {
    let (min, max) = (rules.min.unwrap_or(-MAX_SAFE), rules.max.unwrap_or(MAX_SAFE));
    let mut value = if rules.clamp { value.min(max).max(min) } else { value };
    if let Some(step) = rules.snap.filter(|step| *step != 0.0) {
        let base = rules.min.unwrap_or(0.0);
        let tolerance = step * 1e-10;
        let size = if rules.small { step } else { step.abs() };
        let steps = (value - base + tolerance) / size;
        let steps = if rules.small {
            (steps + 0.5).floor()
        } else if step > 0.0 {
            steps.floor()
        } else {
            steps.ceil()
        };
        value = base + steps * size;
    }
    let least = format.minimum_fraction_digits.unwrap_or(0);
    let digits = format.maximum_fraction_digits.unwrap_or(3).max(least).min(20);
    if value.is_finite() { to_fixed(value, digits.into()).parse().unwrap_or(value) } else { value }
}

/// `toFixed` de JavaScript : une moitié exacte s'arrondit en s'éloignant de zéro.
pub(crate) fn to_fixed(value: f64, digits: usize) -> String {
    let text = rounded(&format!("{:.*}", digits + 60, value.abs()), digits);
    let zero = text.bytes().all(|byte| matches!(byte, b'0' | b'.'));
    if value < 0.0 && !zero { format!("-{text}") } else { text }
}

/// Arrondit un nombre positif écrit en décimal. Une moitié monte.
fn rounded(exact: &str, digits: usize) -> String {
    let (whole, part) = exact.split_once('.').unwrap_or((exact, ""));
    let exact = format!("{whole}.{part:0<width$}", width = digits + 1);
    let cut = whole.len() + 1 + digits;
    let up = exact.as_bytes()[cut] >= b'5';
    let mut kept: Vec<u8> = exact.as_bytes()[..cut].to_vec();
    if kept.last() == Some(&b'.') {
        kept.pop();
    }
    if up {
        let mut carry = true;
        for byte in kept.iter_mut().rev().filter(|byte| byte.is_ascii_digit()) {
            if *byte == b'9' {
                *byte = b'0';
            } else {
                *byte += 1;
                carry = false;
                break;
            }
        }
        if carry {
            kept.insert(0, b'1');
        }
    }
    String::from_utf8(kept).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn format_of(options: &Value) -> NumberFormat {
        let text = |name: &str| options[name].as_str().unwrap_or_default().to_string();
        let digits = |name: &str| options[name].as_u64().map(|digits| digits as u8);
        NumberFormat {
            style: match options["style"].as_str() {
                Some("percent") => NumberStyle::Percent,
                Some("currency") => NumberStyle::Currency(text("currency")),
                Some("unit") => NumberStyle::Unit(text("unit")),
                _ => NumberStyle::Decimal,
            },
            minimum_fraction_digits: digits("minimumFractionDigits"),
            maximum_fraction_digits: digits("maximumFractionDigits"),
            ungrouped: options["useGrouping"] == Value::Bool(false),
        }
    }

    fn marks_of(marks: &Value) -> Marks {
        let text = |name: &str| marks[name].as_str().map(str::to_string);
        let units = marks["units"].as_array().into_iter().flatten().filter_map(Value::as_str);
        Marks {
            decimal: text("decimal"),
            group: text("group"),
            currency: text("currency"),
            literal: text("literal"),
            percent: text("percentSign"),
            units: units.map(str::to_string).collect(),
        }
    }

    /// serde_json se trompe parfois sur la dernière décimale.
    fn same(a: Option<f64>, b: Option<f64>) -> bool {
        match (a, b) {
            (Some(a), Some(b)) => (a - b).abs() <= a.abs() * 1e-15,
            (a, b) => a.is_none() && b.is_none(),
        }
    }

    /// Résultats relevés en exécutant Base UI (`tools/codegen/numbers.mjs`).
    #[test]
    fn identique_a_base_ui() {
        let cases: Value = serde_json::from_str(include_str!("../tests/fixtures/numbers.json")).unwrap();
        let mut wrong = Vec::new();
        for case in cases["parse"].as_array().unwrap() {
            let format = format_of(&case["options"]);
            let locale = case["locale"].as_str();
            let marks =
                |locale: Option<&str>| marks_of(&cases["marks"][case["key"].as_str().unwrap()][locale.unwrap_or("")]);
            let got = parse(case["text"].as_str().unwrap(), &format, locale, marks);
            if !same(got, case["value"].as_f64()) {
                wrong.push(format!("{case} -> {got:?}"));
            }
        }
        for case in cases["validate"].as_array().unwrap() {
            let number = |name: &str| case[name].as_f64();
            let rules = Rules {
                min: number("min"),
                max: number("max"),
                clamp: case["clamp"] == Value::Bool(true),
                snap: number("step").filter(|_| case["snap"] == Value::Bool(true)),
                small: case["small"] == Value::Bool(true),
            };
            let got = validated(number("value").unwrap(), rules, &format_of(&case["options"]));
            if !same(Some(got), number("result")) {
                wrong.push(format!("{case} -> {got}"));
            }
        }
        for case in cases["write"].as_array().unwrap() {
            let got = format_of(&case["options"]).write(case["value"].as_f64(), None);
            if Some(got.as_str()) != case["text"].as_str() {
                wrong.push(format!("{case} -> {got}"));
            }
        }
        assert!(wrong.is_empty(), "{} écarts\n{}", wrong.len(), wrong[..wrong.len().min(12)].join("\n"));
    }
}
