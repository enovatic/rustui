//! Valeurs de date, absolues ou relatives. D'après `filters-date.tsx` de ReUI (MIT).

use super::types::FilterValue;
use crate::Date;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterDateUnit {
    #[default]
    Day,
    Week,
    Month,
    Year,
}

impl FilterDateUnit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
            Self::Year => "year",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [Self::Day, Self::Week, Self::Month, Self::Year].into_iter().find(|unit| unit.as_str() == text)
    }
}

/// Écart avec aujourd'hui, recalculé à chaque lecture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilterRelativeDate {
    pub unit: FilterDateUnit,
    pub offset: i32,
}

impl FilterRelativeDate {
    pub const TODAY: Self = Self::new(FilterDateUnit::Day, 0);
    pub const TOMORROW: Self = Self::new(FilterDateUnit::Day, 1);
    pub const YESTERDAY: Self = Self::new(FilterDateUnit::Day, -1);
    pub const NEXT_WEEK: Self = Self::new(FilterDateUnit::Week, 1);

    pub const fn new(unit: FilterDateUnit, offset: i32) -> Self {
        Self { unit, offset }
    }

    /// Le jour désigné, vu de `now`.
    pub fn resolve(self, now: Date) -> Date {
        match self.unit {
            FilterDateUnit::Day => now.add_days(i64::from(self.offset)),
            FilterDateUnit::Week => now.add_days(i64::from(self.offset) * 7),
            FilterDateUnit::Month => now.add_months(self.offset),
            FilterDateUnit::Year => now.add_years(self.offset),
        }
    }
}

/// Date d'une règle. « Aujourd'hui » reste relatif : une vue enregistrée ne se fige pas au jour de sa création.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilterDateValue {
    /// Un jour précis. Exclut `relative`.
    pub date: Option<Date>,
    pub relative: Option<FilterRelativeDate>,
    /// Heure facultative, `HH:mm`.
    pub time: Option<String>,
}

impl From<Date> for FilterDateValue {
    fn from(date: Date) -> Self {
        Self { date: Some(date), ..Self::default() }
    }
}

impl From<FilterRelativeDate> for FilterDateValue {
    fn from(relative: FilterRelativeDate) -> Self {
        Self { relative: Some(relative), ..Self::default() }
    }
}

impl From<FilterDateValue> for FilterValue {
    fn from(value: FilterDateValue) -> Self {
        let mut parts = Vec::new();
        if let Some(date) = value.date {
            parts.push(("date".to_string(), date.to_string().into()));
        }
        if let Some(relative) = value.relative {
            let unit = FilterValue::from(relative.unit.as_str());
            let relative = FilterValue::record([("unit", unit), ("offset", relative.offset.into())]);
            parts.push(("relative".to_string(), relative));
        }
        if let Some(time) = value.time {
            parts.push(("time".to_string(), time.into()));
        }
        Self::Record(parts)
    }
}

impl FilterDateValue {
    /// Relit une date enregistrée dans une règle.
    pub fn from_value(value: &FilterValue) -> Option<Self> {
        let text = |key: &str| value.get(key).and_then(FilterValue::as_str);
        let relative = value.get("relative").and_then(|relative| {
            Some(FilterRelativeDate {
                unit: FilterDateUnit::parse(relative.get("unit")?.as_str()?)?,
                offset: relative.get("offset")?.as_number()? as i32,
            })
        });
        let date = text("date").and_then(|date| date.parse().ok());
        (date.is_some() || relative.is_some()).then(|| Self { date, relative, time: text("time").map(str::to_string) })
    }

    pub fn time(mut self, time: Option<String>) -> Self {
        self.time = time.filter(|time| !time.is_empty());
        self
    }

    /// Le jour désigné, vu de `now`.
    pub fn resolve(&self, now: Date) -> Option<Date> {
        self.relative.map(|relative| relative.resolve(now)).or(self.date)
    }

