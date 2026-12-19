//! Sélection de cellules à la manière d'un tableur : d'après `data-grid-cell-selection.tsx` (MIT, ReUI).

mod clipboard;
mod editor;
mod fill;
mod keys;
mod pointer;

use super::sizing::{VIEWPORT, closest};
use super::{DataGridContext, use_data_grid};
use crate::cn;
use crate::components::button::Button;
use crate::components::generated::{ButtonSize, ButtonVariant};
use crate::overlay::dom::{Listener, Slot, Timer, focus, hold, query_all, set_scroll};
use crate::table::{CellBounds, CellValue, DataTable, GridCell, GridColumn, GridRow, Places};
pub use clipboard::{data_grid_clipboard_text, parse_data_grid_clipboard_text};
pub(super) use editor::cell_editor;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
pub(super) use pointer::select_with_pointer;
use send_wrapper::SendWrapper;
use std::collections::HashSet;

/// Nombre d'essais, espacés de 32 ms, pour atteindre une ligne qui vient d'être créée.
const TRIES: u32 = 12;
const FOCUSED: &str = "td[data-cell-focused]";
const ROWS: &str = "tbody tr[data-row-id]";

// ------------------------------------------------------------------ réglages et évènements

/// Étendue de la sélection de cellules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataGridCellSelectionMode {
    /// Une ou plusieurs plages.
    #[default]
    Range,
    /// Une cellule à la fois.
    Single,
}

/// Aspect de la poignée de recopie, dans le coin de la sélection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataGridFillHandle {
    /// Point placé à l'intérieur de la cellule.
    Dot,
    /// Anneau à cheval sur le coin.
    Ring,
    /// Petit carré plein.
    Square,
}

impl DataGridFillHandle {
    pub(super) const fn class(self) -> &'static str {
        match self {
            Self::Dot => "bg-primary border-background end-0 bottom-0 size-[9px] rounded-full border",
            Self::Ring => {
                "border-primary bg-background -end-[5px] -bottom-[5px] size-[11px] rounded-full border-2 in-[td:has(+[data-slot=data-grid-table-fill-body-cell]+td[data-pinned])]:end-0 in-[td:has(+[data-slot=data-grid-table-fill-body-cell]:last-child)]:end-0 in-[td:has(+td[data-pinned])]:end-0 in-[td:last-child]:end-0 in-[tr:last-child]:bottom-0"
            }
            Self::Square => "bg-primary end-0 bottom-0 size-[5px]",
        }
    }
}

/// Geste à l'origine d'une modification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataGridCellsSource {
    Paste,
    Cut,
    Clear,
    Fill,
    Edit,
}

/// Nouvelle valeur d'une cellule.
#[derive(Clone)]
pub struct DataGridCellChange {
    pub row: GridRow,
    pub column: String,
    pub previous: CellValue,
    pub value: CellValue,
}

/// Raison d'un refus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataGridCellRefusal {
    /// La cellule ne se modifie pas.
    ReadOnly,
    /// La colonne n'a pas compris le texte.
    Invalid,
}

/// Texte qui n'a pas pu être écrit.
#[derive(Clone, Debug, PartialEq)]
pub struct DataGridCellRejection {
    pub cell: GridCell,
    pub raw: String,
    pub reason: DataGridCellRefusal,
}

/// Modification demandée par l'utilisateur. Le tableau n'écrit rien lui-même : l'appelant met ses données à jour.
#[derive(Clone)]
pub struct DataGridCellsChange {
    pub source: DataGridCellsSource,
    pub changes: Vec<DataGridCellChange>,
    pub rejected: Vec<DataGridCellRejection>,
}

impl DataGridCellsChange {
    /// Modification inverse, pour annuler. L'inverse de l'inverse rétablit.
    pub fn inverse(&self) -> Self {
        let swap = |change: &DataGridCellChange| DataGridCellChange {
            value: change.previous.clone(),
            previous: change.value.clone(),
            ..change.clone()
        };
        Self { source: self.source, changes: self.changes.iter().map(swap).collect(), rejected: Vec::new() }
    }
}

