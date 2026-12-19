//! Graduations de l'axe du temps.

use super::labels::GanttLabels;
use super::model::GanttScale;
use crate::date::{Date, DateLocale, Moment, TimeZone};
use crate::schedule::{MomentRange, OffDays};

const DAY: f64 = 86_400_000.0;

/// Colonne de l'axe : une heure, un jour, une semaine ou un mois.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Unit {
    pub label: String,
    pub start: Moment,
    /// Largeur relative, proportionnelle à la durée réelle : un jour de 23 h est un peu plus étroit.
    pub weight: f64,
    pub is_today: bool,
    pub is_off: bool,
    /// Place dans l'axe, de 0 à 1.
    pub from: f64,
    pub width: f64,
}

/// Regroupement de colonnes, au-dessus d'elles.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Group {
    pub label: String,
    pub span: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Axis {
    pub units: Vec<Unit>,
    pub groups: Vec<Group>,
    /// Limites entre les regroupements, de 0 à 1.
    pub boundaries: Vec<f64>,
    /// Largeur d'une colonne sans zoom, en rem.
    pub unit_width: f64,
    /// Toutes les colonnes ont la même largeur.
    pub uniform: bool,
}

/// Ce dont dépend l'axe.
pub(super) struct AxisSetup<'a> {
    pub scale: GanttScale,
    pub range: MomentRange,
    pub zone: TimeZone,
    /// Durée d'une colonne à l'échelle du jour, en minutes.
    pub interval: i64,
    pub week_start: u32,
    pub locale: &'static DateLocale,
    pub labels: &'a GanttLabels,
    pub off_days: &'a OffDays,
    pub today: Date,
    /// Largeur imposée d'une colonne.
    pub unit_width: Option<f64>,
}

/// Colonnes et regroupements en cours de construction.
#[derive(Default)]
struct Building {
    units: Vec<Unit>,
    groups: Vec<(String, Group)>,
}

impl Building {
    fn unit(&mut self, label: String, start: Moment, weight: f64, is_today: bool, is_off: bool) {
        self.units.push(Unit { label, start, weight, is_today, is_off, from: 0.0, width: 0.0 });
    }

    /// Agrandit le dernier regroupement si c'est encore le même, sinon en ouvre un autre.
    fn group(&mut self, key: String, span: f64, label: impl FnOnce() -> String) {
        match self.groups.last_mut() {
            Some((last, group)) if *last == key => group.span += span,
            _ => self.groups.push((key, Group { label: label(), span })),
        }
    }
}

impl Axis {
    pub fn new(setup: AxisSetup) -> Self {
        let AxisSetup { scale, range, zone, interval, week_start, locale, labels, off_days, today, unit_width } = setup;
        let mut axis = Building::default();
        let is_off = |day: Date| off_days.days.iter().any(|matcher| matcher.matches(day));
        let mut day = zone.date(range.start);
        while zone.midnight(day) < range.end {
            let start = zone.midnight(day);
            let next = match scale {
                GanttScale::Day | GanttScale::Week | GanttScale::Month => day.add_days(1),
                GanttScale::Quarter => day.add_days(7),
                GanttScale::Year => day.start_of_month().add_months(1),
            };
            let length = (zone.midnight(next) - start) as f64;
            let holds_today = day <= today && today < next;
            match scale {
                GanttScale::Day => {
                    let pattern = if interval % 60 == 0 { labels.time_gutter } else { "h:mm" };
                    let minutes = length / 60_000.0;
                    let mut span = 0.0;
                    let mut at = 0;
                    while (at as f64) < minutes {
                        let time = start.add_minutes(at);
                        // Le changement d'heure peut laisser une dernière colonne plus courte.
                        let weight = (interval as f64).min(minutes - at as f64) / interval as f64;
                        axis.unit(zone.wall(time).format_in(pattern, locale), time, weight, false, is_off(day));
                        span += weight;
                        at += interval;
                    }
                    axis.group(day.to_string(), span, || day.format_in(labels.day_title, locale));
                }
                GanttScale::Week | GanttScale::Month => {
                    let weight = length / DAY;
                    axis.unit(day.format_in("EEE d", locale), start, weight, day == today, is_off(day));
                    let week = day.start_of_week(week_start);
                    axis.group(week.to_string(), weight, || {
                        let number = (labels.week)(day.week(week_start, locale.first_week_contains));
                        let last = week.add_days(6);
                        let (first_format, last_format) = labels.week_days;
                        format!(
                            "{number} {} - {}",
                            week.format_in(first_format, locale),
                            last.format_in(last_format, locale)
                        )
                    });
                }
                GanttScale::Quarter => {
                    let weight = length / (7.0 * DAY);
                    axis.unit(day.format_in("MMM d", locale), start, weight, holds_today, false);
                    axis.group(day.format("yyyy-MM"), weight, || day.format_in("MMMM", locale));
                }
                GanttScale::Year => {
                    let weight = length / DAY;
                    axis.unit(day.format_in("MMM", locale), start, weight, holds_today, false);
                    axis.group(day.format("yyyy-QQQ"), weight, || day.format_in("QQQ yyyy", locale));
                }
            }
            day = next;
        }

        let Building { mut units, groups } = axis;
        let total: f64 = units.iter().map(|unit| unit.weight).sum();
        let mut before = 0.0;
        for unit in &mut units {
            unit.from = before / total;
            unit.width = unit.weight / total;
            before += unit.weight;
        }
        let groups: Vec<Group> = groups.into_iter().map(|(_, group)| group).collect();
        let boundaries = groups.iter().scan(0.0, |before, group| {
            *before += group.span;
            Some(*before / total)
        });
        let boundaries = boundaries.take(groups.len().saturating_sub(1)).collect();
        let natural = match scale {
            GanttScale::Day => (5.0 * (interval as f64 / 60.0)).max(2.5),
            GanttScale::Week | GanttScale::Year => 10.0,
            GanttScale::Month => 4.0,
            GanttScale::Quarter => 8.0,
        };
        let uniform = units.iter().all(|unit| (unit.weight - units[0].weight).abs() < 1e-9);
        Self { units, groups, boundaries, unit_width: unit_width.unwrap_or(natural), uniform }
    }