    /// Lit une phrase anglaise : `today`, `in 3 days`, `last friday`, `Aug 14`, `2026-08-14`… Une phrase relative
    /// donne une date relative.
    pub fn parse(text: &str, now: Date) -> Option<Self> {
        const WEEKDAYS: [&str; 7] = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];
        const FORMATS: [&str; 10] = [
            "yyyy-MM-dd",
            "MM/dd/yyyy",
            "M/d/yyyy",
            "dd/MM/yyyy",
            "MMMM d, yyyy",
            "MMM d, yyyy",
            "MMMM d",
            "MMM d",
            "d MMMM yyyy",
            "d MMM yyyy",
        ];
        let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let input = words.join(" ");
        let relative = |unit, offset| Some(FilterRelativeDate::new(unit, offset).into());
        match words[..] {
            [] => return None,
            ["today" | "now"] => return relative(FilterDateUnit::Day, 0),
            ["tomorrow"] => return relative(FilterDateUnit::Day, 1),
            ["yesterday"] => return relative(FilterDateUnit::Day, -1),
            _ => {}
        }
        if let [direction @ ("next" | "last" | "this"), unit] = words[..]
            && let Some(unit) = FilterDateUnit::parse(unit)
        {
            return relative(unit, i32::from(direction == "next") - i32::from(direction == "last"));
        }
        // « in 3 days », « 3 days ago », « in 2 weeks »
        let past = words.last() == Some(&"ago");
        let counted = words.strip_prefix(&["in"]).unwrap_or(&words);
        if let [count, unit] = *counted.strip_suffix(&["ago"]).unwrap_or(counted)
            && count.bytes().all(|byte| byte.is_ascii_digit())
            && let Some(unit) = FilterDateUnit::parse(unit.strip_suffix('s').unwrap_or(unit))
            && let Ok(count) = count.parse::<i32>()
        {
            return relative(unit, if past { -count } else { count });
        }
        // « next tuesday », « last friday », « tuesday »
        let (qualifier, day) = match words[..] {
            [qualifier @ ("next" | "last" | "this"), day] => (Some(qualifier), Some(day)),
            [day] => (None, Some(day)),
            _ => (None, None),
        };
        if let Some(index) = day.and_then(|day| WEEKDAYS.iter().position(|name| *name == day)) {
            let delta = index as i32 - now.weekday() as i32;
            // « last » est toujours passé ; les autres désignent le prochain, jamais aujourd'hui.
            let delta = match qualifier {
                Some("last") if delta >= 0 => delta - 7,
                Some("last") => delta,
                _ if delta <= 0 => delta + 7,
                _ => delta,
            };
            return relative(FilterDateUnit::Day, delta);
        }
        FORMATS.into_iter().find_map(|pattern| {
            // « Aug 14 » prend l'année en cours.
            let date = if pattern.contains("yyyy") {
                Date::parse(&input, pattern)
            } else {
                Date::parse(&format!("{input}, {}", now.year()), &format!("{pattern}, yyyy"))
            };
            date.map(Self::from)
        })
    }

    /// Phrase anglaise, par exemple `tomorrow`, `in 3 weeks` ou `Aug 14, 2026` selon le motif.
    pub fn format(&self, pattern: &str) -> String {
        if let Some(FilterRelativeDate { unit, offset }) = self.relative {
            let count = offset.unsigned_abs();
            let name = format!("{}{}", unit.as_str(), if count == 1 { "" } else { "s" });
            return match (unit, offset) {
                (FilterDateUnit::Day, 0) => "today".to_string(),
                (FilterDateUnit::Day, 1) => "tomorrow".to_string(),
                (FilterDateUnit::Day, -1) => "yesterday".to_string(),
                (_, 0) => format!("this {}", unit.as_str()),
                (_, 1..) => format!("in {count} {name}"),
                _ => format!("{count} {name} ago"),
            };
        }
        let Some(date) = self.date else { return String::new() };
        let day = date.format(pattern);
        match &self.time {
            Some(time) => format!("{day} {time}"),
            None => day,
        }
    }
}

/// `HH:mm`, de `00:00` à `23:59`.
pub fn is_filter_time(time: &str) -> bool {
    let &[h1, h2, b':', m1, m2] = time.as_bytes() else { return false };
    let hours = matches!((h1, h2), (b'0' | b'1', b'0'..=b'9') | (b'2', b'0'..=b'3'));
    hours && matches!((m1, m2), (b'0'..=b'5', b'0'..=b'9'))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un mardi.
    const NOW: Date = Date::new(2026, 2, 3).unwrap();

    #[test]
    fn phrases_stay_relative() {
        let of = |unit, offset| Some(FilterRelativeDate::new(unit, offset).into());
        for (text, expected) in [
            (" Today ", of(FilterDateUnit::Day, 0)),
            ("in 3 days", of(FilterDateUnit::Day, 3)),
            ("2 weeks ago", of(FilterDateUnit::Week, -2)),
            ("last month", of(FilterDateUnit::Month, -1)),
            ("this year", of(FilterDateUnit::Year, 0)),
            ("tuesday", of(FilterDateUnit::Day, 7)),
            ("next friday", of(FilterDateUnit::Day, 3)),
            ("last tuesday", of(FilterDateUnit::Day, -7)),
            ("last monday", of(FilterDateUnit::Day, -1)),
            ("someday", None),
            ("", None),
        ] {
            assert_eq!(FilterDateValue::parse(text, NOW), expected, "{text}");
        }
    }

    #[test]
    fn explicit_dates_are_absolute() {
        let day = Date::new(2026, 8, 14).map(FilterDateValue::from);
        for text in ["Aug 14", "August 14", "14 aug 2026", "8/14/2026", "14/08/2026", "2026-08-14", "Aug 14, 2026"] {
            assert_eq!(FilterDateValue::parse(text, NOW), day, "{text}");
        }
    }

    #[test]
    fn values_survive_a_round_trip() {
        for value in [
            FilterDateValue::from(NOW).time(Some("09:30".into())),
            FilterDateValue::from(FilterRelativeDate::new(FilterDateUnit::Week, -2)),
        ] {
            assert_eq!(FilterDateValue::from_value(&value.clone().into()), Some(value));
        }
    }

    #[test]
    fn wording() {
        let of = |unit, offset| FilterDateValue::from(FilterRelativeDate::new(unit, offset)).format("MMM d, yyyy");
        assert_eq!(of(FilterDateUnit::Day, 0), "today");
        assert_eq!(of(FilterDateUnit::Week, 1), "in 1 week");
        assert_eq!(of(FilterDateUnit::Month, -3), "3 months ago");
        assert_eq!(of(FilterDateUnit::Year, 0), "this year");
        assert_eq!(FilterDateValue::from(NOW).time(Some("09:30".into())).format("MMM d, yyyy"), "Feb 3, 2026 09:30");
        assert!(is_filter_time("23:59") && !is_filter_time("24:00") && !is_filter_time("9:30"));
    }
}
