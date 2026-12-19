//! Calculs du calendrier d'évènements : périodes des vues, découpage par jour, empilement.

use crate::date::{Date, Moment, TimeZone};
use crate::schedule::{MomentRange, Occurrence};
use std::cmp::Reverse;
use std::collections::HashMap;

/// Vue du calendrier d'évènements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarView {
    #[default]
    Month,
    Week,
    Day,
    /// Quelques jours à partir de la date, voir la prop `day_count`.
    Days,
    Agenda,
    /// Une colonne par ressource, sur un jour.
    Resource,
}

impl CalendarView {
    /// Toutes les vues, dans l'ordre du menu.
    pub const ALL: [Self; 6] = [Self::Month, Self::Week, Self::Day, Self::Days, Self::Agenda, Self::Resource];

    /// Nom employé par les attributs `data-view`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Month => "month",
            Self::Week => "week",
            Self::Day => "day",
            Self::Days => "days",
            Self::Agenda => "agenda",
            Self::Resource => "resource",
        }
    }

    /// Vrai pour les vues graduées en heures.
    pub const fn has_hours(self) -> bool {
        matches!(self, Self::Week | Self::Day | Self::Days | Self::Resource)
    }

    /// Jours affichés, puis jours de la période elle-même. La fin est exclue.
    pub(super) fn days(self, at: Date, rules: ViewRules) -> (DaySpan, DaySpan) {
        let ViewRules { week_start, day_count, agenda_days, fixed_weeks, .. } = rules;
        let span = |start: Date, days: i64| {
            let span = DaySpan { start, end: start.add_days(days) };
            (span, span)
        };
        match self {
            Self::Month => {
                let active = DaySpan { start: at.start_of_month(), end: at.start_of_month().add_months(1) };
                let start = active.start.start_of_week(week_start);
                let end = if fixed_weeks {
                    start.add_days(42)
                } else {
                    active.end.add_days(-1).start_of_week(week_start).add_days(7)
                };
                (DaySpan { start, end }, active)
            }
            Self::Week => span(at.start_of_week(week_start), 7),
            Self::Day | Self::Resource => span(at, 1),
            Self::Days => span(at, day_count.max(1)),
            Self::Agenda => span(at, agenda_days.max(1)),
        }
    }

    /// Date avancée ou reculée d'autant de périodes.
    pub(super) fn step(self, at: Moment, periods: i32, rules: ViewRules) -> Moment {
        let ViewRules { zone, day_count, agenda_days, .. } = rules;
        let days = match self {
            Self::Month => {
                let stepped = zone.add_months(at, periods);
                let (from, to) = (zone.date(at), zone.date(stepped));
                // Une fin de mois reste une fin de mois : avancer puis reculer ramène au même jour.
                let is_last = from == from.end_of_month();
                return if is_last { zone.add_days(stepped, to.end_of_month().days_since(to)) } else { stepped };
            }
            Self::Week => 7,
            Self::Day | Self::Resource => 1,
            Self::Days => day_count.max(1),
            Self::Agenda => agenda_days.max(1),
        };
        zone.add_days(at, days * i64::from(periods))
    }
}

/// Ce dont dépend la période d'une vue.
#[derive(Clone, Copy)]
pub(super) struct ViewRules {
    pub zone: TimeZone,
    pub week_start: u32,
    pub day_count: i64,
    pub agenda_days: i64,
    /// Toujours six semaines dans la vue du mois.
    pub fixed_weeks: bool,
}

/// Jours qui se suivent. La fin est exclue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DaySpan {
    pub start: Date,
    pub end: Date,
}

impl DaySpan {
    pub fn iter(self) -> impl Iterator<Item = Date> {
        (0..self.end.days_since(self.start)).map(move |n| self.start.add_days(n))
    }

    pub fn contains(self, day: Date) -> bool {
        day >= self.start && day < self.end
    }

    pub fn moments(self, zone: TimeZone) -> MomentRange {
        MomentRange::new(zone.midnight(self.start), zone.midnight(self.end))
    }
}

// ------------------------------------------------------------------ ressources