/// Demande de modification d'une cellule dont la colonne n'a pas de champ de saisie.
#[derive(Clone)]
pub struct DataGridCellEditRequest {
    pub row: GridRow,
    pub column: String,
    pub previous: CellValue,
    /// Caractère tapé sur la cellule. Absent avec Entrée, F2 ou un double clic.
    pub initial_text: Option<String>,
}

/// État de la sélection de cellules.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataGridCellSnapshot {
    pub focused: Option<GridCell>,
    pub bounds: Vec<CellBounds>,
    /// Rectangle de la dernière plage.
    pub active: Option<CellBounds>,
    /// Cellules sélectionnées que le tableau montre.
    pub visible_count: usize,
}

/// Cellules copiées ou coupées.
#[derive(Clone, Debug, PartialEq)]
pub struct DataGridCellsCopy {
    /// Texte écrit dans le presse-papiers : une tabulation entre les cellules.
    pub text: String,
    pub cells: Vec<Vec<String>>,
    pub cut: bool,
}

#[derive(Clone, Copy, Default)]
pub(super) struct SheetEvents {
    pub change: Option<Callback<DataGridCellsChange>>,
    pub edit: Option<Callback<DataGridCellEditRequest>>,
    pub select: Option<Callback<DataGridCellSnapshot>>,
    pub copy: Option<Callback<DataGridCellsCopy>>,
}

impl SheetEvents {
    fn change(self, change: Option<DataGridCellsChange>) {
        if let Some((on_change, change)) = self.change.zip(change) {
            on_change.run(change);
        }
    }
}

// ------------------------------------------------------------------ état partagé

#[derive(Clone, Copy)]
pub(super) struct Sheet {
    pub events: SheetEvents,
    /// Partie du tableau qui porte les lignes, une fois `DataGridCellSelection` en place.
    viewport: Slot,
    /// Vrai si le tableau reçoit le focus et les touches.
    pub keyboard: RwSignal<bool>,
    session: RwSignal<Option<editor::Session>>,
    fill: StoredValue<Option<SendWrapper<Vec<Listener>>>>,
    retry: Timer,
    /// Vrai du premier appui au relâchement.
    selecting: StoredValue<bool>,
}

impl Sheet {
    pub fn new(events: SheetEvents) -> Self {
        Self {
            events,
            viewport: Slot::new(),
            keyboard: RwSignal::new(false),
            session: RwSignal::new(None),
            fill: StoredValue::new(None),
            retry: Timer::new(),
            selecting: StoredValue::new(false),
        }
    }
}

// ------------------------------------------------------------------ recherche dans la page

/// Le tableau porte `role="grid"` : c'est lui qui a le focus, et qui désigne la cellule active aux lecteurs d'écran.
fn focus_target(viewport: &HtmlElement) -> HtmlElement {
    find(viewport, "table[data-slot=\"data-grid-table\"]").unwrap_or_else(|| viewport.clone())
}

fn find(root: &HtmlElement, selector: &str) -> Option<HtmlElement> {
    root.query_selector(selector).ok().flatten()?.dyn_into().ok()
}

fn cell_element(viewport: &HtmlElement, cell: &GridCell) -> Option<HtmlElement> {
    let (row, column) = (web_sys::css::escape(&cell.row), web_sys::css::escape(&cell.column));
    find(viewport, &format!("tr[data-row-id=\"{row}\"] td[data-col-id=\"{column}\"]"))
}

/// Cellule que montre cet élément.
fn cell_of(element: &HtmlElement) -> Option<GridCell> {
    let row = closest(element, "tr[data-row-id]")?.get_attribute("data-row-id")?;
    Some(GridCell { row, column: element.get_attribute("data-col-id")? })
}

fn shown_ids(viewport: &HtmlElement) -> Vec<String> {
    query_all(viewport, ROWS).iter().filter_map(|row| row.get_attribute("data-row-id")).collect()
}

