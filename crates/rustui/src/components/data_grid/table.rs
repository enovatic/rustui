//! Table elle-même : d'après `data-grid-table.tsx` (MIT, ReUI).

use super::dnd::{
    Dragging, cell_drag_style, column_grip, grab_class, grab_page, head_drag_style, row_drag_style, row_marks, tracked,
};
use super::looks::{Looks, Part, classes, look_class, look_style, read};
use super::resize::{ResizeIndicator, resize_handle};
use super::sheet::{DataGridCellSelectionMode, cell_editor, select_with_pointer};
use super::sizing::{center_on_screen, closest, column_size, fill_column, total, watch_free_space};
use super::{
    DataGridCellStatus, DataGridContext, DataGridLoadingMode, DataGridRowStatus, DataGridWidth, use_data_grid,
};
use crate::cn;
use crate::components::button::Button;
use crate::components::generated::{ButtonSize, ButtonVariant};
use crate::drag::{DragArea, SortItem};
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{Slot, active_element, body, current_of, focus, keep_focus, num, scroll_of};
use crate::table::{CellLook, GridCell, GridRow, PinSide, RowEdge, SortDirection};
use crate::virtualize::{Span, Window};
use leptos::prelude::*;
use leptos::web_sys::MouseEvent;
use std::collections::HashMap;
use std::sync::Arc;

mod windowed;

pub use windowed::*;

const ROW_LINES: &str = "[&:not(:last-child)>td]:border-b";

// ------------------------------------------------------------------ table

/// En-tête, lignes et pied du tableau.
#[component]
pub fn DataGridTable(
    /// Lignes du pied, faites de `DataGridTableFootRow`.
    #[prop(into, optional)]
    footer_content: Option<ViewFn>,
    /// Faux si l'en-tête est placé à part avec `DataGridTableHeader`.
    #[prop(default = true)]
    render_header: bool,
) -> impl IntoView {
    let grid = use_data_grid();
    let footer = footer_content.map(|content| view! { <DataGridTableFoot>{content.run()}</DataGridTableFoot> });
    view! {
        <Viewport>
            <Base>
                {render_header.then(|| view! { <Head /> })} {render_header.then(|| spacer(grid))}
                <tbody data-slot="data-grid-table-body" class=move || body_class(grid)>
                    <Body />
                    {grid.custom(|custom| custom.append_row.as_ref().map(ViewFn::run))}
                    <AddRow />
                </tbody> {footer}
            </Base>
        </Viewport>
    }
}

/// Tableau dont les colonnes ou les lignes se déplacent.
pub(super) fn drag_table(area: DragArea, viewport: Slot, dragging: Dragging, footer: Option<ViewFn>) -> impl IntoView {
    let grid = use_data_grid();
    grab_page(area);
    view! {
        <Viewport place=viewport class=grab_class(area)>
            <Base>
                <Head dragging=dragging />
                {spacer(grid)}
                <tbody data-slot="data-grid-table-body" class=move || body_class(grid)>
                    <Body dragging=dragging />
                </tbody>
                {footer.map(|content| view! { <DataGridTableFoot>{content.run()}</DataGridTableFoot> })}
            </Base>
        </Viewport>
    }
}

fn spacer(grid: DataGridContext) -> impl IntoView {
    let spaced = Memo::new(move |_| grid.layout().striped || !grid.layout().row_border);
    move || {
        spaced
            .get()
            .then(|| view! { <tbody aria-hidden="true" class="h-2" data-slot="data-grid-table-body-spacer"></tbody> })
    }
}

/// Pied d'un tableau. La prop `footer_content` d'un tableau le pose déjà ; ce composant sert à composer le sien.
#[component]
pub fn DataGridTableFoot(children: Children) -> impl IntoView {
    let grid = use_data_grid();
    let class = move || {
        let footer = grid.classes.with(|classes| classes.footer.clone());
        classes(&[(grid.layout().row_border, "[&>tr:first-child>td]:border-t"), (true, &footer)])
    };
    view! {
        <tfoot data-slot="data-grid-table-foot" class=class>
            {children()}
        </tfoot>
    }
}

/// En-tête seul, pour le garder hors de la zone qui défile. Le tableau reçoit alors `render_header=false`.
#[component]
pub fn DataGridTableHeader() -> impl IntoView {
    view! {
        <Viewport>
            <Base>
                <Head />
            </Base>
        </Viewport>
    }
}

