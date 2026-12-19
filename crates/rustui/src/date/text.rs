//! Écriture et lecture des dates selon les motifs de date-fns.

use super::{Date, DateLocale, locale};
use std::fmt::Write;

/// Découpe un motif en suites de la même lettre et en textes recopiés. `do` forme une seule suite.
fn tokens(pattern: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            // Deux apostrophes de suite en donnent une, dans un texte comme en dehors.
            let mut text = String::new();
            if chars.next_if_eq(&'\'').is_some() {
                text.push('\'');
            } else {
                while let Some(c) = chars.next() {
                    if c != '\'' {
                        text.push(c);
                    } else if chars.next_if_eq(&'\'').is_some() {
                        text.push('\'');
                    } else {
                        break;
                    }
                }
            }
            out.push((false, text));
        } else if c.is_ascii_alphabetic() {
            let mut run = c.to_string();
            while chars.next_if_eq(&c).is_some() {
                run.push(c);
            }
            if run == "d" && chars.next_if_eq(&'o').is_some() {
                run.push('o');
            }
            out.push((true, run));
        } else {
            out.push((false, c.to_string()));
        }
    }
    out
}

/// `time` : millisecondes depuis minuit. Sans heure, ses motifs restent tels quels.
pub(super) fn format(date: Date, time: Option<i64>, pattern: &str, locale: &DateLocale) -> String {
    let mut out = String::new();
    let (month, weekday) = (date.month() as usize - 1, date.weekday() as usize);
    for (is_token, text) in tokens(pattern) {
        if !is_token {
            out.push_str(&text);
            continue;
        }
        let len = text.len();
        let letter = text.as_bytes()[0];
        if let (b'H' | b'h' | b'm' | b's' | b'a', Some(time)) = (letter, time) {
            let hour = time / 3_600_000;
            let number = match letter {
                b'H' => hour,
                b'h' => (hour + 11) % 12 + 1,
                b'm' => time / 60_000 % 60,
                b's' => time / 1000 % 60,
                _ => {
                    out.push_str(locale.day_periods[usize::from(hour >= 12)]);
                    continue;
                }
            };
            let _ = write!(out, "{number:0len$}");
            continue;
        }
        match (letter, len) {
            (b'd', 2) if text == "do" => out.push_str(locale.ordinals[date.day() as usize - 1]),
            (b'P', 1..=4) => out.push_str(&format(date, time, locale.formats[len - 1], locale)),
            (b'y', 2) => drop(write!(out, "{:02}", date.year().rem_euclid(100))),
            (b'y', _) => drop(write!(out, "{:0len$}", date.year())),
            (b'M', 3) => out.push_str(locale.months_short[month]),
            (b'L', 3) => out.push_str(locale.months_short_alone[month]),
            (b'M', 4) => out.push_str(locale.months[month]),
            (b'L', 4) => out.push_str(locale.months_alone[month]),
            (b'M' | b'L', 1 | 2) => drop(write!(out, "{:0len$}", date.month())),
            (b'd', 1 | 2) => drop(write!(out, "{:0len$}", date.day())),
            (b'E' | b'c', 1..=3) => out.push_str(locale.weekdays_short[weekday]),
            (b'E' | b'c', 4) => out.push_str(locale.weekdays[weekday]),
            (b'E' | b'c', 5) => out.push_str(locale.weekdays_narrow[weekday]),
            (b'E' | b'c', 6) => out.push_str(locale.weekdays_min[weekday]),
            (b'Q', 1) => drop(write!(out, "{}", month / 3 + 1)),
            (b'Q', 3) => out.push_str(locale.quarters_short[month / 3]),
            // Motif inconnu : laissé tel quel, l'erreur se voit.
            _ => out.push_str(&text),
        }
    }
    out
}

pub(super) fn parse(text: &str, pattern: &str) -> Option<Date> {
    /// Retire jusqu'à `max` chiffres du début du texte.
    fn number(rest: &mut &str, max: usize) -> Option<u32> {
        let len = rest.bytes().take(max).take_while(u8::is_ascii_digit).count();
        let (digits, after) = rest.split_at(len);
        *rest = after;
        digits.parse().ok()
    }
    let mut rest = text;
    let (mut year, mut month, mut day) = (None, 1, 1);
    for (is_token, token) in tokens(pattern) {
        match token.as_bytes().first() {
            _ if !is_token => rest = rest.strip_prefix(token.as_str())?,
            Some(b'y') => year = Some(number(&mut rest, 4)?),
            Some(b'M') if token.len() > 2 => {
                let names = if token.len() == 3 { &locale::EN_US.months_short } else { &locale::EN_US.months };
                let starts = |name: &&str| rest.get(..name.len()).is_some_and(|start| start.eq_ignore_ascii_case(name));
                let at = names.iter().position(starts)?;
                rest = &rest[names[at].len()..];
                month = at as u32 + 1;
            }
            Some(b'M') => month = number(&mut rest, 2)?,
            Some(b'd') => day = number(&mut rest, 2)?,
            _ => return None,
        }
    }
    if !rest.is_empty() {
        return None;
    }
    // Comme date-fns, qui refuse l'an zéro.
    Date::new(year.filter(|year| *year > 0)? as i32, month, day)
}

#[cfg(test)]
mod tests {
    use super::super::{Date, locale};

    const DAY: Date = Date { year: 2026, month: 2, day: 3 };

    #[test]
    fn mise_en_forme() {
        for (pattern, expected) in [
            ("yyyy-MM-dd", "2026-02-03"),
            ("LLL dd, y", "Feb 03, 2026"),
            ("PPP", "February 3rd, 2026"),
            ("PPPP", "Tuesday, February 3rd, 2026"),
            ("EEEE, d", "Tuesday, 3"),
            ("cccccc", "Tu"),
            ("QQQ yy", "Q1 26"),
            ("d 'o''clock' ''", "3 o'clock '"),
        ] {
            assert_eq!(DAY.format(pattern), expected, "{pattern}");
        }
        assert_eq!(DAY.format_in("PPPP", &locale::FR), "mardi 3 février 2026");
        assert_eq!(DAY.format_in("PPPP", &locale::ZH_CN), "2026年2月3日 星期二");
        assert_eq!(DAY.format_in(locale::JA.month_year, &locale::JA), "2026年2月");
    }

    #[test]
    fn lecture() {
        assert_eq!(Date::parse("3/2/2026", "dd/MM/yyyy"), Some(DAY));
        assert_eq!(Date::parse("03.02.2026", "dd.MM.yyyy"), Some(DAY));
        assert_eq!(Date::parse("Feb 3, 2026", "MMM d, yyyy"), Some(DAY));
        assert_eq!(Date::parse("3 february 2026", "d MMMM yyyy"), Some(DAY));
        assert_eq!(Date::parse("Fév 3, 2026", "MMM d, yyyy"), None);
        for (text, pattern) in [("31/02/2026", "dd/MM/yyyy"), ("2026-02", "yyyy-MM-dd"), ("2026-02-03x", "yyyy-MM-dd")]
        {
            assert_eq!(Date::parse(text, pattern), None, "{text}");
        }
    }
}