/// Ressource à réserver : une salle, une personne. La vue des ressources affiche une colonne par ressource sans
/// enfants ; celles qui en ont ne servent qu'à les regrouper.
#[derive(Clone, Debug, PartialEq)]
pub struct EventCalendarResource {
    pub id: String,
    pub title: String,
    /// Couleur CSS.
    pub color: Option<String>,
    pub children: Vec<Self>,
}

impl EventCalendarResource {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self { id: id.into(), title: title.into(), color: None, children: Vec::new() }
    }

    pub fn color(self, color: impl Into<String>) -> Self {
        Self { color: Some(color.into()), ..self }
    }

    pub fn children(self, children: impl IntoIterator<Item = Self>) -> Self {
        Self { children: children.into_iter().collect(), ..self }
    }
}

/// Ressources qui ont une colonne.
pub(super) fn leaves(resources: &[EventCalendarResource]) -> Vec<EventCalendarResource> {
    let own = |one: &EventCalendarResource| {
        if one.children.is_empty() { vec![one.clone()] } else { leaves(&one.children) }
    };
    resources.iter().flat_map(own).collect()
}

// ------------------------------------------------------------------ découpage

/// Partie d'une occurrence affichée sur un jour, ou sur plusieurs jours d'une même semaine.
#[derive(Clone, Debug, PartialEq)]
pub struct EventCalendarSegment {
    pub occurrence: Occurrence,
    /// Jour du segment, ou premier jour de l'occurrence dans la semaine.
    pub day: Date,
    /// Contient le vrai début de l'occurrence.
    pub is_start: bool,
    /// Contient sa vraie fin.
    pub is_end: bool,
    /// Minutes écoulées depuis minuit, début et fin. Sans objet pour une journée entière.
    pub minutes: Option<(i64, i64)>,
    pub(super) place: Place,
}

/// Place d'un segment parmi les autres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Place {
    /// Rang de la barre, de haut en bas.
    pub lane: usize,
    /// Première colonne, et nombre de colonnes occupées.
    pub column: usize,
    pub span: usize,
    /// Nombre de colonnes que se partagent les évènements simultanés.
    pub columns: usize,
}

impl EventCalendarSegment {
    pub const fn continues_before(&self) -> bool {
        !self.is_start
    }

    pub const fn continues_after(&self) -> bool {
        !self.is_end
    }

    /// Minute du début, 0 pour une journée entière.
    pub(super) fn start_minute(&self) -> i64 {
        self.minutes.map_or(0, |(start, _)| start)
    }

    pub(super) fn end_minute(&self) -> i64 {
        self.minutes.map_or(0, |(_, end)| end)
    }
}

/// Vrai si l'occurrence dure plus que le jour où elle commence, qui compte parfois 23 ou 25 heures.
pub(super) fn spans_days(one: MomentRange, zone: TimeZone) -> bool {
    let day = zone.date(one.start);
    one.length() > zone.midnight(day.add_days(1)) - zone.midnight(day)
}

/// Vrai si l'occurrence se dessine en barre : sur la journée entière, ou sur plusieurs jours.
pub(super) fn is_bar(one: &Occurrence, zone: TimeZone) -> bool {
    one.event.all_day || spans_days(one.range(), zone)
}

/// Découpe une occurrence par jour. Une occurrence qui finit à minuit n'a rien sur le jour suivant.
pub(super) fn segments_of(one: &Occurrence, shown: MomentRange, zone: TimeZone) -> Vec<EventCalendarSegment> {
    let is_empty = one.is_milestone();
    let from = one.start.max(shown.start);
    let to = one.end.min(shown.end);
    if to < from || (to == from && !is_empty) {
        return Vec::new();
    }
    let mut found = Vec::new();
    let mut day = zone.date(from);
    loop {
        let (midnight, next) = (zone.midnight(day), zone.midnight(day.add_days(1)));
        let (start, end) = (from.max(midnight), to.min(next));
        if end > start || is_empty {
            let minutes = (start.minutes_since(midnight), end.max(start).minutes_since(midnight));
            found.push(EventCalendarSegment {
                occurrence: one.clone(),
                day,
                is_start: start == one.start,
                is_end: end == one.end,
                minutes: (!one.event.all_day).then_some(minutes),
                place: Place::default(),
            });
        }
        if is_empty || next >= to {
            return found;
        }
        day = day.add_days(1);
    }
}