#[component]
fn Viewport(
    /// Élément à suivre, si l'appelant en a besoin.
    #[prop(default = Slot::new())]
    place: Slot,
    /// Classes ajoutées pendant un déplacement.
    #[prop(into, optional)]
    class: Signal<&'static str>,
    /// Vrai si le cadre fait défiler lui-même ses lignes.
    #[prop(into, optional)]
    scrolls: Signal<bool>,
    /// Hauteur du cadre qui défile.
    #[prop(into, optional)]
    height: Signal<Option<String>>,
    children: Children,
) -> impl IntoView {
    let grid = use_data_grid();
    let slot = place;
    watch_free_space(grid, slot);
    select_with_pointer(grid, slot);
    // Chaque propriété est écrite à part : la place libre, mesurée dans la page, se trouve dans le même style.
    let width = Memo::new(move |_| match scrolls.get() {
        true => Some("auto".to_string()),
        false => grid.layout().columns_resizable.then(|| total(grid.table.total_width())),
    });
    view! {
        <div
            data-slot="data-grid-table-viewport"
            class=move || classes(&[(true, "relative min-w-full align-top"), (true, class.get())])
            style:height=move || height.get().filter(|_| scrolls.get())
            style:overflow=move || scrolls.get().then_some("auto")
            style:position=move || scrolls.get().then_some("relative")
            style:width=move || width.get()
            {..slot.capture()}
        >
            {children()}
            <ResizeIndicator viewport=slot />
            {cell_editor(grid, slot)}
        </div>
    }
}

#[component]
fn Base(children: Children) -> impl IntoView {
    let grid = use_data_grid();
    let class = move || {
        let layout = grid.layout();
        let base = grid.classes.with(|classes| classes.base.clone());
        classes(&[
            (true, "text-foreground caption-bottom text-left align-middle text-sm font-normal rtl:text-right"),
            (true, "in-data-[slot=card]:[--data-grid-card-surface:var(--card)]"),
            (true, "rtl:[--data-grid-dir:-1]"),
            (true, if layout.columns_resizable { "min-w-0" } else { "w-full min-w-full" }),
            (true, if layout.width == DataGridWidth::Auto { "table-auto" } else { "table-fixed" }),
            (!layout.columns_draggable, "border-separate border-spacing-0"),
            (true, &base),
        ])
    };
    let style = Memo::new(move |_| {
        grid.layout().columns_resizable.then(|| {
            let fills = fill_column(grid);
            let mut style = String::new();
            grid.plan.with(|plan| {
                for spot in plan.0.iter() {
                    let id = spot.column.id();
                    let size = column_size(spot.width, fills.as_deref() == Some(id));
                    style.push_str(&format!("--header-{id}-size:{};--col-{id}-size:{size};", num(spot.width)));
                }
            });
            style.push_str(&format!("width:{}", total(grid.table.total_width())));
            style
        })
    });
    let col = move |cell: Option<String>| {
        let slot = cell.is_none().then_some("data-grid-table-fill-col");
        let style = move || {
            let Some(id) = &cell else { return Some(grid.fill_width().to_string()) };
            let layout = grid.layout();
            if layout.columns_resizable {
                return Some(format!("width:calc(var(--col-{id}-size) * 1px)"));
            }
            let width = || grid.spot(id, |spot| format!("width:{}px", num(spot.width)));
            (layout.width == DataGridWidth::Fixed).then(width).flatten()
        };
        view! { <col data-slot=slot style=style /> }
    };
    let sheet = Memo::new(move |_| grid.has_sheet());
    let ranges = move || sheet.get() && grid.layout().cell_selection_mode == DataGridCellSelectionMode::Range;
    let row_count = move || {
        let shown = || grid.table.places().with(|places| places.rows.len());
        sheet.get().then(|| grid.record_count.get().max(shown()) + 1)
    };
    let keyboard = move || grid.sheet.keyboard.get();
    let style = move || {
        let quiet = keyboard().then(|| "outline:none".to_string());
        match (style.get(), quiet) {
            (Some(style), Some(quiet)) => Some(format!("{style};{quiet}")),
            (style, quiet) => style.or(quiet),
        }
    };
    view! {
        <table
            data-slot="data-grid-table"
            role=move || sheet.get().then_some("grid")
            aria-multiselectable=move || ranges().then_some("true")
            aria-rowcount=row_count
            tabindex=move || keyboard().then_some("0")
            class=class
            style=style
        >
            <colgroup>
                <For each=move || grid.cells() key=Clone::clone children=col />
            </colgroup>
            {children()}
        </table>
    }
}

// ------------------------------------------------------------------ cellules d'une ligne

#[derive(Clone, Hash, PartialEq, Eq)]
enum Cell {
    Column(String),
    /// Place laissée libre par les colonnes.
    Fill,
    /// Colonnes libres qui précèdent et qui suivent celles qu'on affiche.
    Before,
    After,
}

/// Cellules communes à toutes les lignes, dans l'ordre.
#[derive(Clone, Copy)]
struct Lineup {
    cells: Memo<Vec<Cell>>,
    /// Nombre de colonnes non affichées de chaque côté.
    sides: Memo<(usize, usize)>,
    window: Option<Signal<Option<Span>>>,
}

