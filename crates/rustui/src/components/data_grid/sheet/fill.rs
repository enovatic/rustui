//! Poignée de recopie : étend la dernière plage vers le bas ou vers la droite en répétant ses valeurs.
//!
//! L'aperçu est écrit directement dans la page : le geste ne recalcule rien avant le relâchement.

use super::clipboard::select_region;
use super::{
    DataGridCellChange, DataGridCellRefusal, DataGridCellRejection, DataGridCellsChange, DataGridCellsSource,
    active_bounds, cell_element, cell_of, shown_ids,
};
use crate::components::data_grid::DataGridContext;
use crate::overlay::dom::{listen, microtask, num, scroll_of, set_style};
use crate::table::{CellBounds, GridCell, GridColumn, GridRow};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, KeyboardEvent, MouseEvent};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

/// Contour en pointillés de la zone à remplir, source comprise. Il passe devant les colonnes épinglées et derrière
/// l'en-tête.
const OUTLINE: &str = "outline-primary pointer-events-none absolute z-[35] outline-1 outline-dashed -outline-offset-1";
const TARGET: &str = "data-cell-fill-target";
const FILLING: &str = "data-cell-filling";

type TargetRows<'a> = Vec<&'a (usize, GridRow)>;
type TargetColumns<'a> = Vec<(usize, &'a GridColumn)>;

/// Direction et nombre de lignes ou de colonnes ajoutées.
#[derive(Clone, Copy, PartialEq)]
enum Reach {
    Rows(usize),
    Columns(usize),
}

struct Session {
    grid: DataGridContext,
    viewport: HtmlElement,
    outline: HtmlElement,
    bound: CellBounds,
    /// Lignes affichées, avec leur rang dans l'ordre d'affichage.
    rows: Vec<(usize, GridRow)>,
    columns: Vec<GridColumn>,
    /// Lignes recopiées : leurs places dans `rows`.
    source: std::ops::Range<usize>,
    reach: Cell<Option<Reach>>,
    marked: RefCell<Vec<HtmlElement>>,
}

impl Session {
    fn new(grid: DataGridContext, viewport: &HtmlElement) -> Option<Self> {
        let table = grid.table;
        // Excel refuse aussi de recopier une sélection en plusieurs morceaux.
        let bound = untrack(|| (table.cell_bounds().len() <= 1).then(|| active_bounds(table)))??;
        let shown: HashSet<String> = shown_ids(viewport).into_iter().collect();
        let (rows, columns) = table.places().with_untracked(|places| {
            let rows = places.rows.iter().enumerate().filter(|(_, row)| shown.contains(row.id()));
            (rows.map(|(at, row)| (at, row.clone())).collect::<Vec<_>>(), places.columns.to_vec())
        });
        let first = rows.iter().position(|(at, _)| *at >= bound.top && *at <= bound.bottom)?;
        let last = rows.iter().rposition(|(at, _)| *at >= bound.top && *at <= bound.bottom)?;
        let outline: HtmlElement = document().create_element("div").ok()?.unchecked_into();
        let _ = outline.set_attribute("data-slot", "data-grid-cell-fill-preview");
        let _ = outline.set_attribute("class", OUTLINE);
        set_style(&outline, "display", Some("none"));
        let _ = viewport.append_child(&outline);
        let _ = viewport.set_attribute(FILLING, "");
        let (viewport, source) = (viewport.clone(), first..last + 1);
        let (reach, marked) = (Cell::new(None), RefCell::default());
        Some(Self { grid, viewport, outline, bound, rows, columns, source, reach, marked })
    }

    /// Lignes et colonnes à remplir. Une colonne qui ne s'écrit pas n'en fait pas partie.
    fn targets(&self, reach: Reach) -> (TargetRows<'_>, TargetColumns<'_>) {
        let columns = |from: usize, count: usize| {
            let columns = self.columns.iter().enumerate().skip(from).take(count);
            columns.filter(|(_, column)| column.can_select_cells() && column.definition.edit.is_some()).collect()
        };
        match reach {
            Reach::Rows(count) => (
                self.rows.iter().skip(self.source.end).take(count).collect(),
                columns(self.bound.left, self.bound.right + 1 - self.bound.left),
            ),
            Reach::Columns(count) => {
                (self.rows[self.source.clone()].iter().collect(), columns(self.bound.right + 1, count))
            }
        }
    }

    fn clear(&self) {
        for cell in self.marked.take() {
            let _ = cell.remove_attribute(TARGET);
        }
    }

    fn show(&self) {
        self.clear();
        if let Some(reach) = self.reach.get() {
            let (rows, columns) = self.targets(reach);
            let mut marked = self.marked.borrow_mut();
            for (_, row) in rows {
                for (_, column) in &columns {
                    let cell = column.writable(row).map(|_| GridCell::new(row.id(), column.id()));
                    let Some(cell) = cell.and_then(|cell| cell_element(&self.viewport, &cell)) else { continue };
                    let _ = cell.set_attribute(TARGET, "true");
                    marked.push(cell);
                }
            }
        }
        self.draw();
    }