// ------------------------------------------------------------------ empilement

/// Un évènement plus court occupe quand même cette durée, en minutes, pour ne pas disparaître sous un autre.
const SHORTEST: i64 = 30;

/// Répartit en colonnes les segments d'un jour qui se chevauchent.
fn pack_columns(segments: &mut [EventCalendarSegment]) {
    struct Item {
        at: usize,
        start: i64,
        end: i64,
        column: usize,
    }
    let mut items: Vec<Item> = segments
        .iter()
        .enumerate()
        .map(|(at, own)| {
            let start = own.start_minute();
            Item { at, start, end: own.end_minute().max(start + SHORTEST), column: 0 }
        })
        .collect();
    items.sort_by(|a, b| {
        let key = |item: &Item| (item.start, Reverse(item.end));
        key(a).cmp(&key(b)).then_with(|| segments[a.at].occurrence.key.cmp(&segments[b.at].occurrence.key))
    });
    let mut first = 0;
    while first < items.len() {
        // Un groupe s'arrête dès qu'un évènement commence après tous ceux d'avant.
        let mut end = items[first].end;
        let mut last = first + 1;
        while last < items.len() && items[last].start < end {
            end = end.max(items[last].end);
            last += 1;
        }
        let group = &mut items[first..last];
        let mut ends: Vec<i64> = Vec::new();
        for item in group.iter_mut() {
            item.column = ends.iter().position(|end| *end <= item.start).unwrap_or(ends.len());
            if item.column == ends.len() {
                ends.push(item.end);
            } else {
                ends[item.column] = item.end;
            }
        }
        for item in group.iter() {
            // S'élargit vers la droite tant que la colonne voisine est libre à ces heures.
            let is_free = |column: usize| {
                !group.iter().any(|other| other.column == column && other.start < item.end && other.end > item.start)
            };
            let span = 1 + (item.column + 1..ends.len()).take_while(|column| is_free(*column)).count();
            segments[item.at].place = Place { lane: 0, column: item.column, span, columns: ends.len() };
        }
        first = last;
    }
}

/// Réunit en une barre les jours qui se suivent, puis range les barres sur le moins de lignes possible. `column_of` donne
/// la colonne d'un jour, s'il est affiché.
pub(super) fn pack_lanes(
    segments: &[EventCalendarSegment],
    column_of: impl Fn(Date) -> Option<usize>,
) -> Vec<EventCalendarSegment> {
    let mut bars: Vec<EventCalendarSegment> = Vec::new();
    for one in segments {
        let Some(column) = column_of(one.day) else { continue };
        match bars.iter_mut().find(|bar| bar.occurrence.key == one.occurrence.key) {
            Some(bar) => {
                let start = bar.place.column.min(column);
                bar.place.span = (bar.place.column + bar.place.span).max(column + 1) - start;
                bar.place.column = start;
                bar.is_start |= one.is_start;
                bar.is_end |= one.is_end;
            }
            None => {
                let place = Place { column, span: 1, ..Place::default() };
                bars.push(EventCalendarSegment { place, ..one.clone() });
            }
        }
    }
    bars.sort_by(|a, b| {
        let key = |bar: &EventCalendarSegment| (bar.place.column, Reverse(bar.place.span));
        key(a).cmp(&key(b)).then_with(|| a.occurrence.key.cmp(&b.occurrence.key))
    });
    // Les barres arrivent dans l'ordre de leur première colonne : il suffit de savoir où finit chaque ligne.
    let mut ends: Vec<usize> = Vec::new();
    for bar in &mut bars {
        let Place { column, span, .. } = bar.place;
        let lane = ends.iter().position(|end| *end <= column).unwrap_or(ends.len());
        if lane == ends.len() {
            ends.push(0);
        }
        ends[lane] = column + span;
        bar.place.lane = lane;
    }
    bars
}

// ------------------------------------------------------------------ index

/// Segments d'un jour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EventCalendarDay {
    /// Journées entières, et évènements de plusieurs jours.
    pub all_day: Vec<EventCalendarSegment>,
    pub timed: Vec<EventCalendarSegment>,
}

