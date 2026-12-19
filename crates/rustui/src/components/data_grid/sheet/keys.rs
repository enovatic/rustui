//! Clavier d'un tableau à sélection de cellules.

use super::pointer::has_own_keys;
use super::{
    DataGridCellsSource, FOCUSED, ROWS, active_bounds, clipboard, far_corner, find, focus_target, follow,
    name_active_cell, name_active_cell_soon, scroller, shown_ids,
};
use crate::components::data_grid::DataGridContext;
use crate::components::data_grid::sizing::closest;
use crate::overlay::dom::{Listener, active_element, css, focus, listen, style_of, target_of};
use crate::table::{CellRange, CellStep, DataTable, GridCell};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, KeyboardEvent};
use std::collections::HashSet;

/// Voisine d'une cellule dans ce que l'utilisateur voit.
#[derive(Debug, PartialEq)]
pub(super) enum Neighbour {
    Cell(GridCell),
    /// Le déplacement sortirait du tableau.
    Edge,
    /// La cellule de départ n'est pas affichée.
    Unknown,
}

/// Les lignes suivent l'ordre de la page, pour passer aussi par celles qui y sont épinglées.
pub(super) fn neighbour(table: DataTable, viewport: &HtmlElement, from: &GridCell, step: CellStep) -> Neighbour {
    let pick = |ids: Vec<String>, from: &str, forward: bool| {
        let at = ids.iter().position(|id| id == from)?;
        Some(if forward { ids.get(at + 1).cloned() } else { at.checked_sub(1).map(|at| ids[at].clone()) })
    };
    let next = match step {
        CellStep::Left | CellStep::Right => {
            let ids = table
                .places()
                .with_untracked(|places| places.selectable().map(|column| column.id().to_string()).collect());
            pick(ids, &from.column, step == CellStep::Right)
                .map(|column| column.map(|column| GridCell { row: from.row.clone(), column }))
        }
        CellStep::Up | CellStep::Down => pick(shown_ids(viewport), &from.row, step == CellStep::Down)
            .map(|row| row.map(|row| GridCell { row, column: from.column.clone() })),
    };
    match next {
        None => Neighbour::Unknown,
        Some(None) => Neighbour::Edge,
        Some(Some(cell)) => Neighbour::Cell(cell),
    }
}

fn active_cell(table: DataTable) -> Option<GridCell> {
    untrack(|| table.focused_cell()).map(|(row, column)| GridCell::new(row.id(), column.id()))
}

/// Déplace la cellule active d'un pas. Faux si elle est déjà au bord.
pub(super) fn step_to(table: DataTable, viewport: &HtmlElement, step: CellStep) -> bool {
    match active_cell(table).map(|cell| neighbour(table, viewport, &cell, step)) {
        Some(Neighbour::Edge) => return false,
        Some(Neighbour::Cell(cell)) => table.focus_cell(cell),
        Some(Neighbour::Unknown) | None => table.move_cell(step),
    }
    true
}

/// Étend la plage active d'un pas, et renvoie le coin qui a bougé.
fn extend(table: DataTable, viewport: &HtmlElement, step: CellStep) -> Option<GridCell> {
    let before = untrack(|| table.cell_bounds());
    table.extend_cells(step);
    if untrack(|| table.cell_bounds()) != before {
        return untrack(|| far_corner(table));
    }
    // Le pas passe par une ligne épinglée, hors de la page.
    let anchor = active_cell(table)?;
    let corner = untrack(|| far_corner(table)).unwrap_or_else(|| anchor.clone());
    let Neighbour::Cell(next) = neighbour(table, viewport, &corner, step) else { return None };
    table.select_cells(CellRange::new(anchor, next.clone()));
    Some(next)
}

#[derive(Clone, Copy, PartialEq)]
enum Jump {
    First,
    Last,
    Same,
    /// Nombre de lignes vers le bas.
    By(isize),
}

