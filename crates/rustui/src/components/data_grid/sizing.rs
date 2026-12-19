//! Largeur des colonnes : poignées, place libre et colonnes ajustées au tableau.

use super::{DataGridContext, DataGridResizeMode};
use crate::overlay::dom::{Listener, Slot, Timer, html, listen, listen_touch, microtask, num, observe_size};
use crate::table::{DataTable, GridColumn, PinSide, Resizing};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FocusEvent, HtmlElement, MouseEvent, TouchEvent, TouchList};
use send_wrapper::SendWrapper;
use std::cell::Cell;
use std::rc::Rc;

/// Attente avant de suivre une largeur qui change en continu, en millisecondes.
const SETTLE: f64 = 150.0;

pub(super) const VIEWPORT: &str = "[data-slot=\"data-grid-table-viewport\"]";

pub(super) fn closest(el: &HtmlElement, selector: &str) -> Option<HtmlElement> {
    el.closest(selector).ok().flatten()?.dyn_into().ok()
}

/// Zone de défilement du tableau. Celle d'une page qui contiendrait le tableau ne compte pas.
pub(super) fn scroll_viewport(el: &HtmlElement) -> Option<HtmlElement> {
    let viewport = closest(el, "[data-slot=\"scroll-area-viewport\"]")?;
    let inside = closest(el, "[data-slot=\"data-grid\"]").is_none_or(|grid| grid.contains(Some(&viewport)));
    inside.then_some(viewport)
}

/// Élément dont la largeur est à remplir.
fn filled(el: &HtmlElement) -> HtmlElement {
    scroll_viewport(el).or_else(|| el.parent_element()?.dyn_into().ok()).unwrap_or_else(|| el.clone())
}

fn put(el: &HtmlElement, name: &str, value: &str) {
    let _ = HtmlElement::style(el).set_property(name, value);
}

/// Somme qui suit la largeur du tableau et la place libre.
pub(super) fn total(width: f64) -> String {
    format!("calc({}px + var(--data-grid-fill-size, 0px))", num(width))
}

/// Valeur de la variable de largeur d'une colonne.
pub(super) fn column_size(width: f64, fills: bool) -> String {
    if fills { format!("calc({} + var(--data-grid-fill, 0))", num(width)) } else { num(width) }
}

// ------------------------------------------------------------------ colonne ajustée

#[derive(Clone)]
struct Applied {
    column: String,
    base: f64,
    grown: f64,
}

/// Largeur que la colonne ajustée prendrait, et celle qu'elle a.
struct Preview {
    column: String,
    current: f64,
    size: f64,
}

/// Donne la place libre à la première colonne `auto_size` visible, puis la fait suivre la largeur du tableau.
/// Une largeur choisie par l'utilisateur est respectée jusqu'à sa remise à zéro.
#[derive(Clone, Copy)]
pub(super) struct AutoSize {
    table: DataTable,
    applied: StoredValue<Option<Applied>>,
    /// Vrai tant qu'un changement vient d'être suivi : les suivants attendent la fin du mouvement.
    recent: Timer,
    settle: Timer,
}

impl AutoSize {
    pub fn new(table: DataTable) -> Self {
        Self { table, applied: StoredValue::new(None), recent: Timer::new(), settle: Timer::new() }
    }

    fn column(self) -> Option<GridColumn> {
        untrack(|| self.table.visible_columns())
            .into_iter()
            .find(|column| column.definition.auto_size && column.can_resize())
    }

    fn chosen(self, column: &str) -> Option<f64> {
        self.table.column_sizing().with_untracked(|sizes| sizes.get(column).copied())
    }

    fn resolve(self, free: f64) -> Option<(Applied, f64, f64)> {
        let applied = self.applied.get_value()?;
        let column = self.column().filter(|column| column.id() == applied.column)?;
        if self.chosen(&applied.column).is_some_and(|width| width != applied.grown) {
            return None;
        }
        let floor = column.definition.min_size.unwrap_or(applied.base);
        let target = floor.max(applied.grown + free);
        Some((applied, target, column.max_size()))
    }

    fn preview(self, free: f64) -> Option<Preview> {
        let (applied, target, max) = self.resolve(free)?;
        Some(Preview { column: applied.column, current: applied.grown.min(max), size: target.min(max) })
    }

