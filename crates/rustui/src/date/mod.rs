//! Dates et heures : calculs, fuseaux horaires, répétitions, mise en forme et langues.

pub mod locale;
pub(crate) mod recurrence;
mod text;
mod zone;

pub use recurrence::{Frequency, RecurrenceDay, RecurrenceEnd, RecurrenceError, RecurrenceRule};
pub use zone::{Moment, TimeZone, Wall};

use crate::behavior::in_browser;
use crate::overlay::dom::{hold, listen};
use leptos::prelude::*;
use leptos::web_sys::Event;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

/// Jour du calendrier grégorien.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

/// Date à considérer comme aujourd'hui, à fournir par [`provide_today`].
#[derive(Clone, Copy)]
struct Today(Date);

/// Fixe la date du jour pour les composants situés en dessous.
///
/// Le serveur ne connaît pas le fuseau horaire du visiteur et utilise la date UTC. Fournir ici la sienne, si elle
/// est connue, évite que le calendrier change de jour au chargement de la page.
pub fn provide_today(date: Date) {
    provide_context(Today(date));
}

/// Date du jour, identique sur le serveur et à l'hydratation, puis corrigée selon l'horloge du visiteur.
pub fn use_today() -> Signal<Date> {
    let first =
        SharedValue::new_str(|| Date::today().to_string()).into_inner().parse().unwrap_or_else(|_| Date::today());
    let today = RwSignal::new(first);
    let fixed = use_context::<Today>().is_some();
    Effect::new(move || {
        let now = Date::today();
        if !fixed && today.get_untracked() != now {
            today.set(now);
        }
    });
    today.into()
}

/// Instant à considérer comme le présent, à fournir par [`provide_now`].
#[derive(Clone, Copy)]
struct Now(Moment);

/// Fixe l'instant présent pour les composants situés en dessous, par exemple dans un rapport daté.
pub fn provide_now(moment: Moment) {
    provide_context(Now(moment));
}

/// Instant fixé par [`provide_now`], s'il y en a un.
pub(crate) fn fixed_now() -> Option<Moment> {
    use_context::<Now>().map(|Now(moment)| moment)
}

/// Instant présent, identique sur le serveur et à l'hydratation. Il suit ensuite l'horloge : il est actualisé toutes les
/// 30 secondes et au retour sur la page.
pub fn use_now() -> Signal<Moment> {
    use_now_every(Duration::from_secs(30))
}

/// Comme [`use_now`], actualisé à cet intervalle.
pub fn use_now_every(interval: Duration) -> Signal<Moment> {
    let fixed = fixed_now();
    let first = SharedValue::new_str(move || fixed.unwrap_or_else(Moment::now).millis().to_string()).into_inner();
    let now = RwSignal::new(first.parse().map_or_else(|_| Moment::now(), Moment::from_millis));
    Effect::new(move || {
        if fixed.is_some() {
            return;
        }
        let tick = move || {
            now.try_set(Moment::now());
        };
        tick();
        let beat = set_interval_with_handle(tick, interval).ok();
        hold(listen::<Event>(&document(), "visibilitychange", false, move |_| tick()));
        hold(listen::<Event>(&window(), "focus", false, move |_| tick()));
        on_cleanup(move || {
            if let Some(beat) = beat {
                beat.clear();
            }
        });
    });
    now.into()
}

/// Jours écoulés depuis le 1er janvier 1970 (algorithme de Howard Hinnant).
const fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = year as i64 - (month <= 2) as i64;
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

const fn civil_from_days(days: i64) -> Date {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + (month <= 2) as i64;
    Date { year: year as i32, month: month as u32, day: (doy - (153 * mp + 2) / 5 + 1) as u32 }
}

const fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    /// Date à partir de l'année, du mois (1 à 12) et du jour. `None` si ce jour n'existe pas.
    pub const fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if month < 1 || month > 12 || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Date du jour : celle du visiteur dans le navigateur, celle d'UTC sur le serveur.
    /// Une date fournie par [`provide_today`] l'emporte.
    pub fn today() -> Self {
        if let Some(Today(date)) = use_context() {
            return date;
        }
        if in_browser() {
            let now = js_sys::Date::new_0();
            return Self { year: now.get_full_year() as i32, month: now.get_month() + 1, day: now.get_date() };
        }
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs() as i64);
        civil_from_days(seconds.div_euclid(86_400))
    }

    pub const fn year(self) -> i32 {
        self.year
    }

    /// Mois, de 1 à 12.
    pub const fn month(self) -> u32 {
        self.month
    }

    /// Jour du mois, à partir de 1.
    pub const fn day(self) -> u32 {
        self.day
    }

    /// Jour de la semaine : 0 pour dimanche, 6 pour samedi.
    pub const fn weekday(self) -> u32 {
        (self.number() + 4).rem_euclid(7) as u32
    }

    const fn number(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// Nombre de jours de `other` à cette date. Négatif si cette date vient avant.
    pub const fn days_since(self, other: Self) -> i64 {
        self.number() - other.number()
    }

    /// Nombre de mois du calendrier de `other` à cette date, sans tenir compte du jour.
    pub const fn months_since(self, other: Self) -> i32 {
        (self.year - other.year) * 12 + self.month as i32 - other.month as i32
    }

    /// Avance de `days` jours, ou recule s'il est négatif.
    pub const fn add_days(self, days: i64) -> Self {
        civil_from_days(self.number() + days)
    }

    /// Avance de `months` mois. Le 31 devient le dernier jour d'un mois plus court.
    pub const fn add_months(self, months: i32) -> Self {
        let index = self.year * 12 + self.month as i32 - 1 + months;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
        let last = days_in_month(year, month);
        Self { year, month, day: if self.day < last { self.day } else { last } }
    }

    /// Avance de `years` années. Le 29 février devient le 28 hors année bissextile.
    pub const fn add_years(self, years: i32) -> Self {
        self.add_months(years * 12)
    }

    pub const fn start_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    pub const fn end_of_month(self) -> Self {
        Self { day: days_in_month(self.year, self.month), ..self }
    }

    pub const fn start_of_year(self) -> Self {
        Self { month: 1, day: 1, ..self }
    }

    pub const fn end_of_year(self) -> Self {
        Self { month: 12, day: 31, ..self }
    }

    /// Premier jour de la semaine, qui commence le jour `first` (0 pour dimanche).
    pub const fn start_of_week(self, first: u32) -> Self {
        self.add_days(-((self.weekday() + 7 - first % 7) as i64 % 7))
    }

    pub const fn end_of_week(self, first: u32) -> Self {
        self.start_of_week(first).add_days(6)
    }

    pub const fn is_same_month(self, other: Self) -> bool {
        self.months_since(other) == 0
    }

    /// Numéro de la semaine. La première de l'année contient le jour `contains` de janvier : 4 pour la norme ISO.
    pub const fn week(self, first: u32, contains: u32) -> u32 {
        const fn opening(year: i32, first: u32, contains: u32) -> Date {
            Date { year, month: 1, day: contains }.start_of_week(first)
        }
        let mut start = opening(self.year + 1, first, contains);
        if self.days_since(start) < 0 {
            start = opening(self.year, first, contains);
        }
        if self.days_since(start) < 0 {
            start = opening(self.year - 1, first, contains);
        }
        (self.days_since(start) / 7) as u32 + 1
    }

    /// Met la date en forme en anglais, par exemple `"MMM d, yyyy"`. Voir [`Date::format_in`].
    pub fn format(self, pattern: &str) -> String {
        self.format_in(pattern, &locale::EN_US)
    }

    /// Met la date en forme dans une langue, avec les motifs de date-fns.
    ///
    /// `y` année, `M` mois, `d` jour du mois, `E` jour de la semaine : répéter la lettre allonge le résultat (`M` : 2,
    /// `MM` : 02, `MMM` : Feb, `MMMM` : February). `do` donne 3rd, `Q` le trimestre et `P` à `PPPP` la date usuelle de
    /// la langue, de courte à complète. Le texte entre apostrophes est recopié.
    pub fn format_in(self, pattern: &str, locale: &DateLocale) -> String {
        text::format(self, None, pattern, locale)
    }

    /// Lit une date écrite selon un motif, par exemple `"dd/MM/yyyy"` ou `"MMM d, yyyy"`. Les mois en lettres se lisent
    /// en anglais, sans tenir compte des majuscules.
    pub fn parse(text: &str, pattern: &str) -> Option<Self> {
        text::parse(text, pattern)
    }
}