impl EventCalendarDay {
    /// Tous les segments, les journées entières d'abord.
    pub fn all(&self) -> impl Iterator<Item = &EventCalendarSegment> {
        self.all_day.iter().chain(&self.timed)
    }
}

/// Occurrences de la période, rangées par jour et par semaine.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Index {
    pub occurrences: Vec<Occurrence>,
    days: HashMap<Date, EventCalendarDay>,
    /// Barres de chaque semaine, désignée par son premier jour.
    weeks: HashMap<Date, Vec<EventCalendarSegment>>,
}

impl Index {
    pub fn new(occurrences: Vec<Occurrence>, shown: DaySpan, zone: TimeZone, week_start: u32) -> Self {
        let mut days: HashMap<Date, EventCalendarDay> = HashMap::new();
        let mut rows: HashMap<Date, Vec<EventCalendarSegment>> = HashMap::new();
        let shown = shown.moments(zone);
        for one in &occurrences {
            let is_bar = is_bar(one, zone);
            for segment in segments_of(one, shown, zone) {
                let day = days.entry(segment.day).or_default();
                if is_bar {
                    rows.entry(segment.day.start_of_week(week_start)).or_default().push(segment.clone());
                    day.all_day.push(segment);
                } else {
                    day.timed.push(segment);
                }
            }
        }
        for day in days.values_mut() {
            pack_columns(&mut day.timed);
        }
        let weeks = rows.into_iter().map(|(week, segments)| {
            let column_of = |day: Date| usize::try_from(day.days_since(week)).ok();
            (week, pack_lanes(&segments, column_of))
        });
        let weeks = weeks.collect();
        Self { occurrences, days, weeks }
    }

    pub fn day(&self, day: Date) -> EventCalendarDay {
        self.days.get(&day).cloned().unwrap_or_default()
    }

    /// Barres de la semaine qui commence ce jour-là.
    pub fn week(&self, week: Date) -> Vec<EventCalendarSegment> {
        self.weeks.get(&week).cloned().unwrap_or_default()
    }
}

/// Répartit en colonnes les segments d'une ressource, ou d'un jour dont certains évènements sont masqués.
pub(super) fn packed(mut segments: Vec<EventCalendarSegment>) -> Vec<EventCalendarSegment> {
    pack_columns(&mut segments);
    segments
}