impl Lineup {
    /// `window` donne la première et la dernière colonne à afficher parmi celles qui ne sont pas épinglées.
    fn new(grid: DataGridContext, window: Option<Signal<Option<Span>>>) -> Self {
        let free = move || grid.plan.with(|plan| plan.0.iter().filter(|spot| spot.pinned.is_none()).count());
        let sides = Memo::new(move |_| {
            let span = window.and_then(|window| window.get());
            span.map_or((0, 0), |span| (span.first, free().saturating_sub(span.last + 1)))
        });
        let cells = Memo::new(move |_| {
            let (before, after) = sides.get();
            let mut cells: Vec<_> =
                grid.cells().into_iter().map(|cell| cell.map_or(Cell::Fill, Cell::Column)).collect();
            let start = grid.plan.with(|plan| plan.0.iter().take_while(|spot| spot.pinned.is_some()).count());
            if after > 0 {
                let end = start + free();
                cells.splice(end - after..end, [Cell::After]);
            }
            if before > 0 {
                cells.splice(start..start + before, [Cell::Before]);
            }
            cells
        });
        Self { cells, sides, window }
    }

    /// Rang d'une colonne libre, quand toutes ne sont pas affichées.
    fn place(self, grid: DataGridContext, id: &str) -> Option<usize> {
        self.window?.get()?;
        grid.plan
            .with(|plan| plan.0.iter().filter(|spot| spot.pinned.is_none()).position(|spot| spot.column.id() == id))
    }
}

// ------------------------------------------------------------------ en-tête

#[component]
fn Head(
    #[prop(optional)] dragging: Dragging,
    /// Colonnes affichées, si ce ne sont pas toutes.
    #[prop(optional)]
    lineup: Option<Lineup>,
) -> impl IntoView {
    let grid = use_data_grid();
    let lineup = lineup.unwrap_or_else(|| Lineup::new(grid, None));
    let looks = grid.looks(Part::Head);
    let head_class = move || {
        let sticky = grid.layout().header_sticky;
        grid.classes.with(|parts| classes(&[(true, &parts.header), (sticky, &parts.header_sticky)]))
    };
    let row_class = move || {
        let layout = grid.layout();
        grid.classes.with(|parts| {
            classes(&[
                (layout.header_border, "[&>th]:border-b"),
                (layout.cell_border, "*:last:border-e-0"),
                (layout.striped, "bg-transparent"),
                (!layout.header_background, "bg-transparent"),
                (true, &parts.header_row),
            ])
        })
    };
    let cell = move |cell: Cell| match cell {
        Cell::Column(id) => head_cell(grid, looks, id, dragging).into_any(),
        Cell::Before => {
            view! { <th aria-hidden="true" data-col-spacer="start" colspan=move || lineup.sides.get().0 class="p-0" /> }
                .into_any()
        }
        Cell::After => {
            view! { <th aria-hidden="true" data-col-spacer="end" colspan=move || lineup.sides.get().1 class="p-0" /> }
                .into_any()
        }
        Cell::Fill => {
            let class = move || if grid.layout().header_background { "p-0 bg-muted" } else { "p-0" };
            let style = move || grid.fill_width();
            view! { <th aria-hidden="true" data-slot="data-grid-table-fill-head-cell" style=style class=class /> }
                .into_any()
        }
    };
    view! {
        <thead class=head_class>
            <tr aria-rowindex=move || grid.has_sheet().then_some("1") class=row_class>
                <For each=move || lineup.cells.get() key=Clone::clone children=cell />
            </tr>
        </thead>
    }
}

