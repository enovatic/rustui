//! Calendrier : d'après le composant `calendar` de shadcn/ui et react-day-picker 9 (MIT).

use super::button::Button;
use super::generated::{ButtonSize, ButtonVariant, button_variants};
use crate::behavior::ElementSlot;
use crate::date::{Date, DateLocale, DateMatcher, DateRange, locale::EN_US, use_today};
use crate::icons::{Icon, lucide};
use crate::{As, cn};
use leptos::attr::custom::custom_attribute;
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::{FocusEvent, KeyboardEvent, MouseEvent};

// ------------------------------------------------------------------ choix

#[derive(Clone, Debug, PartialEq)]
enum Picked {
    Single(Option<Date>),
    Multiple(Vec<Date>),
    Range(Option<DateRange>),
}

impl Picked {
    const fn mode(&self) -> &'static str {
        match self {
            Self::Single(_) => "single",
            Self::Multiple(_) => "multiple",
            Self::Range(_) => "range",
        }
    }
}

/// Ce que le calendrier laisse choisir, et où le choix est rangé.
///
/// Un signal suffit : `RwSignal<Option<Date>>` pour un jour, `RwSignal<Vec<Date>>` pour plusieurs,
/// `RwSignal<Option<DateRange>>` pour une période. Les fonctions ci-dessous servent à réagir au choix.
#[derive(Clone, Copy)]
pub struct CalendarSelection {
    value: Signal<Picked>,
    on_select: Callback<Picked>,
}

impl CalendarSelection {
    /// Un jour. Recliquer dessus le retire, sauf si un choix est requis.
    pub fn single(
        value: impl Into<Signal<Option<Date>>>,
        on_select: impl Fn(Option<Date>) + Send + Sync + 'static,
    ) -> Self {
        let value = value.into();
        Self {
            value: Signal::derive(move || Picked::Single(value.get())),
            on_select: Callback::new(move |picked| {
                if let Picked::Single(date) = picked {
                    on_select(date);
                }
            }),
        }
    }

    /// Plusieurs jours, ajoutés ou retirés un par un.
    pub fn multiple(
        value: impl Into<Signal<Vec<Date>>>,
        on_select: impl Fn(Vec<Date>) + Send + Sync + 'static,
    ) -> Self {
        let value = value.into();
        Self {
            value: Signal::derive(move || Picked::Multiple(value.get())),
            on_select: Callback::new(move |picked| {
                if let Picked::Multiple(dates) = picked {
                    on_select(dates);
                }
            }),
        }
    }

    /// Une période, du premier clic au second.
    pub fn range(
        value: impl Into<Signal<Option<DateRange>>>,
        on_select: impl Fn(Option<DateRange>) + Send + Sync + 'static,
    ) -> Self {
        let value = value.into();
        Self {
            value: Signal::derive(move || Picked::Range(value.get())),
            on_select: Callback::new(move |picked| {
                if let Picked::Range(range) = picked {
                    on_select(range);
                }
            }),
        }
    }
}

impl CalendarSelection {
    /// Montre une période quand `is_range` est vrai, un jour sinon. Le calendrier reste en place d'un mode à l'autre.
    /// L'appelant réagit au clic avec `on_day_click`.
    pub(super) fn day_or_range(
        is_range: Memo<bool>,
        day: Signal<Option<Date>>,
        range: Signal<Option<DateRange>>,
    ) -> Self {
        Self {
            value: Signal::derive(
                move || {
                    if is_range.get() { Picked::Range(range.get()) } else { Picked::Single(day.get()) }
                },
            ),
            on_select: Callback::new(|_| {}),
        }
    }

    fn mode(self) -> &'static str {
        self.value.with(Picked::mode)
    }
}

impl From<RwSignal<Option<Date>>> for CalendarSelection {
    fn from(date: RwSignal<Option<Date>>) -> Self {
        Self::single(date, move |new| date.set(new))
    }
}

impl From<RwSignal<Vec<Date>>> for CalendarSelection {
    fn from(dates: RwSignal<Vec<Date>>) -> Self {
        Self::multiple(dates, move |new| dates.set(new))
    }
}

impl From<RwSignal<Option<DateRange>>> for CalendarSelection {
    fn from(range: RwSignal<Option<DateRange>>) -> Self {
        Self::range(range, move |new| range.set(new))
    }
}

/// Limites du choix.
#[derive(Clone, Copy)]
struct Rules {
    required: bool,
    min: Option<usize>,
    max: Option<usize>,
    exclude_disabled: bool,
    reset_on_select: bool,
}

impl Rules {
    fn pick(self, current: Picked, date: Date, disabled: &[DateMatcher]) -> Option<Picked> {
        Some(match current {
            Picked::Single(current) => Picked::Single((self.required || current != Some(date)).then_some(date)),
            Picked::Multiple(mut dates) => {
                if dates.contains(&date) {
                    if Some(dates.len()) == self.min || (self.required && dates.len() == 1) {
                        return None;
                    }
                    dates.retain(|d| *d != date);
                } else {
                    if Some(dates.len()) == self.max {
                        dates.clear();
                    }
                    dates.push(date);
                }
                Picked::Multiple(dates)
            }
            Picked::Range(current) => {
                let range = match current {
                    Some(DateRange { from, to: Some(to) }) if self.reset_on_select => {
                        (self.required || from != to || from != date).then_some(DateRange::starting(date))
                    }
                    None if self.reset_on_select => Some(DateRange::starting(date)),
                    _ => self.extend(current, date),
                };
                let blocked = |range: &DateRange| {
                    let touched = |to: Date| disabled.iter().any(|matcher| matcher.touches(range.from, to));
                    self.exclude_disabled && range.to.is_some_and(touched)
                };
                Picked::Range(range.map(|range| if blocked(&range) { DateRange::starting(date) } else { range }))
            }
        })
    }

