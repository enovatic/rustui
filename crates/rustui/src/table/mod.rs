//! Moteur de tableau, sans aucun affichage : d'après TanStack Table 9 (MIT, Tanner Linsley).
//!
//! Les lignes passent par les filtres, le tri, les pages, puis les sous-lignes dépliées. Chaque étape n'est
//! recalculée que si les données ou l'état dont elle dépend ont changé.

mod cells;
mod column;
mod value;

pub use cells::{CellBounds, CellEdit, CellEditor, CellRange, CellStep, GridCell};
pub(crate) use cells::{CellLook, Edit, Places};
pub use column::{DataColumn, GridColumn};
use leptos::prelude::*;
use std::any::Any;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::Arc;
pub use value::{CellValue, SortBy};

// ------------------------------------------------------------------ état

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// Tri d'une colonne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnSort {
    pub id: String,
    pub desc: bool,
}

impl ColumnSort {
    pub fn asc(id: impl Into<String>) -> Self {
        Self { id: id.into(), desc: false }
    }

    pub fn desc(id: impl Into<String>) -> Self {
        Self { id: id.into(), desc: true }
    }
}

/// Page affichée. La première porte le numéro 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pagination {
    pub page: usize,
    pub size: usize,
}

impl Default for Pagination {
    fn default() -> Self {
        Self { page: 0, size: 10 }
    }
}

/// Bord auquel une colonne est épinglée : le début est à gauche dans une langue écrite de gauche à droite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinSide {
    Start,
    End,
}

impl PinSide {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Colonnes épinglées, dans leur ordre d'affichage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColumnPinning {
    pub start: Vec<String>,
    pub end: Vec<String>,
}

impl ColumnPinning {
    pub(crate) fn side(&self, id: &str) -> Option<PinSide> {
        if self.start.iter().any(|other| other == id) {
            Some(PinSide::Start)
        } else if self.end.iter().any(|other| other == id) {
            Some(PinSide::End)
        } else {
            None
        }
    }
}

/// Bord auquel une ligne est épinglée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowEdge {
    Top,
    Bottom,
}

impl RowEdge {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// Lignes épinglées, dans leur ordre d'affichage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowPinning {
    pub top: Vec<String>,
    pub bottom: Vec<String>,
}

/// Lignes dépliées.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expanded {
    All,
    Rows(BTreeSet<String>),
}

impl Default for Expanded {
    fn default() -> Self {
        Self::Rows(BTreeSet::new())
    }
}

impl Expanded {
    /// Lignes désignées par leur identifiant.
    pub fn rows<S: Into<String>>(ids: impl IntoIterator<Item = S>) -> Self {
        Self::Rows(ids.into_iter().map(Into::into).collect())
    }

    fn contains(&self, id: &str) -> bool {
        match self {
            Self::All => true,
            Self::Rows(rows) => rows.contains(id),
        }
    }
}

/// Filtre d'une colonne.
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnFilter {
    pub id: String,
    pub value: CellValue,
}

/// Redimensionnement en cours.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Resizing {
    pub column: String,
    /// Distance parcourue par le pointeur, dans le sens qui agrandit la colonne.
    pub offset: f64,
}

// ------------------------------------------------------------------ lignes

struct RowData {
    id: String,
    index: usize,
    depth: usize,
    parent: Option<String>,
    original: Arc<dyn Any + Send + Sync>,
}

/// Ligne d'un tableau, sans le type de ses données.
#[derive(Clone)]
pub struct GridRow {
    table: DataTable,
    data: Arc<RowData>,
    children: Arc<Vec<GridRow>>,
}

impl PartialEq for GridRow {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.data, &other.data)
            && (Arc::ptr_eq(&self.children, &other.children) || self.children == other.children)
    }
}

impl GridRow {
    pub fn id(&self) -> &str {
        &self.data.id
    }

    /// Place de la ligne dans les données, ou parmi les sous-lignes de son parent.
    pub fn index(&self) -> usize {
        self.data.index
    }

    /// Nombre de parents.
    pub fn depth(&self) -> usize {
        self.data.depth
    }

    pub fn table(&self) -> DataTable {
        self.table
    }

    pub fn children(&self) -> &[GridRow] {
        &self.children
    }

