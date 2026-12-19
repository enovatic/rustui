//! Souris : choix des cellules, et premier appui sur un contrôle placé dans une cellule.
//!
//! Les écouteurs du cadre agissent pendant la descente de l'évènement, donc avant les contrôles des cellules : c'est
//! ce qui permet de réserver le premier appui au choix de la cellule. Le choix lui-même est fait au niveau du
//! document, une fois que chacun a pu retenir l'évènement.

use super::clipboard::is_field;
use super::{FOCUSED, cell_of, fill, focus_target, name_active_cell_soon};
use crate::components::data_grid::DataGridContext;
use crate::components::data_grid::sizing::closest;
use crate::overlay::dom::{Listener, Slot, focus, hold, listen, node_of, target_of};
use crate::table::{CellBounds, DataTable, GridCell};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, MouseEvent, PointerEvent};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const CELL: &str = "td[data-col-id]";
const HANDLE: &str = "[data-slot=\"data-grid-cell-fill-handle\"]";
/// Contenus qui gardent le sens de leurs clics.
const INTERACTIVE: &str = "button, a, input, select, textarea, [contenteditable], [role=\"checkbox\"], [data-cell-interactive], [data-slot=\"data-grid-table-row-expand\"], [data-slot=\"data-grid-cell-fill-handle\"]";

fn within(target: Option<&Element>, selector: &str) -> Option<HtmlElement> {
    target?.closest(selector).ok().flatten()?.dyn_into().ok()
}

fn has_modifier(ev: &MouseEvent) -> bool {
    ev.shift_key() || ev.ctrl_key() || ev.meta_key()
}

/// Contrôle qui a ses propres touches : Entrée, Espace et Tab lui reviennent.
pub(super) fn has_own_keys(target: Option<&Element>) -> bool {
    is_field(target) || within(target, "button, a, [role=\"checkbox\"]").is_some()
}

/// Commence le choix de cellules depuis celle-ci. Les touches Maj et Ctrl étendent ou complètent la sélection.
fn press(grid: DataGridContext, cell: GridCell, ev: &MouseEvent) {
    let table = grid.table;
    if !untrack(|| table.column(&cell.column)).is_some_and(|column| column.can_select_cells()) {
        return;
    }
    if grid.selects_ranges() {
        grid.sheet.selecting.set_value(true);
        table.press_cell(cell, ev.shift_key(), ev.ctrl_key() || ev.meta_key());
    } else {
        table.focus_cell(cell);
    }
}

/// Choisit les cellules à la souris. Fonctionne sans `DataGridCellSelection`.
pub(in crate::components::data_grid) fn select_with_pointer(grid: DataGridContext, viewport: Slot) {
    let enabled = Memo::new(move |_| grid.has_sheet());
    let selecting = grid.sheet.selecting;
    Effect::new(move |_| {
        let Some(frame) = viewport.get().filter(|_| enabled.get()) else { return };
        let page = document();
        let inside = {
            let frame = frame.clone();
            move |ev: &MouseEvent| within(target_of(ev).as_ref(), CELL).filter(|cell| frame.contains(Some(cell)))
        };
        let down = {
            let inside = inside.clone();
            move |ev: MouseEvent| {
                let Some(cell) = inside(&ev).filter(|_| ev.button() == 0).and_then(|cell| cell_of(&cell)) else {
                    return;
                };
                let control = within(target_of(&ev).as_ref(), INTERACTIVE).is_some();
                if control && has_modifier(&ev) && grid.selects_ranges() {
                    ev.prevent_default();
                }
                press(grid, cell, &ev);
            }
        };
        let over = move |ev: MouseEvent| {
            if selecting.try_get_value() != Some(true) {
                return;
            }
            let entered = inside(&ev).filter(|cell| !cell.contains(node_of(ev.related_target()).as_ref()));
            let Some(cell) = entered.and_then(|cell| cell_of(&cell)) else { return };
            if untrack(|| grid.table.column(&cell.column)).is_some_and(|column| column.can_select_cells()) {
                grid.table.drag_cells_to(cell);
            }
        };
        let up = move |_: MouseEvent| {
            selecting.try_set_value(false);
        };
        hold(vec![
            listen(&page, "mousedown", false, down),
            listen(&page, "mouseover", false, over),
            listen(&page, "mouseup", false, up),
        ]);
    });
}

/// Ce qui change quand un mouvement étend la sélection.
type Extent = (usize, usize, Option<CellBounds>);

fn extent(table: DataTable) -> Extent {
    untrack(|| {
        let bounds = table.cell_bounds();
        (table.selected_cell_count(), bounds.len(), bounds.last().copied())
    })
}