    fn adopt(self, column: &str, size: f64) {
        self.applied.update_value(|applied| {
            if let Some(applied) = applied.as_mut().filter(|applied| applied.column == column) {
                applied.grown = size;
            }
        });
    }

    fn reflow(self, free: f64) {
        let Some((applied, target, _)) = self.resolve(free) else { return };
        if (target - applied.grown).abs() < 1.0 {
            return;
        }
        self.adopt(&applied.column, target);
        self.table.column_sizing().update(|sizes| {
            sizes.insert(applied.column, target);
        });
    }

    /// `free` est négatif quand le tableau dépasse.
    pub fn apply(self, free: f64) {
        let applied = self.applied.get_value().filter(|applied| self.chosen(&applied.column).is_some());
        if applied.is_none() {
            self.applied.set_value(None);
        }
        let Some(column) = self.column() else { return };
        if applied.as_ref().is_some_and(|applied| applied.column == column.id()) {
            if !self.recent.is_started() {
                self.recent.start(SETTLE, || {});
                self.reflow(free);
                return;
            }
            self.settle.start(SETTLE, move || {
                self.recent.start(SETTLE, || {});
                self.reflow(free);
            });
            return;
        }
        if free <= 0.0 || self.chosen(column.id()).is_some() {
            return;
        }
        // La colonne qui avait pris la place la rend, sauf si l'utilisateur l'a retouchée depuis.
        let revert = applied.filter(|applied| self.chosen(&applied.column) == Some(applied.grown));
        let base = untrack(|| column.width());
        let grown = base + free;
        self.applied.set_value(Some(Applied { column: column.id().to_string(), base, grown }));
        self.table.column_sizing().update(|sizes| {
            if let Some(revert) = revert {
                sizes.insert(revert.column, revert.base);
            }
            sizes.insert(column.id().to_string(), grown);
        });
    }
}

/// Tient à jour la place libre à droite des colonnes redimensionnables.
pub(super) fn watch_free_space(grid: DataGridContext, viewport: Slot) {
    let container = StoredValue::new(0.0);
    let applied = StoredValue::new(None::<f64>);
    let sync = move || {
        let Some(node) = viewport.peek() else { return };
        let free = container.get_value() - untrack(|| grid.table.total_width());
        let fill = free.max(0.0);
        if applied.get_value() != Some(fill) {
            applied.set_value(Some(fill));
            put(&node, "--data-grid-fill-size", &format!("{}px", num(fill)));
            put(&node, "--data-grid-fill", &num(fill));
        }
        grid.auto_size.apply(free);
    };
    let resizable = Memo::new(move |_| grid.layout().columns_resizable);
    Effect::new(move |_| {
        let Some(node) = viewport.get() else { return };
        if !resizable.get() {
            applied.set_value(None);
            let style = HtmlElement::style(&node);
            let _ = style.remove_property("--data-grid-fill-size");
            let _ = style.remove_property("--data-grid-fill");
            return;
        }
        let target = filled(&node);
        let measure = {
            let target = target.clone();
            move || {
                container.set_value(f64::from(target.client_width()));
                sync();
            }
        };
        measure();
        observe_size(&target, measure);
    });
    Effect::new(move |_| {
        grid.table.total_width();
        if resizable.get() && viewport.peek().is_some() {
            sync();
        }
    });
}

// ------------------------------------------------------------------ poignée

type End = Rc<dyn Fn(Option<f64>)>;

/// Fin du geste et écouteurs posés pendant qu'il dure.
type Gesture = (End, Vec<Listener>);

/// Redimensionnement en cours. Un seul à la fois par tableau.
#[derive(Clone, Copy)]
pub(super) struct Drag(StoredValue<Option<SendWrapper<Gesture>>>);