    /// Données de la ligne.
    ///
    /// # Panics
    ///
    /// Si `T` n'est pas le type des données du tableau.
    pub fn original<T: 'static>(&self) -> &T {
        self.data.original.downcast_ref().expect("le type demandé n'est pas celui des lignes de ce tableau")
    }

    /// Valeur de la ligne dans une colonne.
    pub fn value(&self, column: &str) -> CellValue {
        self.table.column(column).map(|column| column.value(self)).unwrap_or_default()
    }

    // -------------------------------------------------------------- sélection

    pub fn can_select(&self) -> bool {
        self.table.options(|options| options.can_select.as_ref().is_none_or(|can| can(self)))
    }

    pub fn is_selected(&self) -> bool {
        self.table.row_selection().with(|selected| selected.contains(self.id()))
    }

    /// Vrai si la ligne est choisie et que son aspect doit le montrer.
    pub(crate) fn looks_selected(&self) -> bool {
        self.is_selected() && !self.table.options(|options| options.plain_selection)
    }

    /// Vrai si une partie seulement des sous-lignes est sélectionnée.
    pub fn is_partly_selected(&self) -> bool {
        self.table.row_selection().with(|selected| children_selected(self, selected) == Some(Share::Some))
    }

    /// Sélectionne ou non la ligne et ses sous-lignes.
    pub fn select(&self, selected: bool) {
        self.table.row_selection().update(|selection| mark(self, selection, selected, false));
    }

    // -------------------------------------------------------------- dépliage

    pub fn can_expand(&self) -> bool {
        let can = self.table.options(|options| options.can_expand.as_ref().map(|can| can(self)));
        can.unwrap_or(!self.children.is_empty())
    }

    pub fn is_expanded(&self) -> bool {
        self.table.expanded().with(|expanded| expanded.contains(self.id()))
    }

    pub fn expand(&self, expanded: bool) {
        if expanded == self.table.expanded().with_untracked(|state| state.contains(self.id()))
            || expanded && !self.can_expand()
        {
            return;
        }
        let state = self.table.expanded();
        let mut rows = match state.get_untracked() {
            Expanded::Rows(rows) => rows,
            Expanded::All => {
                let all = flatten(&self.table.sorted_rows().get_untracked().0);
                all.iter().filter(|row| row.can_expand()).map(|row| row.id().to_string()).collect()
            }
        };
        if expanded {
            rows.insert(self.id().to_string());
        } else {
            rows.remove(self.id());
        }
        state.set(Expanded::Rows(rows));
    }

    pub fn toggle_expanded(&self) {
        self.expand(!self.table.expanded().with_untracked(|state| state.contains(self.id())));
    }

    // -------------------------------------------------------------- épinglage

    pub fn pinned(&self) -> Option<RowEdge> {
        self.table.row_pinning().with(|pinning| {
            let holds = |rows: &[String]| rows.iter().any(|row| row == self.id());
            if holds(&pinning.top) { Some(RowEdge::Top) } else { holds(&pinning.bottom).then_some(RowEdge::Bottom) }
        })
    }

    pub fn pin(&self, edge: Option<RowEdge>) {
        self.table.row_pinning().update(|pinning| {
            pinning.top.retain(|row| row != self.id());
            pinning.bottom.retain(|row| row != self.id());
            match edge {
                Some(RowEdge::Top) => pinning.top.push(self.id().to_string()),
                Some(RowEdge::Bottom) => pinning.bottom.push(self.id().to_string()),
                None => {}
            }
        });
    }
}

/// Ligne dont les données sont de type `T`. Elle offre aussi les méthodes de [`GridRow`].
pub struct DataRow<T> {
    row: GridRow,
    original: PhantomData<fn() -> T>,
}

impl<T> Clone for DataRow<T> {
    fn clone(&self) -> Self {
        Self { row: self.row.clone(), original: PhantomData }
    }
}

impl<T: 'static> DataRow<T> {
    pub(crate) fn new(row: GridRow) -> Self {
        Self { row, original: PhantomData }
    }

    pub fn original(&self) -> &T {
        self.row.original::<T>()
    }
}

impl<T> Deref for DataRow<T> {
    type Target = GridRow;

    fn deref(&self) -> &GridRow {
        &self.row
    }
}

impl<T> From<DataRow<T>> for GridRow {
    fn from(row: DataRow<T>) -> Self {
        row.row
    }
}

/// Suite de lignes. Deux suites sont égales si elles portent les mêmes lignes dans le même ordre.
#[derive(Clone, PartialEq)]
pub(crate) struct Rows(pub Arc<Vec<GridRow>>);

