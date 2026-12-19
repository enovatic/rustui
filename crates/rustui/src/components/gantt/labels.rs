//! Textes du Gantt, en anglais par défaut.

use super::model::GanttScale;
use crate::date::{DateLocale, TimeZone, Wall};
use crate::schedule::MomentRange;

/// De quoi composer le titre de la période affichée.
#[derive(Clone, Copy)]
pub struct GanttTitleContext {
    pub scale: GanttScale,
    pub at: Wall,
    /// Période entière de l'échelle autour de `at`.
    pub range: MomentRange,
    pub zone: TimeZone,
    pub locale: &'static DateLocale,
}

/// De quoi décrire une barre aux lecteurs d'écran.
#[derive(Clone, Debug, Default)]
pub struct GanttBarDescription {
    pub title: String,
    pub time: String,
    pub milestone: Option<&'static str>,
    pub row: Option<String>,
    pub progress: Option<String>,
    pub planned: Option<String>,
    /// La barre continue hors de la période affichée.
    pub continues: bool,
}

/// Textes du Gantt. Les dates suivent en plus la langue donnée au composant.
///
/// ```
/// # use rustui::GanttLabels;
/// let labels = GanttLabels { today: "Aujourd'hui", scales: ["Jour", "Semaine", "Mois", "Trimestre", "Année"], ..GanttLabels::default() };
/// ```
#[derive(Clone, Copy)]
pub struct GanttLabels {
    pub today: &'static str,
    pub previous: &'static str,
    pub next: &'static str,
    pub add_task: &'static str,
    pub loading: &'static str,
    pub events: fn(usize) -> String,
    pub week: fn(u32) -> String,
    /// Formats du premier et du dernier jour affichés après le numéro de la semaine.
    pub week_days: (&'static str, &'static str),
    pub resources: &'static str,
    pub go_to_date: &'static str,
    pub schedule_hint: &'static str,
    /// Même indication quand on peut aussi tracer une période.
    pub schedule_hint_drag: &'static str,
    pub reorder: &'static str,
    pub select_view: &'static str,
    pub zoom_in: &'static str,
    pub zoom_out: &'static str,
    pub resize_panel: &'static str,
    pub jump_to_bar: fn(&str) -> String,
    pub progress: fn(i64) -> String,
    pub duration_days: fn(i64) -> String,
    pub continues: &'static str,
    pub planned: fn(&str) -> String,
    pub milestone: &'static str,
    /// Noms des échelles, dans l'ordre de [`GanttScale::ALL`].
    pub scales: [&'static str; 5],
    /// Motifs de date, voir [`Wall::format_in`].
    pub month_title: &'static str,
    pub day_title: &'static str,
    pub time_gutter: &'static str,
    pub event_time: &'static str,
    pub title: fn(&Self, GanttTitleContext) -> String,
    /// Période d'un évènement : début, fin, journée entière et langue.
    pub event_range: fn(&Self, Wall, Wall, bool, &'static DateLocale) -> String,
    pub bar: fn(&Self, GanttBarDescription) -> String,
}

impl Default for GanttLabels {
    fn default() -> Self {
        Self {
            today: "Today",
            previous: "Previous",
            next: "Next",
            add_task: "Add task",
            loading: "Loading events",
            events: |count| if count == 1 { "1 event".to_string() } else { format!("{count} events") },
            week: |number| format!("W{number}"),
            week_days: ("MMM d", "d"),
            resources: "Resources",
            go_to_date: "Go to date",
            schedule_hint: "Click to add a schedule",
            schedule_hint_drag: "Click or drag to add a schedule",
            reorder: "Reorder",
            select_view: "Select view",
            zoom_in: "Zoom in",
            zoom_out: "Zoom out",
            resize_panel: "Resize panel",
            jump_to_bar: |title| format!("Scroll to \"{title}\""),
            progress: |percent| format!("{percent}% complete"),
            duration_days: |days| if days == 1 { "1 day".to_string() } else { format!("{days} days") },
            continues: "continues",
            planned: |range| format!("Planned {range}"),
            milestone: "milestone",
            scales: ["Day", "Week", "Month", "Quarter", "Year"],
            month_title: "MMMM yyyy",
            day_title: "EEEE, MMMM d, yyyy",
            time_gutter: "h a",
            event_time: "h:mm a",
            title: period_title,
            event_range,
            bar: describe,
        }
    }
}

/// Deux dates reliées par un tiret. L'année et le mois ne sont répétés que s'ils changent.
fn period_title(labels: &GanttLabels, context: GanttTitleContext) -> String {
    let GanttTitleContext { scale, at, range, zone, locale } = context;
    match scale {
        GanttScale::Day => at.format_in(labels.day_title, locale),
        GanttScale::Month => at.format_in(labels.month_title, locale),
        GanttScale::Quarter => at.format_in("QQQ yyyy", locale),
        GanttScale::Year => at.format_in("yyyy", locale),
        GanttScale::Week => {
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
    }
}

/// Dernier instant d'une période dont la fin est exclue.
fn last_of(start: Wall, end: Wall) -> Wall {
    match end.time {
        _ if end <= start => start,
        0 => Wall { date: end.date.add_days(-1), time: 86_399_999 },
        time => Wall { time: time - 1, ..end },
    }
}

fn event_range(labels: &GanttLabels, start: Wall, end: Wall, all_day: bool, locale: &'static DateLocale) -> String {
    let time = labels.event_time;
    let dated = format!("MMM d, {time}");
    if start == end {
        return start.format_in(if all_day { "MMM d, yyyy" } else { &dated }, locale);
    }
    let last = last_of(start, end).date;
    if all_day {
        let (from, to) = (start.date, last.format_in("MMM d, yyyy", locale));
        return if from == last {
            to
        } else if from.year() == last.year() {
            format!("{} - {to}", from.format_in("MMM d", locale))
        } else {
            format!("{} - {to}", from.format_in("MMM d, yyyy", locale))
        };
    }
    let pattern = if start.date == last { time } else { &dated };
    format!("{} - {}", start.format_in(pattern, locale), end.format_in(pattern, locale))
}

fn describe(labels: &GanttLabels, bar: GanttBarDescription) -> String {
    let continues = bar.continues.then(|| labels.continues.to_string());
    let milestone = bar.milestone.map(str::to_string);
    let parts = [Some(bar.title), Some(bar.time), milestone, bar.row, bar.progress, bar.planned, continues];
    parts.into_iter().flatten().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::locale::{EN_US, FR};

    #[test]
    fn periodes_d_evenement() {
        let at = |text: &str, hour| Wall::new(text.parse().expect("date valide"), hour, 0);
        let labels = GanttLabels::default();
        let range = |start, end, all_day| event_range(&labels, start, end, all_day, &EN_US);
        let (monday, thursday) = (at("2026-12-14", 0), at("2026-12-17", 0));
        assert_eq!(range(monday, thursday, true), "Dec 14 - Dec 16, 2026");
        assert_eq!(range(monday, at("2026-12-15", 0), true), "Dec 14, 2026");
        assert_eq!(range(at("2026-12-30", 0), at("2027-01-02", 0), true), "Dec 30, 2026 - Jan 1, 2027");
        assert_eq!(range(monday, monday, true), "Dec 14, 2026");
        assert_eq!(range(at("2026-12-14", 9), at("2026-12-14", 9), false), "Dec 14, 9:00 AM");
        assert_eq!(range(at("2026-12-14", 14), at("2026-12-15", 0), false), "2:00 PM - 12:00 AM");
        assert_eq!(range(at("2026-12-14", 14), at("2026-12-15", 10), false), "Dec 14, 2:00 PM - Dec 15, 10:00 AM");
        assert_eq!(event_range(&labels, monday, thursday, true, &FR), "déc. 14 - déc. 16, 2026");
    }
}
