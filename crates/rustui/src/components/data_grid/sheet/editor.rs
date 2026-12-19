//! Champ de saisie posé exactement sur la cellule active.

use super::keys::step_to;
use super::{
    DataGridCellChange, DataGridCellRefusal, DataGridCellRejection, DataGridCellsChange, DataGridCellsSource, FOCUSED,
    find, focus_target, name_active_cell, scroll_to,
};
use crate::components::data_grid::DataGridContext;
use crate::overlay::dom::{Slot, cleanup, css, current_of, focus, num, prop, px, scroll_of, style_of};
use crate::table::{CellEditor, CellStep, GridCell};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Event, HtmlElement, KeyboardEvent};
use std::time::Duration;

/// Saisie en cours.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::components::data_grid) struct Session {
    pub cell: GridCell,
    pub control: CellEditor,
    pub initial: String,
    /// Texte de la valeur actuelle : le valider sans le changer n'écrit rien.
    pub baseline: String,
    /// Nom du champ pour les lecteurs d'écran.
    pub label: String,
}

impl DataGridContext {
    /// Ferme la saisie. `step` déplace la cellule active ; `refocus` rend le focus au tableau.
    fn close_editor(self, viewport: &HtmlElement, step: Option<CellStep>, refocus: bool) {
        self.sheet.session.set(None);
        if let Some(step) = step {
            step_to(self.table, viewport, step);
        }
        if !refocus {
            return;
        }
        let viewport = viewport.clone();
        request_animation_frame(move || {
            focus(&focus_target(&viewport), false);
            if let Some(cell) = find(&viewport, FOCUSED) {
                name_active_cell(&viewport);
                scroll_to(Some(&cell));
            }
        });
    }

    fn commit_editor(self, viewport: &HtmlElement, raw: String, step: Option<CellStep>, refocus: bool) {
        let session = self.sheet.session.get_untracked();
        self.close_editor(viewport, step, refocus);
        let Some(session) = session.filter(|session| raw != session.baseline) else { return };
        let GridCell { row, column } = &session.cell;
        let Some((row, column)) = untrack(|| self.table.row(row).zip(self.table.column(column))) else { return };
        let Some(edit) = column.writable(&row) else { return };
        let (mut changes, mut rejected) = (Vec::new(), Vec::new());
        match edit.parse(&raw, &row) {
            Some(value) => {
                let (previous, column) = (column.value(&row), column.id().to_string());
                changes.push(DataGridCellChange { row, column, previous, value });
            }
            None => {
                let reason = DataGridCellRefusal::Invalid;
                rejected.push(DataGridCellRejection { cell: session.cell, raw, reason });
            }
        }
        self.sheet.events.change(Some(DataGridCellsChange { source: DataGridCellsSource::Edit, changes, rejected }));
    }
}

/// Place, police et marges de la cellule active. Le texte est centré comme dans la cellule.
fn cell_style(viewport: &HtmlElement) -> Option<String> {
    let cell = find(viewport, FOCUSED)?;
    let (place, frame, style) = (cell.get_bounding_client_rect(), viewport.get_bounding_client_rect(), style_of(&cell));
    let line = [px(&css(&style, "line-height")), px(&css(&style, "font-size")) * 1.5, 20.0];
    let line = line.into_iter().find(|line| *line > 0.0).unwrap_or(20.0);
    let padding = px(&css(&style, "padding-top")).max((place.height() - line) / 2.0);
    let mut text = format!(
        "left:{}px;top:{}px;width:{}px;min-height:{}px;",
        num(place.left() - frame.left() + scroll_of(viewport, "scrollLeft")),
        num(place.top() - frame.top() + scroll_of(viewport, "scrollTop")),
        num(place.width()),
        num(place.height()),
    );
    const COPIED: [&str; 10] = [
        "font",
        "font-family",
        "font-size",
        "font-weight",
        "font-style",
        "line-height",
        "letter-spacing",
        "text-align",
        "padding-left",
        "padding-right",
    ];
    for name in COPIED {
        let value = css(&style, name);
        if !value.is_empty() {
            text.push_str(&format!("{name}:{value};"));
        }
    }
    text.push_str(&format!("padding-top:{0}px;padding-bottom:{0}px", num(padding)));
    Some(text)
}

/// Ferme la saisie si les lignes changent : le champ ne serait plus sur la bonne cellule.
fn watch_rows(viewport: &HtmlElement, changed: impl Fn() + 'static) {
    let Some(body) = find(viewport, "tbody") else { return };
    let callback = Closure::<dyn FnMut()>::new(changed);
    let Ok(observer) = web_sys::MutationObserver::new(callback.as_ref().unchecked_ref()) else { return };
    let options = web_sys::MutationObserverInit::new();
    options.set_child_list(true);
    options.set_subtree(true);
    let _ = observer.observe_with_options(&body, &options);
    cleanup(move || {
        observer.disconnect();
        drop(callback);
    });
}