/// Minute la plus proche sur une grille de ce pas.
pub(super) fn snapped(minutes: f64, step: i64) -> i64 {
    ((minutes / step as f64 + 0.5).floor() as i64) * step
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Wall;
    use crate::schedule::{ScheduleEvent, occurrences_in};
    use std::sync::Arc;

    fn day(text: &str) -> Date {
        text.parse().expect("date valide")
    }

    fn at(text: &str, hour: i64, minute: i64) -> Moment {
        TimeZone::UTC.moment(Wall::new(day(text), hour, minute))
    }

    fn event(id: &str, start: Moment, end: Moment) -> ScheduleEvent {
        ScheduleEvent::new(id, id, start, end)
    }

    const RULES: ViewRules =
        ViewRules { zone: TimeZone::UTC, week_start: 1, day_count: 3, agenda_days: 30, fixed_weeks: true };

    fn index(events: Vec<ScheduleEvent>, view: CalendarView, date: &str) -> Index {
        let (shown, _) = view.days(day(date), RULES);
        let events: Vec<_> = events.into_iter().map(Arc::new).collect();
        let found = occurrences_in(&events, shown.moments(TimeZone::UTC), TimeZone::UTC, None);
        Index::new(found, shown, TimeZone::UTC, 1)
    }

    #[test]
    fn periodes() {
        let span = |start, end| DaySpan { start: day(start), end: day(end) };
        let (shown, active) = CalendarView::Month.days(day("2026-12-19"), RULES);
        assert_eq!((shown, active), (span("2026-11-30", "2027-01-11"), span("2026-12-01", "2027-01-01")));
        let loose = ViewRules { fixed_weeks: false, ..RULES };
        assert_eq!(CalendarView::Month.days(day("2026-12-19"), loose).0, span("2026-11-30", "2027-01-04"));
        assert_eq!(CalendarView::Week.days(day("2026-12-20"), RULES).0, span("2026-12-14", "2026-12-21"));
        assert_eq!(CalendarView::Days.days(day("2026-12-20"), RULES).0, span("2026-12-20", "2026-12-23"));
    }

    #[test]
    fn pas() {
        let january = at("2026-01-31", 9, 0);
        let february = CalendarView::Month.step(january, 1, RULES);
        assert_eq!(february, at("2026-02-28", 9, 0));
        assert_eq!(CalendarView::Month.step(february, 1, RULES), at("2026-03-31", 9, 0), "une fin de mois le reste");
        assert_eq!(CalendarView::Month.step(at("2026-01-15", 9, 0), -1, RULES), at("2025-12-15", 9, 0));
        assert_eq!(CalendarView::Agenda.step(january, 1, RULES), at("2026-03-02", 9, 0));
    }

    #[test]
    fn decoupage() {
        let night = event("nuit", at("2026-12-15", 22, 0), at("2026-12-16", 6, 0));
        let late = event("soir", at("2026-12-15", 20, 0), at("2026-12-16", 0, 0));
        let index = index(vec![night, late], CalendarView::Week, "2026-12-15");
        let tuesday = index.day(day("2026-12-15"));
        let of = |segment: &EventCalendarSegment| (segment.minutes, segment.is_start, segment.is_end);
        assert_eq!(tuesday.timed.len(), 2);
        assert_eq!(of(&tuesday.timed[0]), (Some((1200, 1440)), true, true), "finir à minuit reste sur le jour");
        assert_eq!(of(&tuesday.timed[1]), (Some((1320, 1440)), true, false));
        let wednesday = index.day(day("2026-12-16"));
        assert_eq!(wednesday.timed.iter().map(of).collect::<Vec<_>>(), [(Some((0, 360)), false, true)]);
    }

    #[test]
    fn colonnes() {
        let on = |id, from: (i64, i64), to: (i64, i64)| {
            event(id, at("2026-12-15", from.0, from.1), at("2026-12-15", to.0, to.1))
        };
        let events = vec![
            on("a", (9, 0), (12, 0)),
            on("b", (9, 30), (10, 30)),
            on("c", (9, 45), (10, 15)),
            on("d", (11, 0), (11, 30)),
            on("e", (14, 0), (15, 0)),
        ];
        let timed = index(events, CalendarView::Day, "2026-12-15").day(day("2026-12-15")).timed;
        let places: Vec<_> = timed
            .iter()
            .map(|own| (own.occurrence.event.id.as_str(), own.place.column, own.place.span, own.place.columns))
            .collect();
        assert_eq!(places, [("a", 0, 1, 3), ("b", 1, 1, 3), ("c", 2, 1, 3), ("d", 1, 2, 3), ("e", 0, 1, 1)]);
    }

    #[test]
    fn barres() {
        let bar = |id, from, to| ScheduleEvent { all_day: true, ..event(id, at(from, 0, 0), at(to, 0, 0)) };
        let events = vec![
            bar("long", "2026-12-18", "2026-12-23"),
            bar("court", "2026-12-18", "2026-12-19"),
            bar("libre", "2026-12-14", "2026-12-16"),
            // Plus de 24 heures sans être sur la journée entière : une barre aussi.
            event("trajet", at("2026-12-21", 22, 0), at("2026-12-23", 4, 0)),
        ];
        let index = index(events, CalendarView::Month, "2026-12-15");
        let places = |week| {
            let bars = index.week(day(week));
            let place = |bar: &EventCalendarSegment| {
                (
                    bar.occurrence.event.id.clone(),
                    bar.place.column,
                    bar.place.span,
                    bar.place.lane,
                    bar.is_start,
                    bar.is_end,
                )
            };
            bars.iter().map(place).collect::<Vec<_>>()
        };
        assert_eq!(
            places("2026-12-14"),
            [
                ("libre".to_string(), 0, 2, 0, true, true),
                ("long".to_string(), 4, 3, 0, true, false),
                ("court".to_string(), 4, 1, 1, true, true),
            ]
        );
        assert_eq!(
            places("2026-12-21"),
            [("trajet".to_string(), 0, 3, 0, true, true), ("long".to_string(), 0, 2, 1, false, true)]
        );
    }
}
