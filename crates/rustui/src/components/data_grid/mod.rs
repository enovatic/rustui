//! Tableau de données : d'après `data-grid` de ReUI (MIT). Le moteur est dans [`crate::DataTable`].

mod cells;
mod dnd;
mod filter;
mod header;
mod i18n;
mod looks;
mod pagination;
mod resize;
mod scroll;
mod sheet;
mod sizing;
mod table;
mod visibility;

use crate::behavior::auto_id;
use crate::cn;
use crate::table::{DataTable, GridColumn, GridRow, PinSide};
pub use cells::*;
pub use dnd::*;
pub use filter::*;
pub use header::*;
pub use i18n::*;
use leptos::context::Provider;
use leptos::prelude::*;
pub use pagination::*;
pub use scroll::*;
pub use sheet::{
    DataGridCellChange, DataGridCellEditRequest, DataGridCellRefusal, DataGridCellRejection, DataGridCellSelection,
    DataGridCellSelectionApi, DataGridCellSelectionMode, DataGridCellSnapshot, DataGridCellsChange, DataGridCellsCopy,
    DataGridCellsSource, DataGridFillHandle, DataGridSelectionBar, data_grid_clipboard_text,
    parse_data_grid_clipboard_text,
};
use sheet::{Sheet, SheetEvents};
use sizing::{AutoSize, Drag};
use std::sync::Arc;
pub use table::*;
pub use visibility::*;

/// Apparence et fonctions du tableau.
///
/// ```
/// # use rustui::DataGridLayout;
/// let layout = DataGridLayout { dense: true, cell_border: true, ..Default::default() };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DataGridLayout {
    pub dense: bool,
    /// Traits entre les colonnes.
    pub cell_border: bool,
    /// Traits entre les lignes.
    pub row_border: bool,
    pub row_rounded: bool,
    /// Une ligne sur deux est teintée.
    pub striped: bool,
    pub header_background: bool,
    pub footer_background: bool,
    pub header_border: bool,
    /// L'en-tête reste visible pendant le défilement.
    pub header_sticky: bool,
    pub width: DataGridWidth,
    /// Propose la liste des colonnes dans le menu d'une colonne.
    pub columns_visibility: bool,
    pub columns_resizable: bool,
    pub resize_mode: DataGridResizeMode,
    pub columns_pinnable: bool,
    /// Propose de déplacer une colonne dans son menu.
    pub columns_movable: bool,
    pub columns_draggable: bool,
    pub rows_draggable: bool,
    pub rows_pinnable: bool,
    /// Sélection de cellules comme dans un tableur. Le clavier et le presse-papiers viennent de
    /// [`DataGridCellSelection`].
    pub cell_selection: bool,
    pub cell_selection_mode: DataGridCellSelectionMode,
    /// Poignée qui recopie la sélection vers les cellules voisines.
    pub cell_fill_handle: Option<DataGridFillHandle>,
    /// Un clic sur la cellule active ouvre sa saisie, au lieu d'un double clic.
    pub cell_edit_on_click: bool,
    /// Entrée valide la saisie puis descend d'une ligne.
    pub cell_edit_enter_advance: bool,
}

impl Default for DataGridLayout {
    fn default() -> Self {
        Self {
            dense: false,
            cell_border: false,
            row_border: true,
            row_rounded: false,
            striped: false,
            header_background: false,
            footer_background: false,
            header_border: true,
            header_sticky: false,
            width: DataGridWidth::Fixed,
            columns_visibility: false,
            columns_resizable: false,
            resize_mode: DataGridResizeMode::OnEnd,
            columns_pinnable: false,
            columns_movable: false,
            columns_draggable: false,
            rows_draggable: false,
            rows_pinnable: false,
            cell_selection: false,
            cell_selection_mode: DataGridCellSelectionMode::Range,
            cell_fill_handle: None,
            cell_edit_on_click: false,
            cell_edit_enter_advance: false,
        }
    }
}

/// Répartition de la largeur entre les colonnes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataGridWidth {
    /// Selon la taille donnée à chaque colonne.
    #[default]
    Fixed,
    /// Selon le contenu des cellules.
    Auto,
}

/// Moment où une colonne prend sa nouvelle largeur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataGridResizeMode {
    /// Au relâchement ; un trait suit le pointeur jusque-là.
    #[default]
    OnEnd,
    /// Pendant le geste.
    OnChange,
}

/// Classes ajoutées aux parties du tableau.
#[derive(Clone, Debug, PartialEq)]
pub struct DataGridClasses {
    pub base: String,
    pub header: String,
    pub header_row: String,
    /// Classes de l'en-tête quand il reste visible. Les remplacer retire son fond translucide.
    pub header_sticky: String,
    pub body: String,
    pub body_row: String,
    pub footer: String,
    /// Première et dernière cellule de chaque ligne.
    pub edge_cell: String,
    pub row_new: String,
    pub row_dirty: String,
    pub row_deleted: String,
    pub row_pinned: String,
    pub row_create: String,
    pub cell_fill_handle: String,
}

