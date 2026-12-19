//! Textes du calendrier d'évènements, en anglais par défaut.

use super::model::CalendarView;
use crate::date::{DateLocale, TimeZone, Wall};
use crate::schedule::MomentRange;

/// De quoi composer le titre de la période affichée.
#[derive(Clone, Copy)]
pub struct EventCalendarTitleContext {
    pub view: CalendarView,
    pub at: Wall,
    /// Mois, semaine ou jours de la vue, sans les jours des mois voisins.
    pub range: MomentRange,
    pub zone: TimeZone,
    pub locale: &'static DateLocale,
}

/// Textes du calendrier d'évènements. Les dates suivent en plus la langue donnée au composant.
///
/// ```
/// # use rustui::EventCalendarLabels;
/// let labels = EventCalendarLabels { today: "Aujourd'hui", all_day: "Journée", ..EventCalendarLabels::default() };
/// ```
#[derive(Clone, Copy)]
pub struct EventCalendarLabels {
    pub today: &'static str,
    pub previous: &'static str,
    pub next: &'static str,
    pub add_event: &'static str,
    pub all_day: &'static str,
    pub more: fn(usize) -> String,
    pub no_events: &'static str,
    pub events: fn(usize) -> String,
    pub select_view: &'static str,
    pub week: fn(u32) -> String,
    pub go_to_date: &'static str,
    /// Affiché sous le pointeur quand la place visée est refusée.
    pub drop_not_allowed: &'static str,
    /// Ajouté au nom d'un évènement qui déborde de la case.
    pub continues: &'static str,
    /// Premier jour d'un évènement de plusieurs jours, dans l'agenda.
    pub time_from: fn(&str) -> String,
    /// Dernier jour d'un évènement de plusieurs jours, dans l'agenda.
    pub time_until: fn(&str) -> String,
    /// Touches indiquées dans le menu des vues, dans l'ordre de [`CalendarView::ALL`]. Celle de la vue de plusieurs jours
    /// est leur nombre.
    pub view_shortcuts: [&'static str; 6],
    /// Noms des vues, dans l'ordre de [`CalendarView::ALL`]. Celui de la vue de plusieurs jours vient de `days`.
    pub views: [&'static str; 6],
    pub days: fn(i64) -> String,
    /// Motifs de date, voir [`Wall::format_in`].
    pub month_title: &'static str,
    /// Motif du titre de la semaine, à la place de la période.
    pub week_title: Option<&'static str>,
    pub day_title: &'static str,
    pub agenda_title: Option<&'static str>,
    /// Motif du titre de la vue des ressources. Par défaut, celui du jour.
    pub resource_title: Option<&'static str>,
    pub month_day_header: &'static str,
    /// Même en-tête quand le calendrier est étroit.
    pub month_day_header_narrow: &'static str,
    pub month_cell_day: &'static str,
    pub time_grid_day_header: &'static str,
    /// En-tête de la liste ouverte par « +N ».
    pub more_day_header: &'static str,
    /// Nom d'une case ou d'une colonne pour les lecteurs d'écran.
    pub day_name: &'static str,
    pub time_gutter: &'static str,
    /// Heures de la marge quand l'intervalle ne fait pas un nombre entier d'heures.
    pub time_gutter_minute: &'static str,
    pub event_time: &'static str,
    pub title: fn(&Self, EventCalendarTitleContext) -> String,
    /// Horaires d'un évènement : début, fin, journée entière et langue.
    pub event_range: fn(&Self, Wall, Wall, bool, &'static DateLocale) -> String,
    /// Période de plusieurs jours entiers. La fin est exclue.
    pub day_range: fn(&Self, Wall, Wall, &'static DateLocale) -> String,
    /// Infobulle d'un évènement, d'après son titre et ses horaires. Vide, elle n'apparaît pas.
    pub event_label: fn(&str, &str) -> String,
    /// Nom d'un évènement pour les lecteurs d'écran, d'après son titre et ses horaires.
    pub event_name: fn(&Self, &str, &str, bool) -> String,
}

impl Default for EventCalendarLabels {
    fn default() -> Self {
        Self {
            today: "Today",
            previous: "Previous",
            next: "Next",
            add_event: "Add event",
            all_day: "All day",
            more: |count| format!("+{count} more"),
            no_events: "No events",
            events: |count| if count == 1 { "1 event".to_string() } else { format!("{count} events") },
            select_view: "Select view",
            week: |number| format!("W{number}"),
            go_to_date: "Go to date",
            drop_not_allowed: "Can't place here",
            continues: "continues",
            time_from: |time| format!("From {time}"),
            time_until: |time| format!("Until {time}"),
            view_shortcuts: ["M", "W", "D", "", "A", "G"],
            views: ["Month", "Week", "Day", "", "Agenda", "Time Grid"],
            days: |count| if count == 1 { "1 day".to_string() } else { format!("{count} days") },
            month_title: "MMMM yyyy",
            week_title: None,
            day_title: "EEEE, MMMM d, yyyy",
            agenda_title: None,
            resource_title: None,
            month_day_header: "EEE",
            month_day_header_narrow: "EEEEE",
            month_cell_day: "d",
            time_grid_day_header: "EEE d",
            more_day_header: "EEEE, MMMM d",
            day_name: "PPPP",
            time_gutter: "h a",
            time_gutter_minute: "h:mm a",
            event_time: "h:mm a",
            title: period_title,
            event_range,
            day_range,
            event_label: |title, time| format!("{title}, {time}"),
            event_name: |labels, title, time, continues| {
                let more = if continues { format!(", {}", labels.continues) } else { String::new() };
                format!("{title}, {time}{more}")
            },
        }
    }
}

impl EventCalendarLabels {
    pub(super) fn view_name(&self, view: CalendarView, day_count: i64) -> String {
        match view {
            CalendarView::Days => (self.days)(day_count),
            _ => self.views[view as usize].to_string(),
        }
    }
}

/// Deux dates reliées par un tiret. L'année et le mois ne sont répétés que s'ils changent.
fn period_title(labels: &EventCalendarLabels, context: EventCalendarTitleContext) -> String {
    let EventCalendarTitleContext { view, at, range, zone, locale } = context;
    let pattern = match view {
        CalendarView::Month => Some(labels.month_title),
        CalendarView::Day => Some(labels.day_title),
        CalendarView::Resource => Some(labels.resource_title.unwrap_or(labels.day_title)),
        CalendarView::Week => labels.week_title,
        CalendarView::Agenda => labels.agenda_title,
        CalendarView::Days => None,
    };
    if let Some(pattern) = pattern {
        return at.format_in(pattern, locale);
    }
    let (start, last) = (zone.date(range.start), zone.date(range.end + -1));
    let (from, to) = if start.is_same_month(last) {
        ("MMMM d", "d, yyyy")
    } else if start.year() == last.year() {
        ("MMM d", "MMM d, yyyy")
    } else {
        ("MMM d, yyyy", "MMM d, yyyy")
    };
    format!("{} - {}", start.format_in(from, locale), last.format_in(to, locale))
}

fn event_range(
    labels: &EventCalendarLabels,
    start: Wall,
    end: Wall,
    all_day: bool,
    locale: &'static DateLocale,
) -> String {
    if all_day {
        return labels.all_day.to_string();
    }
    // Un évènement qui finit à minuit s'arrête la veille.
    let ends_before = end.time == 0 && end.date > start.date;
    let last = if ends_before { end.date.add_days(-1) } else { end.date };
    let dated = format!("MMM d, {}", labels.event_time);
    let pattern = if start.date == last { labels.event_time } else { &dated };
    format!("{} - {}", start.format_in(pattern, locale), end.format_in(pattern, locale))
}

fn day_range(_: &EventCalendarLabels, start: Wall, end: Wall, locale: &'static DateLocale) -> String {
    let last = if end.time == 0 { end.date.add_days(-1) } else { end.date };
    format!("{} - {}", start.format_in("MMM d", locale), last.format_in("MMM d", locale))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::locale::EN_US;

    #[test]
    fn horaires() {
        let at = |text: &str, hour| Wall::new(text.parse().expect("date valide"), hour, 0);
        let labels = EventCalendarLabels::default();
        let range = |start, end| event_range(&labels, start, end, false, &EN_US);
        let nine = at("2026-12-14", 9);
        assert_eq!(range(nine, at("2026-12-14", 10)), "9:00 AM - 10:00 AM");
        assert_eq!(range(nine, nine), "9:00 AM - 9:00 AM");
        assert_eq!(range(at("2026-12-14", 14), at("2026-12-15", 0)), "2:00 PM - 12:00 AM");
        assert_eq!(range(nine, at("2026-12-15", 10)), "Dec 14, 9:00 AM - Dec 15, 10:00 AM");
        assert_eq!(event_range(&labels, nine, nine, true, &EN_US), "All day");
        assert_eq!(day_range(&labels, at("2026-12-14", 0), at("2026-12-17", 0), &EN_US), "Dec 14 - Dec 16");
    }

    #[test]
    fn titres() {
        let zone = TimeZone::UTC;
        let of = |view, from: &str, to: &str| {
            let (from, to) = (from.parse().expect("date valide"), to.parse().expect("date valide"));
            let range = MomentRange::new(zone.midnight(from), zone.midnight(to));
            let at = zone.wall(range.start);
            let context = EventCalendarTitleContext { view, at, range, zone, locale: &EN_US };
            period_title(&EventCalendarLabels::default(), context)
        };
        assert_eq!(of(CalendarView::Month, "2026-12-01", "2027-01-01"), "December 2026");
        assert_eq!(of(CalendarView::Week, "2026-12-13", "2026-12-20"), "December 13 - 19, 2026");
        assert_eq!(of(CalendarView::Agenda, "2026-11-13", "2026-12-13"), "Nov 13 - Dec 12, 2026");
        assert_eq!(of(CalendarView::Days, "2026-12-30", "2027-01-02"), "Dec 30, 2026 - Jan 1, 2027");
        assert_eq!(of(CalendarView::Resource, "2026-12-19", "2026-12-20"), "Saturday, December 19, 2026");
    }
}