/// Saute à une ligne et une colonne. Avec `extend`, la sélection va jusque-là depuis son coin opposé.
fn jump(table: DataTable, viewport: &HtmlElement, row: Jump, column: Jump, extend: bool) -> bool {
    let target = untrack(|| {
        let (focused, focused_column) = table.focused_cell()?;
        let page = table.page_rows();
        table.places().with(|places| {
            let last = places.rows.len().checked_sub(1)?;
            let from = places.row(focused.id())?;
            let mut to = match row {
                Jump::First => 0,
                Jump::Last => last,
                Jump::Same => from,
                Jump::By(rows) => from.saturating_add_signed(rows).min(last),
            };
            // Une autre page n'est pas à l'écran : on s'arrête à la dernière ligne affichée.
            if page.len() != places.rows.len() {
                let shown: HashSet<String> =
                    page.iter().map(|row| row.id().to_string()).chain(shown_ids(viewport)).collect();
                while to != from && !shown.contains(places.rows[to].id()) {
                    to = if to >= from { to - 1 } else { to + 1 };
                }
            }
            let column = match column {
                Jump::First => places.selectable().next()?.id(),
                Jump::Last => places.selectable().last()?.id(),
                _ => {
                    places.selectable().next()?;
                    focused_column.id()
                }
            };
            Some((to, places.rows.len(), GridCell::new(places.rows[to].id(), column)))
        })
    });
    let Some((at, count, cell)) = target else { return false };
    if !extend {
        table.focus_cell(cell);
        follow(viewport, Some((at, count)), None);
        return true;
    }
    let anchor = untrack(|| far_corner(table)).or_else(|| active_cell(table)).unwrap_or_else(|| cell.clone());
    table.select_cells(CellRange::new(anchor, cell.clone()));
    follow(viewport, Some((at, count)), Some(cell));
    true
}

/// Nombre de lignes visibles à la fois, moins une.
fn page_height(viewport: &HtmlElement) -> isize {
    let row = find(viewport, ROWS).map_or(0.0, |row| row.get_bounding_client_rect().height());
    let seen = scroller(viewport).map_or(0, |scroller| scroller.client_height());
    let seen = f64::from(if seen == 0 { viewport.client_height() } else { seen });
    if row == 0.0 || seen == 0.0 { 10 } else { ((seen / row).floor() as isize - 1).max(1) }
}

// ------------------------------------------------------------------ lignes ajoutées

/// Lignes placées après les données : bouton d'ajout, ligne de saisie.
fn appended_rows(viewport: &HtmlElement) -> Vec<HtmlElement> {
    let mut rows = Vec::new();
    let mut row = find(viewport, "tbody:not([aria-hidden])").and_then(|body| body.last_element_child());
    while let Some(at) = row.filter(|row| !row.has_attribute("data-row-id")) {
        row = at.previous_element_sibling();
        if !at.has_attribute("aria-hidden") {
            rows.extend(at.dyn_into::<HtmlElement>());
        }
    }
    rows.reverse();
    rows
}

fn focus_first_in(row: Option<&HtmlElement>) -> bool {
    const CONTROLS: &str = "button:not([disabled]), input:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";
    let Some(control) = row.and_then(|row| find(row, CONTROLS)) else { return false };
    focus(&control, false);
    active_element() == Some(control)
}

/// Touches tapées dans une ligne ajoutée. Faux si la touche vient d'ailleurs.
fn in_appended_row(ev: &KeyboardEvent, viewport: &HtmlElement) -> bool {
    let row = target_of(ev).and_then(|target| target.closest("tbody > tr:not([data-row-id])").ok().flatten());
    let Some(row) = row.filter(|row| viewport.contains(Some(row))) else { return false };
    let rows = appended_rows(viewport);
    let Some(at) = rows.iter().position(|other| other.is_same_node(Some(&row))) else { return true };
    match ev.key().as_str() {
        "ArrowDown" => {
            if focus_first_in(rows.get(at + 1)) {
                ev.prevent_default();
            }
        }
        "ArrowUp" => {
            if !at.checked_sub(1).is_some_and(|at| focus_first_in(rows.get(at))) {
                focus(&focus_target(viewport), false);
                name_active_cell(viewport);
            }
            ev.prevent_default();
        }
        _ => {}
    }
    true
}

// ------------------------------------------------------------------ touches

pub(super) fn listen_to(grid: DataGridContext, viewport: &HtmlElement, clipboard: bool) -> Listener {
    let frame = viewport.clone();
    listen::<KeyboardEvent>(viewport, "keydown", true, move |ev| {
        if ev.default_prevented() || in_appended_row(&ev, &frame) {
            return;
        }
        let target = target_of(&ev);
        if has_own_keys(target.as_ref()) {
            // Échap rend le focus au tableau, pour reprendre la navigation.
            let cell = target.and_then(|target| closest(target.dyn_ref()?, "td[data-col-id]"));
            if ev.key() == "Escape" && cell.is_some_and(|cell| frame.contains(Some(&cell))) {
                ev.prevent_default();
                ev.stop_propagation();
                focus(&focus_target(&frame), false);
                name_active_cell(&frame);
            }
            return;
        }
        if press(grid, &ev, &frame, clipboard) {
            ev.prevent_default();
        }
    })
}