impl Default for DataGridClasses {
    fn default() -> Self {
        Self {
            base: String::new(),
            header: String::new(),
            header_row: String::new(),
            header_sticky: "sticky top-0 z-40 bg-background/90 backdrop-blur-xs".to_string(),
            body: String::new(),
            body_row: String::new(),
            footer: String::new(),
            edge_cell: String::new(),
            row_new: String::new(),
            row_dirty: String::new(),
            row_deleted: String::new(),
            row_pinned: String::new(),
            row_create: String::new(),
            cell_fill_handle: String::new(),
        }
    }
}

/// Affichage pendant le chargement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataGridLoadingMode {
    /// Autant de lignes grisées que la page peut en contenir.
    #[default]
    Skeleton,
    Spinner,
}

/// État d'une ligne modifiée mais pas encore enregistrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataGridRowStatus {
    New,
    Dirty,
    Deleted,
}

impl DataGridRowStatus {
    const fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Dirty => "dirty",
            Self::Deleted => "deleted",
        }
    }
}

/// État d'une cellule modifiée mais pas encore enregistrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataGridCellStatus {
    Dirty,
    Invalid,
}

impl DataGridCellStatus {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Dirty => "dirty",
            Self::Invalid => "invalid",
        }
    }
}

/// Colonne à sa place dans une ligne.
#[derive(Clone, PartialEq)]
struct Spot {
    column: GridColumn,
    pinned: Option<PinSide>,
    /// Première et dernière colonne de son groupe : début, centre ou fin.
    first_there: bool,
    last_there: bool,
    /// Première et dernière colonne de la ligne.
    first: bool,
    last: bool,
    width: f64,
    /// Largeur des colonnes qui précèdent et qui suivent dans son groupe.
    before: f64,
    after: f64,
}

/// Colonnes visibles, dans l'ordre d'affichage.
#[derive(Clone, PartialEq)]
struct Plan(Arc<Vec<Spot>>);

impl Plan {
    fn read(table: DataTable) -> Self {
        let groups = [Some(PinSide::Start), None, Some(PinSide::End)].map(|side| (side, table.columns_at(side)));
        let count: usize = groups.iter().map(|(_, columns)| columns.len()).sum();
        let mut spots = Vec::with_capacity(count);
        for (pinned, columns) in groups {
            let widths: Vec<f64> = columns.iter().map(GridColumn::width).collect();
            let total: f64 = widths.iter().sum();
            let mut before = 0.0;
            let last = columns.len().saturating_sub(1);
            for (at, (column, width)) in columns.into_iter().zip(widths).enumerate() {
                spots.push(Spot {
                    column,
                    pinned,
                    first_there: at == 0,
                    last_there: at == last,
                    first: spots.is_empty(),
                    last: spots.len() + 1 == count,
                    width,
                    before,
                    after: total - before - width,
                });
                before += width;
            }
        }
        Self(Arc::new(spots))
    }

    fn spot(&self, id: &str) -> Option<&Spot> {
        self.0.iter().find(|spot| spot.column.id() == id)
    }

    fn width_of(&self, side: PinSide) -> f64 {
        self.0.iter().filter(|spot| spot.pinned == Some(side)).map(|spot| spot.width).sum()
    }
}

/// Fonctions et contenus fournis par l'appelant.
#[derive(Clone)]
struct Custom {
    loading_message: Option<ViewFn>,
    fetching_message: Option<ViewFn>,
    all_loaded_message: Option<ViewFn>,
    empty_message: Option<ViewFn>,
    row_create_label: Option<ViewFn>,
    append_row: Option<ViewFn>,
    row_status: Option<Callback<GridRow, Option<DataGridRowStatus>>>,
    cell_status: Option<Callback<(GridRow, String), Option<DataGridCellStatus>>>,
}

/// Tableau partagé avec les composants placés dans `DataGrid`.
#[derive(Clone, Copy)]
pub struct DataGridContext {
    pub table: DataTable,
    pub layout: Signal<DataGridLayout>,
    pub classes: Signal<DataGridClasses>,
    pub i18n: Signal<&'static DataGridI18n>,
    pub record_count: Signal<usize>,
    pub is_loading: Signal<bool>,
    loading_mode: DataGridLoadingMode,
    on_row_click: Option<Callback<GridRow>>,
    on_row_create: Option<Callback<()>>,
    custom: StoredValue<Custom>,
    plan: Memo<Plan>,
    auto_size: AutoSize,
    drag: Drag,
    /// Début de l'identifiant des cellules.
    id: Signal<Option<String>>,
    sheet: Sheet,
}

impl DataGridContext {
    fn spot<R>(self, id: &str, read: impl FnOnce(&Spot) -> R) -> Option<R> {
        self.plan.with(|plan| plan.spot(id).map(read))
    }

    fn layout(self) -> DataGridLayout {
        self.layout.get()
    }