    fn extend(self, current: Option<DateRange>, date: Date) -> Option<DateRange> {
        let (min, max) = (self.min.unwrap_or(0) as i64, self.max.unwrap_or(0) as i64);
        let alone = |from: Date| if min > 0 { DateRange::starting(from) } else { DateRange::new(from, date) };
        let range = match current {
            None => alone(date),
            Some(DateRange { from, to: None }) if from == date => match (min, self.required) {
                (0, _) => DateRange::new(from, date),
                (_, true) => DateRange::starting(from),
                _ => return None,
            },
            Some(DateRange { from, to: None }) => DateRange::new(from.min(date), from.max(date)),
            Some(DateRange { from, to: Some(to) }) if from == date && to == date => {
                return self.required.then_some(DateRange::new(from, to));
            }
            Some(DateRange { from, to: Some(to) }) if from == date || to == date => alone(date),
            Some(DateRange { from, to: Some(to) }) if date < from => DateRange::new(date, to),
            Some(DateRange { from, .. }) => DateRange::new(from, date),
        };
        let length = range.to.map(|to| to.days_since(range.from));
        let refused = length.is_some_and(|days| (max > 0 && days > max) || (min > 1 && days < min));
        Some(if refused { DateRange::starting(date) } else { range })
    }
}

// ------------------------------------------------------------------ apparence

/// Titre du mois : texte seul, ou listes pour changer de mois et d'année.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CalendarCaption {
    #[default]
    Label,
    Dropdown,
    DropdownMonths,
    DropdownYears,
}

impl CalendarCaption {
    const fn months(self) -> bool {
        matches!(self, Self::Dropdown | Self::DropdownMonths)
    }

    const fn years(self) -> bool {
        matches!(self, Self::Dropdown | Self::DropdownYears)
    }
}

/// Classes qui remplacent celles d'une partie du calendrier. Une partie à `None` garde les siennes.
#[derive(Clone, Copy, Debug, Default)]
pub struct CalendarClasses {
    pub months: Option<&'static str>,
    pub month: Option<&'static str>,
    pub nav: Option<&'static str>,
    pub button_previous: Option<&'static str>,
    pub button_next: Option<&'static str>,
    pub month_caption: Option<&'static str>,
    pub caption_label: Option<&'static str>,
    pub dropdowns: Option<&'static str>,
    pub dropdown_root: Option<&'static str>,
    pub dropdown: Option<&'static str>,
    pub month_grid: Option<&'static str>,
    pub weekdays: Option<&'static str>,
    pub weekday: Option<&'static str>,
    pub week: Option<&'static str>,
    pub week_number_header: Option<&'static str>,
    pub week_number: Option<&'static str>,
    pub day: Option<&'static str>,
    pub day_button: Option<&'static str>,
    pub range_start: Option<&'static str>,
    pub range_middle: Option<&'static str>,
    pub range_end: Option<&'static str>,
    pub today: Option<&'static str>,
    pub outside: Option<&'static str>,
    pub disabled: Option<&'static str>,
    pub hidden: Option<&'static str>,
}

const ROOT: &str = r"w-fit rdp-root cn-calendar group/calendar bg-background in-data-[slot=card-content]:bg-transparent in-data-[slot=popover-content]:bg-transparent rtl:**:[.rdp-button\_next>svg]:rotate-180 rtl:**:[.rdp-button\_previous>svg]:rotate-180";
const NAV_BUTTON: &str = "size-(--cell-size) p-0 select-none aria-disabled:opacity-50";
const CHEVRON: &str = "size-4 rdp-chevron";
const DAY: &str = "group/day relative aspect-square h-full w-full rounded-(--cell-radius) p-0 text-center select-none [&:last-child[data-selected=true]_button]:rounded-r-(--cell-radius) rdp-day";
const DAY_BUTTON: &str = "cn-calendar-day-button relative isolate z-10 flex aspect-square size-auto w-full min-w-(--cell-size) flex-col gap-1 border-0 leading-none font-normal group-data-[focused=true]/day:relative group-data-[focused=true]/day:z-10 group-data-[focused=true]/day:border-ring group-data-[focused=true]/day:ring-[3px] group-data-[focused=true]/day:ring-ring/50 data-[range-end=true]:rounded-(--cell-radius) data-[range-end=true]:rounded-r-(--cell-radius) data-[range-end=true]:bg-primary data-[range-end=true]:text-primary-foreground data-[range-middle=true]:rounded-none data-[range-middle=true]:bg-muted data-[range-middle=true]:text-foreground data-[range-start=true]:rounded-(--cell-radius) data-[range-start=true]:rounded-l-(--cell-radius) data-[range-start=true]:bg-primary data-[range-start=true]:text-primary-foreground data-[selected-single=true]:bg-primary data-[selected-single=true]:text-primary-foreground dark:hover:text-foreground [&>span]:text-xs [&>span]:opacity-70 rdp-day";
/// Texte lu par les lecteurs d'écran, invisible à l'écran.
const SPOKEN: &str = "border:0;clip:rect(0 0 0 0);height:1px;margin:-1px;overflow:hidden;padding:0;position:absolute;width:1px;white-space:nowrap;word-wrap:normal";

/// Jours à mettre en avant par des classes, par exemple les jours fériés.
#[derive(Clone)]
pub struct CalendarModifier {
    pub days: Vec<DateMatcher>,
    pub class: &'static str,
}

/// Jour affiché, donné à `day_content`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    pub date: Date,
    /// Vrai si le jour appartient au mois d'avant ou d'après.
    pub outside: bool,
}

/// Numéro de semaine, donné à `week_number`.
#[derive(Clone, Debug, PartialEq)]
pub struct CalendarWeekNumber {
    pub number: u32,
    /// Classes habituelles de la cellule.
    pub class: String,
    /// Libellé pour les lecteurs d'écran.
    pub label: Signal<String>,
}

/// Choix proposé dans une liste de mois ou d'années.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

/// Liste de mois ou d'années, donnée à `dropdown`.
#[derive(Clone, Copy)]
pub struct CalendarDropdown {
    /// Libellé pour les lecteurs d'écran.
    pub label: Signal<String>,
    pub options: Signal<Vec<CalendarOption>>,
    /// `value` de l'option affichée.
    pub value: Signal<String>,
    /// À appeler avec la `value` de l'option choisie.
    pub on_change: Callback<String>,
}