fn head_cell(grid: DataGridContext, looks: Memo<Looks>, id: String, dragging: Dragging) -> impl IntoView {
    let item = dragging.column(id.clone());
    let id = StoredValue::new(id);
    let column = move || id.with_value(|id| grid.table.column(id));
    let sort = move || {
        let column = column()?;
        match column.sorted() {
            Some(SortDirection::Ascending) => Some("ascending"),
            Some(SortDirection::Descending) => Some("descending"),
            None => column.can_sort().then_some("none"),
        }
    };
    let outer = move || {
        let edge = id.with_value(|id| {
            grid.spot(id, |spot| match spot.pinned {
                Some(PinSide::Start) if spot.first_there => Some("start"),
                Some(PinSide::End) if spot.last_there => Some("end"),
                _ => None,
            })
        });
        edge.flatten()
    };
    let resizable =
        Memo::new(move |_| grid.layout().columns_resizable && column().is_some_and(|column| column.can_resize()));
    let content = move || column().map(|column| column.header_content());
    let handle = move || resizable.get().then(|| resize_handle(grid, id.get_value()));
    view! {
        <th
            scope="col"
            aria-sort=sort
            aria-colindex=move || id.with_value(|id| column_rank(grid, id))
            data-col-id=id.get_value()
            data-header-id=id.get_value()
            data-header-depth="0"
            data-pinned=move || read(looks, id, |look| look.pinned)
            data-outer-pinned-col=outer
            data-last-col=move || read(looks, id, |look| look.last)
            style=move || match item {
                Some(item) => head_drag_style(grid, item, id, look_style(looks, id)),
                None => look_style(looks, id),
            }
            class=move || look_class(looks, id)
            {..tracked(item)}
        >
            {match item {
                Some(item) => {
                    view! {
                        <div class="flex items-center justify-start gap-0.5">
                            {move || column().filter(|column| column.can_drag()).map(|_| column_grip(grid, item))}
                            <div class="grow">{content}</div>
                            {handle}
                        </div>
                    }
                        .into_any()
                }
                None => view! { {content} {handle} }.into_any(),
            }}
        </th>
    }
}

/// Rang d'une colonne annoncé aux lecteurs d'écran, dans un tableau à sélection de cellules.
fn column_rank(grid: DataGridContext, id: &str) -> Option<usize> {
    let columns = grid.has_sheet().then(|| grid.table.visible_columns())?;
    Some(columns.iter().position(|column| column.id() == id)? + 1)
}

// ------------------------------------------------------------------ lignes

fn body_class(grid: DataGridContext) -> String {
    let rounded = grid.layout().row_rounded;
    grid.classes.with(|parts| {
        classes(&[
            (
                rounded,
                "style-vega:[&_td:first-child]:rounded-l-lg style-nova:[&_td:first-child]:rounded-l-lg style-maia:[&_td:first-child]:rounded-l-2xl style-lyra:[&_td:first-child]:rounded-l-none style-mira:[&_td:first-child]:rounded-l-lg style-luma:[&_td:first-child]:rounded-l-3xl style-sera:[&_td:first-child]:rounded-l-none style-rhea:[&_td:first-child]:rounded-l-2xl",
            ),
            (
                rounded,
                "style-vega:[&_td:last-child]:rounded-r-lg style-nova:[&_td:last-child]:rounded-r-lg style-maia:[&_td:last-child]:rounded-r-2xl style-lyra:[&_td:last-child]:rounded-r-none style-mira:[&_td:last-child]:rounded-r-lg style-luma:[&_td:last-child]:rounded-r-3xl style-sera:[&_td:last-child]:rounded-r-none style-rhea:[&_td:last-child]:rounded-r-2xl",
            ),
            (true, &parts.body),
        ])
    })
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Skeleton(usize),
    Spinner,
    Empty,
    Rows,
}

/// Lignes épinglées qui touchent les autres lignes : une ombre les en sépare.
#[derive(Clone, Default, PartialEq)]
struct Seams {
    top: Option<String>,
    bottom: Option<String>,
}

#[derive(Clone, PartialEq)]
struct Shown {
    ids: Arc<Vec<String>>,
    seams: Seams,
}

impl Shown {
    fn read(grid: DataGridContext, dragging: Dragging) -> Self {
        let table = grid.table;
        let ids = |rows: Vec<GridRow>| rows.iter().map(|row| row.id().to_string()).collect::<Vec<_>>();
        if !grid.layout().rows_pinnable || dragging.is_on() {
            return Self { ids: Arc::new(ids(table.page_rows())), seams: Seams::default() };
        }
        let mut top = ids(table.rows_at(RowEdge::Top));
        let mut center = ids(table.free_rows());
        let mut bottom = ids(table.rows_at(RowEdge::Bottom));
        let seams = Seams {
            top: top.last().filter(|_| !center.is_empty() || !bottom.is_empty()).cloned(),
            bottom: bottom.first().filter(|_| !center.is_empty() || !top.is_empty()).cloned(),
        };
        top.append(&mut center);
        top.append(&mut bottom);
        Self { ids: Arc::new(top), seams }
    }
}

#[component]
fn Body(#[prop(optional)] dragging: Dragging) -> impl IntoView {
    let grid = use_data_grid();
    let shown = Memo::new(move |_| Shown::read(grid, dragging));
    let state = Memo::new(move |_| {
        if grid.is_loading.get() {
            match grid.loading_mode {
                DataGridLoadingMode::Skeleton => return State::Skeleton(grid.table.pagination().get().size),
                DataGridLoadingMode::Spinner if !dragging.is_on() => return State::Spinner,
                DataGridLoadingMode::Spinner => {}
            }
        }
        if shown.with(|shown| shown.ids.is_empty()) { State::Empty } else { State::Rows }
    });
    move || match state.get() {
        State::Skeleton(count) => skeleton(grid, count).into_any(),
        State::Spinner => loading(grid).into_any(),
        State::Empty => view! { <NoRows /> }.into_any(),
        State::Rows => {
            let seams = Memo::new(move |_| shown.with(|shown| shown.seams.clone()));
            let rows = Rows::new(grid, seams, dragging);
            let ids = move || {
                keep_focus();
                shown.with(|shown| shown.ids.to_vec())
            };
            view! { <For each=ids key=Clone::clone children=move |id| body_row(rows, id) /> }.into_any()
        }
    }
}

