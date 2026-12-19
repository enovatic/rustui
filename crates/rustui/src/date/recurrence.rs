//! Répétition d'un évènement : la partie de la RFC 5545 qu'emploient les calendriers (ReUI `event-calendar`, MIT).

use super::{Date, Moment, TimeZone, Wall};
use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

/// Nombre maximal d'occurrences visibles rendues pour un évènement.
const MAX_OCCURRENCES: usize = 1000;
/// Nombre maximal de périodes parcourues, même sans rien produire.
const MAX_PERIODS: i64 = 10_000;
const DAY: i64 = 86_400_000;

/// Jours de la semaine dans l'ordre de [`Date::weekday`].
const WEEKDAYS: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];

/// Fréquence d'une répétition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// Jour de la semaine retenu par une répétition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecurrenceDay {
    /// 0 pour dimanche, 6 pour samedi.
    pub weekday: u32,
    /// Rang dans le mois : 2 pour le deuxième, -1 pour le dernier. 0 les retient tous.
    pub ordinal: i32,
}

impl RecurrenceDay {
    /// Tous les jours de la semaine de ce nom. 0 pour dimanche.
    pub const fn every(weekday: u32) -> Self {
        Self { weekday, ordinal: 0 }
    }
}

/// Règle de répétition. Se lit aussi dans une ligne `RRULE` : `"FREQ=WEEKLY;BYDAY=MO,WE".parse()`.
///
/// ```
/// # use rustui::{Frequency, RecurrenceRule};
/// let rule = RecurrenceRule { interval: 2, count: Some(10), ..RecurrenceRule::new(Frequency::Weekly) };
/// assert_eq!(rule.to_string(), "FREQ=WEEKLY;INTERVAL=2;COUNT=10");
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RecurrenceRule {
    pub frequency: Frequency,
    /// Une période sur `interval`.
    pub interval: u32,
    /// Nombre d'occurrences de la série, dates exclues comprises.
    pub count: Option<u32>,
    /// Dernier instant possible, compris.
    pub until: Option<RecurrenceEnd>,
    pub by_weekday: Vec<RecurrenceDay>,
    /// Jours du mois. Un nombre négatif compte depuis la fin.
    pub by_month_day: Vec<i32>,
    /// Mois, de 1 à 12.
    pub by_month: Vec<u32>,
    /// Premier jour de la semaine. Il décide quels jours vont ensemble quand `interval` dépasse 1. Lundi par défaut.
    pub week_start: Option<u32>,
    /// Occurrences supprimées, d'après leur début.
    pub excluded: Vec<Moment>,
    /// Occurrences ajoutées.
    pub extra: Vec<Moment>,
}

/// Fin d'une répétition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecurrenceEnd {
    At(Moment),
    /// Heure lue dans le fuseau d'affichage.
    Wall(Wall),
}

impl RecurrenceEnd {
    fn moment(self, zone: TimeZone) -> Moment {
        match self {
            Self::At(moment) => moment,
            Self::Wall(wall) => zone.moment(wall),
        }
    }
}

impl From<Moment> for RecurrenceEnd {
    fn from(moment: Moment) -> Self {
        Self::At(moment)
    }
}

/// Partie d'une règle de répétition qui n'est pas prise en charge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecurrenceError(String);

impl fmt::Display for RecurrenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Unsupported recurrence part: {}. Use the `occurrences_of` option to plug a full RRULE engine for exotic rules.",
            self.0
        )
    }
}

impl std::error::Error for RecurrenceError {}

impl RecurrenceRule {
    pub const fn new(frequency: Frequency) -> Self {
        Self {
            frequency,
            interval: 1,
            count: None,
            until: None,
            by_weekday: Vec::new(),
            by_month_day: Vec::new(),
            by_month: Vec::new(),
            week_start: None,
            excluded: Vec::new(),
            extra: Vec::new(),
        }
    }
}

impl FromStr for RecurrenceRule {
    type Err = RecurrenceError;

