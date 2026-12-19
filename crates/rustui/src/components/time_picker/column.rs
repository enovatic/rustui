//! Colonnes : une liste par unité.

use super::labels::on_twelve;
use super::time::{TimeFilter, normalize_typed};
use super::{
    Ctx, Goal, TimePickerGranularity, TimePickerHourCycle, TimePickerPeriod, TimePickerPeriodPosition, TimePickerTime,
    TimePickerUnit, ctx,
};
use crate::behavior::{ElementSlot, auto_id, flag};
use crate::cn;
use crate::forward::forward_attrs;
use crate::overlay::dom::{Slot, current_of, microtask, observe_size, query_all};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, KeyboardEvent};

const LIST_SELECTOR: &str = "[data-slot=\"time-picker-column-list\"]:not([aria-disabled=\"true\"])";

/// Hauteur des lignes et marge de la liste suivent le Select de shadcn dans chaque style : une liste fait exactement N lignes.
const COLUMN_CLASS: &str = "group/time-picker-column flex min-w-16 flex-1 flex-col style-vega:[--time-picker-option-height:calc(var(--spacing)*8)] style-nova:[--time-picker-option-height:calc(var(--spacing)*7)] style-maia:[--time-picker-option-height:calc(var(--spacing)*9)] style-lyra:[--time-picker-option-height:calc(var(--spacing)*8)] style-mira:[--time-picker-option-height:calc(var(--spacing)*7)] style-luma:[--time-picker-option-height:calc(var(--spacing)*9)] style-rhea:[--time-picker-option-height:calc(var(--spacing)*8)] style-sera:[--time-picker-option-height:calc(var(--spacing)*9)] style-vega:[--time-picker-list-padding:calc(var(--spacing)*1)] style-nova:[--time-picker-list-padding:calc(var(--spacing)*1)] style-maia:[--time-picker-list-padding:calc(var(--spacing)*1)] style-lyra:[--time-picker-list-padding:calc(var(--spacing)*1)] style-mira:[--time-picker-list-padding:calc(var(--spacing)*1)] style-luma:[--time-picker-list-padding:calc(var(--spacing)*1.5)] style-rhea:[--time-picker-list-padding:calc(var(--spacing)*1)] style-sera:[--time-picker-list-padding:calc(var(--spacing)*1.5)]";

/// L'en-tête prend du contraste tant que sa liste a le focus au clavier : il dit quelle colonne les flèches parcourent.
const LABEL_CLASS: &str = "text-muted-foreground text-center text-xs whitespace-nowrap transition-colors select-none group-has-focus-visible/time-picker-column:text-foreground style-vega:px-2 style-vega:pt-2.5 style-vega:pb-1.5 style-nova:px-1.5 style-nova:pt-2 style-nova:pb-1 style-maia:px-3 style-maia:pt-3 style-maia:pb-2.5 style-lyra:px-2 style-lyra:pt-2.5 style-lyra:pb-2 style-mira:px-2 style-mira:pt-2 style-mira:pb-1.5 style-luma:px-3 style-luma:pt-3 style-luma:pb-2.5 style-rhea:px-2 style-rhea:pt-2 style-rhea:pb-1 style-sera:px-3 style-sera:pt-2.5 style-sera:pb-2 style-sera:uppercase style-sera:tracking-wider style-sera:font-semibold";

/// Cinq lignes, sauf si un parent règle `--time-picker-rows` ; un nombre impair garde le choix au milieu.
const LIST_CLASS: &str = "group/time-picker-list relative flex h-[calc(var(--time-picker-option-height)*var(--time-picker-rows,5)+var(--spacing)*(var(--time-picker-rows,5)-1)+var(--time-picker-list-padding)*2)] flex-col gap-1 overflow-y-auto overscroll-contain px-2 py-(--time-picker-list-padding) outline-none [scrollbar-width:none] data-empty:focus-visible:outline-solid data-empty:focus-visible:outline-2 data-empty:focus-visible:-outline-offset-2 data-empty:focus-visible:outline-ring data-fade:[mask-image:linear-gradient(to_bottom,transparent,#000_var(--time-picker-fade-start,0px),#000_calc(100%-var(--time-picker-fade-end,0px)),transparent)] data-overflow-start:[--time-picker-fade-start:var(--time-picker-fade-size,var(--time-picker-option-height))] data-overflow-end:[--time-picker-fade-end:var(--time-picker-fade-size,var(--time-picker-option-height))] [&::-webkit-scrollbar]:hidden";

