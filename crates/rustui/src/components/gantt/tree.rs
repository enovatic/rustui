//! Arbre des lignes, à gauche de l'axe.

use super::gesture::{adopt_typography, hold_cursor, make};
use super::layout::GanttRow;
use super::model::{GanttReorder, GanttRowAlign, reorder};
use super::nav::truthy;
use super::options::GanttColumnAlign;
use super::store::Board;
use super::view::{Reorder, Sheet, toggle_button};
use crate::components::context_menu::context_menu_content;
use crate::components::{Checkbox, ContextMenu, ContextMenuTrigger};
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{Listener, body, current_of, listen, microtask, num, query_all, set_style, target_of};
use crate::{As, cn};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

const fn justify(align: GanttColumnAlign) -> &'static str {
    match align {
        GanttColumnAlign::Start => "",
        GanttColumnAlign::Center => "justify-center",
        GanttColumnAlign::End => "justify-end",
    }
}

/// Contenu du panneau de l'arbre : l'en-tête, les lignes et l'ajout d'une ligne.
pub(super) fn tree(sheet: Sheet, native: Memo<bool>) -> AnyView {
    let Sheet { board, rows, can_add, .. } = sheet;
    let labels = board.rules.labels;
    let can_reorder = board.on.resource_reorder.is_some();
    view! {
        <div class=move || {
            cn!("flex min-h-full w-max min-w-full flex-col", if native.get() { "" } else { "pb-2.5" })
        }>
            {header(board, can_reorder)}
            <div class="flex flex-col" {..board.parts.tree_rows.capture()}>
                <For
                    each=move || rows.get()
                    key=|row| row.resource.id.clone()
                    children=move |row| tree_row(sheet, row)
                />
                {move || {
                    can_add
                        .get()
                        .then(|| {
                            let add = move |_| {
                                if let Some(create) = board.on.create_task {
                                    create.run(board.rules.resources.with_untracked(Vec::len));
                                }
                            };
                            view! {
                                <button
                                    type="button"
                                    data-slot="gantt-create-task"
                                    class="text-muted-foreground hover:text-foreground hover:bg-muted/40 flex h-10 w-full shrink-0 items-center border-b ps-3 pe-3"
                                    on:click=add
                                >
                                    <span class="flex h-full w-full items-center">
                                        {can_reorder
                                            .then(|| {
                                                view! { <span aria-hidden="true" class="w-3.5 shrink-0"></span> }
                                            })}
                                        <span class="me-1 flex w-5 shrink-0 items-center justify-center">
                                            <Icon icon=lucide::PLUS_ICON class="size-3.5" />
                                        </span>
                                        <span>{move || labels.get().add_task}</span>
                                    </span>
                                </button>
                            }
                        })
                }}
            </div>
        </div>
    }
    .into_any()
}

/// En-tête, de la même hauteur que celui de l'axe.
fn header(board: Board, can_reorder: bool) -> impl IntoView {
    let look = board.look;
    // Le titre s'aligne sur celui des lignes, après leur poignée et leur case.
    let indent = if can_reorder { "3.125rem" } else { "2.25rem" };
    let columns = move || {
        let column = |column: super::GanttColumn| {
            view! {
                <div
                    data-slot="gantt-column-header"
                    data-column=column.id
                    class=cn!(
                        "text-muted-foreground flex h-full shrink-0 items-center px-2 font-medium",
                        justify(column.align),
                        column.class
                    )
                    style=format!("width:{}px", num(column.width))
                >
                    <span class="truncate">{column.title}</span>
                </div>
            }
        };
        look.columns.get().into_iter().map(column).collect_view()
    };
    view! {
        <div
            data-slot="gantt-tree-header"
            class="bg-background sticky top-0 z-30 box-content h-16 shrink-0 border-b border-b-transparent"
        >
            <div class="flex h-8 border-b">
                <div class="flex h-full min-w-0 flex-1">
                    <div
                        class="flex h-full shrink-0 items-center"
                        style=move || {
                            let width = num(look.tree_panel.get().name_column_width);
                            format!("width:{width}px;padding-inline-start:{indent}")
                        }
                    >
                        <span class="text-muted-foreground truncate font-medium">
                            {move || board.rules.labels.get().resources}
                        </span>
                    </div>
                    {columns}
                    <div class="min-w-0 flex-1"></div>
                </div>
                {board
                    .render
                    .columns_menu
                    .get_value()
                    .map(|menu| {
                        view! {
                            <div
                                data-slot="gantt-columns-menu"
                                class="bg-background before:from-background sticky end-0 z-10 flex h-full shrink-0 items-center ps-1.5 pe-2.5 before:pointer-events-none before:absolute before:inset-y-0 before:-start-5 before:w-5 before:bg-linear-to-l before:to-transparent rtl:before:bg-linear-to-r"
                            >
                                {menu.run()}
                            </div>
                        }
                    })}
            </div>
        </div>
    }
}