/// Forme ISO : `2026-02-03`.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Le texte n'est pas une date de la forme `2026-02-03`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseDateError;

impl fmt::Display for ParseDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("date attendue sous la forme AAAA-MM-JJ")
    }
}

impl std::error::Error for ParseDateError {}

impl std::str::FromStr for Date {
    type Err = ParseDateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text, "yyyy-MM-dd").ok_or(ParseDateError)
    }
}

/// Période choisie dans un calendrier. `to` est vide tant que la fin n'est pas choisie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    pub from: Date,
    pub to: Option<Date>,
}

impl DateRange {
    pub const fn new(from: Date, to: Date) -> Self {
        Self { from, to: Some(to) }
    }

    /// Période dont seul le début est choisi.
    pub const fn starting(from: Date) -> Self {
        Self { from, to: None }
    }

    /// Vrai si le jour est dans la période, bornes comprises.
    pub fn contains(self, date: Date) -> bool {
        match self.to {
            Some(to) => (self.from.min(to)..=self.from.max(to)).contains(&date),
            None => self.from == date,
        }
    }

    /// Vrai si le jour est strictement entre les bornes.
    pub(crate) fn surrounds(self, date: Date) -> bool {
        self.to.is_some_and(|to| date > self.from.min(to) && date < self.from.max(to))
    }

    fn overlaps(self, other: Self) -> bool {
        self.contains(other.from)
            || other.to.is_some_and(|to| self.contains(to))
            || other.contains(self.from)
            || self.to.is_some_and(|to| other.contains(to))
    }
}

/// Désigne des jours, par exemple ceux à désactiver dans un calendrier.
#[derive(Clone)]
pub enum DateMatcher {
    Day(Date),
    /// Jours d'une période, bornes comprises.
    Range(DateRange),
    /// Jours avant celui-ci, qui n'en fait pas partie.
    Before(Date),
    /// Jours après celui-ci, qui n'en fait pas partie.
    After(Date),
    /// Jours de la semaine : 0 pour dimanche, 6 pour samedi.
    Weekdays(Vec<u32>),
    When(Arc<dyn Fn(Date) -> bool + Send + Sync>),
}

impl From<Date> for DateMatcher {
    fn from(date: Date) -> Self {
        Self::Day(date)
    }
}

impl From<DateRange> for DateMatcher {
    fn from(range: DateRange) -> Self {
        Self::Range(range)
    }
}

impl DateMatcher {
    /// Jours pour lesquels la fonction répond vrai.
    pub fn when(test: impl Fn(Date) -> bool + Send + Sync + 'static) -> Self {
        Self::When(Arc::new(test))
    }

    pub fn matches(&self, date: Date) -> bool {
        match self {
            Self::Day(day) => *day == date,
            Self::Range(range) => range.contains(date),
            Self::Before(limit) => date < *limit,
            Self::After(limit) => date > *limit,
            Self::Weekdays(days) => days.contains(&date.weekday()),
            Self::When(test) => test(date),
        }
    }

    /// Vrai si au moins un jour de la période est désigné.
    pub(crate) fn touches(&self, from: Date, to: Date) -> bool {
        match self {
            Self::Day(day) => DateRange::new(from, to).contains(*day),
            Self::Range(range) => range.to.is_some() && DateRange::new(from, to).overlaps(*range),
            Self::Before(_) | Self::After(_) => self.matches(from) || self.matches(to),
            Self::Weekdays(_) | Self::When(_) => {
                (0..=to.days_since(from)).map(|n| from.add_days(n)).any(|day| self.matches(day))
            }
        }
    }
}