/// Contrôle dont le premier appui ne fait que choisir la cellule.
fn two_step_control(target: Option<&Element>) -> Option<HtmlElement> {
    if within(target, "[data-cell-interactive], [role=\"checkbox\"], input[type=\"checkbox\"]").is_some() {
        return None;
    }
    let control = "button, a, select, input, textarea, [contenteditable], [role=\"combobox\"]";
    within(target, "[data-cell-control]").or_else(|| within(target, control))
}

pub(super) fn listen_to(grid: DataGridContext, viewport: &HtmlElement) -> Vec<Listener> {
    let table = grid.table;
    // Vrai si l'appui en cours vise le contrôle d'une cellule qui n'était pas active.
    let held_back = Rc::new(Cell::new(false));
    // Vrai juste après un glissement : le clic qui le termine ne doit rien déclencher.
    let dragged = Rc::new(Cell::new(false));
    let start: Rc<RefCell<Option<Extent>>> = Rc::default();

    let pointer_down = {
        let (viewport, held_back) = (viewport.clone(), held_back.clone());
        move |ev: PointerEvent| {
            held_back.set(false);
            if ev.button() != 0 || has_modifier(&ev) || grid.layout.with_untracked(|layout| layout.cell_edit_on_click) {
                return;
            }
            let Some(control) = two_step_control(target_of(&ev).as_ref()) else { return };
            let Some(cell) = closest(&control, CELL).filter(|cell| viewport.contains(Some(cell))) else { return };
            let column = cell.get_attribute("data-col-id").unwrap_or_default();
            let selectable = untrack(|| table.column(&column)).is_some_and(|column| column.can_select_cells());
            if selectable && !cell.has_attribute("data-cell-focused") {
                held_back.set(true);
                ev.stop_propagation();
            }
        }
    };

    let mouse_down = {
        let (viewport, held_back, start) = (viewport.clone(), held_back.clone(), start.clone());
        move |ev: MouseEvent| {
            let target = target_of(&ev);
            if held_back.get() {
                ev.stop_propagation();
                ev.prevent_default();
                if let Some(cell) = within(target.as_ref(), CELL).and_then(|cell| cell_of(&cell)) {
                    press(grid, cell, &ev);
                    focus(&focus_target(&viewport), false);
                    name_active_cell_soon(&viewport);
                }
            }
            if ev.button() != 0 {
                return;
            }
            name_active_cell_soon(&viewport);
            // Étendre la sélection ne donne pas le focus au contrôle placé sous le pointeur.
            if has_modifier(&ev) && grid.selects_ranges() && within(target.as_ref(), CELL).is_some() {
                let target = focus_target(&viewport);
                set_timeout(move || focus(&target, false), Duration::ZERO);
            }
            *start.borrow_mut() = within(target.as_ref(), "td").map(|_| extent(table));
            if start.borrow().is_some() {
                let _ = viewport.set_attribute("data-cell-selecting", "");
            }
            if within(target.as_ref(), HANDLE).is_some() {
                ev.prevent_default();
                ev.stop_propagation();
                fill::start(grid, &viewport);
            }
        }
    };

    let mouse_up = {
        let (viewport, dragged) = (viewport.clone(), dragged.clone());
        move |_: MouseEvent| {
            let _ = viewport.remove_attribute("data-cell-selecting");
            let Some(before) = start.borrow_mut().take() else { return };
            let now = extent(table);
            if now.0 > 1 && now != before {
                dragged.set(true);
                let dragged = dragged.clone();
                set_timeout(move || dragged.set(false), Duration::ZERO);
            }
        }
    };

    // Cellule active sous le pointeur, hors de ses contrôles.
    let on_active = |ev: &MouseEvent| {
        let target = target_of(ev);
        let own = has_own_keys(target.as_ref());
        !own && within(target.as_ref(), "td").is_some_and(|cell| cell.matches(FOCUSED).unwrap_or(false))
    };
    let click = {
        let viewport = viewport.clone();
        move |ev: MouseEvent| {
            if dragged.get() || held_back.replace(false) {
                ev.stop_propagation();
                ev.prevent_default();
                return;
            }
            let opens = grid.layout.with_untracked(|layout| layout.cell_edit_on_click) && !has_modifier(&ev);
            if opens && on_active(&ev) {
                grid.request_edit(&viewport, None);
            }
        }
    };
    let double_click = {
        let viewport = viewport.clone();
        move |ev: MouseEvent| {
            if on_active(&ev) {
                grid.request_edit(&viewport, None);
            }
        }
    };
    vec![
        listen(viewport, "pointerdown", true, pointer_down),
        listen(viewport, "mousedown", true, mouse_down),
        listen(viewport, "click", true, click),
        listen(viewport, "dblclick", true, double_click),
        listen(&document(), "mouseup", false, mouse_up),
    ]
}