    fn from_str(line: &str) -> Result<Self, RecurrenceError> {
        let line = line.trim();
        let body = match line.get(..6) {
            Some(prefix) if prefix.eq_ignore_ascii_case("RRULE:") => &line[6..],
            _ => line,
        };
        let mut rule = Self::new(Frequency::Daily);
        let mut frequency = None;
        for pair in body.split(';').filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let key = key.to_uppercase();
            let value = value.trim().to_uppercase();
            let refused = |part: &str| RecurrenceError(format!("{key}={part}"));
            let weekday = |name: &str| WEEKDAYS.iter().position(|day| *day == name).map(|day| day as u32);
            match key.as_str() {
                "FREQ" => {
                    frequency = Some(match value.as_str() {
                        "DAILY" => Frequency::Daily,
                        "WEEKLY" => Frequency::Weekly,
                        "MONTHLY" => Frequency::Monthly,
                        "YEARLY" => Frequency::Yearly,
                        _ => return Err(refused(&value)),
                    });
                }
                "INTERVAL" => rule.interval = value.parse().unwrap_or(1).max(1),
                "COUNT" => rule.count = Some(value.parse().unwrap_or(1).max(1)),
                "UNTIL" => rule.until = Some(parse_until(&value).ok_or_else(|| refused(&value))?),
                "BYDAY" => {
                    for part in value.split(',').map(str::trim) {
                        let (ordinal, day) = part.split_at(part.len().saturating_sub(2));
                        let ordinal = if ordinal.is_empty() { Some(0) } else { ordinal.parse().ok() };
                        let (Some(ordinal), Some(weekday)) = (ordinal, weekday(day)) else { return Err(refused(part)) };
                        rule.by_weekday.push(RecurrenceDay { weekday, ordinal });
                    }
                }
                "BYMONTHDAY" => {
                    for part in value.split(',') {
                        rule.by_month_day.push(part.trim().parse().map_err(|_| refused(part))?);
                    }
                }
                "BYMONTH" => rule.by_month = value.split(',').filter_map(|month| month.trim().parse().ok()).collect(),
                "WKST" => rule.week_start = Some(weekday(&value).ok_or_else(|| refused(&value))?),
                _ => return Err(RecurrenceError(key)),
            }
        }
        rule.frequency = frequency.ok_or_else(|| RecurrenceError("missing FREQ".into()))?;
        Ok(rule)
    }
}

/// `AAAAMMJJ`, ou `AAAAMMJJTHHMMSS` suivi ou non de `Z`. Une date seule vaut jusqu'à la fin du jour.
fn parse_until(value: &str) -> Option<RecurrenceEnd> {
    let (date, time) = value.split_once('T').map_or((value, None), |(date, time)| (date, Some(time)));
    let digits = |text: &str, len: usize| text.len() == len && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(date, 8) {
        return None;
    }
    let date = Date::new(date[..4].parse().ok()?, date[4..6].parse().ok()?, date[6..].parse().ok()?)?;
    let (time, utc) = match time {
        Some(time) => (time.trim_end_matches('Z'), time.ends_with('Z')),
        None => ("235959", false),
    };
    if !digits(time, 6) {
        return None;
    }
    let part = |at: usize| time[at..at + 2].parse::<i64>().unwrap_or(0);
    let wall = Wall { date, time: ((part(0) * 60 + part(2)) * 60 + part(4)) * 1000 };
    Some(if utc { RecurrenceEnd::At(TimeZone::UTC.moment(wall)) } else { RecurrenceEnd::Wall(wall) })
}