fn scroll_to(element: Option<&HtmlElement>) {
    let Some(element) = element else { return };
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_block(web_sys::ScrollLogicalPosition::Nearest);
    options.set_inline(web_sys::ScrollLogicalPosition::Nearest);
    options.set_behavior(web_sys::ScrollBehavior::Instant);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

/// Désigne la cellule active aux lecteurs d'écran.
fn name_active_cell(viewport: &HtmlElement) {
    let target = focus_target(viewport);
    let _ = match find(viewport, FOCUSED).map(|cell| cell.id()).filter(|id| !id.is_empty()) {
        Some(id) => target.set_attribute("aria-activedescendant", &id),
        None => target.remove_attribute("aria-activedescendant"),
    };
}

/// Les attributs de la nouvelle cellule active ne sont posés qu'après l'évènement en cours.
fn name_active_cell_soon(viewport: &HtmlElement) {
    let viewport = viewport.clone();
    request_animation_frame(move || name_active_cell(&viewport));
}

/// Premier élément qui défile vraiment, en remontant.
fn scroller(viewport: &HtmlElement) -> Option<HtmlElement> {
    let mut element = Some(viewport.clone());
    while let Some(at) = element {
        if at.scroll_height() > at.client_height() {
            return Some(at);
        }
        element = at.parent_element().and_then(|parent| parent.dyn_into().ok());
    }
    None
}

/// Amène une cellule à l'écran, la cellule active par défaut. `place` donne le rang visé et le nombre de lignes, pour
/// une ligne qu'un tableau virtuel n'affiche pas encore.
fn follow(viewport: &HtmlElement, place: Option<(usize, usize)>, cell: Option<GridCell>) {
    let viewport = viewport.clone();
    let wanted = move |viewport: &HtmlElement| match &cell {
        Some(cell) => cell_element(viewport, cell),
        None => find(viewport, FOCUSED),
    };
    request_animation_frame(move || {
        let cell = wanted(&viewport);
        name_active_cell(&viewport);
        let Some((row, count)) = place.filter(|(_, count)| cell.is_none() && *count > 0) else {
            return scroll_to(cell.as_ref());
        };
        let Some(scroller) = scroller(&viewport) else { return };
        let height = f64::from(scroller.scroll_height());
        set_scroll(&scroller, (row as f64 + 0.5) / count as f64 * height - f64::from(scroller.client_height()) / 2.0);
        request_animation_frame(move || {
            scroll_to(wanted(&viewport).as_ref());
            name_active_cell(&viewport);
        });
    });
}

// ------------------------------------------------------------------ calculs communs

/// Lignes que le tableau montre. Aucune liste quand la page les contient toutes.
struct Shown(Option<HashSet<String>>);

impl Shown {
    fn read(table: DataTable, viewport: Option<&HtmlElement>) -> Self {
        Self(viewport.and_then(|viewport| {
            let rows = table.page_rows();
            if rows.len() == table.places().with(|places| places.rows.len()) {
                return None;
            }
            let mut shown: HashSet<String> = rows.iter().map(|row| row.id().to_string()).collect();
            shown.extend(shown_ids(viewport));
            Some(shown)
        }))
    }

    fn has(&self, row: &GridRow) -> bool {
        self.0.as_ref().is_none_or(|shown| shown.contains(row.id()))
    }
}

/// Rectangle de la dernière plage : celui qui contient la cellule active.
fn active_bounds(table: DataTable) -> Option<CellBounds> {
    let bounds = table.cell_bounds();
    let place = table
        .focused_cell()
        .and_then(|(row, column)| table.places().with(|places| places.of(&GridCell::new(row.id(), column.id()))));
    let active = place.and_then(|(row, column)| bounds.iter().find(|bound| bound.contains(row, column)).copied());
    active.or_else(|| bounds.last().copied())
}

/// Coin de la dernière plage opposé à la cellule active.
fn far_corner(table: DataTable) -> Option<GridCell> {
    let (row, column) = table.focused_cell()?;
    let bound = active_bounds(table)?;
    table.places().with(|places| {
        let (at_row, at_column) = (places.row(row.id()), places.column(column.id()));
        let far_row = if at_row == Some(bound.top) { bound.bottom } else { bound.top };
        let far_column = if at_column == Some(bound.left) { bound.right } else { bound.left };
        let far_row = places.rows.get(far_row).unwrap_or(&row).id();
        Some(GridCell::new(far_row, places.columns.get(far_column).unwrap_or(&column).id()))
    })
}

/// Colonnes d'un rectangle dont les cellules se sélectionnent.
fn columns_in<'a>(places: &'a Places, bound: &CellBounds) -> impl Iterator<Item = &'a GridColumn> + use<'a> {
    places.columns.iter().take(bound.right + 1).skip(bound.left).filter(|column| column.can_select_cells())
}