/// Le clic vient-il d'un bouton ou d'une case de la ligne, qui ont leur propre effet ?
fn on_control(ev: &MouseEvent) -> bool {
    target_of(ev).is_some_and(|target| target.closest("button, [role=checkbox]").ok().flatten().is_some())
}

fn tree_row(sheet: Sheet, first: GanttRow) -> AnyView {
    let Sheet { board, .. } = sheet;
    let Board { look, rules, on, render, .. } = board;
    let id = first.resource.id.clone();
    let row = sheet.row(first);
    let bars = sheet.bars_of(id.clone());
    let key = StoredValue::new(id.clone());
    let selected = Memo::new(move |_| key.with_value(|id| board.selected_rows.get().contains(id)));
    let held = Memo::new({
        let id = id.clone();
        move |_| sheet.reorder.with(|reorder| reorder.as_ref().is_some_and(|reorder| reorder.id == id))
    });
    let title = Signal::derive(move || row.with(|row| row.resource.title.clone()));
    let band = move || format!("height:{}rem", num(bars.get().band));
    let align = move || match look.row_align.get() {
        GanttRowAlign::Start => "items-start",
        GanttRowAlign::Center => "items-center",
    };

    let grip = on.resource_reorder.map(|_| {
        view! {
            <button
                type="button"
                data-slot="gantt-row-grip"
                aria-label=move || rules.labels.get().reorder
                class="text-muted-foreground/60 hover:text-foreground -ms-1.5 me-1.5 flex w-3.5 shrink-0 cursor-grab touch-none items-center justify-center opacity-0 group-hover/gantt-row:opacity-100 group-data-hover/gantt-row:opacity-100 focus-visible:opacity-100 pointer-coarse:opacity-100"
                on:pointerdown=move |ev| untrack(|| begin_reorder(sheet, &ev, &key.get_value()))
                on:click=|ev| ev.stop_propagation()
            >
                <Icon icon=lucide::GRIP_VERTICAL_ICON class="size-3" />
            </button>
        }
    });
    let toggle = move || {
        let mut closed = board.collapsed.get_untracked();
        let id = key.get_value();
        match closed.iter().position(|known| *known == id) {
            Some(at) => drop(closed.remove(at)),
            None => closed.push(id),
        }
        board.collapsed.set(closed);
    };
    let is_group = Memo::new(move |_| row.with(|row| row.is_group));
    let collapsed = Memo::new(move |_| row.with(|row| row.collapsed));
    let chevron = move || {
        let class = Signal::derive(move || {
            cn!(
                "size-5! aria-expanded:bg-transparent!",
                if collapsed.get() {
                    "text-foreground"
                } else {
                    "text-muted-foreground aria-expanded:text-muted-foreground! hover:text-foreground!"
                }
            )
        });
        let icon_class = Signal::derive(move || {
            cn!("size-3.5 transition-transform", if collapsed.get() { "" } else { "rotate-90" })
        });
        let expanded = Signal::derive(move || !collapsed.get());
        let children = move || view! { <Icon icon=lucide::CHEVRON_RIGHT_ICON class=icon_class /> }.into_any();
        toggle_button(class, expanded, title, toggle, Box::new(children)).into_any()
    };
    let check = move |checked: bool| {
        let id = key.get_value();
        let mut rows = board.selected_rows.get_untracked();
        rows.retain(|known| *known != id);
        if checked {
            rows.push(id);
        }
        board.selected_rows.set(rows);
    };
    let checkbox = move || {
        let class = Signal::derive(move || {
            cn!(
                "size-3.5 opacity-0 transition-opacity group-hover/gantt-row:opacity-100 group-data-hover/gantt-row:opacity-100 focus-visible:opacity-100",
                if selected.get() { "opacity-100" } else { "" }
            )
        });
        view! {
            <Checkbox
                data_slot="gantt-row-checkbox"
                attr:aria-label=move || title.get()
                checked=selected
                on_checked_change=check
                class=class
            />
        }
        .into_any()
    };
    let gutter = move || match is_group.get() {
        true => Some(chevron()),
        false => look.row_checkboxes.get().then(checkbox),
    };
    let label = move || match render.resource_label {
        Some(label) => label.run(row.get()),
        None => view! { <span class="truncate">{move || title.get()}</span> }.into_any(),
    };
    let cells = move || {
        let cell = |column: super::GanttColumn| {
            let show = column.render;
            let (name, own) = (column.id, column.class);
            view! {
                <div
                    data-slot="gantt-tree-column-cell"
                    data-column=name
                    class=move || cn!("flex shrink-0 px-2", align(), own.clone())
                    style=format!("width:{}px", num(column.width))
                >
                    <div class=cn!("flex w-full min-w-0 items-center", justify(column.align)) style=band>
                        {move || show.run(row.get())}
                    </div>
                </div>
            }
        };
        look.columns.get().into_iter().map(cell).collect_view()
    };
    let inside = move || {
        view! {
            <div class="flex h-full w-full min-w-0">
                <div
                    data-slot="gantt-tree-cell"
                    class=move || {
                        cn!("flex shrink-0 ps-3 pe-3", align(), if is_group.get() { "font-medium" } else { "" })
                    }
                    style=move || format!("width:{}px", num(look.tree_panel.get().name_column_width))
                >
                    <div class="flex w-full min-w-0 items-center" style=band>
                        {grip}
                        <span
                            aria-hidden="true"
                            class="shrink-0"
                            style=move || format!("width:{}rem", num(row.with(|row| row.depth) as f64 * 0.875))
                        ></span>
                        <span class="me-1 flex w-5 shrink-0 items-center justify-start">{gutter}</span>
                        {label}
                    </div>
                </div>
                {cells}
                <div class="min-w-0 flex-1"></div>
            </div>
        }
        .into_any()
    };

    let clicked = move |click: Option<Callback<(GanttRow, MouseEvent)>>| {
        move |ev: MouseEvent| {
            if let Some(click) = click.filter(|_| !on_control(&ev)) {
                click.run((row.get_untracked(), ev));
            }
        }
    };
    let node = As::div()
        .slot("gantt-row-group")
        .class(Signal::derive(move || {
            cn!(
                "group/gantt-row data-hover:bg-muted/40 data-selected:bg-primary/5 data-selected:data-hover:bg-primary/5 flex border-b",
                if held.get() { "opacity-50" } else { "" }
            )
        }))
        .attrs([
            ("data-gantt-row-id", Signal::stored(Some(id))),
            ("data-selected", truthy(move || selected.get())),
            ("style", Signal::derive(move || Some(format!("height:{}rem", num(bars.get().height))))),
        ])
        .on(ev::click, clicked(on.resource_click))
        .on(ev::dblclick, clicked(on.resource_double_click));
    let Some(menu) = render.resource_menu else { return node.view(Some(Box::new(inside))) };
    let children: ChildrenFn = Arc::new(move || (move || menu.run(row.get())).into_any());
    let content = move || context_menu_content("gantt-resource-menu", "min-w-44", children);
    view! {
        <ContextMenu>
            <ContextMenuTrigger render=node>{inside()}</ContextMenuTrigger>
            {content()}
        </ContextMenu>
    }
    .into_any()
}