/// Écrit la règle sous forme de ligne `RRULE`, sans préfixe ni dates ajoutées ou supprimées.
impl fmt::Display for RecurrenceRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn list<T: ToString>(items: &[T]) -> String {
            items.iter().map(T::to_string).collect::<Vec<_>>().join(",")
        }
        f.write_str(match self.frequency {
            Frequency::Daily => "FREQ=DAILY",
            Frequency::Weekly => "FREQ=WEEKLY",
            Frequency::Monthly => "FREQ=MONTHLY",
            Frequency::Yearly => "FREQ=YEARLY",
        })?;
        if self.interval > 1 {
            write!(f, ";INTERVAL={}", self.interval)?;
        }
        if let Some(count) = self.count {
            write!(f, ";COUNT={count}")?;
        }
        if let Some(until) = self.until {
            let (wall, zone) = match until {
                RecurrenceEnd::At(moment) => (TimeZone::UTC.wall(moment), "Z"),
                RecurrenceEnd::Wall(wall) => (wall, ""),
            };
            write!(f, ";UNTIL={}{zone}", wall.format("yyyyMMdd'T'HHmmss"))?;
        }
        if !self.by_weekday.is_empty() {
            let days: Vec<_> = self
                .by_weekday
                .iter()
                .map(|day| {
                    let name = WEEKDAYS[day.weekday as usize % 7];
                    if day.ordinal == 0 { name.to_string() } else { format!("{}{name}", day.ordinal) }
                })
                .collect();
            write!(f, ";BYDAY={}", days.join(","))?;
        }
        if !self.by_month_day.is_empty() {
            write!(f, ";BYMONTHDAY={}", list(&self.by_month_day))?;
        }
        if !self.by_month.is_empty() {
            write!(f, ";BYMONTH={}", list(&self.by_month))?;
        }
        if let Some(day) = self.week_start {
            write!(f, ";WKST={}", WEEKDAYS[day as usize % 7])?;
        }
        Ok(())
    }
}

/// Une occurrence : début, fin, et rang dans la série.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Repeat {
    pub start: Moment,
    pub end: Moment,
    pub index: usize,
}

/// Vrai si l'occurrence touche la période, dont la fin est exclue. Un instant posé sur le début en fait partie.
pub(crate) fn is_visible(start: Moment, end: Moment, range: (Moment, Moment)) -> bool {
    if start == end { start >= range.0 && start < range.1 } else { start < range.1 && end > range.0 }
}

/// Répétition en cours de calcul. Les périodes se comptent depuis le début de la série, sans dérive.
struct Series<'a> {
    rule: &'a RecurrenceRule,
    zone: TimeZone,
    start: Moment,
    wall: Wall,
    interval: i64,
    /// Jours choisis d'une répétition hebdomadaire.
    days: Vec<u32>,
    /// Mois parcourus par une répétition annuelle.
    months: Vec<u32>,
    week_start: u32,
}

