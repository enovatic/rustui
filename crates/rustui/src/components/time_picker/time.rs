//! Heures : lecture, écriture et grille des heures proposées.

use leptos::prelude::*;

/// Heure de la journée. `hour` va de 0 à 23 quel que soit l'affichage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct TimePickerTime {
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl TimePickerTime {
    pub const fn new(hour: u32, minute: u32, second: u32) -> Self {
        Self { hour, minute, second }
    }

    pub(super) const fn seconds(self) -> i64 {
        (self.hour * 3600 + self.minute * 60 + self.second) as i64
    }

    pub(super) const fn period(self) -> TimePickerPeriod {
        if self.hour < 12 { TimePickerPeriod::Am } else { TimePickerPeriod::Pm }
    }
}

/// Colonne la plus fine, et précision de la valeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TimePickerGranularity {
    Hour,
    #[default]
    Minute,
    Second,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TimePickerHourCycle {
    H12,
    #[default]
    H24,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimePickerPeriod {
    Am,
    Pm,
}

/// Place de AM/PM : après l'heure en anglais, avant elle en chinois, en japonais et en coréen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TimePickerPeriodPosition {
    Start,
    #[default]
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimePickerUnit {
    Hour,
    Minute,
    Second,
}

// ------------------------------------------------------------------ valeurs

/// Un ou deux chiffres, ou exactement deux.
fn digits(text: &str, exact: bool) -> Option<u32> {
    let fits = text.len() == 2 || (text.len() == 1 && !exact);
    if fits && text.bytes().all(|byte| byte.is_ascii_digit()) { text.parse().ok() } else { None }
}

/// Lit une valeur, au format de `<input type="time">` : `HH:mm` ou `HH:mm:ss` sur 24 heures.
///
/// Une fraction de seconde est ignorée. Tout autre texte, `24:00` compris, ne donne rien.
pub fn parse_time_value(value: &str) -> Option<TimePickerTime> {
    let mut parts = value.trim().splitn(3, ':');
    let hour = digits(parts.next()?, false)?;
    let minute = digits(parts.next()?, true)?;
    let second = match parts.next() {
        None => 0,
        Some(text) => {
            let (whole, fraction) = text.split_once('.').unwrap_or((text, "0"));
            if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            digits(whole, true)?
        }
    };
    (hour < 24 && minute < 60 && second < 60).then_some(TimePickerTime { hour, minute, second })
}

/// Écrit une valeur : `HH:mm`, ou `HH:mm:ss` quand la précision est la seconde.
pub fn format_time_value(time: &TimePickerTime, granularity: TimePickerGranularity) -> String {
    let TimePickerTime { hour, minute, second } = time;
    match granularity {
        TimePickerGranularity::Second => format!("{hour:02}:{minute:02}:{second:02}"),
        _ => format!("{hour:02}:{minute:02}"),
    }
}

/// Ramène ce qui est tapé à des chiffres et des signes ordinaires : pleine chasse, chiffres arabes et persans.
pub(super) fn normalize_typed(text: &str) -> String {
    let folded = if cfg!(target_arch = "wasm32") {
        String::from(js_sys::JsString::from(text).normalize("NFKC"))
    } else {
        text.chars()
            .map(|c| match c {
                '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
                '\u{3000}' => ' ',
                _ => c,
            })
            .collect()
    };
    let plain = |c: char| match c {
        '\u{660}'..='\u{669}' => char::from_digit(c as u32 - 0x660, 10).unwrap_or(c),
        '\u{6f0}'..='\u{6f9}' => char::from_digit(c as u32 - 0x6f0, 10).unwrap_or(c),
        // L'espace sans chasse vient parfois avec un texte collé.
        '\u{a0}' | '\u{202f}' | '\u{feff}' => ' ',
        _ => c,
    };
    folded.chars().map(plain).collect::<String>().to_lowercase()
}

/// Sépare un « a », « p », « am » ou « p.m. » final du reste.
fn split_suffix(source: &str) -> Option<(&str, TimePickerPeriod)> {
    let ending = |text: &str| {
        let text = text.trim_end();
        let text = text.strip_suffix('.').unwrap_or(text);
        let period = match text.chars().last()? {
            'a' => TimePickerPeriod::Am,
            'p' => TimePickerPeriod::Pm,
            _ => return None,
        };
        Some((text.len() - 1, period))
    };
    let without_m = source.strip_suffix("m.").or_else(|| source.strip_suffix('m'));
    let (at, period) = without_m.and_then(ending).or_else(|| ending(source))?;
    Some((source[..at].trim_end(), period))
}

/// Comment lire une heure tapée. Par défaut sur 24 heures, avec AM et PM en anglais.
#[derive(Clone, Copy, Debug)]
pub struct TimeInputOptions<'a> {
    pub hour_cycle: TimePickerHourCycle,
    /// Moitié de la journée d'une heure tapée sans AM ni PM, sur 12 heures.
    pub period: TimePickerPeriod,
    pub am: &'a str,
    pub pm: &'a str,
}