/// Vrai si la touche a servi.
fn press(grid: DataGridContext, ev: &KeyboardEvent, viewport: &HtmlElement, clipboard: bool) -> bool {
    let table = grid.table;
    let key = ev.key();
    let control = ev.ctrl_key() || ev.meta_key();
    let ranges = grid.selects_ranges();
    let grows = ev.shift_key() && ranges;
    // La position de la touche compte aussi, pour les claviers non latins.
    let letter = |letter: &str, code: &str| key.eq_ignore_ascii_case(letter) || ev.code() == code;
    // AltGr arrive comme Ctrl+Alt : il tape un caractère.
    if control && !ev.alt_key() {
        if letter("a", "KeyA") {
            if ranges {
                table.select_all_cells();
                name_active_cell_soon(viewport);
            }
            return true;
        }
        let cut = letter("x", "KeyX");
        if clipboard && (cut || letter("c", "KeyC")) {
            clipboard::copy_with_keys(grid, viewport, cut);
            return true;
        }
    }
    match key.as_str() {
        "ArrowUp" => return arrow(grid, ev, viewport, CellStep::Up),
        "ArrowDown" => return arrow(grid, ev, viewport, CellStep::Down),
        "ArrowLeft" | "ArrowRight" => {
            let mirrored = css(&style_of(viewport), "direction") == "rtl";
            let step = if (key == "ArrowLeft") == mirrored { CellStep::Right } else { CellStep::Left };
            return arrow(grid, ev, viewport, step);
        }
        "Home" | "End" => {
            let edge = if key == "Home" { Jump::First } else { Jump::Last };
            return jump(table, viewport, if control { edge } else { Jump::Same }, edge, grows);
        }
        "PageUp" | "PageDown" => {
            let rows = page_height(viewport);
            let by = Jump::By(if key == "PageUp" { -rows } else { rows });
            return jump(table, viewport, by, Jump::Same, grows);
        }
        "Enter" => {
            if ev.shift_key() || !grid.request_edit(viewport, None) {
                step_to(table, viewport, if ev.shift_key() { CellStep::Up } else { CellStep::Down });
                follow(viewport, None, None);
            }
            return true;
        }
        "F2" => return grid.request_edit(viewport, None),
        "Tab" => {
            let before = active_cell(table);
            step_to(table, viewport, if ev.shift_key() { CellStep::Left } else { CellStep::Right });
            let after = active_cell(table);
            // Au bord, Tab quitte le tableau.
            let moved = after.is_some() && after != before;
            if moved {
                follow(viewport, None, None);
            }
            return moved;
        }
        "Delete" | "Backspace" => {
            let events = grid.sheet.events;
            let clear = || clipboard::cleared(table, Some(viewport), DataGridCellsSource::Clear, false);
            if events.change.is_some() {
                events.change(untrack(clear));
            }
            return events.change.is_some();
        }
        "Escape" => {
            // Sans sélection à vider, la touche reste à la fenêtre qui contient le tableau.
            let selected = untrack(|| active_bounds(table)).is_some();
            if selected {
                table.clear_cells();
                name_active_cell_soon(viewport);
                ev.stop_propagation();
            }
            return selected;
        }
        _ => {}
    }
    if key == " " {
        let checkbox = "[role=\"checkbox\"], input[type=\"checkbox\"]";
        if let Some(checkbox) = find(viewport, FOCUSED).and_then(|cell| find(&cell, checkbox)) {
            checkbox.click();
            return true;
        }
    }
    let types = key.encode_utf16().count() == 1 && !ev.meta_key() && (!ev.ctrl_key() || ev.alt_key());
    if types && grid.request_edit(viewport, Some(key.clone())) {
        return true;
    }
    // Espace ne doit pas faire défiler la page sous la cellule active.
    key == " " && active_cell(table).is_some()
}

fn arrow(grid: DataGridContext, ev: &KeyboardEvent, viewport: &HtmlElement, step: CellStep) -> bool {
    let table = grid.table;
    let grows = ev.shift_key() && grid.selects_ranges();
    if ev.ctrl_key() || ev.meta_key() {
        let (row, column) = match step {
            CellStep::Up => (Jump::First, Jump::Same),
            CellStep::Down => (Jump::Last, Jump::Same),
            CellStep::Left => (Jump::Same, Jump::First),
            CellStep::Right => (Jump::Same, Jump::Last),
        };
        return jump(table, viewport, row, column, grows);
    }
    if step == CellStep::Down && !ev.shift_key() {
        let last = shown_ids(viewport).pop();
        let at_last = last.is_some() && active_cell(table).map(|cell| cell.row) == last;
        if at_last && focus_first_in(appended_rows(viewport).first()) {
            return true;
        }
    }
    if grows {
        let corner = extend(table, viewport, step);
        follow(viewport, None, corner);
    } else if step_to(table, viewport, step) {
        follow(viewport, None, None);
    }
    true
}