impl Series<'_> {
    fn from_week_start(&self, weekday: u32) -> i64 {
        i64::from((weekday + 7 - self.week_start) % 7)
    }

    /// Premier jour de la période, ou son ancre.
    fn anchor(&self, period: i64) -> Date {
        let (date, step) = (self.wall.date, period * self.interval);
        match self.rule.frequency {
            Frequency::Daily => date.add_days(step),
            Frequency::Weekly => date.add_days(step * 7),
            Frequency::Monthly => date.add_months(step as i32),
            Frequency::Yearly => date.add_years(step as i32),
        }
    }

    fn at(&self, date: Date) -> Moment {
        self.zone.moment(Wall { date, time: self.wall.time })
    }

    /// Jours retenus dans un mois, dans l'ordre.
    fn month_days(&self, first: Date) -> Vec<Date> {
        let total = first.end_of_month().day();
        let rule = self.rule;
        let by_number = (!rule.by_month_day.is_empty()).then(|| {
            let place = |day: &i32| if *day < 0 { total as i32 + 1 + day } else { *day };
            let days = rule.by_month_day.iter().map(place).filter(|day| *day >= 1 && *day <= total as i32);
            days.map(|day| day as u32).collect::<BTreeSet<_>>()
        });
        let by_name = (!rule.by_weekday.is_empty()).then(|| {
            let mut days = BTreeSet::new();
            for wanted in &rule.by_weekday {
                let same: Vec<u32> =
                    (1..=total).filter(|day| first.add_days(i64::from(*day) - 1).weekday() == wanted.weekday).collect();
                match wanted.ordinal {
                    0 => days.extend(same),
                    ordinal if ordinal > 0 => days.extend(same.get(ordinal as usize - 1)),
                    ordinal => days.extend(same.iter().rev().nth(ordinal.unsigned_abs() as usize - 1)),
                }
            }
            days
        });
        let days = match (by_number, by_name) {
            (Some(a), Some(b)) => a.intersection(&b).copied().collect(),
            (Some(days), None) | (None, Some(days)) => days,
            // Le 31 devient le dernier jour d'un mois plus court.
            (None, None) => BTreeSet::from([self.wall.date.day().min(total)]),
        };
        days.into_iter().map(|day| first.add_days(i64::from(day) - 1)).collect()
    }

    /// Occurrences d'une période, dans l'ordre.
    fn candidates(&self, period: i64) -> Vec<Moment> {
        let anchor = self.anchor(period);
        let dates = match self.rule.frequency {
            Frequency::Weekly if !self.days.is_empty() => {
                let first = anchor.add_days(-self.from_week_start(anchor.weekday()));
                (0..7).map(|day| first.add_days(day)).filter(|day| self.days.contains(&day.weekday())).collect()
            }
            Frequency::Daily | Frequency::Weekly => vec![anchor],
            Frequency::Monthly => self.month_days(anchor.start_of_month()),
            Frequency::Yearly => {
                let year = anchor.start_of_year();
                self.months.iter().flat_map(|month| self.month_days(year.add_months(*month as i32 - 1))).collect()
            }
        };
        let kept = dates.into_iter().filter(|date| self.passes(*date)).map(|date| self.at(date));
        kept.filter(|moment| *moment >= self.start).collect()
    }

    /// Aux petites fréquences, les jours et les mois choisis retirent des occurrences au lieu d'en ajouter.
    fn passes(&self, date: Date) -> bool {
        let rule = self.rule;
        if rule.frequency != Frequency::Yearly && !rule.by_month.is_empty() && !rule.by_month.contains(&date.month()) {
            return false;
        }
        if rule.frequency != Frequency::Daily {
            return true;
        }
        let total = date.end_of_month().day() as i32;
        let is_day = |day: &i32| (if *day < 0 { total + 1 + day } else { *day }) == date.day() as i32;
        (rule.by_weekday.is_empty() || rule.by_weekday.iter().any(|day| day.weekday == date.weekday()))
            && (rule.by_month_day.is_empty() || rule.by_month_day.iter().any(is_day))
    }

    /// Premier ou dernier instant possible d'une période.
    fn edge(&self, period: i64, last: bool) -> Moment {
        let anchor = self.anchor(period);
        let of_month = |date: Date| if last { date.end_of_month() } else { date.start_of_month() };
        let date = match self.rule.frequency {
            Frequency::Weekly if !self.days.is_empty() => {
                anchor.add_days(if last { 6 } else { 0 } - self.from_week_start(anchor.weekday()))
            }
            Frequency::Daily | Frequency::Weekly => anchor,
            Frequency::Monthly => of_month(anchor),
            Frequency::Yearly => {
                let month = if last { self.months.last() } else { self.months.first() };
                of_month(anchor.start_of_year().add_months(month.map_or(0, |month| *month as i32 - 1)))
            }
        };
        self.at(date)
    }
}