fn rows_in<'a>(
    places: &'a Places,
    bound: &CellBounds,
    shown: &'a Shown,
) -> impl Iterator<Item = &'a GridRow> + use<'a> {
    places.rows.iter().take(bound.bottom + 1).skip(bound.top).filter(|row| shown.has(row))
}

impl DataGridContext {
    pub(super) fn has_sheet(self) -> bool {
        self.layout().cell_selection
    }

    fn selects_ranges(self) -> bool {
        self.layout.with_untracked(|layout| layout.cell_selection_mode) == DataGridCellSelectionMode::Range
    }

    fn snapshot(self, viewport: &HtmlElement) -> DataGridCellSnapshot {
        let table = self.table;
        let bounds = table.cell_bounds();
        let shown = Shown::read(table, Some(viewport));
        let count = |bound: &CellBounds| {
            table.places().with(|places| rows_in(places, bound, &shown).count() * columns_in(places, bound).count())
        };
        DataGridCellSnapshot {
            focused: table.focused_cell().map(|(row, column)| GridCell::new(row.id(), column.id())),
            active: active_bounds(table),
            visible_count: bounds.iter().map(count).sum(),
            bounds,
        }
    }

    /// Ouvre la saisie de la cellule active : le champ du tableau, celui de l'appelant, ou à défaut le contrôle que la
    /// cellule contient. Faux si rien ne s'ouvre.
    fn request_edit(self, viewport: &HtmlElement, typed: Option<String>) -> bool {
        let Some((row, column)) = untrack(|| self.table.focused_cell()) else { return false };
        if let Some(edit) = column.writable(&row) {
            if let Some(control) = edit.editor {
                let baseline = column.cell_text(&row);
                self.sheet.session.set(Some(editor::Session {
                    cell: GridCell::new(row.id(), column.id()),
                    control,
                    initial: typed.unwrap_or_else(|| baseline.clone()),
                    baseline,
                    label: column.label(),
                }));
                return true;
            }
            if let Some(on_edit) = self.sheet.events.edit {
                let (previous, column) = (column.value(&row), column.id().to_string());
                on_edit.run(DataGridCellEditRequest { row, column, previous, initial_text: typed });
                return true;
            }
        }
        // Une lettre tapée ne doit pas déclencher un bouton.
        if typed.is_some() {
            return false;
        }
        const CONTROLS: [&str; 4] = [
            "[role=\"combobox\"]",
            "select",
            "input, textarea",
            "button, a, [role=\"checkbox\"], [tabindex]:not([tabindex=\"-1\"])",
        ];
        let Some(cell) = find(viewport, FOCUSED) else { return false };
        let Some(control) = CONTROLS.into_iter().find_map(|control| find(&cell, control)) else { return false };
        focus(&control, false);
        control.click();
        true
    }

    /// Rejoint une cellule, en attendant que sa ligne existe.
    fn reach(self, cell: GridCell, edit: bool, tries: u32) {
        let Some(viewport) = self.sheet.viewport.peek().filter(|viewport| viewport.is_connected()) else { return };
        let Some(element) = cell_element(&viewport, &cell) else {
            if tries > 0 {
                self.sheet.retry.start(32.0, move || self.reach(cell, edit, tries - 1));
            }
            return;
        };
        self.table.focus_cell(cell);
        let target = focus_target(&viewport);
        focus(&target, false);
        if !element.id().is_empty() {
            let _ = target.set_attribute("aria-activedescendant", &element.id());
        }
        scroll_to(Some(&element));
        if edit {
            self.edit_when_active(element, TRIES);
        }
    }