fn skeleton(grid: DataGridContext, count: usize) -> impl IntoView {
    let looks = grid.looks(Part::Skeleton);
    let class = move || {
        let layout = grid.layout();
        grid.classes.with(|parts| {
            classes(&[
                (true, "hover:bg-muted/40 data-[state=selected]:bg-muted/50"),
                (grid.on_row_click.is_some(), "cursor-pointer"),
                (!layout.striped && layout.row_border, "border-border border-b [&:not(:last-child)>td]:border-b"),
                (layout.cell_border, "*:last:border-e-0"),
                (layout.striped, "odd:bg-muted/90 odd:hover:bg-muted hover:bg-transparent"),
                (true, &parts.body_row),
            ])
        })
    };
    let cell = move |cell: Option<String>| match cell {
        None => fill_cell(grid, "data-grid-table-fill-body-cell").into_any(),
        Some(id) => {
            let id = StoredValue::new(id);
            let content = move || {
                let column = id.with_value(|id| grid.table.column(id))?;
                column.definition.skeleton.as_ref().map(|skeleton| skeleton())
            };
            view! {
                <td
                    data-pinned=move || read(looks, id, |look| look.pinned)
                    data-last-col=move || read(looks, id, |look| look.last)
                    style=move || look_style(looks, id)
                    class=move || look_class(looks, id)
                >
                    {content}
                </td>
            }
            .into_any()
        }
    };
    let row = move |_| {
        view! {
            <tr class=class>
                <For each=move || grid.cells() key=Clone::clone children=cell />
            </tr>
        }
    };
    (0..count).map(row).collect_view()
}

fn loading(grid: DataGridContext) -> impl IntoView {
    view! {
        <tr>
            <td colspan=move || grid.cell_count() class="p-8">
                <div class="flex items-center justify-center">
                    <svg
                        class="text-muted-foreground mr-3 -ml-1 h-5 w-5 animate-spin"
                        xmlns="http://www.w3.org/2000/svg"
                        fill="none"
                        viewBox="0 0 24 24"
                        inner_html=r#"<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle><path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>"#
                    ></svg>
                    {grid.loading_message()}
                </div>
            </td>
        </tr>
    }
}

#[component]
fn NoRows() -> impl IntoView {
    let grid = use_data_grid();
    let slot = Slot::new();
    center_on_screen(slot);
    let message = match grid.custom(|custom| custom.empty_message.clone()) {
        Some(message) => message.run(),
        None => (move || grid.i18n.get().empty).into_any(),
    };
    view! {
        <tr>
            <td colspan=move || grid.cell_count().max(1) class="text-muted-foreground py-6 text-center text-sm">
                <div data-slot="data-grid-table-empty" class="sticky start-0" {..slot.capture()}>
                    {message}
                </div>
            </td>
        </tr>
    }
}

fn fill_cell(grid: DataGridContext, slot: &'static str) -> impl IntoView {
    view! { <td aria-hidden="true" data-slot=slot style=move || grid.fill_width() class="p-0" /> }
}