fn flatten(rows: &[GridRow]) -> Vec<GridRow> {
    fn walk(rows: &[GridRow], into: &mut Vec<GridRow>) {
        for row in rows {
            into.push(row.clone());
            walk(&row.children, into);
        }
    }
    let mut flat = Vec::with_capacity(rows.len());
    walk(rows, &mut flat);
    flat
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Share {
    Some,
    All,
}

fn children_selected(row: &GridRow, selected: &BTreeSet<String>) -> Option<Share> {
    let (mut some, mut all, mut selectable) = (false, true, false);
    for child in row.children.iter() {
        if child.can_select() {
            selectable = true;
            if selected.contains(child.id()) {
                some = true;
            } else {
                all = false;
            }
        }
        if !child.children.is_empty() {
            match children_selected(child, selected) {
                Some(share) => {
                    some = true;
                    selectable = true;
                    all &= share == Share::All;
                }
                None => all = false,
            }
        }
    }
    match (selectable, all, some) {
        (false, ..) => None,
        (_, true, _) if !row.children.is_empty() => Some(Share::All),
        (_, _, true) => Some(Share::Some),
        _ => None,
    }
}

/// Marque une ligne et ses sous-lignes. `careful` laisse en place celles que l'utilisateur ne peut pas choisir.
fn mark(row: &GridRow, selection: &mut BTreeSet<String>, selected: bool, careful: bool) {
    if selected {
        if row.can_select() {
            if row.table.options(|options| options.single_selection) {
                selection.clear();
            }
            selection.insert(row.id().to_string());
        }
    } else if !careful || row.can_select() {
        selection.remove(row.id());
    }
    if !row.table.options(|options| options.single_selection) {
        for child in row.children.iter() {
            mark(child, selection, selected, careful);
        }
    }
}

// ------------------------------------------------------------------ tableau

type RowTest = Arc<dyn Fn(&GridRow) -> bool + Send + Sync>;
type Search = Arc<dyn Fn(&GridRow, &str) -> bool + Send + Sync>;

#[derive(Clone, Default)]
struct Options {
    can_select: Option<RowTest>,
    can_expand: Option<RowTest>,
    search: Option<Search>,
    single_selection: bool,
    /// Les lignes choisies ne changent pas d'aspect.
    plain_selection: bool,
    manual_pagination: bool,
    manual_sorting: bool,
    manual_filtering: bool,
    /// Les sous-lignes dépliées ne comptent pas dans la taille d'une page.
    keep_children_with_parent: bool,
    keep_pinned_rows: bool,
    /// De nouvelles lignes ne ramènent pas à la première page.
    keep_page: bool,
}

#[derive(Clone, Copy)]
struct State {
    sorting: RwSignal<Vec<ColumnSort>>,
    pagination: RwSignal<Pagination>,
    column_order: RwSignal<Vec<String>>,
    column_visibility: RwSignal<BTreeMap<String, bool>>,
    column_pinning: RwSignal<ColumnPinning>,
    column_sizing: RwSignal<BTreeMap<String, f64>>,
    column_resizing: RwSignal<Option<Resizing>>,
    column_filters: RwSignal<Vec<ColumnFilter>>,
    search: RwSignal<String>,
    row_selection: RwSignal<BTreeSet<String>>,
    row_pinning: RwSignal<RowPinning>,
    expanded: RwSignal<Expanded>,
    cell_selection: RwSignal<Vec<CellRange>>,
    places: Memo<Places>,
    cell_bounds: Memo<Vec<CellBounds>>,
    row_count: Signal<Option<usize>>,
    columns: Memo<Columns>,
    core: Memo<Rows>,
    filtered: Memo<Rows>,
    sorted: Memo<Rows>,
    /// Lignes de la page, sous-lignes dépliées comprises.
    page: Memo<Rows>,
}

/// Colonnes dans l'ordre de leur description.
#[derive(Clone, PartialEq)]
struct Columns(Arc<Vec<GridColumn>>);

/// Tableau : ses lignes, ses colonnes et son état. Se copie librement.
///
/// ```ignore
/// let table = DataTable::builder(columns, users)
///     .row_id(|user: &User| user.id.clone())
///     .page_size(5)
///     .sorted_by(ColumnSort::desc("name"))
///     .build();
/// view! { <DataGrid table=table record_count=users.len()>…</DataGrid> }
/// ```
#[derive(Clone, Copy)]
pub struct DataTable {
    state: StoredValue<Option<State>>,
    options: StoredValue<Options>,
}

impl PartialEq for DataTable {
    fn eq(&self, other: &Self) -> bool {
        self.state == other.state
    }
}

impl DataTable {
    /// Prépare un tableau. Les colonnes et les lignes peuvent être fixes ou des signaux.
    pub fn builder<T: Clone + PartialEq + Send + Sync + 'static>(
        columns: impl Into<Signal<Vec<DataColumn<T>>>>,
        data: impl Into<Signal<Vec<T>>>,
    ) -> DataTableBuilder<T> {
        DataTableBuilder {
            columns: columns.into(),
            data: data.into(),
            row_id: None,
            sub_rows: None,
            options: Options { keep_pinned_rows: true, ..Options::default() },
            row_count: Signal::stored(None),
            pagination: Pagination::default(),
            sorting: Vec::new(),
            column_order: Vec::new(),
            column_visibility: BTreeMap::new(),
            column_pinning: ColumnPinning::default(),
            column_sizing: BTreeMap::new(),
            row_selection: BTreeSet::new(),
            row_pinning: RowPinning::default(),
            expanded: Expanded::default(),
        }
    }

    fn state(self) -> State {
        self.state.with_value(|state| state.expect("tableau non construit"))
    }

    fn options<R>(self, read: impl FnOnce(&Options) -> R) -> R {
        let options = self.options.with_value(Clone::clone);
        read(&options)
    }

    // -------------------------------------------------------------- état, à lire ou à modifier

    pub fn sorting(self) -> RwSignal<Vec<ColumnSort>> {
        self.state().sorting
    }

    pub fn pagination(self) -> RwSignal<Pagination> {
        self.state().pagination
    }

    /// Ordre des colonnes. Celles qui n'y figurent pas viennent ensuite, dans l'ordre de leur description.
    pub fn column_order(self) -> RwSignal<Vec<String>> {
        self.state().column_order
    }

    /// Colonnes montrées ou masquées ; les autres sont visibles.
    pub fn column_visibility(self) -> RwSignal<BTreeMap<String, bool>> {
        self.state().column_visibility
    }

    pub fn column_pinning(self) -> RwSignal<ColumnPinning> {
        self.state().column_pinning
    }

    /// Largeurs choisies, en pixels.
    pub fn column_sizing(self) -> RwSignal<BTreeMap<String, f64>> {
        self.state().column_sizing
    }

    pub(crate) fn column_resizing(self) -> RwSignal<Option<Resizing>> {
        self.state().column_resizing
    }

    pub fn column_filters(self) -> RwSignal<Vec<ColumnFilter>> {
        self.state().column_filters
    }

    /// Texte recherché dans toutes les lignes.
    pub fn search(self) -> RwSignal<String> {
        self.state().search
    }

    /// Identifiants des lignes sélectionnées.
    pub fn row_selection(self) -> RwSignal<BTreeSet<String>> {
        self.state().row_selection
    }

    pub fn row_pinning(self) -> RwSignal<RowPinning> {
        self.state().row_pinning
    }

    pub fn expanded(self) -> RwSignal<Expanded> {
        self.state().expanded
    }

    // -------------------------------------------------------------- colonnes

    /// Toutes les colonnes, dans l'ordre de leur description.
    pub fn columns(self) -> Vec<GridColumn> {
        self.state().columns.with(|columns| columns.0.to_vec())
    }

    pub fn column(self, id: &str) -> Option<GridColumn> {
        self.state().columns.with(|columns| columns.0.iter().find(|column| column.id() == id).cloned())
    }

    /// Toutes les colonnes, dans l'ordre choisi.
    pub(crate) fn ordered_columns(self) -> Vec<GridColumn> {
        let mut rest = self.columns();
        let mut ordered = Vec::with_capacity(rest.len());
        self.column_order().with(|order| {
            for id in order {
                if let Some(at) = rest.iter().position(|column| column.id() == id) {
                    ordered.push(rest.remove(at));
                }
            }
        });
        ordered.append(&mut rest);
        ordered
    }

    /// Colonnes visibles, dans l'ordre choisi et sans tenir compte de l'épinglage.
    pub fn visible_columns(self) -> Vec<GridColumn> {
        self.ordered_columns().into_iter().filter(GridColumn::is_visible).collect()
    }

    /// Colonnes visibles épinglées à un bord, ou libres pour `None`.
    pub(crate) fn columns_at(self, side: Option<PinSide>) -> Vec<GridColumn> {
        let pinning = self.column_pinning().get();
        let pinned = |ids: &[String]| {
            ids.iter().filter_map(|id| self.column(id)).filter(GridColumn::is_visible).collect::<Vec<_>>()
        };
        match side {
            Some(PinSide::Start) => pinned(&pinning.start),
            Some(PinSide::End) => pinned(&pinning.end),
            None => self.visible_columns().into_iter().filter(|column| pinning.side(column.id()).is_none()).collect(),
        }
    }

    /// Vrai si des colonnes sont épinglées à la fin.
    pub(crate) fn has_end_pinned(self) -> bool {
        self.column_pinning().with(|pinning| !pinning.end.is_empty())
    }

    /// Largeur totale des colonnes visibles, en pixels.
    pub fn total_width(self) -> f64 {
        self.visible_columns().iter().map(GridColumn::width).sum()
    }

    // -------------------------------------------------------------- lignes

    /// Toutes les lignes, avant filtres, tri et pages.
    pub fn all_rows(self) -> Vec<GridRow> {
        self.state().core.with(|rows| rows.0.to_vec())
    }

    fn sorted_rows(self) -> Memo<Rows> {
        self.state().sorted
    }

    /// Lignes affichées : celles de la page, sous-lignes dépliées comprises.
    pub fn page_rows(self) -> Vec<GridRow> {
        self.state().page.with(|rows| rows.0.to_vec())
    }

    /// Ligne d'après son identifiant, qu'elle soit affichée ou non.
    pub fn row(self, id: &str) -> Option<GridRow> {
        fn find(rows: &[GridRow], id: &str) -> Option<GridRow> {
            rows.iter().find_map(|row| if row.id() == id { Some(row.clone()) } else { find(&row.children, id) })
        }
        self.state().sorted.with(|rows| find(&rows.0, id)).or_else(|| self.state().core.with(|rows| find(&rows.0, id)))
    }

    /// Lignes sélectionnées parmi toutes les lignes.
    pub fn selected_rows(self) -> Vec<GridRow> {
        let rows = self.state().core.with(|rows| flatten(&rows.0));
        self.row_selection().with(|selected| rows.into_iter().filter(|row| selected.contains(row.id())).collect())
    }

    /// Lignes épinglées à un bord.
    pub(crate) fn rows_at(self, edge: RowEdge) -> Vec<GridRow> {
        let ids = self.row_pinning().with(|pinning| match edge {
            RowEdge::Top => pinning.top.clone(),
            RowEdge::Bottom => pinning.bottom.clone(),
        });
        if !self.options(|options| options.keep_pinned_rows) {
            let shown = self.page_rows();
            return ids.iter().filter_map(|id| shown.iter().find(|row| row.id() == id).cloned()).collect();
        }
        let is_open = |row: &GridRow| {
            let mut parent = row.data.parent.clone();
            while let Some(id) = parent {
                let Some(row) = self.row(&id) else { return false };
                if !row.is_expanded() {
                    return false;
                }
                parent = row.data.parent.clone();
            }
            true
        };
        ids.iter().filter_map(|id| self.row(id)).filter(is_open).collect()
    }

    /// Lignes de la page qui ne sont pas épinglées.
    pub(crate) fn free_rows(self) -> Vec<GridRow> {
        let mut rows = self.page_rows();
        self.row_pinning().with(|pinning| {
            if !pinning.top.is_empty() || !pinning.bottom.is_empty() {
                rows.retain(|row| !pinning.top.iter().chain(&pinning.bottom).any(|id| id == row.id()));
            }
        });
        rows
    }

    pub fn is_page_selected(self) -> bool {
        let rows = self.page_rows_with_children();
        let mut any = false;
        self.row_selection().with(|selected| {
            for row in &rows {
                if row.can_select() {
                    if !selected.contains(row.id()) {
                        return false;
                    }
                    any = true;
                }
            }
            any
        })
    }

    /// Vrai si au moins une ligne de la page est sélectionnée.
    pub fn is_page_partly_selected(self) -> bool {
        let rows = self.page_rows_with_children();
        rows.iter().any(|row| row.can_select() && (row.is_selected() || row.is_partly_selected()))
    }

    pub fn select_page(self, selected: bool) {
        let rows = self.state().page.get_untracked();
        self.row_selection().update(|selection| {
            for row in rows.0.iter() {
                mark(row, selection, selected, true);
            }
        });
    }

    fn page_rows_with_children(self) -> Vec<GridRow> {
        let mut seen = BTreeSet::new();
        let mut rows = flatten(&self.page_rows());
        rows.retain(|row| seen.insert(row.id().to_string()));
        rows
    }

    // -------------------------------------------------------------- pages

    /// Nombre de lignes de toutes les pages.
    pub fn row_count(self) -> usize {
        self.state().row_count.get().unwrap_or_else(|| self.state().sorted.with(|rows| rows.0.len()))
    }

    pub fn page_count(self) -> usize {
        self.row_count().div_ceil(self.pagination().get().size.max(1))
    }

    pub fn set_page(self, page: usize) {
        self.pagination().update(|pagination| pagination.page = page);
    }

    /// Change la taille des pages en gardant à l'écran la première ligne affichée.
    pub fn set_page_size(self, size: usize) {
        let size = size.max(1);
        self.pagination().update(|pagination| {
            *pagination = Pagination { page: pagination.page * pagination.size / size, size };
        });
    }

    pub fn has_previous_page(self) -> bool {
        self.pagination().get().page > 0
    }

    pub fn has_next_page(self) -> bool {
        self.pagination().get().page + 1 < self.page_count()
    }

    // -------------------------------------------------------------- tri et filtres

    /// Par défaut, les textes se trient d'abord par ordre croissant et les autres valeurs par ordre décroissant.
    fn sorts_desc_first(self, column: &GridColumn) -> bool {
        let rows = self.state().filtered.with(|rows| flatten(&rows.0));
        let first = rows.iter().take(10).map(|row| column.value(row)).find(|value| !value.is_empty());
        !matches!(first, Some(CellValue::Text(_)))
    }

    fn value_counts(self, column: &GridColumn) -> Vec<(CellValue, usize)> {
        let rows = self.state().core.with(|rows| flatten(&rows.0));
        let filters = self.column_filters().get();
        let filters: Vec<_> = filters.into_iter().filter(|filter| filter.id != column.id()).collect();
        let keep = self.filter_for(&filters, &self.search().get());
        let mut counts: Vec<(CellValue, usize)> = Vec::new();
        for row in rows.iter().filter(|row| keep(row)) {
            let value = column.value(row);
            let values = match value {
                CellValue::List(items) => items,
                value => vec![value],
            };
            for value in values {
                match counts.iter_mut().find(|(known, _)| *known == value) {
                    Some((_, count)) => *count += 1,
                    None => counts.push((value, 1)),
                }
            }
        }
        counts
    }

    fn filter_for(self, filters: &[ColumnFilter], search: &str) -> impl Fn(&GridRow) -> bool + use<> {
        let filters: Vec<_> = filters
            .iter()
            .filter_map(|filter| Some((self.column(&filter.id)?.definition.matches.clone()?, filter.value.clone())))
            .collect();
        let search =
            self.options(|options| options.search.clone()).filter(|_| !search.is_empty()).zip(Some(search.to_string()));
        move |row: &GridRow| {
            filters.iter().all(|(keep, value)| keep(row, value))
                && search.as_ref().is_none_or(|(found, text)| found(row, text))
        }
    }

    fn filter(self, rows: Rows, filters: &[ColumnFilter], search: &str) -> Rows {
        if filters.is_empty() && search.is_empty() {
            return rows;
        }
        // Une ligne écartée emporte ses sous-lignes.
        fn keep_in(rows: &[GridRow], keep: &impl Fn(&GridRow) -> bool) -> Vec<GridRow> {
            rows.iter()
                .filter(|row| keep(row))
                .map(|row| match row.children.is_empty() {
                    true => row.clone(),
                    false => GridRow { children: Arc::new(keep_in(&row.children, keep)), ..row.clone() },
                })
                .collect()
        }
        Rows(Arc::new(keep_in(&rows.0, &self.filter_for(filters, search))))
    }

    fn sort(self, rows: Rows, sorting: &[ColumnSort]) -> Rows {
        let first: Vec<GridRow> = flatten(&rows.0).into_iter().take(10).collect();
        let rules: Vec<_> = sorting
            .iter()
            .filter_map(|sort| Some((self.column(&sort.id).filter(GridColumn::can_sort)?, sort.desc)))
            .map(|(column, desc)| {
                let by = match column.definition.sort_by {
                    SortBy::Auto => SortBy::guess(first.iter().map(|row| column.value(row)).collect::<Vec<_>>().iter()),
                    by => by,
                };
                (column, by, desc)
            })
            .collect();
        if rules.is_empty() {
            return rows;
        }
        Rows(Arc::new(sort_rows(&rows.0, &rules)))
    }

    /// Découpe la page, puis insère les sous-lignes des lignes dépliées.
    fn paginate(self, rows: Rows, pagination: Pagination) -> Rows {
        let (manual, together) = self.options(|options| (options.manual_pagination, options.keep_children_with_parent));
        let rows = if together || manual { rows } else { self.open(rows) };
        let rows = match manual {
            true => rows,
            false => {
                let cut = rows.0.iter().skip(pagination.page * pagination.size).take(pagination.size).cloned();
                Rows(Arc::new(cut.collect()))
            }
        };
        if together || manual { self.open(rows) } else { rows }
    }

    fn open(self, rows: Rows) -> Rows {
        if rows.0.iter().all(|row| row.children.is_empty()) {
            return rows;
        }
        fn walk(rows: &[GridRow], expanded: &Expanded, into: &mut Vec<GridRow>) {
            for row in rows {
                into.push(row.clone());
                if expanded.contains(row.id()) {
                    walk(&row.children, expanded, into);
                }
            }
        }
        let mut open = Vec::with_capacity(rows.0.len());
        self.expanded().with(|expanded| walk(&rows.0, expanded, &mut open));
        Rows(Arc::new(open))
    }
}

