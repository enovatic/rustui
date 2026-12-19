//! Sélecteur de dates : d'après le composant `date-selector` de ReUI (MIT, Keenthemes Inc).

use super::button::Button;
use super::calendar::{Calendar, CalendarClasses, CalendarSelection};
use super::disclosure::{Tabs, TabsList, TabsTrigger};
use super::field::Input;
use super::generated::{ButtonSize, ButtonVariant};
use super::scroll_area::ScrollArea;
use crate::behavior::use_is_mobile;
use crate::cn;
use crate::date::{Date, DateRange, use_today};
use crate::icons::{Icon, lucide};
use leptos::prelude::*;

// ------------------------------------------------------------------ valeur

/// Grandeur de la période choisie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateSelectorPeriodType {
    #[default]
    Day,
    Month,
    Quarter,
    HalfYear,
    Year,
}

impl DateSelectorPeriodType {
    pub const ALL: [Self; 5] = [Self::Day, Self::Month, Self::Quarter, Self::HalfYear, Self::Year];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Month => "month",
            Self::Quarter => "quarter",
            Self::HalfYear => "half-year",
            Self::Year => "year",
        }
    }

    const fn label(self, i18n: &DateSelectorI18n) -> &'static str {
        match self {
            Self::Day => i18n.day,
            Self::Month => i18n.month,
            Self::Quarter => i18n.quarter,
            Self::HalfYear => i18n.half_year,
            Self::Year => i18n.year,
        }
    }
}

/// Sens du choix : cette date, avant, après, ou entre deux dates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateSelectorFilterType {
    #[default]
    Is,
    Before,
    After,
    Between,
}

impl DateSelectorFilterType {
    pub const ALL: [Self; 4] = [Self::Is, Self::Before, Self::After, Self::Between];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::Before => "before",
            Self::After => "after",
            Self::Between => "between",
        }
    }

    const fn label(self, i18n: &DateSelectorI18n) -> &'static str {
        match self {
            Self::Is => i18n.is,
            Self::Before => i18n.before,
            Self::After => i18n.after,
            Self::Between => i18n.between,
        }
    }
}

/// Borne d'une période plus longue qu'un jour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DateSelectorBound {
    pub year: i32,
    /// Rang du mois, du trimestre ou du semestre dans l'année, à partir de 0. Toujours 0 pour une année.
    pub value: usize,
}

/// Choix fait dans un [`DateSelector`]. Seuls les champs de la grandeur choisie sont remplis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateSelectorValue {
    pub period: DateSelectorPeriodType,
    pub operator: DateSelectorFilterType,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub year: Option<i32>,
    /// Rang du mois, à partir de 0.
    pub month: Option<usize>,
    /// Rang du trimestre, à partir de 0.
    pub quarter: Option<usize>,
    /// Rang du semestre, à partir de 0.
    pub half_year: Option<usize>,
    pub range_start: Option<DateSelectorBound>,
    pub range_end: Option<DateSelectorBound>,
}

impl DateSelectorValue {
    /// Garde la grandeur et le sens, oublie les dates.
    fn cleared(self) -> Self {
        Self { period: self.period, operator: self.operator, ..Self::default() }
    }

    fn rank(&self) -> Option<usize> {
        match self.period {
            DateSelectorPeriodType::Month => self.month,
            DateSelectorPeriodType::Quarter => self.quarter,
            DateSelectorPeriodType::HalfYear => self.half_year,
            DateSelectorPeriodType::Day | DateSelectorPeriodType::Year => None,
        }
    }

    fn set_rank(&mut self, rank: usize) {
        match self.period {
            DateSelectorPeriodType::Month => self.month = Some(rank),
            DateSelectorPeriodType::Quarter => self.quarter = Some(rank),
            DateSelectorPeriodType::HalfYear => self.half_year = Some(rank),
            DateSelectorPeriodType::Day | DateSelectorPeriodType::Year => {}
        }
    }

    fn pick_day(&mut self, day: Date, range: bool) {
        match (self.start_date, self.end_date) {
            (Some(start), None) if range => {
                self.start_date = Some(start.min(day));
                self.end_date = Some(start.max(day));
            }
            _ => {
                self.start_date = Some(day);
                self.end_date = None;
            }
        }
    }