impl CalendarDropdown {
    /// Libellé de l'option affichée.
    pub fn current(self) -> String {
        let value = self.value.get();
        self.options
            .with(|options| options.iter().find(|o| o.value == value).map(|o| o.label.clone()))
            .unwrap_or_default()
    }
}

/// Grille d'un mois, donnée à `month_grid`.
pub struct CalendarGrid {
    /// Classes habituelles de l'élément `<table>`.
    pub class: String,
    /// Contenu du `<table>`.
    pub children: Children,
}

// ------------------------------------------------------------------ calculs

/// Un jour et le mois sous lequel il est affiché : le 1er mars peut apparaître deux fois.
type Cell = (Date, Date);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Flags {
    focused: bool,
    disabled: bool,
    hidden: bool,
    outside: bool,
    today: bool,
    selected: bool,
    /// Début, milieu et fin de la période choisie.
    range: Option<(bool, bool, bool)>,
}

#[derive(Clone, Copy, PartialEq)]
struct Weeks {
    first: u32,
    contains: u32,
    fixed: bool,
}

impl Weeks {
    fn of(self, month: Date) -> Vec<Vec<Date>> {
        let start = month.start_of_week(self.first);
        let days = month.end_of_month().end_of_week(self.first).days_since(start) + 1;
        let weeks = if self.fixed { 6 } else { days / 7 };
        (0..weeks).map(|week| (0..7).map(|day| start.add_days(week * 7 + day)).collect()).collect()
    }
}

fn matches(matchers: &[DateMatcher], date: Date) -> bool {
    matchers.iter().any(|matcher| matcher.matches(date))
}

#[derive(Clone, Copy)]
enum Step {
    Days(i64),
    Months(i32),
    WeekStart,
    WeekEnd,
}

impl Step {
    fn from_key(event: &KeyboardEvent) -> Option<(Self, bool)> {
        let shift = event.shift_key();
        let (step, after) = match event.key().as_str() {
            "ArrowLeft" => (if shift { Self::Months(-1) } else { Self::Days(-1) }, false),
            "ArrowRight" => (if shift { Self::Months(1) } else { Self::Days(1) }, true),
            "ArrowUp" => (if shift { Self::Months(-12) } else { Self::Days(-7) }, false),
            "ArrowDown" => (if shift { Self::Months(12) } else { Self::Days(7) }, true),
            "PageUp" => (Self::Months(if shift { -12 } else { -1 }), false),
            "PageDown" => (Self::Months(if shift { 12 } else { 1 }), true),
            "Home" => (Self::WeekStart, false),
            "End" => (Self::WeekEnd, true),
            _ => return None,
        };
        Some((step, after))
    }
}

// ------------------------------------------------------------------ composant