impl Default for TimeInputOptions<'_> {
    fn default() -> Self {
        Self { hour_cycle: TimePickerHourCycle::H24, period: TimePickerPeriod::Am, am: "AM", pm: "PM" }
    }
}

/// Lit ce qu'une personne tape : `9`, `930`, `0930`, `9:30`, `14.30`, `14h30`, `2:30 pm`, `2p`, une moitié de journée
/// traduite, avant ou après l'heure, et des chiffres pleine chasse, arabes ou persans.
pub fn parse_time_input(text: &str, options: TimeInputOptions) -> Option<TimePickerTime> {
    let typed = normalize_typed(text);
    let mut source = typed.trim().to_string();
    let mut period = None;
    // Les textes traduits d'abord : un « a » seul se lirait aussi dans « am ».
    for (label, value) in [(options.pm, TimePickerPeriod::Pm), (options.am, TimePickerPeriod::Am)] {
        let needle = normalize_typed(label);
        let needle = needle.trim();
        if !needle.is_empty() && source.contains(needle) {
            period = Some(value);
            source = source.replacen(needle, " ", 1).trim().to_string();
            break;
        }
    }
    if period.is_none()
        && let Some((rest, value)) = split_suffix(&source)
    {
        period = Some(value);
        source = rest.to_string();
    }
    if source.chars().any(|c| !(c.is_ascii_digit() || c.is_whitespace() || matches!(c, ':' | '.' | 'h'))) {
        return None;
    }
    let mut fields: Vec<&str> = source.split(|c: char| !c.is_ascii_digit()).filter(|part| !part.is_empty()).collect();
    if let [packed] = fields[..]
        && packed.len() > 2
    {
        // Chiffres collés : 930, 0930, 93015, 093015.
        if packed.len() > 6 {
            return None;
        }
        let (hour, rest) = packed.split_at(if packed.len() % 2 == 1 { 1 } else { 2 });
        fields = vec![hour];
        fields.extend((0..rest.len()).step_by(2).map(|at| &rest[at..at + 2]));
    }
    let (first, others) = fields.split_first()?;
    if others.len() > 2 || others.iter().any(|field| field.len() != 2) {
        return None;
    }
    let other = |index: usize| others.get(index).map_or(Some(0), |field| field.parse::<u32>().ok());
    let mut hour: u32 = first.parse().ok()?;
    let (minute, second) = (other(0)?, other(1)?);
    if minute > 59 || second > 59 {
        return None;
    }
    let assumed = options.hour_cycle == TimePickerHourCycle::H12 && (1..=12).contains(&hour);
    if let Some(period) = period.or(assumed.then_some(options.period)) {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + if period == TimePickerPeriod::Pm { 12 } else { 0 };
    }
    (hour < 24).then_some(TimePickerTime { hour, minute, second })
}

// ------------------------------------------------------------------ grille