/// `place` est le rang de la ligne dans un tableau virtuel : ses rayures ne peuvent pas suivre les lignes affichées.
fn row_class(
    grid: DataGridContext,
    pinned: bool,
    seam: Option<RowEdge>,
    status: Option<DataGridRowStatus>,
    place: Option<usize>,
) -> String {
    let layout = grid.layout();
    let tracked = grid.custom(|custom| custom.row_status.is_some());
    let pinned = layout.rows_pinnable && pinned;
    grid.classes.with(|parts| {
        classes(&[
            (true, "hover:bg-muted/40 data-[state=selected]:bg-muted/50"),
            (
                layout.columns_pinnable,
                "hover:[&>td[data-pinned]]:bg-[color-mix(in_oklab,var(--muted)_40%,var(--data-grid-surface,var(--data-grid-card-surface,var(--background))))] data-[state=selected]:[&>td[data-pinned]]:bg-[color-mix(in_oklab,var(--muted)_50%,var(--data-grid-surface,var(--data-grid-card-surface,var(--background))))]",
            ),
            (grid.on_row_click.is_some(), "cursor-pointer"),
            (
                tracked,
                "data-[row-status=deleted]:bg-destructive/5 data-[row-status=deleted]:opacity-60 data-[row-status=dirty]:bg-amber-500/5 data-[row-status=new]:bg-green-500/5 data-[row-status=deleted]:[&_td]:line-through",
            ),
            (
                tracked && layout.columns_pinnable,
                "data-[row-status=deleted]:[&>td[data-pinned]]:bg-[color-mix(in_oklab,var(--destructive)_5%,var(--data-grid-surface,var(--data-grid-card-surface,var(--background))))] data-[row-status=dirty]:[&>td[data-pinned]]:bg-[color-mix(in_oklab,var(--color-amber-500)_5%,var(--data-grid-surface,var(--data-grid-card-surface,var(--background))))] data-[row-status=new]:[&>td[data-pinned]]:bg-[color-mix(in_oklab,var(--color-green-500)_5%,var(--data-grid-surface,var(--data-grid-card-surface,var(--background))))]",
            ),
            (status == Some(DataGridRowStatus::New), &parts.row_new),
            (status == Some(DataGridRowStatus::Dirty), &parts.row_dirty),
            (status == Some(DataGridRowStatus::Deleted), &parts.row_deleted),
            (!layout.striped && layout.row_border, ROW_LINES),
            (layout.cell_border, "*:last:border-e-0"),
            (layout.cell_border, ROW_LINES),
            (layout.striped && place.is_none(), "odd:bg-muted/90 odd:hover:bg-muted hover:bg-transparent"),
            (layout.striped && place.is_some(), "hover:bg-transparent"),
            (layout.striped && place.is_some_and(|place| place % 2 == 0), "bg-muted/90 hover:bg-muted"),
            (pinned, "bg-muted/30 hover:bg-muted/50"),
            (
                seam == Some(RowEdge::Top),
                "[&>td]:shadow-[0_2px_0_rgba(0,0,0,0.03)] dark:[&>td]:shadow-[0_2px_0_rgba(255,255,255,0.06)]",
            ),
            (
                seam == Some(RowEdge::Bottom),
                "[&>td]:shadow-[0_-2px_0_rgba(0,0,0,0.03)] dark:[&>td]:shadow-[0_-2px_0_rgba(255,255,255,0.06)]",
            ),
            (pinned, &parts.row_pinned),
            (true, &parts.body_row),
        ])
    })
}

/// Ce que toutes les lignes ont en commun.
#[derive(Clone, Copy)]
struct Rows {
    grid: DataGridContext,
    looks: Memo<Looks>,
    seams: Memo<Seams>,
    dragging: Dragging,
    lineup: Lineup,
    /// Rang des lignes non épinglées d'un tableau virtuel.
    places: Option<Memo<HashMap<String, usize>>>,
    /// Fenêtre qui retient la hauteur réelle des lignes.
    window: Option<Window>,
}

impl Rows {
    fn new(grid: DataGridContext, seams: Memo<Seams>, dragging: Dragging) -> Self {
        let looks = grid.looks(Part::Body);
        Self { grid, looks, seams, dragging, lineup: Lineup::new(grid, None), places: None, window: None }
    }

    fn place(self, id: &str) -> Option<usize> {
        self.places.and_then(|places| places.with(|places| places.get(id).copied()))
    }
}