/// Règle de tri : colonne, comparaison, ordre décroissant.
type Rule = (GridColumn, SortBy, bool);

fn sort_rows(rows: &[GridRow], rules: &[Rule]) -> Vec<GridRow> {
    let mut keyed: Vec<(Vec<CellValue>, GridRow)> =
        rows.iter().map(|row| (rules.iter().map(|(column, ..)| column.value(row)).collect(), row.clone())).collect();
    keyed.sort_by(|(a_values, a), (b_values, b)| {
        for (at, (column, by, desc)) in rules.iter().enumerate() {
            if column.definition.empty_last {
                match (a_values[at] == CellValue::Empty, b_values[at] == CellValue::Empty) {
                    (false, false) => {}
                    (true, true) => continue,
                    (a_empty, _) => return if a_empty { Ordering::Greater } else { Ordering::Less },
                }
            }
            let order = match &column.definition.compare {
                Some(compare) => compare(a, b),
                None => by.compare(&a_values[at], &b_values[at]),
            };
            if order.is_ne() {
                return if *desc { order.reverse() } else { order };
            }
        }
        a.index().cmp(&b.index())
    });
    keyed
        .into_iter()
        .map(|(_, row)| match row.children.is_empty() {
            true => row,
            false => GridRow { children: Arc::new(sort_rows(&row.children, rules)), ..row },
        })
        .collect()
}