    /// Nombre de cellules d'une ligne, remplissage compris.
    fn cell_count(self) -> usize {
        self.plan.with(|plan| plan.0.len()) + usize::from(self.layout().columns_resizable)
    }

    fn custom<R>(self, read: impl FnOnce(&Custom) -> R) -> R {
        let custom = self.custom.get_value();
        read(&custom)
    }
}

/// Tableau dans lequel se trouve le composant courant.
///
/// # Panics
///
/// Hors d'un `DataGrid`.
pub fn use_data_grid() -> DataGridContext {
    expect_context()
}

/// Réunit un tableau et ses composants : `DataGridTable`, `DataGridPagination`, menus et filtres.
#[component]
pub fn DataGrid(
    table: DataTable,
    /// Nombre total de lignes, affiché sous le tableau.
    #[prop(into)]
    record_count: Signal<usize>,
    #[prop(into, optional)] layout: Signal<DataGridLayout>,
    #[prop(into, optional)] classes: Signal<DataGridClasses>,
    /// Textes du tableau, en anglais par défaut.
    #[prop(into, default = (&DEFAULT_DATA_GRID_I18N).into())]
    i18n: Signal<&'static DataGridI18n>,
    #[prop(into, optional)] is_loading: Signal<bool>,
    #[prop(optional)] loading_mode: DataGridLoadingMode,
    #[prop(into, optional)] loading_message: Option<ViewFn>,
    /// Texte affiché sous les lignes pendant le chargement des suivantes, dans un `DataGridTableVirtual`.
    #[prop(into, optional)]
    fetching_more_message: Option<ViewFn>,
    /// Texte affiché sous la dernière ligne une fois tout chargé, dans un `DataGridTableVirtual`.
    #[prop(into, optional)]
    all_rows_loaded_message: Option<ViewFn>,
    #[prop(into, optional)] empty_message: Option<ViewFn>,
    #[prop(into, optional)] on_row_click: Option<Callback<GridRow>>,
    /// Affiche sous les lignes un bouton qui en ajoute une. L'appelant crée la ligne.
    #[prop(into, optional)]
    on_row_create: Option<Callback<()>>,
    #[prop(into, optional)] row_create_label: Option<ViewFn>,
    /// Lignes ajoutées à la fin du tableau, par exemple celle d'une saisie en cours.
    #[prop(into, optional)]
    append_row: Option<ViewFn>,
    /// Signale les lignes nouvelles, modifiées ou supprimées.
    #[prop(into, optional)]
    row_status: Option<Callback<GridRow, Option<DataGridRowStatus>>>,
    /// Signale les cellules modifiées ou refusées, d'après l'identifiant de leur colonne.
    #[prop(into, optional)]
    cell_status: Option<Callback<(GridRow, String), Option<DataGridCellStatus>>>,
    /// Collage, coupe, effacement, recopie ou saisie. Le tableau n'écrit rien : l'appelant met ses données à jour.
    #[prop(into, optional)]
    on_cells_change: Option<Callback<DataGridCellsChange>>,
    /// Demande d'ouvrir la saisie d'une cellule dont la colonne n'a pas de champ.
    #[prop(into, optional)]
    on_cell_edit_request: Option<Callback<DataGridCellEditRequest>>,
    #[prop(into, optional)] on_cell_selection_change: Option<Callback<DataGridCellSnapshot>>,
    #[prop(into, optional)] on_cells_copy: Option<Callback<DataGridCellsCopy>>,
    children: Children,
) -> impl IntoView {
    let custom = StoredValue::new(Custom {
        loading_message,
        fetching_message: fetching_more_message,
        all_loaded_message: all_rows_loaded_message,
        empty_message,
        row_create_label,
        append_row,
        row_status,
        cell_status,
    });
    let grid = DataGridContext {
        table,
        layout,
        classes,
        i18n,
        record_count,
        is_loading,
        loading_mode,
        on_row_click,
        on_row_create,
        custom,
        plan: Memo::new(move |_| Plan::read(table)),
        auto_size: AutoSize::new(table),
        drag: Drag::new(),
        id: auto_id(MaybeProp::default()),
        sheet: Sheet::new(SheetEvents {
            change: on_cells_change,
            edit: on_cell_edit_request,
            select: on_cell_selection_change,
            copy: on_cells_copy,
        }),
    };
    // Les rangs changent d'une page à l'autre : la même plage désignerait d'autres lignes.
    Effect::watch(
        move || table.pagination().get(),
        move |page, before, _| {
            if before != Some(page) && grid.layout.with_untracked(|layout| layout.cell_selection) {
                table.clear_cells();
            }
        },
        false,
    );
    view! { <Provider value=grid>{children()}</Provider> }
}

#[component]
pub fn DataGridContainer(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="data-grid"
            class=move || cn!("relative w-full overflow-hidden", class.get().unwrap_or_default())
        >
            {children()}
        </div>
    }
}
