//! Poignée de redimensionnement d'une colonne, et trait qui suit le pointeur.

use super::sizing::Press;
use super::{DataGridContext, DataGridResizeMode, use_data_grid};
use crate::cn;
use crate::overlay::dom::{Slot, current_of, num, set_style};
use crate::table::PinSide;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, HtmlElement, MouseEvent, TouchEvent};

fn handle_class(grid: DataGridContext, id: &str) -> String {
    let Some(spot) = grid.spot(id, Clone::clone) else { return String::new() };
    let layout = grid.layout();
    let pins = layout.columns_pinnable;
    let end = spot.pinned == Some(PinSide::End);
    // La première colonne épinglée à la fin dessine déjà le trait.
    let hidden = pins && spot.pinned.is_none() && spot.last_there && grid.table.has_end_pinned();
    let (place, line) = if end {
        let line = "before:absolute before:inset-y-0 before:start-0 before:w-px before:bg-border";
        ("start-0 w-5 justify-start", (!pins).then_some(line))
    } else if spot.last {
        ("end-0 w-5 justify-end", None)
    } else if spot.pinned.is_some() {
        let line = "before:absolute before:inset-y-0 before:end-0 before:w-px before:bg-border";
        ("end-0 w-5 justify-end", (!pins).then_some(line))
    } else {
        let line = "before:absolute before:inset-y-0 before:end-2 before:w-px before:bg-border";
        ("-end-2 w-5 justify-center", (!layout.cell_border && !hidden).then_some(line))
    };
    let active = if !spot.column.is_resizing() {
        ""
    } else if layout.resize_mode == DataGridResizeMode::OnEnd {
        "opacity-100"
    } else if spot.last && !end {
        "before:absolute before:end-0 before:block before:inset-y-0 before:w-0.5 before:bg-primary opacity-100"
    } else if spot.pinned.is_some() {
        "before:block before:bg-primary before:w-0.5 opacity-100"
    } else if layout.cell_border && !hidden {
        "before:absolute before:inset-y-0 before:block before:w-0.5 before:bg-primary opacity-100 before:end-[calc(--spacing(2)-1px)]"
    } else {
        "before:absolute before:inset-y-0 before:block before:w-0.5 before:bg-primary opacity-100 before:end-2"
    };
    cn!(
        "absolute top-0 h-full cursor-col-resize touch-none select-none z-10 flex",
        place,
        line.unwrap_or("before:hidden"),
        active
    )
}

pub(super) fn resize_handle(grid: DataGridContext, id: String) -> impl IntoView {
    let id = StoredValue::new(id);
    let column = move || untrack(|| id.with_value(|id| grid.table.column(id)));
    let grab = move |ev: &Event, press: Press| {
        ev.prevent_default();
        ev.stop_propagation();
        if let (Some(column), Some(handle)) = (column(), current_of(ev)) {
            grid.drag.start(grid, &column, &handle, press);
        }
    };
    let reset = move |_| {
        if let Some(column) = column() {
            column.reset_size();
        }
    };
    on_cleanup(move || grid.drag.stop());
    // Un `<span>` : les classes que l'appelant destine au `<div>` de son contenu ne doivent pas l'atteindre.
    view! {
        <span
            data-slot="data-grid-table-resize-handle"
            class=move || id.with_value(|id| handle_class(grid, id))
            on:dblclick=reset
            on:mousedown=move |ev: MouseEvent| {
                if ev.button() == 0 {
                    grab(&ev, Press::Mouse(&ev));
                }
            }
            on:touchstart=move |ev: TouchEvent| grab(&ev, Press::Touch(&ev))
        />
    }
}

/// Trait qui suit le pointeur et montre la largeur que prendra la colonne au relâchement.
#[component]
pub(super) fn ResizeIndicator(viewport: Slot) -> impl IntoView {
    let grid = use_data_grid();
    let resizing = grid.table.column_resizing();
    let active = Memo::new(move |_| {
        let layout = grid.layout();
        layout.columns_resizable && layout.resize_mode == DataGridResizeMode::OnEnd && resizing.with(Option::is_some)
    });
    let (line, head) = (Slot::new(), Slot::new());
    Effect::new(move |_| {
        let (Some(line), Some(head), Some(viewport)) = (line.get(), head.get(), viewport.peek()) else { return };
        let Some(drag) = resizing.get() else { return };
        let Ok(cells) = viewport.query_selector_all("thead th[data-col-id]") else { return };
        let cell = (0..cells.length())
            .filter_map(|at| cells.item(at)?.dyn_into::<HtmlElement>().ok())
            .find(|cell| cell.get_attribute("data-col-id").as_deref() == Some(&drag.column));
        let Some(cell) = cell else { return };
        let end = untrack(|| grid.spot(&drag.column, |spot| spot.pinned)).flatten() == Some(PinSide::End);
        let bounds = cell.get_bounding_client_rect();
        let edge = if end { bounds.left() } else { bounds.right() };
        let offset = if end { -drag.offset } else { drag.offset };
        let thead = viewport.query_selector("[data-slot=\"data-grid-table\"] thead").ok().flatten();
        let height = thead.map_or(0.0, |thead| thead.get_bounding_client_rect().height());
        let left = edge - viewport.get_bounding_client_rect().left();
        set_style(&line, "left", Some(&format!("{}px", num(left))));
        set_style(&line, "transform", Some(&format!("translateX({}px)", num(offset))));
        set_style(&head, "height", Some(&format!("{}px", num(height.max(6.0)))));
    });
    let view = move || {
        view! {
            <div
                aria-hidden="true"
                data-slot="data-grid-table-resize-indicator"
                class="pointer-events-none absolute inset-y-0 z-50"
                {..line.capture()}
            >
                <div class="bg-primary/85 absolute inset-y-0 left-0 w-px -translate-x-1/2"></div>
                <div
                    class="bg-primary style-vega:rounded-b-sm style-nova:rounded-b-sm style-maia:rounded-b-md style-lyra:rounded-b-none style-mira:rounded-b-sm style-luma:rounded-b-lg style-sera:rounded-b-none style-rhea:rounded-b-lg absolute top-0 left-0 -translate-x-1/2 shadow-xs"
                    style="width:5px"
                    {..head.capture()}
                ></div>
            </div>
        }
    };
    move || active.get().then(view)
}