/// Arrondi et texte du Select, anneau de focus du Button, dans chaque style.
const OPTION_CLASS: &str = "flex h-(--time-picker-option-height) shrink-0 cursor-default items-center justify-center tabular-nums transition-[color,background-color,box-shadow] duration-100 select-none not-aria-selected:hover:bg-accent not-aria-selected:hover:text-accent-foreground aria-selected:bg-primary aria-selected:font-medium aria-selected:text-primary-foreground aria-disabled:pointer-events-none aria-disabled:opacity-50 forced-colors:aria-selected:bg-[Highlight] forced-colors:aria-selected:text-[HighlightText] forced-colors:group-focus-visible/time-picker-list:data-highlighted:outline-solid forced-colors:group-focus-visible/time-picker-list:data-highlighted:outline-2 style-vega:group-focus-visible/time-picker-list:data-highlighted:ring-3 style-nova:group-focus-visible/time-picker-list:data-highlighted:ring-3 style-maia:group-focus-visible/time-picker-list:data-highlighted:ring-[3px] style-lyra:group-focus-visible/time-picker-list:data-highlighted:ring-1 style-mira:group-focus-visible/time-picker-list:data-highlighted:ring-2 style-luma:group-focus-visible/time-picker-list:data-highlighted:ring-3 style-rhea:group-focus-visible/time-picker-list:data-highlighted:ring-3 style-sera:group-focus-visible/time-picker-list:data-highlighted:ring-2 style-vega:ring-ring/50 style-nova:ring-ring/50 style-maia:ring-ring/50 style-lyra:ring-ring/50 style-mira:ring-ring/30 style-luma:ring-ring/30 style-rhea:ring-ring/30 style-sera:ring-ring/30 style-vega:rounded-sm style-nova:rounded-md style-maia:rounded-xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-2xl style-rhea:rounded-xl style-sera:rounded-none style-vega:text-sm style-nova:text-sm style-maia:text-sm style-lyra:text-xs style-mira:text-xs/relaxed style-luma:text-sm style-luma:font-medium style-rhea:text-sm style-sera:text-sm";

/// Colonnes utilisables, dans l'ordre de la page.
pub(super) fn lists(columns: &Element) -> Vec<HtmlElement> {
    query_all(columns, LIST_SELECTOR)
}