/// Heures à choisir : valeurs alignées sur les pas, dans une fenêtre, moins celles que l'application exclut.
#[derive(Clone)]
pub(super) struct TimeGrid {
    pub hours: Vec<u32>,
    pub minutes: Vec<u32>,
    pub seconds: Vec<u32>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub granularity: TimePickerGranularity,
    pub is_disabled: Option<Callback<(String, TimePickerTime), bool>>,
}

impl PartialEq for TimeGrid {
    /// `is_disabled` ne change pas pendant la vie du sélecteur.
    fn eq(&self, other: &Self) -> bool {
        (self.min, self.max, self.granularity) == (other.min, other.max, other.granularity)
            && (&self.hours, &self.minutes, &self.seconds) == (&other.hours, &other.minutes, &other.seconds)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct TimeFilter {
    pub hour: Option<u32>,
    pub minute: Option<u32>,
    pub second: Option<u32>,
    pub period: Option<TimePickerPeriod>,
}

fn fits<T: PartialEq>(wanted: Option<T>, value: T) -> bool {
    wanted.is_none_or(|wanted| wanted == value)
}

impl TimeFilter {
    fn accepts(self, time: TimePickerTime) -> bool {
        fits(self.hour, time.hour)
            && fits(self.minute, time.minute)
            && fits(self.second, time.second)
            && fits(self.period, time.period())
    }
}

pub(super) fn step_values(step: u32, limit: u32) -> Vec<u32> {
    (0..limit).step_by(step.max(1) as usize).collect()
}

fn last_at_or_below(values: &[u32], limit: i64, unit: i64) -> usize {
    values.iter().rposition(|value| i64::from(*value) * unit <= limit).unwrap_or(0)
}

impl TimeGrid {
    pub fn size(&self) -> i64 {
        (self.hours.len() * self.minutes.len() * self.seconds.len()) as i64
    }

    fn at(&self, index: i64) -> TimePickerTime {
        let index = index as usize;
        let (minutes, seconds) = (self.minutes.len(), self.seconds.len());
        TimePickerTime {
            hour: self.hours[index / (minutes * seconds)],
            minute: self.minutes[(index / seconds) % minutes],
            second: self.seconds[index % seconds],
        }
    }

    /// Dernière heure de la grille à `seconds` ou avant. Minuit y est toujours.
    pub fn floor(&self, seconds: i64) -> i64 {
        let hour = last_at_or_below(&self.hours, seconds, 3600);
        let in_hour = seconds - i64::from(self.hours[hour]) * 3600;
        let minute = last_at_or_below(&self.minutes, in_hour, 60);
        let second = last_at_or_below(&self.seconds, in_hour - i64::from(self.minutes[minute]) * 60, 1);
        ((hour * self.minutes.len() + minute) * self.seconds.len() + second) as i64
    }

    /// Un minimum après le maximum est une fenêtre de nuit, de 22:00 à 02:00 par exemple.
    fn touches(&self, from: i64, to: i64) -> bool {
        match (self.min, self.max) {
            (Some(min), Some(max)) if min > max => to >= min || from <= max,
            (min, max) => min.is_none_or(|min| to >= min) && max.is_none_or(|max| from <= max),
        }
    }

    pub fn in_window(&self, time: TimePickerTime) -> bool {
        self.touches(time.seconds(), time.seconds())
    }

    fn enabled(&self, time: TimePickerTime) -> bool {
        let excluded = |callback: Callback<_, bool>| callback.run((format_time_value(&time, self.granularity), time));
        self.in_window(time) && !self.is_disabled.is_some_and(excluded)
    }

    /// Reste-t-il une heure à choisir qui réponde au filtre ?
    pub fn any(&self, filter: TimeFilter) -> bool {
        let hours = self.hours.iter().copied().filter(|hour| {
            let start = i64::from(*hour) * 3600;
            fits(filter.hour, *hour)
                && fits(filter.period, TimePickerTime::new(*hour, 0, 0).period())
                && self.touches(start, start + 3599)
        });
        let minutes = || self.minutes.iter().copied().filter(|minute| fits(filter.minute, *minute));
        let seconds = || self.seconds.iter().copied().filter(|second| fits(filter.second, *second));
        hours
            .flat_map(|hour| minutes().map(move |minute| (hour, minute)))
            .any(|(hour, minute)| seconds().any(|second| self.enabled(TimePickerTime { hour, minute, second })))
    }

    /// Heure possible la plus proche de `target`, en s'en éloignant des deux côtés. À égalité, la plus tôt.
    pub fn nearest(&self, target: TimePickerTime, filter: TimeFilter) -> Option<TimePickerTime> {
        let goal = target.seconds();
        let total = self.size();
        let mut back = self.floor(goal);
        let mut ahead = back + 1;
        while back >= 0 || ahead < total {
            let behind = (back >= 0).then(|| self.at(back));
            let next = (ahead < total).then(|| self.at(ahead));
            let time = match (behind, next) {
                (Some(behind), Some(next)) if goal - behind.seconds() > next.seconds() - goal => next,
                (Some(behind), _) => behind,
                (None, next) => next?,
            };
            if filter.accepts(time) && self.enabled(time) {
                return Some(time);
            }
            if behind == Some(time) {
                back -= 1;
            } else {
                ahead += 1;
            }
        }
        None
    }

    /// Première heure possible depuis `start` dans un sens, en passant minuit ou non.
    pub fn walk(&self, start: i64, direction: i64, wrap: bool) -> Option<TimePickerTime> {
        let total = self.size();
        let mut index = start;
        for _ in 0..total {
            if !(0..total).contains(&index) {
                if !wrap {
                    return None;
                }
                index = index.rem_euclid(total);
            }
            let time = self.at(index);
            if self.enabled(time) {
                return Some(time);
            }
            index += direction;
        }
        None
    }

    /// Heure possible qui suit ou précède `from`, en passant minuit.
    pub fn step(&self, from: TimePickerTime, direction: i64) -> Option<TimePickerTime> {
        let index = self.floor(from.seconds());
        let start = match direction {
            1 => index + 1,
            _ if self.at(index) == from => index - 1,
            _ => index,
        };
        self.walk(start, direction, true)
    }

    /// Première heure possible, comptée depuis le minimum : une équipe de nuit commence à 22:00.
    pub fn first(&self) -> Option<TimePickerTime> {
        let Some(min) = self.min else { return self.walk(0, 1, true) };
        let index = self.floor(min);
        self.walk(if self.at(index).seconds() < min { index + 1 } else { index }, 1, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<String> {
        parse_time_input(text, TimeInputOptions::default())
            .map(|time| format_time_value(&time, TimePickerGranularity::Second))
    }

    #[test]
    fn typed_times() {
        for (text, expected) in [
            ("9", "09:00:00"),
            ("930", "09:30:00"),
            ("0930", "09:30:00"),
            ("93015", "09:30:15"),
            ("093015", "09:30:15"),
            ("9:30", "09:30:00"),
            ("14.30", "14:30:00"),
            ("14h30", "14:30:00"),
            ("2:30 pm", "14:30:00"),
            ("2:30 p.m.", "14:30:00"),
            ("2p", "14:00:00"),
            ("12 am", "00:00:00"),
            ("12pm", "12:00:00"),
            ("pm 2:30", "14:30:00"),
            ("１４：３０", "14:30:00"),
            ("٠٩:٣٠", "09:30:00"),
            ("۱۴:۳۰", "14:30:00"),
        ] {
            assert_eq!(read(text).as_deref(), Some(expected), "{text}");
        }
        for text in ["", "abc", "24:00", "9:3", "9:60", "13 pm", "0 am", "1234567", "9:30:15:00", "-5"] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn stored_values() {
        assert_eq!(parse_time_value(" 9:05 "), Some(TimePickerTime::new(9, 5, 0)));
        assert_eq!(parse_time_value("23:59:59.250"), Some(TimePickerTime::new(23, 59, 59)));
        for text in ["", "24:00", "9", "9:5", "09:30:5", "09:30:05.", "a:30"] {
            assert_eq!(parse_time_value(text), None, "{text}");
        }
    }
}
