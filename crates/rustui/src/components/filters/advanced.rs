//! Le constructeur : des groupes imbriqués sur la même requête que les puces. D'après `filters-advanced.tsx` de
//! ReUI (MIT).

use super::Announcer;
use super::builder::FilterTrigger;
use super::context::{FilterEmptyView, FilterSegment, FiltersHandle, sized_button, use_filters};
use super::dnd::{ROW, RowDrag};
use super::rows::{CELL, CELL_INPUT, Nodes, PanelContext, ROW_GAP, TRACK, add_row};
use super::types::*;
use crate::behavior::ElementSlot;
use crate::components::cascader::is_rtl;
use crate::components::{Button, ButtonVariant, Popover, PopoverContent, PopoverTrigger};
use crate::icons::{Icon, lucide};
use crate::overlay::Align;
use crate::overlay::dom::{Frame, active_element, body, hold, listen, query_all, target_of};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, HtmlElement, KeyboardEvent};
use std::collections::HashMap;

/// Où vit le constructeur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FiltersAdvancedMode {
    /// Dans un panneau ouvert par un bouton.
    #[default]
    Popover,
    /// Dans la page, sans bouton.
    Inline,
}

// ------------------------------------------------------------------ parcours au clavier

/// Les cellules d'une ligne sont rangées en deux bandes : on passe d'une ligne à l'autre sans changer de bande.
const CONTENT: [&str; 4] = ["combinator", "field", "operator", "value"];
const ACTIONS: [&str; 4] = ["drag", "menu", "add", "remove"];