    fn edit_when_active(self, cell: HtmlElement, tries: u32) {
        let Some(viewport) = self.sheet.viewport.peek().filter(|_| cell.is_connected()) else { return };
        if cell.has_attribute("data-cell-focused") {
            self.request_edit(&viewport, None);
        } else if tries > 0 {
            self.sheet.retry.start(32.0, move || self.edit_when_active(cell, tries - 1));
        }
    }
}

// ------------------------------------------------------------------ composants

/// Commandes de la sélection de cellules. À créer, puis à donner à [`DataGridCellSelection`].
///
/// ```ignore
/// let cells = DataGridCellSelectionApi::new();
/// let add = move |_| {
///     rows.update(|rows| rows.push(Product::new("p8")));
///     cells.focus_cell(GridCell::new("p8", "name"));
/// };
/// ```
#[derive(Clone, Copy)]
pub struct DataGridCellSelectionApi(StoredValue<Option<DataGridContext>>);

impl Default for DataGridCellSelectionApi {
    fn default() -> Self {
        Self::new()
    }
}

impl DataGridCellSelectionApi {
    pub fn new() -> Self {
        Self(StoredValue::new(None))
    }

    fn grid(self) -> Option<DataGridContext> {
        self.0.try_get_value().flatten()
    }

    /// Choisit une cellule et lui donne le focus, en attendant quelques instants sa ligne si elle vient d'être créée.
    pub fn focus_cell(self, cell: GridCell) {
        if let Some(grid) = self.grid() {
            grid.sheet.retry.clear();
            grid.reach(cell, false, TRIES);
        }
    }

    /// Comme [`focus_cell`](Self::focus_cell), puis ouvre la saisie.
    pub fn edit_cell(self, cell: GridCell) {
        if let Some(grid) = self.grid() {
            grid.sheet.retry.clear();
            grid.reach(cell, true, TRIES);
        }
    }

    pub fn clear_selection(self) {
        if let Some(grid) = self.grid() {
            grid.table.clear_cells();
            if let Some(viewport) = grid.sheet.viewport.peek() {
                name_active_cell_soon(&viewport);
            }
        }
    }

    /// Amène une cellule affichée à l'écran, sans déplacer le focus.
    pub fn scroll_to_cell(self, cell: GridCell) {
        if let Some(viewport) = self.grid().and_then(|grid| grid.sheet.viewport.peek()) {
            scroll_to(cell_element(&viewport, &cell).as_ref());
        }
    }

    /// Cellules que copierait Ctrl+C : celles de la dernière plage.
    pub fn selected_cells(self) -> Option<DataGridCellsCopy> {
        let grid = self.grid()?;
        untrack(|| clipboard::copied(grid.table, grid.sheet.viewport.peek().as_ref(), false))
    }

    /// Modification qui viderait les cellules sélectionnées. `None` si aucune ne se modifie.
    pub fn cleared_cells(self) -> Option<DataGridCellsChange> {
        let grid = self.grid()?;
        let viewport = grid.sheet.viewport.peek();
        untrack(|| clipboard::cleared(grid.table, viewport.as_ref(), DataGridCellsSource::Clear, false))
    }
}