/// Textes et usages d'une langue pour les dates. Les langues fournies sont dans [`locale`].
pub struct DateLocale {
    /// Code de la langue, par exemple `fr`.
    pub code: &'static str,
    pub months: [&'static str; 12],
    pub months_short: [&'static str; 12],
    /// Noms des mois employés sans jour devant.
    pub months_alone: [&'static str; 12],
    pub months_short_alone: [&'static str; 12],
    /// Jours de la semaine, à partir de dimanche.
    pub weekdays: [&'static str; 7],
    pub weekdays_short: [&'static str; 7],
    pub weekdays_min: [&'static str; 7],
    pub weekdays_narrow: [&'static str; 7],
    /// Jour du mois en toutes formes : 1er, 2, 3.
    pub ordinals: [&'static str; 31],
    /// Motifs de `P`, `PP`, `PPP` et `PPPP`.
    pub formats: [&'static str; 4],
    /// Motif de la date entièrement en chiffres.
    pub numeric: &'static str,
    /// Motif du titre d'un mois.
    pub month_year: &'static str,
    pub quarters_short: [&'static str; 4],
    /// Matin et après-midi, pour une heure sur 12.
    pub day_periods: [&'static str; 2],
    /// Vrai si l'année s'écrit avant le mois.
    pub year_first: bool,
    /// Premier jour de la semaine : 0 pour dimanche.
    pub week_starts_on: u32,
    /// Jour de janvier toujours compris dans la première semaine de l'année.
    pub first_week_contains: u32,
    pub labels: DateLabels,
}

/// Libellés du calendrier pour les lecteurs d'écran.
pub struct DateLabels {
    pub navigation: &'static str,
    pub previous_month: &'static str,
    pub next_month: &'static str,
    pub choose_month: &'static str,
    pub choose_year: &'static str,
    /// Numéro de semaine ; `{}` est remplacé par le numéro.
    pub week: &'static str,
    pub week_header: &'static str,
    /// Texte avant et après la date du jour.
    pub today: (&'static str, &'static str),
    /// Texte avant et après une date choisie.
    pub selected: (&'static str, &'static str),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> Date {
        text.parse().expect("date valide")
    }

    #[test]
    fn calculs() {
        let mut day = date("1899-12-28");
        for n in 0..200_000 {
            let next = day.add_days(1);
            assert_eq!((next.days_since(day), next.weekday()), (1, (day.weekday() + 1) % 7), "{day} {n}");
            assert_eq!(Date::new(next.year, next.month, next.day), Some(next));
            day = next;
        }
        assert_eq!(date("2026-12-17").weekday(), 4);
        assert_eq!(date("2024-01-31").add_months(1), date("2024-02-29"));
        assert_eq!(date("2024-02-29").add_years(-1), date("2023-02-28"));
        assert_eq!(date("2026-01-15").add_months(-13), date("2024-12-15"));
        assert_eq!(date("2026-12-17").start_of_week(0), date("2026-12-13"));
        assert_eq!(date("2026-12-20").start_of_week(1), date("2026-12-14"));
        assert_eq!(Date::new(2026, 2, 29), None);
    }

    #[test]
    fn semaines() {
        // Norme ISO : 2026 compte 53 semaines.
        assert_eq!(date("2026-12-31").week(1, 4), 53);
        assert_eq!(date("2027-01-03").week(1, 4), 53);
        assert_eq!(date("2027-01-04").week(1, 4), 1);
        // États-Unis : la première semaine contient le 1er janvier.
        assert_eq!(date("2026-12-27").week(0, 1), 1);
        assert_eq!(date("2026-12-26").week(0, 1), 52);
    }

    #[test]
    fn periodes() {
        let range = DateRange::new(date("2026-12-10"), date("2026-12-14"));
        assert!(range.contains(date("2026-12-14")) && !range.contains(date("2026-12-15")));
        assert!(range.surrounds(date("2026-12-11")) && !range.surrounds(date("2026-12-10")));
        let weekend = DateMatcher::Weekdays(vec![0, 6]);
        assert!(weekend.touches(date("2026-12-10"), date("2026-12-14")));
        assert!(!weekend.touches(date("2026-12-07"), date("2026-12-11")));
        assert!(DateMatcher::Before(date("2026-12-09")).touches(date("2026-12-08"), date("2026-12-14")));
    }
}