/// Rangée de colonnes : par défaut, une par unité utile. Toujours de gauche à droite, car une heure se lit dans cet ordre
/// même dans un texte écrit de droite à gauche.
#[component]
pub fn TimePickerColumns(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let shown = move || match ctx.display.get() {
        Some(time) => ctx.format(time),
        None => ctx.labels().placeholder.to_string(),
    };
    let period = move |place: TimePickerPeriodPosition| {
        let here =
            Memo::new(move |_| ctx.hour_cycle.get() == TimePickerHourCycle::H12 && ctx.period_position.get() == place);
        move || here.get().then(|| view! { <TimePickerColumn r#type=TimePickerColumnType::Period /> })
    };
    view! {
        <div
            {..ctx.columns.capture()}
            dir="ltr"
            data-slot="time-picker-columns"
            class=move || cn!("flex divide-x", class.get().unwrap_or_default())
        >
            <span id=move || ctx.id_of("current") hidden>
                {shown}
            </span>
            {match children {
                Some(children) => children(),
                None => {
                    view! {
                        {period(TimePickerPeriodPosition::Start)}
                        <TimePickerColumn r#type=TimePickerColumnType::Hour />
                        <TimePickerColumn r#type=TimePickerColumnType::Minute />
                        <TimePickerColumn r#type=TimePickerColumnType::Second />
                        {period(TimePickerPeriodPosition::End)}
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimePickerColumnType {
    Hour,
    Minute,
    Second,
    Period,
}

impl TimePickerColumnType {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Second => "second",
            Self::Period => "period",
        }
    }

    const fn of(self, time: TimePickerTime) -> Cell {
        match self {
            Self::Hour => Cell::Number(time.hour),
            Self::Minute => Cell::Number(time.minute),
            Self::Second => Cell::Number(time.second),
            Self::Period => Cell::Period(time.period()),
        }
    }

    const fn unit(self) -> TimePickerUnit {
        match self {
            Self::Minute => TimePickerUnit::Minute,
            Self::Second => TimePickerUnit::Second,
            _ => TimePickerUnit::Hour,
        }
    }
}

/// Valeur d'une ligne.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Cell {
    Number(u32),
    Period(TimePickerPeriod),
}

impl Cell {
    const fn number(self) -> Option<u32> {
        match self {
            Self::Number(value) => Some(value),
            Self::Period(_) => None,
        }
    }

    fn id(self, base: &str) -> String {
        match self {
            Self::Number(value) => format!("{base}-{value}"),
            Self::Period(TimePickerPeriod::Am) => format!("{base}-am"),
            Self::Period(TimePickerPeriod::Pm) => format!("{base}-pm"),
        }
    }
}

#[derive(Clone, PartialEq)]
struct Row {
    cell: Cell,
    label: String,
    /// Nombre à taper pour l'atteindre : celui qui est affiché, pas l'heure sur 24.
    typed: Option<u32>,
    disabled: bool,
}

#[derive(Clone, PartialEq, Default)]
struct Rows {
    rows: Vec<Row>,
    /// Valeur de la colonne, même si aucune ligne ne la porte.
    current: Option<Cell>,
    selected: Option<usize>,
    /// Ligne où se tient le clavier.
    highlighted: Option<usize>,
}

impl Rows {
    fn enabled(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.rows.iter().enumerate().filter(|(_, row)| !row.disabled).map(|(index, _)| index)
    }

    fn position(&self, test: impl Fn(&Row) -> bool) -> Option<usize> {
        self.rows.iter().position(test)
    }

    fn cell(&self, index: Option<usize>) -> Option<Cell> {
        index.map(|index| self.rows[index].cell)
    }

    /// La sélection ; pour une valeur hors des pas, la ligne possible qui la précède ; sinon la première heure possible.
    fn highlight(&self, first: Option<Cell>) -> Option<usize> {
        if self.selected.is_some() {
            return self.selected;
        }
        let first_row = || self.enabled().next();
        if let Some(current) = self.current.and_then(Cell::number) {
            let below = |index: &usize| self.rows[*index].cell.number().is_some_and(|value| value < current);
            return self.enabled().rfind(below).or_else(first_row);
        }
        self.enabled().find(|index| Some(self.rows[*index].cell) == first).or_else(first_row)
    }

    /// D'où partent les flèches : la ligne choisie, entre deux lignes pour une valeur hors des pas, et juste avant la ligne
    /// en vue si la valeur est vide.
    fn start(&self, down: bool) -> f64 {
        if let Some(selected) = self.selected {
            return selected as f64;
        }
        match self.current.and_then(Cell::number) {
            Some(current) => {
                let above = self.position(|row| row.cell.number().is_some_and(|value| value > current));
                above.unwrap_or(self.rows.len()) as f64 - 0.5
            }
            None => {
                let from_highlight = |index: usize| index as f64 + if down { -0.5 } else { 0.5 };
                self.highlighted.map_or(-0.5, from_highlight)
            }
        }
    }
}

/// Disponibilité de chaque ligne : la partie coûteuse, refaite seulement quand l'heure affichée change.
fn flags(ctx: Ctx, kind: TimePickerColumnType) -> Memo<Vec<bool>> {
    let hour = Memo::new(move |_| ctx.display.get().map(|time| time.hour));
    let minute = Memo::new(move |_| ctx.display.get().map(|time| time.minute));
    Memo::new(move |_| {
        ctx.grid.with(|grid| {
            let each = |values: &[u32], filter: &dyn Fn(u32) -> TimeFilter| {
                values.iter().map(|value| grid.any(filter(*value))).collect()
            };
            match kind {
                TimePickerColumnType::Period => [TimePickerPeriod::Am, TimePickerPeriod::Pm]
                    .map(|period| grid.any(TimeFilter { period: Some(period), ..TimeFilter::default() }))
                    .to_vec(),
                TimePickerColumnType::Hour => {
                    each(&grid.hours, &|hour| TimeFilter { hour: Some(hour), ..TimeFilter::default() })
                }
                TimePickerColumnType::Minute => {
                    let hour = hour.get();
                    each(&grid.minutes, &|minute| TimeFilter { hour, minute: Some(minute), ..TimeFilter::default() })
                }
                TimePickerColumnType::Second => {
                    let (hour, minute) = (hour.get(), minute.get());
                    each(&grid.seconds, &|second| TimeFilter { hour, minute, second: Some(second), period: None })
                }
            }
        })
    })
}

fn rows(ctx: Ctx, kind: TimePickerColumnType) -> Memo<Rows> {
    let flags = flags(ctx, kind);
    Memo::new(move |_| {
        let (display, first) = (ctx.display.get(), ctx.first_enabled.get());
        let labels = ctx.labels();
        let twelve = ctx.hour_cycle.get() == TimePickerHourCycle::H12;
        let half = display.or(first).map_or(TimePickerPeriod::Am, TimePickerTime::period);
        let row = |(value, enabled): (&u32, &bool)| {
            let typed = if twelve && kind == TimePickerColumnType::Hour { on_twelve(*value) } else { *value };
            Row {
                cell: Cell::Number(*value),
                label: (labels.format_segment)(typed, kind.unit()),
                typed: Some(typed),
                disabled: !enabled,
            }
        };
        let rows: Vec<Row> = flags.with(|flags| {
            ctx.grid.with(|grid| match kind {
                TimePickerColumnType::Period => [TimePickerPeriod::Am, TimePickerPeriod::Pm]
                    .into_iter()
                    .zip(flags)
                    .map(|(period, enabled)| Row {
                        cell: Cell::Period(period),
                        label: labels.period_name(period).to_string(),
                        typed: None,
                        disabled: !enabled,
                    })
                    .collect(),
                // Sur 12 heures, la colonne montre la moitié de la journée en cours.
                TimePickerColumnType::Hour => grid
                    .hours
                    .iter()
                    .zip(flags)
                    .filter(|(hour, _)| !twelve || TimePickerTime::new(**hour, 0, 0).period() == half)
                    .map(row)
                    .collect(),
                TimePickerColumnType::Minute => grid.minutes.iter().zip(flags).map(row).collect(),
                TimePickerColumnType::Second => grid.seconds.iter().zip(flags).map(row).collect(),
            })
        });
        let current = display.map(|time| kind.of(time));
        let selected = rows.iter().position(|row| Some(row.cell) == current);
        let mut all = Rows { rows, current, selected, highlighted: None };
        all.highlighted = all.highlight(first.filter(|_| display.is_none()).map(|time| kind.of(time)));
        all
    })
}

/// Marque les bouts de la liste où des lignes restent cachées, pour l'estompage. Écrit directement dans la page : cela
/// change à chaque image du défilement et rien d'autre n'en dépend.
fn sync_overflow(list: &HtmlElement) {
    let top = list.scroll_top();
    let _ = list.toggle_attribute_with_force("data-overflow-start", top > 1);
    let more = top + list.client_height() < list.scroll_height() - 1;
    let _ = list.toggle_attribute_with_force("data-overflow-end", more);
}

/// Place la ligne en vue au milieu. `offsetTop` ignore le zoom d'ouverture du panneau, que `scrollIntoView` subirait.
fn center(list: &HtmlElement, id: Option<&str>) {
    let option = id.and_then(|id| document().get_element_by_id(id)).and_then(|el| el.dyn_into::<HtmlElement>().ok());
    if let Some(option) = option {
        let space = f64::from(list.client_height() - option.offset_height()) / 2.0;
        crate::overlay::dom::set_scroll(list, f64::from(option.offset_top()) - space);
    }
    sync_overflow(list);
}

impl Ctx {
    fn pick(self, kind: TimePickerColumnType, row: &Row) {
        if row.disabled || !untrack(|| self.editable()) {
            return;
        }
        let display = self.display.get_untracked();
        // La visée précédente tient tant que l'heure est celle qu'elle a donnée : 09:15 ramené à 08:30 revient à 09:15.
        let kept = self.goal.get_value().filter(|goal| Some(goal.result) == display).map(|goal| goal.target);
        let base = kept.or(display).unwrap_or_default();
        let only = |value: u32| (Some(value), TimeFilter::default());
        let (target, filter) = match (row.cell, kind) {
            (Cell::Period(period), _) => {
                let hour = base.hour % 12 + if period == TimePickerPeriod::Pm { 12 } else { 0 };
                (TimePickerTime { hour, ..base }, TimeFilter { period: Some(period), ..TimeFilter::default() })
            }
            (Cell::Number(value), TimePickerColumnType::Minute) => {
                let (minute, filter) = only(value);
                (TimePickerTime { minute: value, ..base }, TimeFilter { minute, ..filter })
            }
            (Cell::Number(value), TimePickerColumnType::Second) => {
                let (second, filter) = only(value);
                (TimePickerTime { second: value, ..base }, TimeFilter { second, ..filter })
            }
            (Cell::Number(value), _) => {
                let (hour, filter) = only(value);
                (TimePickerTime { hour: value, ..base }, TimeFilter { hour, ..filter })
            }
        };
        let Some(time) = untrack(|| self.grid.with(|grid| grid.nearest(target, filter))) else { return };
        self.goal.set_value(Some(Goal { target, result: time }));
        self.select(Some(time));
    }
}

/// Touches tapées dans une colonne : deux chiffres en moins d'une seconde forment un nombre.
#[derive(Clone, Default)]
struct Typeahead {
    text: String,
    at: f64,
}

/// Ligne atteinte par un chiffre : 1 puis 4 donne 14 ; par quarts d'heure, 3 atteint 30.
fn typed_row(rows: &Rows, buffer: StoredValue<Typeahead>, key: &str, at: f64) -> Option<usize> {
    let before = buffer.get_value();
    let joined = at - before.at <= 1000.0 && before.text.len() == 1;
    let mut typed = if joined { format!("{}{key}", before.text) } else { key.to_string() };
    let find = |text: &str| {
        let number = text.parse::<u32>().ok();
        rows.position(|row| !row.disabled && row.typed.is_some() && row.typed == number)
    };
    let mut index = find(&typed);
    if index.is_none() && typed.len() == 2 {
        typed = key.to_string();
        index = find(&typed);
    }
    let index = index.or_else(|| {
        rows.position(|row| !row.disabled && row.typed.is_some_and(|value| format!("{value:02}").starts_with(&typed)))
    });
    buffer.set_value(Typeahead { text: typed, at });
    index
}

/// Touche lettre dans la colonne AM/PM ; la même lettre passe à la suivante.
fn period_row(rows: &Rows, key: &str) -> Option<usize> {
    let wanted = match key {
        "a" => Some(Cell::Period(TimePickerPeriod::Am)),
        "p" => Some(Cell::Period(TimePickerPeriod::Pm)),
        _ => None,
    };
    let found: Vec<usize> = rows
        .enabled()
        .filter(|index| {
            let row = &rows.rows[*index];
            Some(row.cell) == wanted || normalize_typed(&row.label).starts_with(key)
        })
        .collect();
    let next = found.iter().position(|index| Some(*index) == rows.highlighted).map_or(0, |at| at + 1);
    found.get(next % found.len().max(1)).copied()
}

fn on_key(ctx: Ctx, kind: TimePickerColumnType, rows: &Rows, buffer: StoredValue<Typeahead>, ev: &KeyboardEvent) {
    if ev.ctrl_key() || ev.meta_key() || ev.is_composing() {
        return;
    }
    let is_open = ctx.open.get_untracked();
    let key = ev.key();
    if ev.alt_key() {
        if key == "ArrowUp" && is_open {
            ev.prevent_default();
            ctx.confirm();
        }
        return;
    }
    let go = |index: Option<usize>| {
        ev.prevent_default();
        if let Some(index) = index {
            ctx.pick(kind, &rows.rows[index]);
        }
    };
    let pick_highlighted = || {
        ev.prevent_default();
        if let Some(index) = rows.highlighted.filter(|_| rows.highlighted != rows.selected) {
            ctx.pick(kind, &rows.rows[index]);
        }
    };
    let start = rows.start(matches!(key.as_str(), "ArrowDown" | "PageDown"));
    let at = |index: &usize| *index as f64;
    let (first, last) = (rows.enabled().next(), rows.enabled().next_back());
    match key.as_str() {
        "ArrowDown" => return go(rows.enabled().find(|index| at(index) > start)),
        "ArrowUp" => return go(rows.enabled().rfind(|index| at(index) < start)),
        "Home" => return go(first),
        "End" => return go(last),
        "PageDown" => return go(rows.enabled().find(|index| at(index) >= start + 5.0).or(last)),
        "PageUp" => return go(rows.enabled().rfind(|index| at(index) <= start - 5.0).or(first)),
        "ArrowLeft" | "ArrowRight" => {
            ev.prevent_default();
            let all = ctx.columns.get().map(|columns| lists(&columns)).unwrap_or_default();
            let list = current_of(ev);
            let here = all.iter().position(|other| Some(other) == list.as_ref());
            let next = if key == "ArrowRight" {
                Some(here.map_or(0, |here| here + 1))
            } else {
                here.and_then(|here| here.checked_sub(1))
            };
            if let Some(list) = next.and_then(|next| all.get(next)) {
                let _ = list.focus();
            }
            return;
        }
        " " => return pick_highlighted(),
        "Enter" => {
            // Le choix en attente d'avant la touche : après Effacer, Entrée retient une valeur vide, pas la ligne en vue.
            let draft = ctx.draft.get_untracked();
            pick_highlighted();
            return ctx.confirm_draft(draft);
        }
        "Escape" => {
            // Posé dans la page, Échap abandonne le choix en attente ; dans le panneau flottant, il le ferme.
            if !is_open && ctx.draft.get_untracked().is_some() {
                ev.prevent_default();
                ev.stop_propagation();
                ctx.draft.set(None);
            }
            return;
        }
        _ => {}
    }
    let key = normalize_typed(&key);
    if key.encode_utf16().count() != 1 {
        return;
    }
    let found = match kind {
        TimePickerColumnType::Period => period_row(rows, &key),
        _ if key.as_bytes()[0].is_ascii_digit() => typed_row(rows, buffer, &key, ev.time_stamp()),
        _ => None,
    };
    if found.is_some() {
        go(found);
    }
}

/// Une unité en liste : le choix suit le clavier, comme une molette native.
///
/// N'affiche rien pour une unité que la précision ou l'affichage sur 24 heures écarte.
#[component]
pub fn TimePickerColumn(
    #[prop(into, optional)] class: MaybeProp<String>,
    r#type: TimePickerColumnType,
    /// Texte de l'en-tête. Par défaut, celui de l'unité.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let ctx = ctx();
    let kind = r#type;
    let shown = Memo::new(move |_| match kind {
        TimePickerColumnType::Hour => true,
        TimePickerColumnType::Minute => ctx.granularity.get() != TimePickerGranularity::Hour,
        TimePickerColumnType::Second => ctx.granularity.get() == TimePickerGranularity::Second,
        TimePickerColumnType::Period => ctx.hour_cycle.get() == TimePickerHourCycle::H12,
    });
    let root = ElementSlot::new();
    forward_attrs(root, move |attrs| {
        let attrs = StoredValue::new_local(attrs);
        (move || {
            shown
                .get()
                .then(|| column(ctx, kind, label, class).add_any_attr(root.capture()).add_any_attr(attrs.get_value()))
        })
        .into_any()
    })
}

fn column(ctx: Ctx, kind: TimePickerColumnType, label: MaybeProp<String>, class: MaybeProp<String>) -> AnyView {
    let base = auto_id(MaybeProp::default());
    let label_id = move || base.get().map(|base| format!("{base}-label"));
    let rows = rows(ctx, kind);
    let buffer = StoredValue::new(Typeahead::default());
    let highlighted = Memo::new(move |_| {
        let cell = rows.with(|rows| rows.cell(rows.highlighted))?;
        Some(cell.id(&base.get()?))
    });
    let list = Slot::new();
    // Remet la ligne en vue au milieu quand elle change, ou quand la liste change de taille : la hauteur des lignes vient du
    // style, qui peut arriver après.
    Effect::new(move |_| {
        let Some(el) = list.get() else { return };
        let id = highlighted.get();
        let again = {
            let el = el.clone();
            move || center(&el, id.as_deref())
        };
        again();
        // D'une moitié de la journée à l'autre, les lignes changent : la nouvelle n'est peut-être pas encore posée.
        microtask(again.clone());
        observe_size(&el, again);
    });
    let name = move || {
        let labels = ctx.labels();
        label.get().unwrap_or_else(|| {
            match kind {
                TimePickerColumnType::Hour => labels.hour,
                TimePickerColumnType::Minute => labels.minute,
                TimePickerColumnType::Second => labels.second,
                TimePickerColumnType::Period => labels.period,
            }
            .to_string()
        })
    };
    let option = move |cell: Cell| {
        let row = Memo::new(move |_| {
            rows.with(|rows| {
                let index = rows.position(|row| row.cell == cell);
                let is = |other: Option<usize>| index.is_some() && index == other;
                index.map(|index| (rows.rows[index].clone(), is(rows.selected), is(rows.highlighted)))
            })
        });
        let has = move |test: fn(&(Row, bool, bool)) -> bool| row.with(|row| row.as_ref().is_some_and(test));
        let on_click = move |_| {
            if let Some((row, ..)) = row.get_untracked() {
                ctx.pick(kind, &row);
            }
        };
        view! {
            <div
                id=move || base.get().map(|base| cell.id(&base))
                role="option"
                aria-selected=move || has(|(_, selected, _)| *selected).to_string()
                aria-disabled=move || has(|(row, ..)| row.disabled).then_some("true")
                data-highlighted=move || flag(has(|(.., highlighted)| *highlighted))
                data-slot="time-picker-option"
                class=OPTION_CLASS
                on:click=on_click
            >
                {move || row.with(|row| row.as_ref().map(|(row, ..)| row.label.clone()))}
            </div>
        }
    };
    view! {
        <div
            data-slot="time-picker-column"
            data-type=kind.as_str()
            class=move || cn!(COLUMN_CLASS, class.get().unwrap_or_default())
        >
            <div
                id=label_id
                data-slot="time-picker-column-label"
                class=LABEL_CLASS
            >
                {name}
            </div>
            <div
                {..list.capture()}
                role="listbox"
                aria-labelledby=label_id
                aria-describedby=move || ctx.id_of("current")
                aria-activedescendant=move || highlighted.get()
                aria-disabled=move || ctx.disabled.get().then_some("true")
                aria-readonly=move || ctx.read_only.get().then_some("true")
                tabindex=move || if ctx.disabled.get() { "-1" } else { "0" }
                data-slot="time-picker-column-list"
                data-empty=move || flag(rows.read().highlighted.is_none())
                data-fade=move || flag(ctx.fade.get())
                class=LIST_CLASS
                on:keydown=move |ev: KeyboardEvent| {
                    if !ctx.disabled.get_untracked() {
                        on_key(ctx, kind, &rows.get_untracked(), buffer, &ev);
                    }
                }
                on:scroll=move |ev| {
                    if let Some(list) = current_of(&ev) {
                        sync_overflow(&list);
                    }
                }
            >
                <For
                    each=move || rows.with(|rows| rows.rows.iter().map(|row| row.cell).collect::<Vec<_>>())
                    key=|cell| *cell
                    children=option
                />
            </div>
        </div>
    }
    .into_any()
}