/// Doigt ou souris à l'origine du geste.
pub(super) enum Press<'a> {
    Mouse(&'a MouseEvent),
    Touch(&'a TouchEvent),
}

fn finger(list: &TouchList, id: i32) -> Option<f64> {
    (0..list.length()).filter_map(|at| list.item(at)).find(|touch| touch.identifier() == id).map(|touch| {
        // Les positions des doigts ont des décimales, celles de la souris n'en ont pas.
        js_sys::Reflect::get(&touch, &"clientX".into()).ok().and_then(|x| x.as_f64()).unwrap_or_default()
    })
}

impl Drag {
    pub fn new() -> Self {
        let drag = Self(StoredValue::new(None));
        on_cleanup(move || drag.stop());
        drag
    }

    /// Termine le geste où il en est.
    pub fn stop(self) {
        let end = self.0.try_with_value(|session| session.as_ref().map(|session| session.0.clone())).flatten();
        if let Some(end) = end {
            end(None);
        }
    }

    pub fn start(self, grid: DataGridContext, column: &GridColumn, handle: &HtmlElement, press: Press) {
        self.stop();
        let (from, touch) = match press {
            Press::Mouse(ev) => (f64::from(ev.client_x()), None),
            Press::Touch(ev) => {
                let Some(touch) = ev.touches().item(0).filter(|_| ev.touches().length() == 1) else { return };
                (finger(&ev.touches(), touch.identifier()).unwrap_or_default(), Some(touch.identifier()))
            }
        };
        let table = grid.table;
        let id = column.id().to_string();
        let (start, pinned, live) =
            untrack(|| (column.width(), column.pinned(), grid.layout().resize_mode == DataGridResizeMode::OnChange));
        // Une colonne épinglée à la fin est ancrée à droite : elle grandit vers la gauche.
        let way = if pinned == Some(PinSide::End) { -1.0 } else { 1.0 };
        let (least, most) = if start > 0.0 {
            ((column.min_size() / start - 1.0).max(-0.999_999), column.max_size() / start - 1.0)
        } else {
            (-0.999_999, f64::INFINITY)
        };
        let live = live.then(|| Live::new(grid, handle)).flatten();

        let page = html();
        let body = document().body().expect("document sans corps");
        let cursor = |el: &HtmlElement| HtmlElement::style(el).get_property_value("cursor").unwrap_or_default();
        let before = [(body.clone(), cursor(&body)), (page.clone(), cursor(&page))];
        put(&body, "cursor", "col-resize");
        put(&page, "cursor", "col-resize");

        let last = Rc::new(Cell::new(from));
        let is_over = Rc::new(Cell::new(false));
        let update = Rc::new({
            let (id, last) = (id.clone(), last.clone());
            move |at: f64, commit: bool| {
                last.set(at);
                let part = ((at - from) * way / start).max(least).min(most);
                let size = ((start + start * part).max(0.0) * 100.0).round() / 100.0;
                let preview = live.as_ref().and_then(|live| live.show(grid, &id, start, size));
                if live.is_none() && !commit {
                    table.column_resizing().set(Some(Resizing { column: id.clone(), offset: part * start }));
                }
                if commit {
                    if let Some(preview) = &preview {
                        grid.auto_size.adopt(&preview.column, preview.size);
                    }
                    table.column_sizing().update(|sizes| {
                        if let Some(preview) = preview {
                            sizes.insert(preview.column, preview.size);
                        }
                        sizes.insert(id.clone(), size);
                    });
                }
            }
        });
        let end: End = Rc::new({
            let (update, last) = (update.clone(), last.clone());
            move |at: Option<f64>| {
                if is_over.replace(true) {
                    return;
                }
                // Retirés au prochain tour : l'un des écouteurs est peut-être celui qui s'exécute.
                if let Some(session) = self.0.try_update_value(Option::take).flatten() {
                    microtask(move || drop(session));
                }
                for (el, cursor) in &before {
                    put(el, "cursor", cursor);
                }
                if table.column_sizing().is_disposed() {
                    return;
                }
                update(at.unwrap_or_else(|| last.get()), true);
                table.column_resizing().set(None);
            }
        });

        let document = document();
        let mut listeners = Vec::new();
        match touch {
            Some(touch) => {
                let stop = |ev: &TouchEvent| {
                    if ev.cancelable() {
                        ev.prevent_default();
                        ev.stop_propagation();
                    }
                };
                let update = update.clone();
                listeners.push(listen_touch(&document, "touchmove", false, move |ev| {
                    stop(&ev);
                    if let Some(at) = finger(&ev.touches(), touch) {
                        update(at, false);
                    }
                }));
                let up = end.clone();
                listeners.push(listen_touch(&document, "touchend", false, move |ev| {
                    // Un autre doigt qui se lève ne termine rien.
                    if let Some(at) = finger(&ev.changed_touches(), touch) {
                        stop(&ev);
                        up(Some(at));
                    }
                }));
                let cancel = end.clone();
                listeners.push(listen::<TouchEvent>(&document, "touchcancel", false, move |_| cancel(None)));
            }
            None => {
                let update = update.clone();
                listeners.push(listen::<MouseEvent>(&document, "mousemove", false, move |ev| {
                    update(f64::from(ev.client_x()), false);
                }));
                let up = end.clone();
                listeners.push(listen::<MouseEvent>(&document, "mouseup", false, move |ev| {
                    up(Some(f64::from(ev.client_x())));
                }));
            }
        }
        let blur = end.clone();
        listeners.push(listen::<FocusEvent>(&window(), "blur", false, move |_| blur(None)));
        self.0.set_value(Some(SendWrapper::new((end, listeners))));
        table.column_resizing().set(Some(Resizing { column: id, offset: 0.0 }));
    }
}

/// Éléments redimensionnés pendant le geste, sans passer par l'état du tableau.
struct Live {
    table: HtmlElement,
    viewport: HtmlElement,
    /// Faux si la largeur de la partie visible est fixée autrement.
    sized: bool,
    container: f64,
    total: f64,
    fill: Option<String>,
}

impl Live {
    fn new(grid: DataGridContext, handle: &HtmlElement) -> Option<Self> {
        let table = closest(handle, "table")?;
        let viewport = closest(&table, VIEWPORT)?;
        let width = HtmlElement::style(&viewport).get_property_value("width").unwrap_or_default();
        Some(Self {
            container: f64::from(filled(&viewport).client_width()),
            sized: width.starts_with("calc("),
            total: untrack(|| grid.table.total_width()),
            fill: fill_column(grid),
            table,
            viewport,
        })
    }

    fn show(&self, grid: DataGridContext, column: &str, start: f64, size: f64) -> Option<Preview> {
        let write = |column: &str, size: f64| {
            let fills = self.fill.as_deref() == Some(column);
            put(&self.table, &format!("--col-{column}-size"), &column_size(size, fills));
            put(&self.table, &format!("--header-{column}-size"), &num(size));
        };
        let mut width = self.total + size - start;
        write(column, size);
        let preview = grid.auto_size.preview(self.container - width).filter(|preview| preview.column != column);
        if let Some(preview) = &preview {
            width += preview.size - preview.current;
            write(&preview.column, preview.size);
        }
        let css = total(width);
        put(&self.table, "width", &css);
        if self.sized {
            put(&self.viewport, "width", &css);
        }
        let fill = (self.container - width).max(0.0);
        put(&self.viewport, "--data-grid-fill-size", &format!("{}px", num(fill)));
        put(&self.viewport, "--data-grid-fill", &num(fill));
        preview
    }
}

/// Colonne qui occupe la place libre.
pub(super) fn fill_column(grid: DataGridContext) -> Option<String> {
    grid.plan.with(|plan| {
        plan.0.iter().find(|spot| spot.column.definition.fill_width).map(|spot| spot.column.id().to_string())
    })
}

// ------------------------------------------------------------------ message centré

/// Centre le message d'un tableau vide sur la partie visible quand le tableau est plus large qu'elle.
pub(super) fn center_on_screen(message: Slot) {
    Effect::new(move |_| {
        let Some(node) = message.get() else { return };
        let viewport = scroll_viewport(&node)
            .or_else(|| closest(&node, VIEWPORT).and_then(|viewport| viewport.parent_element()?.dyn_into().ok()));
        let Some(viewport) = viewport else { return };
        let measure = {
            let (node, viewport) = (node.clone(), viewport.clone());
            move || {
                let overflows = viewport.scroll_width() > viewport.client_width();
                put(&node, "width", &if overflows { format!("{}px", viewport.client_width()) } else { String::new() });
            }
        };
        measure();
        observe_size(&viewport, measure.clone());
        if let Some(table) = closest(&node, "table") {
            observe_size(&table, measure);
        }
    });
}