/// Champ ouvert dans ce cadre, s'il porte la sélection de cellules.
pub(in crate::components::data_grid) fn cell_editor(grid: DataGridContext, frame: Slot) -> impl IntoView {
    let session = grid.sheet.session;
    Effect::new(move |_| {
        let open = session.with(Option::is_some);
        let Some(viewport) = grid.sheet.viewport.get().filter(|viewport| Some(viewport) == frame.peek().as_ref())
        else {
            return;
        };
        let _ = match open {
            true => viewport.set_attribute("data-cell-editing", ""),
            false => viewport.remove_attribute("data-cell-editing"),
        };
    });
    move || {
        let session = session.get()?;
        let viewport = untrack(|| grid.sheet.viewport.get())?;
        (Some(&viewport) == frame.peek().as_ref()).then(|| field(grid, viewport, session))
    }
}

fn field(grid: DataGridContext, viewport: HtmlElement, session: Session) -> AnyView {
    let Some(style) = cell_style(&viewport) else {
        grid.close_editor(&viewport, None, true);
        return ().into_any();
    };
    // Un seul dénouement : retirer le champ après Entrée lui fait aussi perdre le focus.
    let finished = StoredValue::new(false);
    let finish = {
        let viewport = viewport.clone();
        move |raw: Option<String>, step: Option<CellStep>, refocus: bool| {
            if finished.try_update_value(|finished| std::mem::replace(finished, true)) != Some(false) {
                return;
            }
            match raw {
                Some(raw) => grid.commit_editor(&viewport, raw, step, refocus),
                None => grid.close_editor(&viewport, None, true),
            }
        }
    };
    let finish = StoredValue::new_local(finish);
    let done = move |raw, step, refocus| {
        if let Some(finish) = finish.try_get_value() {
            finish(raw, step, refocus);
        }
    };
    // L'abandon attend la fin de l'évènement : un clic sur une autre cellule change les lignes, puis valide le champ
    // en lui retirant le focus.
    watch_rows(&viewport, move || set_timeout(move || done(None, None, true), Duration::ZERO));

    let slot = Slot::new();
    Effect::new(move |_| {
        let Some(field) = slot.get() else { return };
        // Le curseur se place après la valeur.
        let value = prop(&field, "value").as_string().unwrap_or_default();
        let end = (value.encode_utf16().count() as u32).into();
        if let Ok(select) = prop(&field, "setSelectionRange").dyn_into::<js_sys::Function>() {
            let _ = select.call2(&field, &end, &end);
        }
        focus(&field, false);
    });
    let typed = |ev: &Event| current_of(ev).and_then(|field| prop(&field, "value").as_string()).unwrap_or_default();
    let multiline = session.control == CellEditor::TextArea;
    let keys = move |ev: KeyboardEvent| {
        let back = ev.shift_key();
        let advance = grid.layout.with_untracked(|layout| layout.cell_edit_enter_advance);
        match ev.key().as_str() {
            "Escape" => {
                ev.prevent_default();
                ev.stop_propagation();
                done(None, None, true);
            }
            "Tab" => {
                ev.prevent_default();
                done(Some(typed(&ev)), Some(if back { CellStep::Left } else { CellStep::Right }), true);
            }
            // Maj+Entrée et Alt+Entrée passent à la ligne dans un champ de plusieurs lignes.
            "Enter" if !(multiline && (back || ev.alt_key())) => {
                ev.prevent_default();
                let step = if back { CellStep::Up } else { CellStep::Down };
                done(Some(typed(&ev)), advance.then_some(step), true);
            }
            _ => {}
        }
    };
    let blur = move |ev| done(Some(typed(&ev)), None, false);
    const CLASS: &str = "text-foreground bg-background outline-primary absolute z-[35] box-border resize-none outline-1 outline-solid -outline-offset-1";
    if multiline {
        view! {
            <textarea
                data-slot="data-grid-cell-editor"
                aria-label=session.label
                rows="1"
                style=style
                class=format!("{CLASS} field-sizing-content overflow-hidden")
                on:keydown=keys
                on:blur=move |ev| blur(ev.into())
                {..slot.capture()}
            >
                {(!session.initial.is_empty()).then_some(session.initial)}
            </textarea>
        }
        .into_any()
    } else {
        view! {
            <input
                data-slot="data-grid-cell-editor"
                aria-label=session.label
                value=session.initial
                style=style
                class=CLASS
                on:keydown=keys
                on:blur=move |ev| blur(ev.into())
                {..slot.capture()}
            />
        }
        .into_any()
    }
}