// ------------------------------------------------------------------ ordre des lignes

/// Déplacement d'une ligne par sa poignée.
struct Carry {
    sheet: Sheet,
    id: String,
    rows: Vec<GanttRow>,
    /// Les lignes ne bougent pas pendant le geste : elles sont mesurées une seule fois.
    places: Vec<DomRect>,
    pane: DomRect,
    copy: HtmlElement,
    /// Écart entre le pointeur et le haut de la ligne, puis hauteur de celle-ci.
    grab: (f64, f64),
    boundary: Cell<Option<usize>>,
    listeners: RefCell<Vec<Listener>>,
}

impl Carry {
    /// Suit le pointeur en hauteur seulement, sans sortir de l'arbre.
    fn place(&self, y: f64) {
        let (grab, height) = self.grab;
        let top = (y - grab).max(self.pane.top()).min(self.pane.bottom() - height);
        set_style(&self.copy, "top", Some(&format!("{}px", num(top))));
    }

    fn propose(&self, boundary: usize) -> Reorder {
        let Self { sheet, id, rows, places, pane, .. } = self;
        let parent = match rows.get(boundary) {
            Some(below) if below.parent_id.is_some() => below.parent_id.clone(),
            _ => rows.last().and_then(|row| row.parent_id.clone()),
        };
        let index = rows[..boundary].iter().filter(|row| row.parent_id == parent && row.resource.id != *id).count();
        let resources =
            sheet.board.rules.resources.with_untracked(|resources| reorder(resources, id, parent.as_deref(), index));
        let proposal =
            resources.map(|resources| GanttReorder { resource_id: id.clone(), parent_id: parent, index, resources });
        let allowed =
            |proposal: &GanttReorder| sheet.board.on.can_reorder_resource.is_none_or(|can| can.run(proposal.clone()));
        let top = places.get(boundary).map(|place| place.top()).or_else(|| places.last().map(|place| place.bottom()));
        Reorder {
            id: id.clone(),
            top: top.unwrap_or(pane.top()) - pane.top(),
            valid: proposal.as_ref().is_some_and(allowed),
            proposal,
        }
    }