    fn pick(&mut self, picked: DateSelectorBound, range: bool) {
        match (self.range_start, self.range_end) {
            (Some(start), None) if range => {
                self.range_start = Some(start.min(picked));
                self.range_end = Some(start.max(picked));
            }
            _ => {
                self.range_start = range.then_some(picked);
                self.range_end = None;
                self.year = Some(picked.year);
                self.set_rank(picked.value);
            }
        }
    }
}

// ------------------------------------------------------------------ textes

/// Textes du sélecteur. Pour une autre langue, partir de [`DEFAULT_DATE_SELECTOR_I18N`] :
/// `DateSelectorI18n { today: "Aujourd'hui", ..DEFAULT_DATE_SELECTOR_I18N }`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DateSelectorI18n {
    pub select_date: &'static str,
    pub apply: &'static str,
    pub cancel: &'static str,
    pub clear: &'static str,
    pub today: &'static str,
    /// Sens du choix.
    pub is: &'static str,
    pub before: &'static str,
    pub after: &'static str,
    pub between: &'static str,
    /// Grandeurs.
    pub day: &'static str,
    pub month: &'static str,
    pub quarter: &'static str,
    pub half_year: &'static str,
    pub year: &'static str,
    pub months: [&'static str; 12],
    pub months_short: [&'static str; 12],
    pub quarters: [&'static str; 4],
    pub half_years: [&'static str; 2],
    /// Jours de la semaine, à partir de dimanche.
    pub weekdays: [&'static str; 7],
    pub weekdays_short: [&'static str; 7],
    pub placeholder: &'static str,
    pub range_placeholder: &'static str,
}

pub const DEFAULT_DATE_SELECTOR_I18N: DateSelectorI18n = DateSelectorI18n {
    select_date: "Select date",
    apply: "Apply",
    cancel: "Cancel",
    clear: "Clear",
    today: "Today",
    is: "is",
    before: "before",
    after: "after",
    between: "between",
    day: "Day",
    month: "Month",
    quarter: "Quarter",
    half_year: "Half-year",
    year: "Year",
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    months_short: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
    quarters: ["Q1", "Q2", "Q3", "Q4"],
    half_years: ["H1", "H2"],
    weekdays: ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
    weekdays_short: ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
    placeholder: "Select date...",
    range_placeholder: "Select date range...",
};

/// Écrit un choix, par exemple `05/10/2026`, `Q4 2026` ou `Jan 2026 - Mar 2026`. Vide si rien n'est choisi.
///
/// `day_date_format` suit les motifs de [`Date::format_in`], `"MM/dd/yyyy"` par défaut dans le composant.
pub fn format_date_value(value: &DateSelectorValue, i18n: &DateSelectorI18n, day_date_format: &str) -> String {
    let names: &[&str] = match value.period {
        DateSelectorPeriodType::Day => {
            return match (value.start_date, value.end_date) {
                (Some(start), Some(end)) => {
                    format!("{} - {}", start.format(day_date_format), end.format(day_date_format))
                }
                (Some(start), None) => start.format(day_date_format),
                _ => String::new(),
            };
        }
        DateSelectorPeriodType::Month => &i18n.months_short,
        DateSelectorPeriodType::Quarter => &i18n.quarters,
        DateSelectorPeriodType::HalfYear => &i18n.half_years,
        DateSelectorPeriodType::Year => &[],
    };
    let write = |bound: DateSelectorBound| match names.get(bound.value) {
        Some(name) => format!("{name} {}", bound.year),
        None => bound.year.to_string(),
    };
    if let (Some(start), Some(end)) = (value.range_start, value.range_end) {
        return format!("{} - {}", write(start), write(end));
    }
    let rank = if names.is_empty() { Some(0) } else { value.rank() };
    value.year.zip(rank).map(|(year, value)| write(DateSelectorBound { year, value })).unwrap_or_default()
}

/// Lit ce que l'utilisateur a tapé : une année, un trimestre (`Q4`, `Q1 2026`) ou une date dans l'un des formats.
fn parse_date_value(
    text: &str,
    operator: DateSelectorFilterType,
    formats: &[String],
    today: Date,
) -> Option<DateSelectorValue> {
    let year_of = |text: &str| -> Option<i32> {
        let digits = text.len() == 4 && text.bytes().all(|b| b.is_ascii_digit());
        text.parse().ok().filter(|year| digits && (1900..=2100).contains(year))
    };
    let text = text.trim();
    let empty = DateSelectorValue { operator, ..Default::default() };
    if let Some(year) = year_of(text) {
        return Some(DateSelectorValue { period: DateSelectorPeriodType::Year, year: Some(year), ..empty });
    }
    let quarter = text.strip_prefix(['Q', 'q']).and_then(|rest| {
        let number = rest.chars().next()?.to_digit(10).filter(|n| (1..=4).contains(n))?;
        let year = match &rest[1..] {
            "" => today.year(),
            after if after.starts_with(char::is_whitespace) => year_of(after.trim_start())?,
            _ => return None,
        };
        Some((year, number as usize - 1))
    });
    if let Some((year, quarter)) = quarter {
        let period = DateSelectorPeriodType::Quarter;
        return Some(DateSelectorValue { period, year: Some(year), quarter: Some(quarter), ..empty });
    }
    let date = formats.iter().find_map(|format| Date::parse(text, format))?;
    Some(DateSelectorValue { start_date: Some(date), ..empty })
}

// ------------------------------------------------------------------ état

/// Réglages de [`use_date_selector`]. Ce sont les props du même nom de [`DateSelector`].
#[derive(Clone)]
pub struct DateSelectorOptions {
    pub value: MaybeProp<DateSelectorValue>,
    pub on_change: Option<Callback<DateSelectorValue>>,
    pub allow_range: bool,
    pub period_types: Option<Vec<DateSelectorPeriodType>>,
    pub default_period_type: DateSelectorPeriodType,
    pub default_filter_type: DateSelectorFilterType,
    pub preset_mode: MaybeProp<DateSelectorFilterType>,
}

impl Default for DateSelectorOptions {
    fn default() -> Self {
        Self {
            value: MaybeProp::default(),
            on_change: None,
            allow_range: true,
            period_types: None,
            default_period_type: DateSelectorPeriodType::default(),
            default_filter_type: DateSelectorFilterType::default(),
            preset_mode: MaybeProp::default(),
        }
    }
}

/// État d'un sélecteur de dates, pour construire sa propre interface.
#[derive(Clone, Copy)]
pub struct DateSelectorState {
    choice: RwSignal<DateSelectorValue>,
    value: Memo<DateSelectorValue>,
    preset_mode: MaybeProp<DateSelectorFilterType>,
    allow_range: bool,
    today: Signal<Date>,
    /// `None` tant que l'utilisateur n'a pas changé de mois : celui du jour est alors affiché.
    month: RwSignal<Option<Date>>,
    hovered: RwSignal<Option<Date>>,
}

/// Gère le choix d'une date, d'un mois, d'un trimestre, d'un semestre, d'une année, ou d'un intervalle.
pub fn use_date_selector(options: DateSelectorOptions) -> DateSelectorState {
    let DateSelectorOptions { value, preset_mode, on_change, allow_range, .. } = options;
    let period = match &options.period_types {
        Some(types) if !types.is_empty() && !types.contains(&options.default_period_type) => types[0],
        _ => options.default_period_type,
    };
    let initial = value.get_untracked().unwrap_or(DateSelectorValue {
        period,
        operator: options.default_filter_type,
        ..Default::default()
    });
    let choice = RwSignal::new(initial);
    let state = DateSelectorState {
        choice,
        value: Memo::new(move |_| {
            let choice = choice.get();
            DateSelectorValue { operator: preset_mode.get().unwrap_or(choice.operator), ..choice }
        }),
        preset_mode,
        allow_range,
        today: use_today(),
        month: RwSignal::new(initial.start_date),
        hovered: RwSignal::new(None),
    };
    Effect::new(move || {
        if let Some(value) = value.get()
            && value != choice.get_untracked()
        {
            choice.set(value);
        }
    });
    Effect::new(move || {
        let value = state.value.get();
        if let Some(on_change) = on_change {
            on_change.run(value);
        }
    });
    state
}

impl DateSelectorState {
    pub fn value(self) -> DateSelectorValue {
        self.value.get()
    }

    /// Remplace le choix.
    pub fn set(self, value: DateSelectorValue) {
        self.choice.set(value);
    }

    /// Change de grandeur et oublie les dates.
    pub fn set_period(self, period: DateSelectorPeriodType) {
        self.choice.update(|value| *value = DateSelectorValue { period, ..value.cleared() });
    }

    /// Change de sens et oublie les dates. Sans effet si `preset_mode` impose le sens.
    pub fn set_filter(self, operator: DateSelectorFilterType) {
        if self.preset_mode.get_untracked().is_none() {
            self.choice.update(|value| *value = DateSelectorValue { operator, ..value.cleared() });
        }
    }

    pub fn clear(self) {
        self.choice.update(|value| *value = value.cleared());
    }

    /// Vrai si deux choix forment un intervalle.
    pub fn is_range(self) -> bool {
        self.allow_range && self.value.with(|value| value.operator == DateSelectorFilterType::Between)
    }

    /// Choisit un jour. Dans un intervalle, le premier clic pose le début et le second la fin.
    pub fn pick_day(self, day: Date) {
        let range = untrack(|| self.is_range());
        self.choice.update(|value| value.pick_day(day, range));
    }

    /// Choisit un mois, un trimestre, un semestre ou une année. `rank` part de 0 ; il vaut 0 pour une année.
    pub fn pick(self, year: i32, rank: usize) {
        let range = untrack(|| self.is_range());
        self.choice.update(|value| value.pick(DateSelectorBound { year, value: rank }, range));
    }

    /// Mois affiché par le calendrier.
    pub fn month(self) -> Date {
        self.month.get().unwrap_or_else(|| self.today.get())
    }

    pub fn set_month(self, month: Date) {
        self.month.set(Some(month));
    }
}

// ------------------------------------------------------------------ composant

const PICKED: &str = "bg-accent dark:bg-accent/60";
const CLEAR: &str = "style-vega:rounded-xs style-nova:rounded-xs style-maia:rounded-full style-lyra:rounded-none style-mira:rounded-xs style-luma:rounded-full style-rhea:rounded-full style-sera:rounded-none absolute end-2.5 top-1/2 size-4 -translate-y-1/2 cursor-pointer opacity-70 transition-opacity hover:opacity-100 ring-offset-background focus:ring-ring focus:ring-2 focus:ring-offset-2 focus:outline-none";

/// Choix d'un jour, d'un mois, d'un trimestre, d'un semestre ou d'une année, avec un sens : le, avant, après, entre.
///
/// `on_change` est appelé une première fois à l'affichage, puis à chaque choix.
#[component]
pub fn DateSelector(
    /// Choix imposé. Sans cette prop, le composant gère son état lui-même.
    #[prop(into, optional)]
    value: MaybeProp<DateSelectorValue>,
    #[prop(into, optional)] on_change: Option<Callback<DateSelectorValue>>,
    /// Propose de choisir un intervalle.
    #[prop(default = true)]
    allow_range: bool,
    /// Grandeurs proposées. Toutes par défaut.
    #[prop(optional)]
    period_types: Option<Vec<DateSelectorPeriodType>>,
    #[prop(optional)] default_period_type: DateSelectorPeriodType,
    #[prop(optional)] default_filter_type: DateSelectorFilterType,
    /// Impose le sens du choix et désactive ses onglets.
    #[prop(into, optional)]
    preset_mode: MaybeProp<DateSelectorFilterType>,
    /// Affiche le champ qui résume le choix.
    #[prop(default = true)]
    show_input: bool,
    /// Affiche deux mois côte à côte. Un seul sur mobile.
    #[prop(into, default = true.into())]
    show_two_months: Signal<bool>,
    #[prop(into, optional)] label: MaybeProp<String>,
    /// Première année des listes. Par défaut 2015.
    #[prop(optional)]
    min_year: Option<i32>,
    /// Dernière année des listes. Par défaut 2026.
    #[prop(optional)]
    max_year: Option<i32>,
    /// Nombre d'années des listes, réparties autour de `base_year`. Ignoré si `min_year` ou `max_year` est donné.
    #[prop(optional)]
    year_range: Option<usize>,
    /// Année au centre des listes. Par défaut, celle du jour.
    #[prop(optional)]
    base_year: Option<i32>,
    #[prop(into, default = (&DEFAULT_DATE_SELECTOR_I18N).into())] i18n: Signal<&'static DateSelectorI18n>,
    /// Rend le champ modifiable. Ce texte y apparaît quand il est vide et qu'il a le focus.
    #[prop(into, optional)]
    input_hint: MaybeProp<String>,
    /// Format d'affichage d'un jour.
    #[prop(into, default = "MM/dd/yyyy".into())]
    day_date_format: Signal<String>,
    /// Formats acceptés à la saisie, en plus de `day_date_format`. Par défaut, les plus courants.
    #[prop(optional)]
    day_date_formats: Vec<&'static str>,
    /// Premier jour de la semaine, 0 pour dimanche.
    #[prop(into, optional)]
    week_starts_on: MaybeProp<u32>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let state = use_date_selector(DateSelectorOptions {
        value,
        on_change,
        allow_range,
        period_types: period_types.clone(),
        default_period_type,
        default_filter_type,
        preset_mode,
    });
    let period = Memo::new(move |_| state.value().period);
    let years = Memo::new(move |_| -> Vec<i32> {
        if min_year.or(max_year).is_none() && (year_range.is_some() || base_year.is_some()) {
            let count = year_range.unwrap_or(10) as i32;
            let first = base_year.unwrap_or_else(|| state.today.get().year()) - count / 2;
            return (first..first + count).collect();
        }
        (min_year.unwrap_or(2015)..=max_year.unwrap_or(2026)).collect()
    });
    let picker = move || match period.get() {
        DateSelectorPeriodType::Day => view! {
            <div class="w-full pb-1">{day_picker(state, i18n, show_two_months, week_starts_on)}</div>
        }
        .into_any(),
        period => {
            let list = match period {
                DateSelectorPeriodType::Month => {
                    period_grid(state, years, 3, move || i18n.get().months_short.to_vec()).into_any()
                }
                DateSelectorPeriodType::Quarter => {
                    period_grid(state, years, 4, move || i18n.get().quarters.to_vec()).into_any()
                }
                DateSelectorPeriodType::HalfYear => {
                    period_grid(state, years, 2, move || i18n.get().half_years.to_vec()).into_any()
                }
                _ => year_list(state, years).into_any(),
            };
            view! {
                <div class="-mr-3 w-full">
                    <ScrollArea class="h-[200px] w-full pe-3">{list}</ScrollArea>
                </div>
            }
            .into_any()
        }
    };
    view! {
        <div class=move || cn!("w-full space-y-4 sm:w-[470px]", class.get().unwrap_or_default())>
            <div class="flex flex-wrap items-center gap-3">
                {move || {
                    label
                        .get()
                        .filter(|label| !label.is_empty())
                        .map(|label| {
                            view! {
                                <h3 class="text-sm font-medium" data-slot="data-selector-label">
                                    {label}
                                </h3>
                            }
                        })
                }}
                {filter_toggle(state, i18n)}
            </div>
            {show_input.then(|| field(state, i18n, input_hint, day_date_format, day_date_formats))}
            {period_tabs(state, i18n, period, period_types)}
            {picker}
        </div>
    }
}

fn filter_toggle(state: DateSelectorState, i18n: Signal<&'static DateSelectorI18n>) -> impl IntoView {
    let locked = move || state.preset_mode.get().is_some();
    let tab = move |filter: DateSelectorFilterType| {
        view! {
            <TabsTrigger
                value=filter.as_str()
                attr:aria-label=move || filter.label(i18n.get())
                class="py-1 font-normal"
            >
                {move || filter.label(i18n.get())}
            </TabsTrigger>
        }
    };
    let choose = move |chosen: String| {
        if let Some(filter) = DateSelectorFilterType::ALL.into_iter().find(|filter| filter.as_str() == chosen) {
            state.set_filter(filter);
        }
    };
    let filters = DateSelectorFilterType::ALL
        .into_iter()
        .filter(move |filter| state.allow_range || *filter != DateSelectorFilterType::Between);
    view! {
        <Tabs value=Signal::derive(move || state.value().operator.as_str().to_string()) on_value_change=choose>
            <TabsList class=Signal::derive(move || {
                cn!("bg-muted/80", if locked() { "pointer-events-none opacity-50" } else { "" })
            })>{filters.map(tab).collect_view()}</TabsList>
        </Tabs>
    }
}

fn field(
    state: DateSelectorState,
    i18n: Signal<&'static DateSelectorI18n>,
    hint: MaybeProp<String>,
    format: Signal<String>,
    formats: Vec<&'static str>,
) -> impl IntoView {
    const USUAL: &[&str] = &["dd/MM/yyyy", "yyyy-MM-dd", "MM-dd-yyyy", "dd-MM-yyyy"];
    let formats = if formats.is_empty() { USUAL.to_vec() } else { formats };
    let editable = move || hint.with(|hint| hint.as_ref().is_some_and(|hint| !hint.is_empty()));
    let display = Memo::new(move |_| format_date_value(&state.value(), i18n.get(), &format.read()));
    // Ce que l'utilisateur tape reste tel quel jusqu'à ce qu'il quitte le champ.
    let typed = RwSignal::new(None::<String>);
    let shown = Memo::new(move |_| typed.get().filter(|_| editable()).unwrap_or_else(|| display.get()));
    let type_in = move |ev| {
        let text = event_target_value(&ev);
        let first = format.get_untracked();
        // Le format d'affichage est essayé en premier, sauf si l'appelant lui a donné une autre place.
        let mut accepted: Vec<String> = formats.iter().map(|format| format.to_string()).collect();
        if !accepted.contains(&first) {
            accepted.insert(0, first);
        }
        let operator = state.value.get_untracked().operator;
        if let Some(value) = parse_date_value(&text, operator, &accepted, state.today.get_untracked()) {
            state.set(value);
        }
        typed.set(Some(text));
    };
    view! {
        <div class="relative">
            <Input
                r#type="text"
                prop:value=move || shown.get()
                attr:value=move || shown.get()
                attr:readonly=move || (!editable()).then_some("")
                attr:placeholder=move || {
                    typed.read().as_ref().and_then(|_| hint.get()).filter(|hint| !hint.is_empty()).unwrap_or_else(|| {
                        i18n.get().placeholder.to_string()
                    })
                }
                on:focus=move |_| typed.set(Some(display.get_untracked()))
                on:blur=move |_| typed.set(None)
                on:input=type_in
            />
            {move || {
                (!shown.read().is_empty())
                    .then(|| {
                        view! {
                            <button type="button" on:click=move |_| state.clear() class=CLEAR>
                                <Icon icon=lucide::XICON class="size-4" />
                            </button>
                        }
                    })
            }}
        </div>
    }
}

fn period_tabs(
    state: DateSelectorState,
    i18n: Signal<&'static DateSelectorI18n>,
    period: Memo<DateSelectorPeriodType>,
    offered: Option<Vec<DateSelectorPeriodType>>,
) -> impl IntoView {
    let tab = move |period: DateSelectorPeriodType| {
        view! {
            <TabsTrigger
                value=period.as_str()
                attr:aria-label=move || period.label(i18n.get())
                class="px-1 py-1 font-normal sm:px-2.5"
            >
                {move || period.label(i18n.get())}
            </TabsTrigger>
        }
    };
    let choose = move |chosen: String| {
        if let Some(period) = DateSelectorPeriodType::ALL.into_iter().find(|period| period.as_str() == chosen) {
            state.set_period(period);
        }
    };
    let periods = DateSelectorPeriodType::ALL
        .into_iter()
        .filter(move |period| offered.as_ref().is_none_or(|offered| offered.contains(period)));
    let step = move |months: i32, icon| {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                class="size-8.5"
                on:click=move |_| state.set_month(untrack(|| state.month()).add_months(months))
            >
                <Icon icon=icon class="size-4" />
            </Button>
        }
    };
    // Écart avec le mois du jour : le bouton de retour n'apparaît que si un autre mois est affiché.
    let away = Memo::new(move |_| state.month().months_since(state.today.get()).signum());
    let back = move || {
        let icon = match away.get() {
            0 => return None,
            1 => lucide::CORNER_UP_LEFT_ICON,
            _ => lucide::CORNER_UP_RIGHT_ICON,
        };
        Some(view! {
            <Button
                variant=ButtonVariant::Ghost
                class="size-8.5"
                attr:title=move || i18n.get().today
                on:click=move |_| state.set_month(state.today.get_untracked())
            >
                <Icon icon=icon />
            </Button>
        })
    };
    view! {
        <div class="flex flex-wrap items-center justify-between gap-3">
            <Tabs value=Signal::derive(move || period.get().as_str().to_string()) on_value_change=choose>
                <TabsList>{periods.map(tab).collect_view()}</TabsList>
            </Tabs>
            {move || {
                (period.get() == DateSelectorPeriodType::Day)
                    .then(|| {
                        view! {
                            <div class="flex items-center">
                                {back} {step(-1, lucide::CHEVRON_LEFT_ICON)} {step(1, lucide::CHEVRON_RIGHT_ICON)}
                            </div>
                        }
                    })
            }}
        </div>
    }
}

fn day_picker(
    state: DateSelectorState,
    i18n: Signal<&'static DateSelectorI18n>,
    show_two_months: Signal<bool>,
    week_starts_on: MaybeProp<u32>,
) -> impl IntoView {
    let classes = CalendarClasses {
        months: Some("flex flex-wrap items-start justify-between gap-5 w-full"),
        month: Some("flex flex-col items-center min-w-0 flex-1"),
        nav: Some("hidden"),
        ..Default::default()
    };
    let is_mobile = use_is_mobile();
    let is_range = Memo::new(move |_| state.is_range());
    let start = move || state.value().start_date;
    // Tant que la fin n'est pas choisie, l'intervalle suit le jour survolé.
    let range = Signal::derive(move || {
        let value = state.value();
        value
            .start_date
            .map(|start| DateRange::new(start, value.end_date.or_else(|| state.hovered.get()).unwrap_or(start)))
    });
    let pick = move |day: Date| {
        let value = state.value.get_untracked();
        let same_again = value.start_date == Some(day) && value.end_date.is_none();
        if !same_again {
            state.pick_day(day);
        }
    };
    // Survoler un jour hors d'un intervalle ne change rien à l'affichage.
    let hover = move |day: Option<Date>| {
        if is_range.get_untracked() {
            state.hovered.set(day);
        }
    };
    view! {
        <div class="flex w-full items-center justify-between">
            <Calendar
                selected=CalendarSelection::day_or_range(is_range, Signal::derive(start), range)
                month=Signal::derive(move || state.month())
                number_of_months=Signal::derive(move || {
                    if show_two_months.get() && !is_mobile.get() { 2 } else { 1 }
                })
                week_starts_on=week_starts_on
                format_weekday=move |date: Date| i18n.get().weekdays_short[date.weekday() as usize].to_string()
                format_caption=move |date: Date| {
                    format!("{} {}", i18n.get().months[date.month() as usize - 1], date.year())
                }
                on_day_click=pick
                on_day_mouse_enter=move |day| hover(Some(day))
                on_day_mouse_leave=move |_| hover(None)
                class="w-full shrink-0 p-0"
                classes=classes
            />
        </div>
    }
}

/// Bouton d'une période : plein s'il est choisi, teinté s'il est entre les deux bornes.
fn period_button(
    state: DateSelectorState,
    bound: DateSelectorBound,
    is_selected: impl Fn(&DateSelectorValue) -> bool + Send + Sync + 'static,
    text: String,
) -> impl IntoView {
    let look = Memo::new(move |_| {
        state.value.with(|value| {
            let is_bound = value.range_start == Some(bound) || value.range_end == Some(bound);
            let is_inside =
                value.range_start.zip(value.range_end).is_some_and(|(start, end)| (start..=end).contains(&bound));
            (is_bound || is_selected(value), is_inside)
        })
    });
    let variant = Signal::derive(move || if look.get().0 { ButtonVariant::Default } else { ButtonVariant::Outline });
    let class = Signal::derive(move || if look.get() == (false, true) { PICKED } else { "" }.to_string());
    view! {
        <Button size=ButtonSize::Sm variant=variant class=class on:click=move |_| state.pick(bound.year, bound.value)>
            {text}
        </Button>
    }
}

fn period_grid(
    state: DateSelectorState,
    years: Memo<Vec<i32>>,
    columns: usize,
    names: impl Fn() -> Vec<&'static str> + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let row = move |year: i32| {
        let buttons = move || {
            names()
                .into_iter()
                .enumerate()
                .map(|(value, name)| {
                    let is_selected =
                        move |chosen: &DateSelectorValue| chosen.year == Some(year) && chosen.rank() == Some(value);
                    period_button(state, DateSelectorBound { year, value }, is_selected, name.to_string())
                })
                .collect_view()
        };
        view! {
            <div>
                <div class="text-muted-foreground mb-3 text-sm font-medium">{year}</div>
                <div class="grid gap-2" style=format!("grid-template-columns:repeat({columns}, minmax(0, 1fr))")>
                    {buttons}
                </div>
            </div>
        }
    };
    view! { <div class="w-full space-y-6">{move || years.get().into_iter().map(row).collect_view()}</div> }
}

fn year_list(state: DateSelectorState, years: Memo<Vec<i32>>) -> impl IntoView {
    let button = move |year: i32| {
        let is_selected = move |value: &DateSelectorValue| {
            value.year == Some(year) && value.range_start.is_none() && value.range_end.is_none()
        };
        period_button(state, DateSelectorBound { year, value: 0 }, is_selected, year.to_string())
    };
    view! { <div class="grid grid-cols-2 gap-2">{move || years.get().into_iter().map(button).collect_view()}</div> }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Date = Date::new(2026, 12, 17).unwrap();
    const US: &str = "MM/dd/yyyy";

    fn read(text: &str) -> Option<DateSelectorValue> {
        let formats: Vec<String> =
            [US, "dd/MM/yyyy", "yyyy-MM-dd", "MM-dd-yyyy", "dd-MM-yyyy"].map(String::from).into();
        parse_date_value(text, DateSelectorFilterType::Is, &formats, TODAY)
    }

    fn written(value: &DateSelectorValue) -> String {
        format_date_value(value, &DEFAULT_DATE_SELECTOR_I18N, US)
    }

    #[test]
    fn saisie() {
        for (text, expected) in [
            ("2025", "2025"),
            (" Q4 ", "Q4 2026"),
            ("q1  2025", "Q1 2025"),
            ("05/10/2025", "05/10/2025"),
            // 25 n'est pas un mois : le format jour/mois prend le relais.
            ("25/10/2025", "10/25/2025"),
            ("2025-1-2", "01/02/2025"),
            // Une date en cours de frappe est déjà lue, avec l'année tapée jusque-là.
            ("05/10/2", "05/10/0002"),
        ] {
            assert_eq!(read(text).map(|value| written(&value)).as_deref(), Some(expected), "{text}");
        }
        for text in ["", "20", "Q5", "Q12025", "Q1 25", "1800", "31/31/2025", "05/10/", "05/10/0", "demain"] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn intervalles() {
        let mut value = DateSelectorValue { period: DateSelectorPeriodType::Quarter, ..Default::default() };
        value.pick(DateSelectorBound { year: 2026, value: 1 }, true);
        assert_eq!(written(&value), "Q2 2026");
        value.pick(DateSelectorBound { year: 2025, value: 3 }, true);
        assert_eq!(written(&value), "Q4 2025 - Q2 2026");
        value.pick(DateSelectorBound { year: 2024, value: 0 }, true);
        assert_eq!(written(&value), "Q1 2024");
        value.pick(DateSelectorBound { year: 2023, value: 2 }, false);
        assert_eq!((written(&value).as_str(), value.range_start), ("Q3 2023", None));

        let mut value = DateSelectorValue::default();
        value.pick_day(TODAY, true);
        value.pick_day(TODAY.add_days(-2), true);
        assert_eq!(written(&value), "12/15/2026 - 12/17/2026");
        assert_eq!(written(&value.cleared()), "");
    }
}