// ------------------------------------------------------------------ construction

type RowId<T> = Arc<dyn Fn(&T) -> String + Send + Sync>;
type SubRows<T> = Arc<dyn Fn(&T) -> Vec<T> + Send + Sync>;

/// Réglages d'un tableau, à terminer par [`build`](Self::build).
pub struct DataTableBuilder<T: Send + Sync + 'static> {
    columns: Signal<Vec<DataColumn<T>>>,
    data: Signal<Vec<T>>,
    row_id: Option<RowId<T>>,
    sub_rows: Option<SubRows<T>>,
    options: Options,
    row_count: Signal<Option<usize>>,
    pagination: Pagination,
    sorting: Vec<ColumnSort>,
    column_order: Vec<String>,
    column_visibility: BTreeMap<String, bool>,
    column_pinning: ColumnPinning,
    column_sizing: BTreeMap<String, f64>,
    row_selection: BTreeSet<String>,
    row_pinning: RowPinning,
    expanded: Expanded,
}

impl<T: Clone + PartialEq + Send + Sync + 'static> DataTableBuilder<T> {
    /// Identifiant stable d'une ligne. Par défaut, sa place dans les données.
    pub fn row_id(mut self, id: impl Fn(&T) -> String + Send + Sync + 'static) -> Self {
        self.row_id = Some(Arc::new(id));
        self
    }

    /// Sous-lignes d'une ligne, pour un tableau en arbre.
    pub fn sub_rows(mut self, rows: impl Fn(&T) -> Vec<T> + Send + Sync + 'static) -> Self {
        self.sub_rows = Some(Arc::new(rows));
        self
    }

    pub fn page_size(mut self, size: usize) -> Self {
        self.pagination.size = size;
        self
    }

    /// Page affichée au départ, à partir de 0.
    pub fn page(mut self, page: usize) -> Self {
        self.pagination.page = page;
        self
    }

    /// Tri de départ. Plusieurs appels trient sur plusieurs colonnes.
    pub fn sorted_by(mut self, sort: ColumnSort) -> Self {
        self.sorting.push(sort);
        self
    }

    pub fn column_order<S: Into<String>>(mut self, order: impl IntoIterator<Item = S>) -> Self {
        self.column_order = order.into_iter().map(Into::into).collect();
        self
    }

    /// Colonnes masquées au départ.
    pub fn hidden<S: Into<String>>(mut self, columns: impl IntoIterator<Item = S>) -> Self {
        self.column_visibility.extend(columns.into_iter().map(|id| (id.into(), false)));
        self
    }

    /// Colonnes épinglées au départ.
    pub fn pinned_columns<S: Into<String>>(mut self, side: PinSide, columns: impl IntoIterator<Item = S>) -> Self {
        let pinned = match side {
            PinSide::Start => &mut self.column_pinning.start,
            PinSide::End => &mut self.column_pinning.end,
        };
        pinned.extend(columns.into_iter().map(Into::into));
        self
    }

    pub fn column_widths<S: Into<String>>(mut self, widths: impl IntoIterator<Item = (S, f64)>) -> Self {
        self.column_sizing.extend(widths.into_iter().map(|(id, width)| (id.into(), width)));
        self
    }

    /// Lignes sélectionnées au départ.
    pub fn selected<S: Into<String>>(mut self, rows: impl IntoIterator<Item = S>) -> Self {
        self.row_selection.extend(rows.into_iter().map(Into::into));
        self
    }

    /// Lignes que l'utilisateur peut sélectionner ; toutes par défaut.
    pub fn can_select(mut self, can: impl Fn(&T) -> bool + Send + Sync + 'static) -> Self {
        self.options.can_select = Some(Arc::new(move |row| can(row.original::<T>())));
        self
    }

    /// Une seule ligne sélectionnée à la fois.
    pub fn single_selection(mut self) -> Self {
        self.options.single_selection = true;
        self
    }

    /// N'ajoute pas `data-state="selected"` aux lignes choisies : seule leur case le montre.
    pub fn plain_selection(mut self) -> Self {
        self.options.plain_selection = true;
        self
    }

    /// Lignes dépliées au départ.
    pub fn expanded(mut self, expanded: Expanded) -> Self {
        self.expanded = expanded;
        self
    }

    /// Lignes qui peuvent se déplier ; par défaut, celles qui ont des sous-lignes.
    pub fn can_expand(mut self, can: impl Fn(&T) -> bool + Send + Sync + 'static) -> Self {
        self.options.can_expand = Some(Arc::new(move |row| can(row.original::<T>())));
        self
    }

    /// Garde les sous-lignes dépliées sur la page de leur parent, sans les compter dans sa taille.
    pub fn keep_children_with_parent(mut self) -> Self {
        self.options.keep_children_with_parent = true;
        self
    }

    pub fn pinned_rows(mut self, pinning: RowPinning) -> Self {
        self.row_pinning = pinning;
        self
    }

    /// Faux pour qu'une ligne épinglée disparaisse avec sa page.
    pub fn keep_pinned_rows(mut self, keep: bool) -> Self {
        self.options.keep_pinned_rows = keep;
        self
    }

    /// Lignes trouvées par la recherche globale. Sans cette fonction, la recherche n'a pas d'effet.
    pub fn search_with(mut self, found: impl Fn(&T, &str) -> bool + Send + Sync + 'static) -> Self {
        self.options.search = Some(Arc::new(move |row, text| found(row.original::<T>(), text)));
        self
    }

    /// Reste sur la même page quand les lignes, le tri ou les filtres changent, par exemple pour modifier des cellules.
    pub fn keep_page(mut self) -> Self {
        self.options.keep_page = true;
        self
    }

    /// Les lignes fournies sont déjà celles de la page. Donner alors le total avec [`row_count`](Self::row_count).
    pub fn manual_pagination(mut self) -> Self {
        self.options.manual_pagination = true;
        self
    }

    /// Les lignes fournies sont déjà triées.
    pub fn manual_sorting(mut self) -> Self {
        self.options.manual_sorting = true;
        self
    }

    /// Les lignes fournies sont déjà filtrées.
    pub fn manual_filtering(mut self) -> Self {
        self.options.manual_filtering = true;
        self
    }

    /// Nombre total de lignes, quand elles ne sont pas toutes fournies.
    pub fn row_count(mut self, count: impl Into<Signal<usize>>) -> Self {
        let count = count.into();
        self.row_count = Signal::derive(move || Some(count.get()));
        self
    }

    pub fn build(self) -> DataTable {
        let Self { columns, data, row_id, sub_rows, options, row_count, .. } = self;
        let (manual_filtering, manual_sorting) = (options.manual_filtering, options.manual_sorting);
        let resets_page = !options.manual_pagination && !options.keep_page;
        let table = DataTable { state: StoredValue::new(None), options: StoredValue::new(options) };
        let columns = Memo::new(move |_| {
            let columns = columns.get().into_iter();
            Columns(Arc::new(
                columns.map(|column| GridColumn { table, definition: Arc::new(column.definition) }).collect(),
            ))
        });
        let core = Memo::new(move |before: Option<&Rows>| {
            let known: HashMap<&str, &GridRow> = before.map(|rows| index_by_id(&rows.0)).unwrap_or_default();
            let build = Build { table, id: row_id.as_deref(), sub_rows: sub_rows.as_ref(), known };
            data.with(|data| Rows(Arc::new(build.rows(data, 0, None))))
        });
        let pagination = RwSignal::new(self.pagination);
        let sorting = RwSignal::new(self.sorting);
        let column_filters = RwSignal::new(Vec::new());
        let search = RwSignal::new(String::new());
        let expanded = RwSignal::new(self.expanded);
        let filtered = Memo::new(move |_| {
            let rows = core.get();
            if manual_filtering {
                return rows;
            }
            table.filter(rows, &column_filters.get(), &search.get())
        });
        let sorted = Memo::new(move |_| {
            let rows = filtered.get();
            if manual_sorting { rows } else { table.sort(rows, &sorting.get()) }
        });
        let page = Memo::new(move |_| table.paginate(sorted.get(), pagination.get()));
        table.state.set_value(Some(State {
            sorting,
            pagination,
            column_order: RwSignal::new(self.column_order),
            column_visibility: RwSignal::new(self.column_visibility),
            column_pinning: RwSignal::new(self.column_pinning),
            column_sizing: RwSignal::new(self.column_sizing),
            column_resizing: RwSignal::new(None),
            column_filters,
            search,
            row_selection: RwSignal::new(self.row_selection),
            row_pinning: RwSignal::new(self.row_pinning),
            expanded,
            cell_selection: RwSignal::new(Vec::new()),
            places: Memo::new(move |_| Places::read(table)),
            cell_bounds: Memo::new(move |_| table.read_cell_bounds()),
            row_count,
            columns,
            core,
            filtered,
            sorted,
            page,
        }));
        // Un nouvel ordre ou de nouvelles lignes ramènent à la première page.
        if resets_page {
            Effect::new(move |before: Option<()>| {
                core.track();
                if !manual_filtering {
                    column_filters.track();
                    search.track();
                }
                if !manual_sorting {
                    sorting.track();
                }
                if before.is_some() && pagination.get_untracked().page != 0 {
                    table.set_page(0);
                }
            });
        }
        // De nouvelles lignes referment tout, comme dans l'original.
        Effect::new(move |before: Option<()>| {
            core.track();
            if before.is_some() && expanded.with_untracked(|expanded| *expanded != Expanded::default()) {
                expanded.set(Expanded::default());
            }
        });
        table
    }
}