/// Calendrier d'un ou plusieurs mois. Sans `selected` ni `on_day_click`, il ne fait qu'afficher les jours.
#[component]
pub fn Calendar(
    /// Signal où ranger le choix ; son type décide s'il s'agit d'un jour, de plusieurs ou d'une période.
    #[prop(into, optional)]
    selected: Option<CalendarSelection>,
    /// Empêche de revenir à « aucun choix ».
    #[prop(optional)]
    required: Option<bool>,
    /// Nombre minimal de jours choisis, ou écart minimal entre les bornes d'une période.
    #[prop(optional)]
    min: Option<usize>,
    /// Nombre maximal de jours choisis, ou écart maximal entre les bornes d'une période.
    #[prop(optional)]
    max: Option<usize>,
    /// Recommence la période quand elle contiendrait un jour désactivé.
    #[prop(optional)]
    exclude_disabled: bool,
    /// Recommence la période à chaque clic qui suit une période complète.
    #[prop(optional)]
    reset_on_select: bool,
    /// Mois affiché, si l'appelant le pilote. Avec plusieurs mois, le premier.
    #[prop(into, optional)]
    month: MaybeProp<Date>,
    #[prop(into, optional)] on_month_change: Option<Callback<Date>>,
    /// Mois affiché au départ. Par défaut, celui du jour.
    #[prop(into, optional)]
    default_month: MaybeProp<Date>,
    /// Premier mois accessible.
    #[prop(into, optional)]
    start_month: MaybeProp<Date>,
    /// Dernier mois accessible.
    #[prop(into, optional)]
    end_month: MaybeProp<Date>,
    #[prop(into, default = 1.into())] number_of_months: Signal<usize>,
    /// Avance d'autant de mois qu'il y en a d'affichés.
    #[prop(optional)]
    paged_navigation: bool,
    /// Affiche les mois du dernier au premier.
    #[prop(optional)]
    reverse_months: bool,
    /// Montre la fin du mois d'avant et le début du mois d'après.
    #[prop(default = true)]
    show_outside_days: bool,
    #[prop(optional)] show_week_number: bool,
    /// Affiche toujours six semaines, pour une hauteur constante.
    #[prop(optional)]
    fixed_weeks: bool,
    /// Premier jour de la semaine, 0 pour dimanche. Par défaut, celui de la langue.
    #[prop(into, optional)]
    week_starts_on: MaybeProp<u32>,
    /// Semaines de la norme ISO 8601, du lundi au dimanche.
    #[prop(optional)]
    iso_week: bool,
    #[prop(optional)] caption_layout: CalendarCaption,
    /// Range les années de la plus récente à la plus ancienne dans la liste.
    #[prop(optional)]
    reverse_years: bool,
    #[prop(optional)] hide_navigation: bool,
    /// Empêche de changer de mois.
    #[prop(optional)]
    disable_navigation: bool,
    #[prop(optional)] hide_weekdays: bool,
    /// Jours affichés mais impossibles à choisir.
    #[prop(into, optional)]
    disabled: Signal<Vec<DateMatcher>>,
    /// Jours laissés vides.
    #[prop(into, optional)]
    hidden: Signal<Vec<DateMatcher>>,
    /// Classes ajoutées à certains jours.
    #[prop(into, optional)]
    modifiers: Signal<Vec<CalendarModifier>>,
    /// Date mise en évidence. Par défaut, celle du jour.
    #[prop(into, optional)]
    today: Option<Signal<Date>>,
    /// Langue des textes : [`crate::date::locale`] en fournit plusieurs.
    #[prop(into, default = (&EN_US).into())]
    locale: Signal<&'static DateLocale>,
    /// Place le focus sur le calendrier à son apparition.
    #[prop(optional)]
    auto_focus: bool,
    #[prop(into, optional)] on_day_click: Option<Callback<Date>>,
    #[prop(into, optional)] on_day_mouse_enter: Option<Callback<Date>>,
    #[prop(into, optional)] on_day_mouse_leave: Option<Callback<Date>>,
    /// Remplace le titre d'un mois, par exemple « Décembre 2026 ».
    #[prop(into, optional)]
    format_caption: Option<Callback<Date, String>>,
    /// Remplace le nom abrégé d'un jour de la semaine.
    #[prop(into, optional)]
    format_weekday: Option<Callback<Date, String>>,
    /// Remplace le contenu du bouton d'un jour.
    #[prop(into, optional)]
    day_content: Option<Callback<CalendarDay, AnyView>>,
    /// Remplace la cellule d'un numéro de semaine.
    #[prop(into, optional)]
    week_number: Option<Callback<CalendarWeekNumber, AnyView>>,
    /// Remplace les listes de mois et d'années.
    #[prop(into, optional)]
    dropdown: Option<Callback<CalendarDropdown, AnyView>>,
    /// Remplace le titre d'un mois. Reçoit son texte.
    #[prop(into, optional)]
    caption: Option<Callback<Signal<String>, AnyView>>,
    /// Remplace l'élément `<table>` d'un mois.
    #[prop(into, optional)]
    month_grid: Option<Callback<CalendarGrid, AnyView>>,
    /// Apparence des boutons de changement de mois.
    #[prop(default = ButtonVariant::Ghost)]
    button_variant: ButtonVariant,
    #[prop(optional)] classes: CalendarClasses,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let clock = use_today();
    let today = today.unwrap_or(clock);
    let is_interactive = selected.is_some() || on_day_click.is_some();
    let rules = Rules { required: required.unwrap_or(false), min, max, exclude_disabled, reset_on_select };

    // --- mois affichés
    let limits = Memo::new(move |_| {
        let years = caption_layout.years();
        let start = start_month.get().map(Date::start_of_month);
        let end = end_month.get().map(Date::end_of_month);
        (
            start.or_else(|| years.then(|| today.get().add_years(-100).start_of_year())),
            end.or_else(|| years.then(|| today.get().end_of_year())),
        )
    });
    let within = move |month: Date| {
        let (start, end) = limits.get();
        let count = number_of_months.get() as i32;
        let mut month = month;
        if let Some(end) = end.filter(|end| end.months_since(month) < count - 1) {
            month = end.add_months(1 - count);
        }
        if let Some(start) = start.filter(|start| month.months_since(*start) < 0) {
            month = start;
        }
        month.start_of_month()
    };
    let opened = RwSignal::new(untrack(|| within(default_month.get().unwrap_or_else(|| today.get()))));
    let first = Memo::new(move |_| month.get().map_or_else(|| opened.get(), within));
    let months = Memo::new(move |_| {
        let (first, (_, end)) = (first.get(), limits.get());
        let shown = (0..number_of_months.get() as i32).map(|n| first.add_months(n));
        let mut months: Vec<Date> = shown.take_while(|month| end.is_none_or(|end| *month <= end)).collect();
        if reverse_months {
            months.reverse();
        }
        months
    });
    let previous = Memo::new(move |_| {
        let step = if paged_navigation { number_of_months.get() as i32 } else { 1 };
        let reachable = limits.get().0.is_none_or(|start| first.get().months_since(start) > 0);
        (!disable_navigation && reachable).then(|| first.get().add_months(-step))
    });
    let next = Memo::new(move |_| {
        let count = number_of_months.get() as i32;
        let reachable = limits.get().1.is_none_or(|end| end.months_since(first.get()) >= count);
        (!disable_navigation && reachable).then(|| first.get().add_months(if paged_navigation { count } else { 1 }))
    });
    let go_to = move |date: Date| {
        if disable_navigation {
            return;
        }
        let (start, end) = limits.get_untracked();
        let mut month = date.start_of_month();
        if let Some(start) = start {
            month = month.max(start.start_of_month());
        }
        if let Some(end) = end {
            month = month.min(end.start_of_month());
        }
        opened.set(month);
        if let Some(callback) = on_month_change {
            callback.run(month);
        }
    };

    // --- jours
    let weeks = Memo::new(move |_| {
        let locale = locale.get();
        let (first, contains) = if iso_week {
            (1, 4)
        } else {
            (week_starts_on.get().unwrap_or(locale.week_starts_on), locale.first_week_contains)
        };
        Weeks { first, contains, fixed: fixed_weeks }
    });
    let is_hidden = move |(date, month): Cell| {
        let (start, end) = limits.get();
        hidden.with(|matchers| matches(matchers, date))
            || start.is_some_and(|start| date < start)
            || end.is_some_and(|end| date > end)
            || (!show_outside_days && !date.is_same_month(month))
    };
    let is_disabled = move |date: Date| disabled.with(|matchers| matches(matchers, date));
    let picked = move |date: Date| {
        selected.is_some_and(|s| {
            s.value.with(|value| match value {
                Picked::Single(day) => *day == Some(date),
                Picked::Multiple(days) => days.contains(&date),
                Picked::Range(range) => range.is_some_and(|range| range.contains(date)),
            })
        })
    };
    let bounds = move |date: Date| {
        selected.and_then(|s| {
            s.value.with(|value| match value {
                Picked::Range(Some(range)) => {
                    Some((range.to.is_some() && range.from == date, range.surrounds(date), range.to == Some(date)))
                }
                _ => None,
            })
        })
    };

    // --- focus
    let focused = RwSignal::new(None::<Cell>);
    let last_focused = RwSignal::new(None::<Cell>);
    let cells = move || -> Vec<Cell> {
        let weeks = weeks.get();
        let months = months.get();
        months
            .into_iter()
            .flat_map(|month| weeks.of(month).into_iter().flatten().map(move |day| (day, month)))
            .collect()
    };
    // Seul jour atteignable avec Tab : le dernier parcouru, sinon le choix, sinon aujourd'hui, sinon le premier.
    let target = Memo::new(move |_| {
        let last = last_focused.get();
        let mut best = None::<(u8, Cell)>;
        for cell in cells() {
            let (date, month) = cell;
            if !date.is_same_month(month) || is_disabled(date) || is_hidden(cell) {
                continue;
            }
            let rank = if last == Some(cell) {
                3
            } else if picked(date) {
                2
            } else if date == today.get() {
                1
            } else {
                0
            };
            if best.is_none_or(|(found, _)| rank > found) {
                best = Some((rank, cell));
            }
        }
        best.map(|(_, cell)| cell)
    });
    if auto_focus {
        Effect::new(move || focused.set(target.get_untracked()));
    }
    // Le bouton qui a le focus va disparaître avec son mois : le quitter ne compte pas.
    let turning = StoredValue::new(false);
    let move_focus = move |from: Cell, step: Step, after: bool| {
        let (start, end) = limits.get_untracked();
        let first_day = weeks.get_untracked().first;
        let mut date = from.0;
        for _ in 0..=365 {
            date = match step {
                Step::Days(days) => date.add_days(days),
                Step::Months(months) => date.add_months(months),
                Step::WeekStart => date.start_of_week(first_day),
                Step::WeekEnd => date.end_of_week(first_day),
            };
            if let Some(end) = end.filter(|_| after) {
                date = date.min(end);
            }
            if let Some(start) = start.filter(|_| !after) {
                date = date.max(start);
            }
            let refused = untrack(|| is_disabled(date) || hidden.with(|matchers| matches(matchers, date)));
            if refused {
                continue;
            }
            let cell = (date, date.start_of_month());
            let shown = untrack(cells).contains(&cell);
            if !shown {
                if disable_navigation {
                    return;
                }
                turning.set_value(true);
                go_to(date);
            }
            focused.set(Some(cell));
            return;
        }
    };

    // --- vues
    let caption_class = classes.caption_label.unwrap_or(if caption_layout == CalendarCaption::Label {
        "font-medium select-none cn-calendar-caption text-sm rdp-caption_label"
    } else {
        "font-medium select-none cn-calendar-caption-label flex items-center gap-1 rounded-(--cell-radius) text-sm [&>svg]:size-3.5 [&>svg]:text-muted-foreground rdp-caption_label"
    });
    let caption_text = move |date: Date| match format_caption {
        Some(format) => format.run(date),
        None => {
            let locale = locale.get();
            date.format_in(locale.month_year, locale)
        }
    };

    let nav_class = |own: &str, replaced: Option<&'static str>| match replaced {
        Some(class) => class.to_string(),
        None => cn!(button_variants(Some(button_variant), None), NAV_BUTTON, own),
    };
    let previous_class = nav_class("rdp-button_previous", classes.button_previous);
    let next_class = nav_class("rdp-button_next", classes.button_next);
    let nav_button = move |class: String, label: fn(&DateLocale) -> &'static str, to: Memo<Option<Date>>, icon| {
        let off = move || to.get().is_none();
        view! {
            <button
                type="button"
                class=class
                tabindex=move || off().then_some("-1")
                aria-disabled=move || off().then_some("true")
                aria-label=move || label(locale.get())
                on:click=move |_| {
                    if let Some(month) = to.get_untracked() {
                        go_to(month);
                    }
                }
            >
                <Icon icon=icon class=format!("cn-rtl-flip {CHEVRON}") attr:disabled=move || off().then_some("") />
            </button>
        }
    };
    let nav = (!hide_navigation).then(|| {
        view! {
            <nav
                class=classes
                    .nav
                    .unwrap_or("absolute inset-x-0 top-0 flex w-full items-center justify-between gap-1 rdp-nav")
                aria-label=move || locale.get().labels.navigation
            >
                {nav_button(previous_class, |l| l.labels.previous_month, previous, lucide::CHEVRON_LEFT_ICON)}
                {nav_button(next_class, |l| l.labels.next_month, next, lucide::CHEVRON_RIGHT_ICON)}
            </nav>
        }
    });

    let month_options = move |month: Date| -> Vec<CalendarOption> {
        let (start, end) = limits.get();
        (1..=12)
            .map(|n| {
                let date = Date::new(month.year(), n, 1).expect("premier du mois");
                CalendarOption {
                    value: (n - 1).to_string(),
                    label: date.format_in("LLL", locale.get()),
                    disabled: start.is_some_and(|start| date < start.start_of_month())
                        || end.is_some_and(|end| date > end),
                }
            })
            .collect()
    };
    let year_options = move || -> Vec<CalendarOption> {
        let (Some(start), Some(end)) = limits.get() else { return Vec::new() };
        let option = |year: i32| CalendarOption { value: year.to_string(), label: year.to_string(), disabled: false };
        let mut years: Vec<_> = (start.year()..=end.year()).map(option).collect();
        if reverse_years {
            years.reverse();
        }
        years
    };
    let list = move |list: CalendarDropdown, own: &'static str| {
        if let Some(custom) = dropdown {
            return custom.run(list);
        }
        let class = classes.dropdown.unwrap_or("absolute inset-0 bg-popover opacity-0 rdp-dropdown");
        view! {
            <span
                data-disabled=if disable_navigation { "true" } else { "false" }
                class=classes
                    .dropdown_root
                    .unwrap_or("cn-calendar-dropdown-root relative rounded-(--cell-radius) rdp-dropdown_root")
            >
                <select
                    class=format!("{class} {own}")
                    aria-label=move || list.label.get()
                    disabled=disable_navigation
                    prop:value=move || list.value.get()
                    on:change=move |ev| list.on_change.run(event_target_value(&ev))
                >
                    {move || {
                        list.options
                            .get()
                            .into_iter()
                            .map(|CalendarOption { value, label, disabled }| {
                                let is_current = list.value.get_untracked() == value;
                                view! {
                                    <option value=value disabled=disabled selected=is_current>
                                        {label}
                                    </option>
                                }
                            })
                            .collect_view()
                    }}
                </select>
                <span class=caption_class aria-hidden="true">
                    {move || list.current()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON size=18 class=CHEVRON />
                </span>
            </span>
        }
        .into_any()
    };

    let month_caption = move |month: Memo<Date>| {
        let text = Signal::derive(move || caption_text(month.get()));
        if caption_layout == CalendarCaption::Label {
            return match caption {
                Some(custom) => custom.run(text),
                None => view! {
                    <span class=caption_class role="status" aria-live="polite">
                        {text}
                    </span>
                }
                .into_any(),
            };
        }
        let parts = move |year_part: bool| {
            if year_part {
                if !caption_layout.years() {
                    return view! { <span>{move || month.get().year()}</span> }.into_any();
                }
                let years = CalendarDropdown {
                    label: Signal::derive(move || locale.get().labels.choose_year.to_string()),
                    options: Signal::derive(year_options),
                    value: Signal::derive(move || month.get().year().to_string()),
                    on_change: Callback::new(move |year: String| {
                        if let Ok(year) = year.parse::<i32>() {
                            let shown = month.get_untracked();
                            go_to(shown.add_years(year - shown.year()));
                        }
                    }),
                };
                return list(years, "rdp-years_dropdown");
            }
            if !caption_layout.months() {
                return view! { <span>{move || month.get().format_in("LLL", locale.get())}</span> }.into_any();
            }
            let months = CalendarDropdown {
                label: Signal::derive(move || locale.get().labels.choose_month.to_string()),
                options: Signal::derive(move || month_options(month.get())),
                value: Signal::derive(move || (month.get().month() - 1).to_string()),
                on_change: Callback::new(move |index: String| {
                    if let Ok(index) = index.parse::<i32>() {
                        let shown = month.get_untracked();
                        go_to(shown.add_months(index + 1 - shown.month() as i32));
                    }
                }),
            };
            list(months, "rdp-months_dropdown")
        };
        let year_first = Memo::new(move |_| locale.get().year_first);
        view! {
            <div class=classes
                .dropdowns
                .unwrap_or(
                    "flex h-(--cell-size) w-full items-center justify-center gap-1.5 text-sm font-medium rdp-dropdowns",
                )>
                {move || {
                    let year_first = year_first.get();
                    (parts(year_first), parts(!year_first))
                }} <span role="status" aria-live="polite" style=SPOKEN>
                    {text}
                </span>
            </div>
        }
        .into_any()
    };

    let day_class = classes.day.map_or_else(
        || {
            let first = if show_week_number {
                "[&:nth-child(2)[data-selected=true]_button]:rounded-l-(--cell-radius)"
            } else {
                "[&:first-child[data-selected=true]_button]:rounded-l-(--cell-radius)"
            };
            format!("{DAY} {first}")
        },
        ToString::to_string,
    );
    let day_class = StoredValue::new(day_class);
    let state_class = move |date: Date, flags: Flags| {
        let (start, middle, end) = flags.range.unwrap_or_default();
        let mut class = day_class.get_value();
        let parts = [
            (flags.focused, None, "rdp-focused"),
            (flags.disabled, classes.disabled, "text-muted-foreground opacity-50 rdp-disabled"),
            (flags.hidden, classes.hidden, "invisible rdp-hidden"),
            (flags.outside, classes.outside, "text-muted-foreground aria-selected:text-muted-foreground rdp-outside"),
            (
                flags.today,
                classes.today,
                "rounded-(--cell-radius) bg-muted text-foreground data-[selected=true]:rounded-none rdp-today",
            ),
            (flags.selected, None, "rdp-selected"),
            (
                start,
                classes.range_start,
                "relative isolate z-0 rounded-l-(--cell-radius) bg-muted after:absolute after:inset-y-0 after:right-0 after:w-4 after:bg-muted rdp-range_start",
            ),
            (
                end,
                classes.range_end,
                "relative isolate z-0 rounded-r-(--cell-radius) bg-muted after:absolute after:inset-y-0 after:left-0 after:w-4 after:bg-muted rdp-range_end",
            ),
            (middle, classes.range_middle, "rounded-none rdp-range_middle"),
        ];
        for (_, replaced, own) in parts.into_iter().filter(|(on, ..)| *on) {
            class.push(' ');
            class.push_str(replaced.unwrap_or(own));
        }
        modifiers.with(|modifiers| {
            for modifier in modifiers.iter().filter(|m| matches(&m.days, date)) {
                class.push(' ');
                class.push_str(modifier.class);
            }
        });
        class
    };

    let day = move |date: Date, month: Date| {
        let cell = (date, month);
        let outside = !date.is_same_month(month);
        let flags = Memo::new(move |_| {
            let hidden = is_hidden(cell);
            Flags {
                focused: !hidden && focused.get() == Some(cell),
                disabled: is_disabled(date),
                hidden,
                outside,
                today: today.get() == date,
                selected: picked(date),
                range: bounds(date),
            }
        });
        let label = move || {
            let (locale, flags) = (locale.get(), flags.get());
            let mut label = date.format_in("PPPP", locale);
            let parts = [(flags.today, locale.labels.today), (flags.selected, locale.labels.selected)];
            // Une cellule sans bouton n'annonce pas de choix.
            for (_, (before, after)) in parts.into_iter().take(1 + usize::from(is_interactive)).filter(|(on, _)| *on) {
                label = format!("{before}{label}{after}");
            }
            label
        };
        let is_hidden = Memo::new(move |_| flags.get().hidden);
        let content = move || match day_content {
            Some(content) => content.run(CalendarDay { date, outside }),
            None => date.day().into_any(),
        };
        let button = move || {
            let slot = ElementSlot::new();
            Effect::new(move || {
                if flags.get().focused
                    && let Some(button) = slot.get()
                {
                    let _ = button.focus();
                }
            });
            let set_focus = move || {
                if focused.get_untracked() != Some(cell) {
                    focused.set(Some(cell));
                }
            };
            let boolean = |value: Option<bool>| value.map(|on| on.to_string());
            let range = move |part: fn((bool, bool, bool)) -> bool| {
                Signal::derive(move || boolean(flags.get().range.map(part)))
            };
            let render = As::button()
                .attrs([
                    ("data-day", Signal::derive(move || Some(date.format_in(locale.get().numeric, locale.get())))),
                    (
                        "data-selected-single",
                        Signal::derive(move || {
                            let flags = flags.get();
                            let (start, middle, end) = flags.range.unwrap_or_default();
                            boolean(flags.selected.then_some(!start && !middle && !end))
                        }),
                    ),
                    ("data-range-start", range(|(start, ..)| start)),
                    ("data-range-middle", range(|(_, middle, _)| middle)),
                    ("data-range-end", range(|(.., end)| end)),
                    (
                        "tabindex",
                        Signal::derive(move || Some(if target.get() == Some(cell) { "0" } else { "-1" }.to_string())),
                    ),
                    (
                        "aria-disabled",
                        Signal::derive(move || {
                            let flags = flags.get();
                            (flags.focused && flags.disabled).then(|| "true".to_string())
                        }),
                    ),
                    ("aria-label", Signal::derive(move || Some(label()))),
                ])
                .with(slot.capture())
                .on(ev::click, move |ev: MouseEvent| {
                    ev.prevent_default();
                    ev.stop_propagation();
                    set_focus();
                    if untrack(|| is_disabled(date)) {
                        return;
                    }
                    if let Some(selection) = selected {
                        let current = selection.value.get_untracked();
                        let chosen = disabled.with_untracked(|matchers| rules.pick(current, date, matchers));
                        if let Some(chosen) = chosen {
                            selection.on_select.run(chosen);
                        }
                    }
                    if let Some(callback) = on_day_click {
                        callback.run(date);
                    }
                })
                .on(ev::focus, move |_: FocusEvent| {
                    turning.set_value(false);
                    set_focus();
                })
                .on(ev::blur, move |_: FocusEvent| {
                    // Le calendrier peut être en train de disparaître, avec la cellule de tableau qui le contient.
                    if turning.try_get_value() != Some(false) {
                        return;
                    }
                    // Avec les flèches, `focused` désigne déjà le jour suivant.
                    last_focused.set(focused.get_untracked());
                    if focused.get_untracked() == Some(cell) {
                        focused.set(None);
                    }
                })
                .on(ev::keydown, move |ev: KeyboardEvent| {
                    if let Some((step, after)) = Step::from_key(&ev) {
                        ev.prevent_default();
                        ev.stop_propagation();
                        move_focus(cell, step, after);
                    }
                })
                .on(ev::mouseenter, move |_: MouseEvent| {
                    if let Some(callback) = on_day_mouse_enter {
                        callback.run(date);
                    }
                })
                .on(ev::mouseleave, move |_: MouseEvent| {
                    if let Some(callback) = on_day_mouse_leave {
                        callback.run(date);
                    }
                });
            let class = cn!(DAY_BUTTON, classes.day_button.unwrap_or("rdp-day_button"));
            view! {
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    class=class
                    disabled=Signal::derive(move || {
                        let flags = flags.get();
                        flags.disabled && !flags.focused
                    })
                    render=render
                >
                    {content()}
                </Button>
            }
            .into_any()
        };
        let yes = move |on: fn(Flags) -> bool| move || on(flags.get()).then_some("true");
        view! {
            <td
                class=move || state_class(date, flags.get())
                role="gridcell"
                aria-selected=yes(|f| f.selected)
                aria-label=move || (!is_interactive && !is_hidden.get()).then(label)
                data-day=date.to_string()
                data-month=outside.then(|| date.format("yyyy-MM"))
                data-selected=yes(|f| f.selected)
                data-disabled=yes(|f| f.disabled)
                data-hidden=yes(|f| f.hidden)
                data-outside=outside.then_some("true")
                data-focused=yes(|f| f.focused)
                data-today=yes(|f| f.today)
            >
                {move || match (is_hidden.get(), is_interactive) {
                    (true, _) => None,
                    (false, true) => Some(button()),
                    (false, false) => Some(content()),
                }}
            </td>
        }
    };

    let week_cell = move |date: Date| {
        let Weeks { first, contains, .. } = weeks.get_untracked();
        let number = date.week(first, contains);
        let class = classes.week_number.unwrap_or("text-[0.8rem] text-muted-foreground select-none rdp-week_number");
        let label = Signal::derive(move || locale.get().labels.week.replace("{}", &number.to_string()));
        match week_number {
            Some(custom) => custom.run(CalendarWeekNumber { number, class: class.to_string(), label }),
            None => view! {
                <td class=class aria-label=label role="rowheader" {..custom_attribute("scope", "row")}>
                    <div class="flex size-(--cell-size) items-center justify-center text-center">
                        {format!("{number:02}")}
                    </div>
                </td>
            }
            .into_any(),
        }
    };

    let weekdays = move || {
        let start = today.get_untracked().start_of_week(weeks.get().first);
        let class = classes.weekday.unwrap_or(
            "flex-1 rounded-(--cell-radius) text-[0.8rem] font-normal text-muted-foreground select-none rdp-weekday",
        );
        (0..7)
            .map(|n| {
                let date = start.add_days(n);
                let name = move || match format_weekday {
                    Some(format) => format.run(date),
                    None => date.format_in("cccccc", locale.get()),
                };
                view! {
                    <th class=class scope="col" aria-label=move || date.format_in("cccc", locale.get())>
                        {name}
                    </th>
                }
            })
            .collect_view()
    };
    let head = move || {
        (!hide_weekdays).then(|| {
            view! {
                <thead aria-hidden="true">
                    <tr class=classes.weekdays.unwrap_or("flex rdp-weekdays")>
                        {show_week_number
                            .then(|| {
                                view! {
                                    <th
                                        class=classes
                                            .week_number_header
                                            .unwrap_or("w-(--cell-size) select-none rdp-week_number_header")
                                        scope="col"
                                        aria-label=move || locale.get().labels.week_header
                                    />
                                }
                            })} {weekdays}
                    </tr>
                </thead>
            }
        })
    };
    let body = move |month: Memo<Date>| {
        let rows = move || {
            let month = month.get();
            weeks
                .get()
                .of(month)
                .into_iter()
                .map(|days| {
                    view! {
                        <tr class=classes
                            .week
                            .unwrap_or(
                                "mt-2 flex w-full rdp-week",
                            )>
                            {show_week_number.then(|| week_cell(days[0]))}
                            {days.into_iter().map(|date| day(date, month)).collect_view()}
                        </tr>
                    }
                })
                .collect_view()
        };
        view! { <tbody class="rdp-weeks">{rows}</tbody> }
    };
    let month_view = move |index: usize| {
        // Le mois peut disparaître de la liste juste avant que cette vue soit retirée.
        let month = Memo::new(move |old: Option<&Date>| {
            let shown = months.with(|months| months.get(index).copied());
            shown.or_else(|| old.copied()).unwrap_or_else(|| first.get())
        });
        let class = classes.month_grid.unwrap_or("w-full border-collapse rdp-month_grid");
        let grid = match month_grid {
            Some(custom) => custom.run(CalendarGrid {
                class: class.to_string(),
                children: Box::new(move || (head(), body(month)).into_any()),
            }),
            None => view! {
                <table
                    class=class
                    role="grid"
                    aria-multiselectable=move || {
                        if selected.is_some_and(|s| s.mode() != "single") { "true" } else { "false" }
                    }
                    aria-label=move || {
                        let locale = locale.get();
                        month.get().format_in(locale.month_year, locale)
                    }
                >
                    {head()}
                    {body(month)}
                </table>
            }
            .into_any(),
        };
        view! {
            <div class=classes
                .month
                .unwrap_or(
                    "flex w-full flex-col gap-4 rdp-month",
                )>
                <div class=classes
                    .month_caption
                    .unwrap_or(
                        "flex h-(--cell-size) w-full items-center justify-center px-(--cell-size) rdp-month_caption",
                    )>{month_caption(month)}</div>
                {grid}
            </div>
        }
    };
    let count = Memo::new(move |_| months.with(Vec::len));

    view! {
        <div
            data-slot="calendar"
            class=move || cn!(ROOT, class.get().unwrap_or_default())
            lang=move || locale.get().code
            data-mode=move || selected.map(CalendarSelection::mode)
            data-required=required.map(|on| on.to_string())
            data-multiple-months=move || (number_of_months.get() > 1).then_some("true")
            data-week-numbers=show_week_number.then_some("true")
        >
            <div class=classes
                .months
                .unwrap_or("relative flex flex-col gap-4 md:flex-row rdp-months")>
                {nav} {move || (0..count.get()).map(month_view).collect_view()}
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: Rules =
        Rules { required: false, min: None, max: None, exclude_disabled: false, reset_on_select: false };

    fn day(n: u32) -> Date {
        Date::new(2026, 12, n).expect("jour de décembre")
    }

    fn range(rules: Rules, current: Option<(u32, Option<u32>)>, date: u32) -> Option<(u32, Option<u32>)> {
        let current = current.map(|(from, to)| DateRange { from: day(from), to: to.map(day) });
        match rules.pick(Picked::Range(current), day(date), &[DateMatcher::Day(day(20))]) {
            Some(Picked::Range(range)) => range.map(|r| (r.from.day(), r.to.map(Date::day))),
            other => panic!("période attendue, obtenu {other:?}"),
        }
    }

    #[test]
    fn choix_d_une_periode() {
        assert_eq!(range(FREE, None, 10), Some((10, Some(10))));
        assert_eq!(range(FREE, Some((10, None)), 8), Some((8, Some(10))));
        assert_eq!(range(FREE, Some((10, Some(14))), 12), Some((10, Some(12))));
        assert_eq!(range(FREE, Some((10, Some(14))), 8), Some((8, Some(14))));
        assert_eq!(range(FREE, Some((10, Some(14))), 14), Some((14, Some(14))));
        assert_eq!(range(FREE, Some((10, Some(10))), 10), None);
        assert_eq!(range(Rules { required: true, ..FREE }, Some((10, Some(10))), 10), Some((10, Some(10))));
    }

    #[test]
    fn limites_d_une_periode() {
        let short = Rules { max: Some(3), ..FREE };
        assert_eq!(range(short, Some((10, None)), 14), Some((14, None)));
        let long = Rules { min: Some(2), ..FREE };
        assert_eq!(range(long, None, 10), Some((10, None)));
        assert_eq!(range(long, Some((10, None)), 11), Some((11, None)));
        assert_eq!(range(long, Some((10, None)), 10), None);
        let strict = Rules { exclude_disabled: true, ..FREE };
        assert_eq!(range(strict, Some((18, Some(19))), 22), Some((22, None)));
        assert_eq!(range(FREE, Some((18, Some(19))), 22), Some((18, Some(22))));
        let restart = Rules { reset_on_select: true, ..FREE };
        assert_eq!(range(restart, Some((10, Some(14))), 12), Some((12, None)));
    }

    #[test]
    fn choix_de_plusieurs_jours() {
        let rules = Rules { max: Some(2), required: true, ..FREE };
        let pick =
            |days: &[u32], date| rules.pick(Picked::Multiple(days.iter().copied().map(day).collect()), day(date), &[]);
        assert_eq!(pick(&[1], 2), Some(Picked::Multiple(vec![day(1), day(2)])));
        assert_eq!(pick(&[1, 2], 3), Some(Picked::Multiple(vec![day(3)])));
        assert_eq!(pick(&[1, 2], 1), Some(Picked::Multiple(vec![day(2)])));
        assert_eq!(pick(&[1], 1), None);
    }
}