/// La colonne de `band` la plus proche de `from` que `has` connaît ; à distance égale, la précédente.
fn nearest(band: &[&'static str], from: &str, has: impl Fn(&str) -> bool) -> Option<&'static str> {
    let at = band.iter().position(|column| *column == from)?;
    (0..band.len()).find_map(|step| {
        let before = at.checked_sub(step).filter(|_| step > 0).map(|at| band[at]);
        let after = band.get(at + step).copied();
        [before, after].into_iter().flatten().find(|column| has(column))
    })
}

fn column_of(cell: &HtmlElement) -> String {
    cell.get_attribute(CELL).unwrap_or_default()
}

fn row_of(cell: &Element) -> Option<HtmlElement> {
    cell.closest(ROW).ok().flatten()?.dyn_into().ok()
}

/// Cellules d'une ligne, sans celles des lignes qu'elle contient.
fn own_cells(row: &HtmlElement) -> Vec<HtmlElement> {
    let mut cells = query_all(row, &format!("[{CELL}]"));
    cells.retain(|cell| row_of(cell).as_ref() == Some(row));
    cells
}

fn focus(target: Option<&HtmlElement>, ev: &KeyboardEvent) {
    if let Some(target) = target {
        ev.prevent_default();
        _ = target.focus();
    }
}

/// La cellule atteinte depuis `cell` en changeant de ligne.
fn across(body: &HtmlElement, row: &HtmlElement, cell: &HtmlElement, step: isize) -> Option<HtmlElement> {
    let from = column_of(cell);
    let band = if CONTENT.contains(&from.as_str()) { CONTENT } else { ACTIONS };
    // Les lignes dans l'ordre de leurs cellules : les commandes d'un groupe sont dans son pied, sous ses règles.
    let mut rows: Vec<HtmlElement> = Vec::new();
    for other in query_all(body, &format!("[{CELL}]")) {
        if band.contains(&column_of(&other).as_str())
            && let Some(owner) = row_of(&other)
            && !rows.contains(&owner)
        {
            rows.push(owner);
        }
    }
    let at = rows.iter().position(|other| other == row)?;
    let cells = own_cells(rows.get(at.checked_add_signed(step)?)?);
    let found = |column: &str| cells.iter().find(|cell| column_of(cell) == column).cloned();
    nearest(&band, &from, |column| found(column).is_some()).and_then(found).or_else(|| cells.first().cloned())
}

fn on_key(filters: FiltersHandle, body: ElementSlot, frame: Frame, ev: &KeyboardEvent) {
    let cell = target_of(ev).filter(|target| target.has_attribute(CELL));
    let Some(cell) = cell.and_then(|cell| cell.dyn_into::<HtmlElement>().ok()) else { return };
    let (Some(body_el), Some(row)) = (body.get(), row_of(&cell)) else { return };
    let Some(id) = row.get_attribute("data-node-id") else { return };
    let key = ev.key();
    let down = match key.as_str() {
        "ArrowDown" => Some(true),
        "ArrowUp" => Some(false),
        _ => None,
    };
    if let Some(down) = down {
        let step = if down { 1 } else { -1 };
        if !ev.alt_key() {
            return focus(across(&body_el, &row, &cell, step).as_ref(), ev);
        }
        // Alt déplace la ligne, dans son groupe seulement.
        if !filters.is_locked_untracked() && filters.reorderable.get_untracked() {
            ev.prevent_default();
            filters.move_by(&id, step);
        }
        return;
    }
    if cell.has_attribute(CELL_INPUT) {
        return;
    }
    let cells = own_cells(&row);
    let Some(at) = cells.iter().position(|other| *other == cell) else { return };
    let (forward, backward) = if is_rtl(&cell) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
    match key.as_str() {
        key if key == forward => focus(cells.get(at + 1), ev),
        key if key == backward => focus(at.checked_sub(1).and_then(|at| cells.get(at)), ev),
        "Home" | "End" => {
            let rows = query_all(&body_el, ROW);
            let home = key == "Home";
            let edge = if home { rows.first() } else { rows.last() };
            let scope = if ev.ctrl_key() { edge.map(own_cells).unwrap_or_default() } else { cells };
            focus(if home { scope.first() } else { scope.last() }, ev);
        }
        "Backspace" | "Delete" if !filters.is_locked_untracked() => {
            ev.prevent_default();
            let at = query_all(&body_el, ROW).iter().position(|other| *other == row).unwrap_or(0);
            filters.remove(&id);
            // La ligne qui prend la place reçoit le focus : une suite de suppressions ne le perd pas.
            frame.request(move || {
                let rows = body.get().map(|body| query_all(&body, ROW)).unwrap_or_default();
                let next = rows.get(at.min(rows.len().saturating_sub(1)));
                if let Some(cell) = next.and_then(|row| own_cells(row).into_iter().next()) {
                    _ = cell.focus();
                }
            });
        }
        _ => {}
    }
}

// ------------------------------------------------------------------ panneau

/// Rend le focus quand une modification a retiré ce qui le tenait : le menu d'une ligne disparaît avec elle.
fn recover_focus(filters: FiltersHandle, panel: ElementSlot, rows: ElementSlot, add: ElementSlot) {
    // Le panneau, ou un menu ouvert depuis lui, avait le focus en dernier.
    let held = StoredValue::new(false);
    Effect::new(move |_| {
        hold(listen::<FocusEvent>(&document(), "focusin", false, move |ev| {
            let (Some(panel), Some(target)) = (panel.get(), target_of(&ev)) else { return };
            const POPUPS: &str = "[data-slot=\"popover-content\"],[data-slot=\"dropdown-menu-content\"]";
            let popup = target.closest(POPUPS).ok().flatten();
            held.set_value(panel.contains(Some(&target)) || popup.is_some_and(|popup| !popup.contains(Some(&panel))));
        }));
    });
    let frame = Frame::new();
    Effect::new(move |before: Option<()>| {
        filters.query.track();
        filters.announced.track();
        // Une étape qui passe la main s'occupe elle-même du focus.
        if before.is_none() || filters.focus.with_untracked(|focus| focus.auto_open) {
            return;
        }
        frame.request(move || {
            let lost = active_element().is_none_or(|active| active == body());
            if !lost || held.try_get_value() != Some(true) {
                return;
            }
            let rows = rows.get().map(|rows| query_all(&rows, ROW)).unwrap_or_default();
            let opened = |row: &HtmlElement| own_cells(row).iter().any(|cell| cell.has_attribute("data-popup-open"));
            if rows.iter().any(opened) {
                return;
            }
            let Some(focus) = filters.focus.try_get_untracked() else { return };
            let row = rows.iter().find(|row| focus.id.is_some() && row.get_attribute("data-node-id") == focus.id);
            let cells = row.or(rows.first()).map(own_cells).unwrap_or_default();
            let wanted = focus.segment.filter(|_| row.is_some()).map(FilterSegment::as_str);
            let target = cells.iter().find(|cell| Some(column_of(cell).as_str()) == wanted).or(cells.first());
            if let Some(target) = target.cloned().or_else(|| add.get()) {
                _ = target.focus();
            }
        });
    });
}

/// Le constructeur, sans bouton ni cadre : c'est la page qui décide de sa surface. À placer dans
/// [`super::Filters`], qui lui donne la requête.
#[component]
pub fn FiltersAdvancedPanel(
    /// Dans un panneau, il garde une marge ; dans la page, il n'en ajoute pas.
    #[prop(optional)]
    mode: FiltersAdvancedMode,
    /// Remplace l'état vide, avant `render_empty` de `Filters`.
    #[prop(optional_no_strip)]
    render_empty: Option<FilterEmptyView>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    const GUTTER: &str = "px-(--filter-panel-pad)";
    let filters = use_filters();
    let (panel, rows, add) = (ElementSlot::new(), ElementSlot::new(), ElementSlot::new());
    let frame = Frame::new();

    // Seuls les refus de `validate` se montrent, et sur une valeur déjà saisie : une ligne à moitié remplie n'est pas
    // une erreur.
    let issues = Memo::new(move |_| {
        let shown = |issue: &FilterIssue| {
            issue.reason == FilterIssueReason::Custom
                && filters.touched.with(|touched| touched.contains(&issue.node_id))
        };
        let issues = filters.issues().into_iter().filter(shown);
        issues.map(|issue| (issue.node_id.clone(), issue)).collect::<HashMap<_, _>>()
    });
    Effect::new(move |before: Option<(usize, usize)>| {
        let count = issues.with(HashMap::len);
        let seq = filters.announced.with(|(seq, _)| *seq);
        // Une autre phrase vient d'être annoncée : elle passe avant.
        if before.is_some_and(|(known, last)| count > known && seq == last) {
            filters.announce((filters.labels.get_untracked().issue_summary)(count));
        }
        (count, filters.announced.with_untracked(|(seq, _)| *seq))
    });
    recover_focus(filters, panel, rows, add);

    let root = Memo::new(move |_| filters.query.with(|query| query.id.clone()));
    let combinator = Memo::new(move |_| filters.query.with(|query| query.combinator));
    let count = Memo::new(move |_| filters.query.with(|query| query.rules.len()));
    let filled = Memo::new(move |_| count.get() > 0);
    let add_filter = move || add_row(filters, None);
    let add_group = move || {
        if let Some(id) = filters.add_group(None, FilterCombinator::Or) {
            filters.set_focus(&id, Some(FilterSegment::Add), false);
        }
    };
    let context = PanelContext { issues, drag: RowDrag::new(filters, panel) };
    let empty_view = render_empty.or_else(|| filters.renders.with_value(|renders| renders.empty.clone()));
    let empty = move || {
        if let Some(render) = &empty_view {
            return render(FilterEmptyState {
                labels: filters.labels.get(),
                read_only: filters.read_only.get(),
                inline: mode == FiltersAdvancedMode::Inline,
                add_filter: Callback::new(move |()| add_filter()),
                add_group: Callback::new(move |()| add_group()),
            });
        }
        // Verrouillé, le conseil montrerait deux boutons sans effet.
        let hint = move || {
            (!filters.read_only.get()).then(|| {
                view! { <p class="text-muted-foreground text-xs">{move || filters.labels.get().builder_empty_hint}</p> }
            })
        };
        view! {
            <div
                data-slot="filters-advanced-empty"
                class=cn!("flex flex-col items-center justify-center gap-1 py-8 text-center", GUTTER)
            >
                <span
                    aria-hidden="true"
                    class="bg-muted text-muted-foreground mb-1 flex size-9 items-center justify-center rounded-full [&_svg]:size-4"
                >
                    <Icon icon=lucide::LIST_FILTER_ICON />
                </span>
                <p class="text-sm font-medium">{move || filters.labels.get().builder_empty}</p>
                {hint}
            </div>
        }
        .into_any()
    };
    let tree = move || {
        if !filled.get() {
            return empty();
        }
        view! {
            <div
                {..rows.capture()}
                data-slot="filters-advanced-body"
                class=cn!(TRACK, "flex min-w-0 flex-col", ROW_GAP, GUTTER)
                on:keydown=move |ev| on_key(filters, rows, frame, &ev)
            >
                {move || view! { <Nodes group=root.get() combinator=combinator depth=1 /> }}
            </div>
        }
        .into_any()
    };
    let size = Signal::derive(move || filters.size.get().button());
    let plain = move || As::button().attrs(filters.read_only_attrs());
    let clear = move || {
        (filters.rule_count() > 0).then(|| {
            view! {
                <Button
                    variant=ButtonVariant::Ghost
                    size=size
                    class="text-muted-foreground hover:text-foreground ms-auto shrink-0"
                    disabled=filters.disabled
                    render=plain()
                    on:click=move |_| filters.clear()
                >
                    {move || filters.labels.get().clear_all}
                </Button>
            }
        })
    };
    let description = move || {
        let labels = filters.labels.get();
        let count = (labels.count_announcement)(filters.rule_count());
        if filters.read_only.get() { format!("{count} {}", labels.read_only) } else { count }
    };
    let pad = if mode == FiltersAdvancedMode::Inline { "0px" } else { "0.75rem" };
    view! {
        <div
            {..panel.capture()}
            role="group"
            aria-label=move || filters.labels.get().advanced_filter
            aria-description=description
            data-slot="filters-advanced"
            data-readonly=move || filters.read_only.get().then_some("true")
            style=format!("--filter-panel-pad:{pad}")
            class=move || {
                cn!("flex w-full min-w-0 flex-col gap-2 py-(--filter-panel-pad)", class.get().unwrap_or_default())
            }
        >
            {move || {
                filters
                    .read_only
                    .get()
                    .then(|| {
                        view! {
                            <p data-slot="filters-readonly" class=cn!("text-muted-foreground text-xs", GUTTER)>
                                {move || filters.labels.get().read_only}
                            </p>
                        }
                    })
            }} <Provider value=context>{tree}</Provider>
            // Le pied est aussi l'endroit où poser une ligne à la fin de la requête.
            <div
                data-slot="filters-advanced-footer"
                data-drop-parent=move || root.get()
                data-drop-index=move || count.get().to_string()
                class=move || {
                    cn!(
                        "relative flex flex-wrap items-center gap-2",
                        GUTTER,
                        "pe-[calc(var(--filter-panel-pad)+4px)]",
                        "data-drop-into:after:absolute data-drop-into:after:start-(--filter-panel-pad)",
                        "data-drop-into:after:end-[calc(var(--filter-panel-pad)+4px)]",
                        "data-drop-into:after:top-0 data-drop-into:after:h-0.5",
                        "data-drop-into:after:rounded-full data-drop-into:after:bg-primary",
                        if filled.get() { "-mt-3 pt-5" } else { "" },
                    )
                }
            >
                <Button
                    {..add.capture()}
                    variant=ButtonVariant::Outline
                    size=size
                    class="shrink-0 font-normal"
                    disabled=filters.disabled
                    render=plain()
                    on:click=move |_| add_filter()
                >
                    <Icon icon=lucide::PLUS_ICON />
                    {move || filters.labels.get().add_condition}
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    size=size
                    class="shrink-0 font-normal"
                    disabled=filters.disabled
                    render=plain()
                    on:click=move |_| add_group()
                >
                    <Icon icon=lucide::FOLDER_PLUS_ICON />
                    {move || filters.labels.get().add_condition_group}
                </Button>
                {clear}
            </div>
            <Announcer />
        </div>
    }
}

/// Le constructeur et son bouton, ou le panneau seul dans la page.
#[component]
pub fn FiltersAdvanced(
    #[prop(optional)] mode: FiltersAdvancedMode,
    /// Remplace le bouton ; sans effet dans la page.
    #[prop(optional_no_strip, into)]
    trigger: Option<FilterTrigger>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let filters = use_filters();
    if mode == FiltersAdvancedMode::Inline {
        return view! { <FiltersAdvancedPanel mode=FiltersAdvancedMode::Inline class=class /> }.into_any();
    }
    let (render, children) = match trigger {
        Some(FilterTrigger { render, children }) => (render(), children),
        None => {
            let name = move || {
                let labels = filters.labels.get();
                let count = Some(filters.rule_count()).filter(|count| *count > 0)?;
                Some(format!("{}, {}", labels.advanced_filter, (labels.count_announcement)(count)))
            };
            let render = As::button()
                .base(sized_button(ButtonVariant::Outline, move || filters.size.get().button()))
                .attrs([("aria-label", Signal::derive(name))]);
            let count = move || {
                Some(filters.rule_count()).filter(|count| *count > 0).map(|count| {
                    view! {
                        <span
                            aria-hidden="true"
                            class="bg-muted text-muted-foreground rounded-sm px-1.5 text-xs tabular-nums"
                        >
                            {count}
                        </span>
                    }
                })
            };
            let children = ViewFn::from(move || {
                view! {
                    <Icon icon=lucide::LIST_FILTER_ICON />
                    {move || filters.labels.get().advanced_filter}
                    {count}
                }
            });
            (render, children)
        }
    };
    view! {
        <Popover>
            // La lecture seule ne le bloque pas : l'ouvrir, c'est lire.
            <PopoverTrigger render=render disabled=filters.disabled>
                {children.run()}
            </PopoverTrigger>
            <PopoverContent
                align=align
                attr:aria-label=move || filters.labels.get().advanced_filter
                class=Signal::derive(move || cn!("w-[42rem] max-w-[95vw] p-0", class.get().unwrap_or_default()))
            >
                <FiltersAdvancedPanel />
            </PopoverContent>
        </Popover>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_column_stays_in_its_band() {
        let has = |columns: &'static [&str]| move |column: &str| columns.contains(&column);
        assert_eq!(nearest(&CONTENT, "value", has(&["field", "operator"])), Some("operator"));
        assert_eq!(nearest(&CONTENT, "combinator", has(&["field", "value"])), Some("field"));
        assert_eq!(nearest(&CONTENT, "operator", has(&["field", "value"])), Some("field"));
        assert_eq!(nearest(&ACTIONS, "menu", has(&["drag", "add"])), Some("drag"));
        assert_eq!(nearest(&CONTENT, "field", has(&["menu"])), None);
        assert_eq!(nearest(&CONTENT, "menu", has(&["field"])), None);
    }
}