fn index_by_id(rows: &[GridRow]) -> HashMap<&str, &GridRow> {
    fn walk<'a>(rows: &'a [GridRow], into: &mut HashMap<&'a str, &'a GridRow>) {
        for row in rows {
            into.insert(row.id(), row);
            walk(&row.children, into);
        }
    }
    let mut index = HashMap::new();
    walk(rows, &mut index);
    index
}

/// Construction des lignes. Une ligne dont les données n'ont pas changé est reprise telle quelle : ses cellules
/// ne sont pas redessinées.
struct Build<'a, T> {
    table: DataTable,
    id: Option<&'a (dyn Fn(&T) -> String + Send + Sync)>,
    sub_rows: Option<&'a SubRows<T>>,
    known: HashMap<&'a str, &'a GridRow>,
}

impl<T: Clone + PartialEq + Send + Sync + 'static> Build<'_, T> {
    fn rows(&self, data: &[T], depth: usize, parent: Option<&str>) -> Vec<GridRow> {
        data.iter().enumerate().map(|(index, original)| self.row(original, index, depth, parent)).collect()
    }

    fn row(&self, original: &T, index: usize, depth: usize, parent: Option<&str>) -> GridRow {
        let id = match (self.id, parent) {
            (Some(id), _) => id(original),
            (None, Some(parent)) => format!("{parent}.{index}"),
            (None, None) => index.to_string(),
        };
        let children = self.sub_rows.map(|sub_rows| self.rows(&sub_rows(original), depth + 1, Some(&id)));
        let same = |row: &&&GridRow| {
            row.index() == index
                && row.depth() == depth
                && row.data.parent.as_deref() == parent
                && row.original::<T>() == original
        };
        let data = self.known.get(id.as_str()).filter(same).map(|row| row.data.clone()).unwrap_or_else(|| {
            let parent = parent.map(str::to_string);
            Arc::new(RowData { id, index, depth, parent, original: Arc::new(original.clone()) })
        });
        GridRow { table: self.table, data, children: Arc::new(children.unwrap_or_default()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Item {
        id: &'static str,
        price: f64,
        parts: Vec<Item>,
    }

    fn item(id: &'static str, price: f64) -> Item {
        Item { id, price, parts: Vec::new() }
    }

    fn columns() -> Vec<DataColumn<Item>> {
        vec![
            DataColumn::new("id", |item: &Item| item.id),
            DataColumn::new("price", |item: &Item| item.price)
                .filter_with(|item, value| value.as_number().is_none_or(|most| item.price <= most)),
            DataColumn::display("actions"),
        ]
    }

    fn ids(rows: &[GridRow]) -> Vec<String> {
        rows.iter().map(|row| row.id().to_string()).collect()
    }

    fn in_owner(test: impl FnOnce()) {
        Owner::new_root(None).with(test);
    }

    #[test]
    fn rows_are_sorted_then_cut_into_pages() {
        in_owner(|| {
            let data = vec![item("b", 2.0), item("a", 3.0), item("c", 1.0)];
            let table = DataTable::builder(columns(), data)
                .row_id(|item| item.id.to_string())
                .page_size(2)
                .sorted_by(ColumnSort::desc("id"))
                .build();
            assert_eq!(ids(&table.page_rows()), ["c", "b"]);
            assert_eq!(table.page_count(), 2);
            assert!(table.has_next_page());
            table.set_page(1);
            assert_eq!(ids(&table.page_rows()), ["a"]);
            table.set_page_size(1);
            assert_eq!(table.pagination().get(), Pagination { page: 2, size: 1 });
        });
    }

    #[test]
    fn sorting_goes_through_both_directions_then_stops() {
        in_owner(|| {
            let table = DataTable::builder(columns(), vec![item("a", 1.0), item("b", 2.0)]).build();
            let (id, price) = (table.column("id").unwrap(), table.column("price").unwrap());
            id.toggle_sorting();
            assert_eq!(id.sorted(), Some(SortDirection::Ascending));
            id.toggle_sorting();
            assert_eq!(id.sorted(), Some(SortDirection::Descending));
            id.toggle_sorting();
            assert_eq!(id.sorted(), None);
            // Les nombres commencent par le plus grand.
            price.toggle_sorting();
            assert_eq!(price.sorted(), Some(SortDirection::Descending));
            assert!(!table.column("actions").unwrap().can_sort());
        });
    }

    #[test]
    fn columns_follow_order_visibility_and_pinning() {
        in_owner(|| {
            let table = DataTable::builder(columns(), vec![item("a", 1.0)])
                .column_order(["actions", "price"])
                .pinned_columns(PinSide::End, ["actions"])
                .build();
            let shown = || {
                let sides = [Some(PinSide::Start), None, Some(PinSide::End)];
                let columns = sides.into_iter().flat_map(|side| table.columns_at(side));
                columns.map(|column| column.id().to_string()).collect::<Vec<_>>()
            };
            assert_eq!(shown(), ["price", "id", "actions"]);
            table.column("price").unwrap().set_visible(false);
            table.column("id").unwrap().pin(Some(PinSide::Start));
            assert_eq!(shown(), ["id", "actions"]);
            assert_eq!(table.total_width(), 300.0);
        });
    }

    #[test]
    fn children_follow_their_parent() {
        in_owner(|| {
            let parent = Item { parts: vec![item("z", 1.0), item("y", 5.0)], ..item("a", 1.0) };
            let table = DataTable::builder(columns(), vec![parent, item("b", 1.0)])
                .row_id(|item| item.id.to_string())
                .sub_rows(|item| item.parts.clone())
                .page_size(1)
                .keep_children_with_parent()
                .sorted_by(ColumnSort::asc("id"))
                .build();
            assert_eq!(ids(&table.page_rows()), ["a"]);
            let parent = table.row("a").unwrap();
            parent.toggle_expanded();
            assert_eq!(ids(&table.page_rows()), ["a", "y", "z"]);
            assert_eq!(table.page_rows()[1].depth(), 1);
            table.row("y").unwrap().select(true);
            assert!(parent.is_partly_selected());
            assert!(!table.is_page_selected() && table.is_page_partly_selected());
            table.select_page(true);
            assert!(table.is_page_selected());
            assert_eq!(table.row_selection().get().len(), 3);
        });
    }

    #[test]
    fn filters_keep_matching_rows_and_count_values() {
        in_owner(|| {
            let data = vec![item("a", 1.0), item("b", 2.0), item("c", 2.0)];
            let table = DataTable::builder(columns(), data).row_id(|item| item.id.to_string()).build();
            let price = table.column("price").unwrap();
            assert_eq!(price.value_counts(), [(1.0.into(), 1), (2.0.into(), 2)]);
            price.set_filter(1.5);
            assert_eq!(ids(&table.page_rows()), ["a"]);
            price.set_filter(CellValue::Empty);
            assert_eq!(table.row_count(), 3);
        });
    }

    #[test]
    fn unchanged_rows_are_kept() {
        in_owner(|| {
            let data = RwSignal::new(vec![item("a", 1.0), item("b", 2.0)]);
            let table = DataTable::builder(columns(), data).row_id(|item| item.id.to_string()).build();
            let before = table.all_rows();
            data.update(|data| data[1].price = 9.0);
            let after = table.all_rows();
            assert!(before[0] == after[0] && before[1] != after[1]);
        });
    }

    #[test]
    fn pinned_rows_stay_on_every_page() {
        in_owner(|| {
            let data = vec![item("a", 1.0), item("b", 2.0), item("c", 2.0)];
            let table = DataTable::builder(columns(), data).row_id(|item| item.id.to_string()).page_size(1).build();
            table.row("c").unwrap().pin(Some(RowEdge::Top));
            assert_eq!(ids(&table.rows_at(RowEdge::Top)), ["c"]);
            assert_eq!(ids(&table.free_rows()), ["a"]);
            table.row("c").unwrap().pin(None);
            assert!(table.rows_at(RowEdge::Top).is_empty());
        });
    }
}