    /// Largeur naturelle de l'axe, en rem.
    pub fn width(&self, zoom: f64) -> f64 {
        self.units.len() as f64 * self.unit_width * zoom
    }

    /// Colonne située à cette fraction de l'axe : son rang, son début et celui de la suivante.
    pub fn stop(&self, fraction: f64) -> Option<Stop> {
        let last = self.units.len().checked_sub(1)?;
        let index = self.units.iter().position(|unit| fraction < unit.from + unit.width).unwrap_or(last);
        let start = self.units[index].start;
        let end = self.units.get(index + 1).map_or(start, |next| next.start);
        Some(Stop { index, start, end: end.max(start + 1) })
    }
}

/// Créneau proposé sous le pointeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stop {
    pub index: usize,
    pub start: Moment,
    pub end: Moment,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::locale::EN_US;

    fn axis(scale: GanttScale, day: &str, zone: TimeZone) -> Axis {
        let day: Date = day.parse().expect("date valide");
        let (range, _) = scale.ranges(zone.midnight(day), zone, 0);
        Axis::new(AxisSetup {
            scale,
            range,
            zone,
            interval: 60,
            week_start: 0,
            locale: &EN_US,
            labels: &GanttLabels::default(),
            off_days: &true.into(),
            today: day,
            unit_width: None,
        })
    }

    #[test]
    fn graduations() {
        let month = axis(GanttScale::Month, "2026-12-17", TimeZone::UTC);
        assert_eq!((month.units.len(), month.groups.len(), month.boundaries.len()), (31, 5, 4));
        assert_eq!(month.groups[0], Group { label: "W49 Nov 29 - 5".into(), span: 5.0 });
        assert_eq!(month.units[16].label, "Thu 17");
        assert!(month.units[16].is_today && month.units[4].is_off && !month.units[6].is_off);
        assert!(month.uniform);
        let stop = month.stop(0.5).expect("un créneau");
        assert_eq!((stop.index, stop.end - stop.start), (15, 86_400_000));
        let quarter = axis(GanttScale::Quarter, "2026-12-17", TimeZone::UTC);
        let names: Vec<_> = quarter.groups.iter().map(|group| group.label.as_str()).collect();
        assert_eq!(names, ["September", "October", "November", "December"]);
        let year = axis(GanttScale::Year, "2026-12-17", TimeZone::UTC);
        assert_eq!((year.units.len(), year.groups[3].label.as_str(), year.uniform), (12, "Q4 2026", false));
    }

    #[test]
    fn jour_court() {
        let day = axis(GanttScale::Day, "2026-03-29", TimeZone::named("Europe/Paris").expect("fuseau connu"));
        assert_eq!((day.units.len(), day.groups[0].span), (23, 23.0));
        assert_eq!(day.units[2].label, "3 AM");
        assert_eq!(day.groups[0].label, "Sunday, March 29, 2026");
    }
}