    fn moved(&self, y: f64) {
        self.place(y);
        let above = |place: &DomRect| y < place.top() + place.height() / 2.0;
        let boundary = self.places.iter().position(above).unwrap_or(self.places.len());
        if self.boundary.replace(Some(boundary)) == Some(boundary) {
            return;
        }
        let next = self.propose(boundary);
        let same = self.sheet.reorder.with_untracked(|current| {
            current.as_ref().is_some_and(|current| (current.top, current.valid) == (next.top, next.valid))
        });
        if !same {
            hold_cursor(Some(if next.valid { "grabbing" } else { "not-allowed" }));
            self.sheet.reorder.set(Some(next));
        }
    }

    fn finish(&self, commit: bool) {
        let listeners = self.listeners.take();
        if listeners.is_empty() {
            return;
        }
        microtask(move || drop(listeners));
        self.copy.remove();
        hold_cursor(None);
        let Sheet { board, reorder, .. } = self.sheet;
        let current = reorder.try_update_untracked(Option::take).flatten();
        reorder.notify();
        let Some(Reorder { valid, proposal: Some(proposal), .. }) = current.filter(|_| commit) else { return };
        if !valid {
            if let Some(reject) = board.on.reorder_reject {
                reject.run(proposal);
            }
            return;
        }
        if let Some(apply) = board.on.resource_reorder {
            apply.run(proposal);
        }
        let title = self.rows.iter().find(|row| row.resource.id == self.id).map(|row| row.resource.title.clone());
        board.news.set(format!("{}: {}", title.unwrap_or_default(), board.rules.labels.get_untracked().reorder));
    }
}

fn begin_reorder(sheet: Sheet, ev: &PointerEvent, id: &str) {
    let Board { parts, .. } = sheet.board;
    if ev.button() != 0 {
        return;
    }
    ev.prevent_default();
    ev.stop_propagation();
    let (Some(container), Some(pane)) = (parts.tree_rows.peek(), parts.tree_pane.peek()) else { return };
    const ROW: &str = "[data-slot=gantt-row-group]";
    let row = current_of(ev).and_then(|grip| grip.closest(ROW).ok().flatten());
    let Some(row) = row.and_then(|row| row.dyn_into::<HtmlElement>().ok()) else { return };
    let place = row.get_bounding_client_rect();

    let copy = make("div", "bg-background pointer-events-none fixed overflow-hidden opacity-95");
    let _ = copy.set_attribute("data-slot", "gantt-drag-overlay");
    adopt_typography(sheet.board, &copy);
    for (name, value) in [
        ("z-index", "100".to_string()),
        ("width", format!("{}px", num(place.width()))),
        ("height", format!("{}px", num(place.height()))),
        ("left", format!("{}px", num(place.left()))),
    ] {
        set_style(&copy, name, Some(&value));
    }
    if let Some(inner) = row.clone_node_with_deep(true).ok().and_then(|node| node.dyn_into::<HtmlElement>().ok()) {
        let _ = inner.remove_attribute("data-gantt-row-id");
        let _ = inner.class_list().remove_1("border-b");
        set_style(&inner, "height", Some("100%"));
        let _ = copy.append_child(&inner);
    }
    let _ = body().append_child(&copy);
    hold_cursor(Some("grabbing"));

    let y = f64::from(ev.client_y());
    let carry = Rc::new(Carry {
        sheet,
        id: id.to_string(),
        rows: sheet.rows.get(),
        places: query_all(&container, ROW).iter().map(|row| row.get_bounding_client_rect()).collect(),
        pane: pane.get_bounding_client_rect(),
        copy,
        grab: (y - place.top(), place.height()),
        boundary: Cell::new(None),
        listeners: RefCell::new(Vec::new()),
    });
    carry.place(y);
    let window = window();
    let same = ev.pointer_id();
    let on = |name, act: fn(&Carry, PointerEvent)| {
        let carry = Rc::clone(&carry);
        listen::<PointerEvent>(&window, name, false, move |ev| {
            if ev.pointer_id() == same {
                untrack(|| act(&carry, ev));
            }
        })
    };
    let escaped = Rc::clone(&carry);
    let listeners = vec![
        on("pointermove", |carry, ev| carry.moved(f64::from(ev.client_y()))),
        on("pointerup", |carry, _| carry.finish(true)),
        on("pointercancel", |carry, _| carry.finish(false)),
        listen::<KeyboardEvent>(&window, "keydown", false, move |ev| {
            if ev.key() == "Escape" {
                untrack(|| escaped.finish(false));
            }
        }),
    ];
    *carry.listeners.borrow_mut() = listeners;
}