    /// Entoure la source et ce que le geste y ajoute.
    fn draw(&self) {
        let corner = |row: usize, column: usize| {
            let cell = GridCell::new(self.rows[row].1.id(), self.columns.get(column)?.id());
            cell_element(&self.viewport, &cell)
        };
        let first = corner(self.source.start, self.bound.left);
        let far = self.marked.borrow().last().cloned().or_else(|| corner(self.source.end - 1, self.bound.right));
        let Some((first, far)) = first.zip(far) else {
            return set_style(&self.outline, "display", Some("none"));
        };
        let (first, far) = (first.get_bounding_client_rect(), far.get_bounding_client_rect());
        let frame = self.viewport.get_bounding_client_rect();
        let (left, top) = (first.left().min(far.left()), first.top().min(far.top()));
        let px = |name: &str, value: f64| set_style(&self.outline, name, Some(&format!("{}px", num(value))));
        set_style(&self.outline, "display", Some("block"));
        px("left", left - frame.left() + scroll_of(&self.viewport, "scrollLeft"));
        px("top", top - frame.top() + scroll_of(&self.viewport, "scrollTop"));
        px("width", first.right().max(far.right()) - left);
        px("height", first.bottom().max(far.bottom()) - top);
    }

    fn follow(&self, ev: &MouseEvent) {
        let under = document().element_from_point(ev.client_x() as f32, ev.client_y() as f32);
        let cell = under.and_then(|under| under.closest("td[data-col-id]").ok().flatten()?.dyn_into().ok());
        let Some(cell) = cell.filter(|cell: &HtmlElement| self.viewport.contains(Some(cell))) else { return };
        let Some(cell) = cell_of(&cell) else { return };
        let row = self.rows.iter().position(|(_, row)| row.id() == cell.row);
        let column = self.columns.iter().position(|column| column.id() == cell.column);
        let Some((row, column)) = row.zip(column) else { return };
        let rows = (row + 1).saturating_sub(self.source.end);
        let columns = column.saturating_sub(self.bound.right);
        let reach = match (rows, columns) {
            (0, 0) => None,
            _ if rows >= columns => Some(Reach::Rows(rows)),
            _ => Some(Reach::Columns(columns)),
        };
        if self.reach.replace(reach) != reach {
            self.show();
        }
    }

    fn end(&self) {
        self.clear();
        self.outline.remove();
        let _ = self.viewport.remove_attribute(FILLING);
    }

    fn commit(&self) {
        let events = self.grid.sheet.events;
        let Some(reach) = self.reach.get().filter(|_| events.change.is_some()) else { return };
        let (rows, columns) = self.targets(reach);
        let Some(last) = rows.last().map(|(at, _)| *at) else { return };
        let (mut changes, mut rejected) = (Vec::new(), Vec::new());
        let source = &self.rows[self.source.clone()];
        for (line, (_, row)) in rows.iter().enumerate() {
            for (at, column) in &columns {
                let Some(edit) = column.writable(row) else { continue };
                let value = match reach {
                    Reach::Rows(_) => column.value(&source[line % source.len()].1),
                    Reach::Columns(_) => {
                        let wide = self.bound.right + 1 - self.bound.left;
                        let from = &self.columns[self.bound.left + (at - self.bound.right - 1) % wide];
                        // D'une colonne à l'autre, la valeur passe par son texte, comme un collage.
                        if edit.has_parse() {
                            let raw = from.cell_text(row);
                            match edit.parse(&raw, row) {
                                Some(value) => value,
                                None => {
                                    let cell = GridCell::new(row.id(), column.id());
                                    let reason = DataGridCellRefusal::Invalid;
                                    rejected.push(DataGridCellRejection { cell, raw, reason });
                                    continue;
                                }
                            }
                        } else {
                            from.value(row)
                        }
                    }
                };
                changes.push(DataGridCellChange {
                    row: row.clone(),
                    column: column.id().to_string(),
                    previous: column.value(row),
                    value,
                });
            }
        }
        if !changes.is_empty() || !rejected.is_empty() {
            events.change(Some(DataGridCellsChange { source: DataGridCellsSource::Fill, changes, rejected }));
        }
        let mut region = self.bound;
        match reach {
            Reach::Rows(_) => region.bottom = last,
            Reach::Columns(count) => region.right += count,
        }
        select_region(self.grid.table, region);
    }
}

pub(super) fn start(grid: DataGridContext, viewport: &HtmlElement) {
    let Some(session) = Session::new(grid, viewport).map(Rc::new) else { return };
    let listeners = grid.sheet.fill;
    let finish = {
        let session = session.clone();
        move |commit: bool| {
            // Retirés au prochain tour : l'un des écouteurs est celui qui s'exécute.
            if let Some(listeners) = listeners.try_update_value(Option::take).flatten() {
                microtask(move || drop(listeners));
            }
            session.end();
            if commit {
                session.commit();
            }
        }
    };
    let release = finish.clone();
    let page = document();
    listeners.set_value(Some(SendWrapper::new(vec![
        listen::<MouseEvent>(&page, "mousemove", false, move |ev| session.follow(&ev)),
        listen::<MouseEvent>(&page, "mouseup", false, move |_| release(true)),
        // Avant le tableau, qui viderait la sélection.
        listen::<KeyboardEvent>(&page, "keydown", true, move |ev| {
            if ev.key() == "Escape" {
                ev.stop_propagation();
                finish(false);
            }
        }),
    ])));
}