fn body_row(rows: Rows, id: String) -> impl IntoView {
    let Rows { grid, seams, dragging, lineup, .. } = rows;
    let table = grid.table;
    let item = dragging.row(id.clone());
    let first = untrack(|| table.row(&id)).expect("ligne affichée absente du tableau");
    // Une ligne retirée garde ses dernières données jusqu'à la disparition de ses cellules.
    let row = Memo::new(move |last: Option<&GridRow>| {
        table.row(first.id()).or_else(|| last.cloned()).unwrap_or_else(|| first.clone())
    });
    let id = StoredValue::new(id);
    let seam = Memo::new(move |_| {
        let is = |row: &Option<String>| id.with_value(|id| row.as_ref() == Some(id));
        seams.with(
            |seams| {
                if is(&seams.top) { Some(RowEdge::Top) } else { is(&seams.bottom).then_some(RowEdge::Bottom) }
            },
        )
    });
    let pinned = Memo::new(move |_| row.with(GridRow::pinned));
    let place = Memo::new(move |_| id.with_value(|id| rows.place(id)));
    let status = Memo::new(move |_| {
        let status = grid.custom(|custom| custom.row_status)?;
        status.run(row.get())
    });
    let selected = Memo::new(move |_| row.with(GridRow::looks_selected));
    let expanded = Memo::new(move |_| row.with(GridRow::is_expanded));
    let cell = move |cell: Cell| match cell {
        Cell::Column(column) => body_cell(rows, row, column, item).into_any(),
        Cell::Fill => fill_cell(grid, "data-grid-table-fill-body-cell").into_any(),
        Cell::Before => {
            view! { <td aria-hidden="true" data-col-spacer="start" colspan=move || lineup.sides.get().0 /> }.into_any()
        }
        Cell::After => {
            view! { <td aria-hidden="true" data-col-spacer="end" colspan=move || lineup.sides.get().1 /> }.into_any()
        }
    };
    let mut extra = tracked(item);
    extra.extend(rows.window.map(|window| windowed::measured(rows, window, id)));
    let detail = move || {
        let content = table.columns().into_iter().find_map(|column| column.definition.expanded.clone())?;
        expanded.get().then(|| {
            let class = move || if grid.layout().row_border { ROW_LINES } else { "" };
            view! {
                <tr class=class>
                    <td colspan=move || grid.cell_count()>{move || content(row.get())}</td>
                </tr>
            }
        })
    };
    let click = move |_| {
        if let Some(on_row_click) = grid.on_row_click {
            on_row_click.run(row.get_untracked());
        }
    };
    view! {
        <tr
            data-state=move || selected.get().then_some("selected")
            aria-rowindex=move || grid.has_sheet().then(|| row.with(GridRow::index) + 2)
            data-row-id=id.get_value()
            data-index=move || place.get()
            data-depth=move || Some(row.with(GridRow::depth)).filter(|depth| *depth > 0)
            data-row-pinned=move || pinned.get().map(RowEdge::as_str)
            data-row-pinned-boundary=move || seam.get().map(RowEdge::as_str)
            data-row-status=move || status.get().map(DataGridRowStatus::as_str)
            data-dragging=move || item.filter(|item| item.is_dragging()).map(|_| "true")
            style=move || item.map(row_drag_style)
            on:click=click
            class=move || row_class(grid, pinned.get().is_some(), seam.get(), status.get(), place.get())
            {..extra}
        >
            <For each=move || lineup.cells.get() key=Clone::clone children=cell />
        </tr>
        {detail}
    }
}

/// Les identifiants de l'appelant peuvent contenir des espaces ou des guillemets.
fn dom_name(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '_' | '-') { c } else { '_' }).collect()
}

fn body_cell(rows: Rows, row: Memo<GridRow>, id: String, held_row: Option<SortItem>) -> impl IntoView {
    let Rows { grid, looks, dragging, lineup, .. } = rows;
    let item = dragging.column(id.clone());
    let id = StoredValue::new(id);
    let status = move || {
        let status = grid.custom(|custom| custom.cell_status)?;
        status.run((row.get(), id.get_value())).map(DataGridCellStatus::as_str)
    };
    let content = move || id.with_value(|id| grid.table.column(id)).map(|column| column.live_content(row.into()));
    let sheet = Memo::new(move |_| grid.has_sheet());
    let here = StoredValue::new(id.with_value(|id| GridCell::new(row.with_untracked(|row| row.id().to_string()), id)));
    let look = Memo::new(move |_| sheet.get().then(|| here.with_value(|here| grid.table.cell_look(here))));
    let is = move |read: fn(&CellLook) -> bool| look.with(|look| look.as_ref().is_some_and(read)).then_some("true");
    let dom_id = move || {
        let start = grid.id.get().filter(|_| sheet.get())?;
        Some(here.with_value(|here| format!("{start}c-{}-{}", dom_name(&here.row), dom_name(&here.column))))
    };
    // La cellule ne coupe plus son contenu, à cause du contour de la sélection : son enveloppe le fait.
    let wraps = Memo::new(move |_| {
        let can_resize = || id.with_value(|id| grid.table.column(id)).is_some_and(|column| column.can_resize());
        sheet.get() && grid.layout().columns_resizable && can_resize()
    });
    let content = move || {
        if !wraps.get() {
            return content.into_any();
        }
        let class = move || match grid.layout().dense {
            true => "-mx-2 -my-1.5 truncate px-2 py-1.5",
            false => "-mx-3 -my-2 truncate px-3 py-2",
        };
        view! { <div class=class>{content}</div> }.into_any()
    };
    let corner = Memo::new(move |_| look.get().is_some_and(|look| look.bottom && look.right));
    let handle = move || {
        let handle = grid.layout().cell_fill_handle.filter(|_| corner.get())?;
        let class = move || {
            grid.classes.with(|parts| {
                cn!(
                    "absolute z-10 cursor-crosshair in-data-[cell-editing]:hidden in-data-[cell-selecting]:hidden",
                    handle.class(),
                    parts.cell_fill_handle
                )
            })
        };
        Some(view! { <span data-slot="data-grid-cell-fill-handle" class=class></span> })
    };
    view! {
        <td
            id=dom_id
            aria-colindex=move || id.with_value(|id| column_rank(grid, id))
            aria-selected=move || look.get().map(|look| if look.selected { "true" } else { "false" })
            data-col-id=move || sheet.get().then(|| id.get_value())
            data-cell-selected=move || is(|look| look.selected)
            data-cell-focused=move || is(|look| look.focused)
            data-cell-edge-top=move || is(|look| look.top)
            data-cell-edge-right=move || is(|look| look.right)
            data-cell-edge-bottom=move || is(|look| look.bottom)
            data-cell-edge-left=move || is(|look| look.left)
            data-pinned=move || read(looks, id, |look| look.pinned)
            data-last-col=move || read(looks, id, |look| look.last)
            data-cell-status=status
            data-column-index=move || id.with_value(|id| lineup.place(grid, id))
            style=move || match item {
                Some(item) => cell_drag_style(grid, item, id, look_style(looks, id)),
                None => look_style(looks, id),
            }
            class=move || look_class(looks, id)
            {..tracked(item)}
        >
            {content}
            {handle}
            {held_row.map(|item| row_marks(grid, dragging, item, row, id))}
        </td>
    }
}