/// Occurrences d'un évènement répété qui touchent la période. L'heure reste la même à l'horloge, été comme hiver.
pub(crate) fn expand(
    rule: &RecurrenceRule,
    (start, end): (Moment, Moment),
    range: (Moment, Moment),
    zone: TimeZone,
) -> Result<Vec<Repeat>, RecurrenceError> {
    let weekly = rule.frequency == Frequency::Weekly;
    if weekly && rule.by_weekday.iter().any(|day| day.ordinal != 0) {
        return Err(RecurrenceError("BYDAY ordinal outside monthly/yearly".into()));
    }
    let wall = zone.wall(start);
    let mut months: Vec<u32> = rule.by_month.iter().copied().filter(|month| (1..=12).contains(month)).collect();
    months.sort_unstable();
    months.dedup();
    if months.is_empty() {
        months.push(wall.date.month());
    }
    let days: BTreeSet<u32> =
        if weekly { rule.by_weekday.iter().map(|day| day.weekday).collect() } else { BTreeSet::new() };
    let series = Series {
        rule,
        zone,
        start,
        wall,
        interval: i64::from(rule.interval.max(1)),
        days: days.into_iter().collect(),
        months,
        week_start: rule.week_start.unwrap_or(1),
    };

    let duration = end - start;
    // Une durée de jours entiers se compte à l'horloge : un évènement de trois jours en garde trois si l'heure change.
    let whole_days = (duration as f64 / DAY as f64).round() as i64;
    let whole_days = (whole_days > 0 && zone.add_days(start, whole_days) == end).then_some(whole_days);
    let end_of = |start: Moment| whole_days.map_or(start + duration, |days| zone.add_days(start, days));
    let until = rule.until.map(|until| until.moment(zone));

    // Une série ancienne reprend un peu avant la période au lieu de partir du début.
    let length = match rule.frequency {
        Frequency::Daily => DAY,
        Frequency::Weekly => 7 * DAY,
        Frequency::Monthly => 2_629_746_000,
        Frequency::Yearly => 31_556_952_000,
    };
    let ahead = range.0 - start - duration;
    let mut period = if ahead > 0 { (ahead / (length * series.interval) - 2).max(0) } else { 0 };
    while series.edge(period, true) + duration <= range.0 {
        period += 1;
    }
    // Rang de la première occurrence de cette période dans la série.
    let varies = matches!(rule.frequency, Frequency::Monthly | Frequency::Yearly)
        && !(rule.by_weekday.is_empty() && rule.by_month_day.is_empty() && rule.by_month.is_empty())
        || !rule.by_month.is_empty()
        || rule.frequency == Frequency::Daily && !(rule.by_weekday.is_empty() && rule.by_month_day.is_empty());
    let mut index = if period == 0 {
        0
    } else if varies {
        (0..period).map(|period| series.candidates(period).len()).sum()
    } else if !series.days.is_empty() {
        series.candidates(0).len() + (period as usize - 1) * series.days.len()
    } else {
        period as usize
    };

    let mut out = Vec::new();
    let last = period + MAX_PERIODS;
    'periods: while period < last && out.len() < MAX_OCCURRENCES {
        if rule.count.is_some_and(|count| index >= count as usize) {
            break;
        }
        let first = series.edge(period, false);
        if first >= range.1 || until.is_some_and(|until| first > until) {
            break;
        }
        for start in series.candidates(period) {
            if rule.count.is_some_and(|count| index >= count as usize)
                || until.is_some_and(|until| start > until)
                || out.len() >= MAX_OCCURRENCES
            {
                break 'periods;
            }
            let end = end_of(start);
            // Une date supprimée garde son rang : `count` la compte.
            if !rule.excluded.contains(&start) && is_visible(start, end, range) {
                out.push(Repeat { start, end, index });
            }
            index += 1;
        }
        period += 1;
    }

    for start in &rule.extra {
        let (start, end) = (*start, end_of(*start));
        let known = out.iter().any(|repeat: &Repeat| repeat.start == start);
        if !known && !rule.excluded.contains(&start) && is_visible(start, end, range) {
            out.push(Repeat { start, end, index });
            index += 1;
        }
    }
    out.sort_by_key(|repeat| repeat.start);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone() -> TimeZone {
        TimeZone::named("Europe/Paris").expect("fuseau connu")
    }

    fn at(date: &str, hour: i64) -> Moment {
        zone().moment(Wall::new(date.parse().expect("date valide"), hour, 0))
    }

    /// Dates des occurrences entre deux jours.
    fn days(rule: &str, start: &str, from: &str, to: &str) -> Vec<String> {
        let rule: RecurrenceRule = rule.parse().expect("règle valide");
        let event = (at(start, 9), at(start, 10));
        let found = expand(&rule, event, (at(from, 0), at(to, 0)), zone()).expect("règle prise en charge");
        assert!(found.iter().all(|repeat| zone().wall(repeat.start).hour() == 9));
        found.iter().map(|repeat| zone().wall(repeat.start).format("MM-dd")).collect()
    }

    #[test]
    fn frequences() {
        assert_eq!(
            days("FREQ=DAILY;INTERVAL=2", "2026-03-27", "2026-03-27", "2026-04-02"),
            ["03-27", "03-29", "03-31"]
        );
        assert_eq!(
            days("FREQ=WEEKLY;BYDAY=MO,WE;COUNT=3", "2026-12-02", "2026-11-01", "2027-01-01"),
            ["12-02", "12-07", "12-09"]
        );
        assert_eq!(
            days("FREQ=MONTHLY", "2026-01-31", "2026-01-01", "2026-05-01"),
            ["01-31", "02-28", "03-31", "04-30"]
        );
        assert_eq!(days("FREQ=MONTHLY;BYDAY=-1FR", "2026-01-01", "2026-01-01", "2026-03-01"), ["01-30", "02-27"]);
        assert_eq!(days("FREQ=YEARLY;BYMONTH=11;BYDAY=4TH", "2020-01-01", "2026-01-01", "2027-01-01"), ["11-26"]);
        assert_eq!(days("FREQ=DAILY;BYDAY=MO", "2026-12-01", "2026-12-01", "2026-12-16"), ["12-07", "12-14"]);
    }

    #[test]
    fn limites() {
        // Le nombre d'occurrences compte depuis le début, même quand la période affichée commence bien après.
        assert_eq!(days("FREQ=DAILY;COUNT=400", "2025-01-01", "2026-02-03", "2026-03-01"), ["02-03", "02-04"]);
        assert_eq!(
            days("FREQ=DAILY;UNTIL=20261203", "2026-12-01", "2026-12-01", "2027-01-01"),
            ["12-01", "12-02", "12-03"]
        );
        // Une semaine sur deux : le premier jour de la semaine décide quels jours vont ensemble.
        assert_eq!(
            days("FREQ=WEEKLY;INTERVAL=2;BYDAY=SU,MO", "2026-12-06", "2026-12-01", "2026-12-25"),
            ["12-06", "12-14", "12-20"]
        );
        assert_eq!(
            days("FREQ=WEEKLY;INTERVAL=2;BYDAY=SU,MO;WKST=SU", "2026-12-06", "2026-12-01", "2026-12-25"),
            ["12-06", "12-07", "12-20", "12-21"]
        );
    }

    #[test]
    fn ecriture() {
        for line in [
            "FREQ=WEEKLY;INTERVAL=2;COUNT=5;BYDAY=MO,-1FR;WKST=SU",
            "FREQ=MONTHLY;UNTIL=20261203T101500Z;BYMONTHDAY=1,-1",
            "FREQ=YEARLY;BYMONTH=2,11",
        ] {
            assert_eq!(line.parse::<RecurrenceRule>().expect("règle valide").to_string(), line);
        }
        assert!("rrule:freq=daily".parse::<RecurrenceRule>().is_ok());
        for line in ["COUNT=2", "FREQ=HOURLY", "FREQ=DAILY;BYDAY=XX", "FREQ=DAILY;BYSETPOS=1", "FREQ=DAILY;UNTIL=2026"]
        {
            assert!(line.parse::<RecurrenceRule>().is_err(), "{line}");
        }
    }

    #[test]
    fn dates_ajoutees_et_supprimees() {
        let mut rule: RecurrenceRule = "FREQ=DAILY;COUNT=3".parse().expect("règle valide");
        rule.excluded = vec![at("2026-12-02", 9)];
        rule.extra = vec![at("2026-12-10", 9), at("2026-12-01", 9)];
        let event = (at("2026-12-01", 9), at("2026-12-01", 10));
        let found = expand(&rule, event, (at("2026-12-01", 0), at("2027-01-01", 0)), zone()).expect("règle simple");
        let found: Vec<_> = found.iter().map(|repeat| (zone().date(repeat.start).day(), repeat.index)).collect();
        assert_eq!(found, [(1, 0), (3, 2), (10, 3)]);
    }
}