/// Clavier, presse-papiers, saisie et recopie d'un tableau à sélection de cellules. Se place dans `DataGridContainer`,
/// à côté du tableau, et demande `cell_selection: true` dans les réglages.
#[component]
pub fn DataGridCellSelection(
    #[prop(optional, into)] api: Option<DataGridCellSelectionApi>,
    /// Copier, couper et coller.
    #[prop(default = true)]
    clipboard: bool,
    /// Flèches, Début, Fin, Page, Entrée, F2, Tab, Ctrl+A, Suppr, Échap, et saisie en tapant sur une cellule.
    #[prop(default = true)]
    keyboard: bool,
) -> impl IntoView {
    let grid = use_data_grid();
    let sheet = grid.sheet;
    let anchor = Slot::new();
    let enabled = Memo::new(move |_| grid.has_sheet());
    Effect::new(move |_| {
        let Some(anchor) = anchor.get().filter(|_| enabled.get()) else { return };
        let root = closest(&anchor, "[data-slot=\"data-grid\"]")
            .or_else(|| anchor.parent_element().and_then(|parent| parent.dyn_into().ok()));
        let Some(root) = root else { return };
        // Un en-tête placé à part a son propre cadre : seul celui des lignes compte.
        let frames = query_all(&root, VIEWPORT);
        let body = frames.iter().find(|frame| find(frame, "[data-slot=\"data-grid-table-body\"]").is_some());
        let Some(viewport) = body.or_else(|| frames.first()).cloned() else { return };

        let mut listeners = pointer::listen_to(grid, &viewport);
        if clipboard {
            listeners.extend(clipboard::listen_to(grid, &viewport));
        }
        if keyboard {
            listeners.push(keys::listen_to(grid, &viewport, clipboard));
        }
        hold(listeners);
        sheet.keyboard.set(keyboard);
        sheet.viewport.set(Some(viewport));
        if let Some(api) = api {
            api.0.set_value(Some(grid));
        }
        on_cleanup(move || {
            if let Some(viewport) = sheet.viewport.peek() {
                let _ = viewport.remove_attribute("data-cell-selecting");
                let _ = focus_target(&viewport).remove_attribute("aria-activedescendant");
            }
            sheet.retry.clear();
            sheet.viewport.set(None);
            sheet.keyboard.try_set(false);
            sheet.session.try_set(None);
            sheet.fill.try_set_value(None);
            if let Some(api) = api {
                api.0.try_set_value(None);
            }
        });
    });
    Effect::watch(
        move || grid.table.cell_selection().track(),
        move |_, _, _| {
            if let Some((on_select, viewport)) = sheet.events.select.zip(sheet.viewport.peek()) {
                on_select.run(untrack(|| grid.snapshot(&viewport)));
            }
        },
        false,
    );
    view! { <span hidden data-slot="data-grid-cell-selection" {..anchor.capture()} /> }
}

/// Barre d'actions groupées, affichée en bas du tableau tant que des lignes sont sélectionnées.
#[component]
pub fn DataGridSelectionBar(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Texte selon le nombre de lignes, « 3 selected » par défaut.
    #[prop(into, optional)]
    label: Option<Callback<usize, String>>,
    /// Texte du bouton qui vide la sélection, « Clear » par défaut.
    #[prop(into, optional)]
    clear_label: MaybeProp<String>,
    /// Appelé après l'effacement de la sélection.
    #[prop(into, optional)]
    on_clear: Option<Callback<()>>,
    children: ChildrenFn,
) -> impl IntoView {
    let table = use_data_grid().table;
    let count = Memo::new(move |_| table.selected_rows().len());
    let shown = Memo::new(move |_| count.get() > 0);
    let children = StoredValue::new(children);
    let clear = move |_| {
        table.row_selection().update(|rows| rows.clear());
        if let Some(on_clear) = on_clear {
            on_clear.run(());
        }
    };
    let text = move || match label {
        Some(label) => label.run(count.get()),
        None => format!("{} selected", count.get()),
    };
    let class = move || {
        cn!(
            "bg-background style-vega:rounded-lg style-nova:rounded-lg style-maia:rounded-2xl style-lyra:rounded-none style-mira:rounded-lg style-luma:rounded-3xl style-sera:rounded-none style-rhea:rounded-2xl sticky inset-x-0 bottom-4 z-40 mx-auto flex w-fit max-w-[calc(100%-2rem)] flex-wrap items-center gap-3 border px-4 py-2.5 shadow-lg",
            class.get().unwrap_or_default()
        )
    };
    let bar = move || {
        view! {
            <div data-slot="data-grid-selection-bar" class=class>
                <span class="text-foreground text-sm font-medium">{text}</span>
                <div class="flex flex-1 flex-wrap items-center justify-end gap-2.5">
                    {children.with_value(|children| children())}
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on:click=clear>
                        {move || clear_label.get().unwrap_or_else(|| "Clear".to_string())}
                    </Button>
                </div>
            </div>
        }
    };
    move || shown.get().then(bar)
}