// ------------------------------------------------------------------ pied

#[component]
pub fn DataGridTableFootRow(children: Children) -> impl IntoView {
    let grid = use_data_grid();
    let class = move || {
        let layout = grid.layout();
        let filled = layout.columns_resizable && (layout.columns_pinnable || !grid.table.has_end_pinned());
        classes(&[
            (
                layout.footer_background,
                "bg-muted/40 dark:bg-[color:var(--data-grid-surface,var(--data-grid-card-surface,var(--background)))]",
            ),
            (layout.row_border, ROW_LINES),
            (layout.cell_border, "*:last:border-e-0"),
            (layout.cell_border && filled, "[&>td:has(+td[data-slot=data-grid-table-fill-foot-cell])]:border-e-0"),
        ])
    };
    let resizable = Memo::new(move |_| grid.layout().columns_resizable);
    view! {
        <tr data-slot="data-grid-table-foot-row" class=class>
            {children()}
            {move || resizable.get().then(|| fill_cell(grid, "data-grid-table-fill-foot-cell"))}
        </tr>
    }
}

#[component]
pub fn DataGridTableFootRowCell(
    /// Nombre de colonnes couvertes.
    #[prop(into, optional)]
    col_span: MaybeProp<usize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let grid = use_data_grid();
    let class = move || {
        let layout = grid.layout();
        classes(&[
            (true, "text-secondary-foreground/80 align-middle font-medium"),
            (true, if layout.dense { "px-2 py-1.5" } else { "px-3 py-2" }),
            (
                layout.footer_background,
                "bg-muted/40 dark:bg-[color:var(--data-grid-surface,var(--data-grid-card-surface,var(--background)))]",
            ),
            (layout.cell_border, "border-e"),
            (true, &class.get().unwrap_or_default()),
        ])
    };
    view! {
        <td colspan=move || col_span.get() class=class>
            {children.map(|children| children())}
        </td>
    }
}

// ------------------------------------------------------------------ ajout d'une ligne

#[component]
fn AddRow() -> impl IntoView {
    let grid = use_data_grid();
    let on_row_create = grid.on_row_create?;
    let create = move |ev: MouseEvent| {
        let button = current_of(&ev);
        let table = button.as_ref().and_then(|button| closest(button, "table"));
        on_row_create.run(());
        // Le bouton disparaît souvent au profit d'une ligne de saisie : le focus revient alors au tableau.
        let restore = move || {
            let (Some(button), Some(table)) = (button, table) else { return };
            let lost = active_element().is_none_or(|el| el == body());
            if !button.is_connected() && table.is_connected() && table.tab_index() >= 0 && lost {
                focus(&table, false);
            }
        };
        set_timeout(restore, std::time::Duration::ZERO);
    };
    let row_class = move || {
        grid.classes.with(|parts| cn!("hover:bg-muted/40 [thead+tbody_&:first-child]:border-t", parts.row_create))
    };
    let button_class = Signal::derive(move || {
        cn!(
            "text-muted-foreground flex w-full items-center justify-start rounded-none px-3",
            if grid.layout().dense { "h-8 px-2" } else { "h-9" }
        )
    });
    let label = match grid.custom(|custom| custom.row_create_label.clone()) {
        Some(label) => label.run(),
        None => (move || grid.i18n.get().row_create).into_any(),
    };
    Some(view! {
        <tr data-slot="data-grid-table-add-row" class=row_class>
            <td colspan=move || grid.cell_count() class="p-0">
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm class=button_class on:click=create>
                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                    {label}
                </Button>
            </td>
        </tr>
    })
}
