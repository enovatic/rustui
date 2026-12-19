//! Colonnes : leur description, et leur état dans un tableau.

use super::value::{CellValue, SortBy};
use super::{CellEdit, ColumnSort, DataRow, DataTable, Edit, GridRow, PinSide, SortDirection};
use leptos::prelude::*;
use std::cmp::Ordering;
use std::marker::PhantomData;
use std::sync::Arc;

pub(crate) const DEFAULT_SIZE: f64 = 150.0;
const DEFAULT_MIN_SIZE: f64 = 20.0;
/// Plus grand entier exact de JavaScript : aucune limite en pratique.
const DEFAULT_MAX_SIZE: f64 = 9_007_199_254_740_991.0;

type Read = Arc<dyn Fn(&GridRow) -> CellValue + Send + Sync>;
type Compare = Arc<dyn Fn(&GridRow, &GridRow) -> Ordering + Send + Sync>;
type Matches = Arc<dyn Fn(&GridRow, &CellValue) -> bool + Send + Sync>;
type CellView = Arc<dyn Fn(GridRow) -> AnyView + Send + Sync>;
type LiveView = Arc<dyn Fn(Signal<GridRow>) -> AnyView + Send + Sync>;
type HeaderView = Arc<dyn Fn(GridColumn) -> AnyView + Send + Sync>;
type StaticView = Arc<dyn Fn() -> AnyView + Send + Sync>;

#[derive(Clone)]
pub(crate) enum Header {
    Text(String),
    View(HeaderView),
}

/// Description d'une colonne, sans le type des lignes.
#[derive(Clone)]
pub(crate) struct Definition {
    pub id: String,
    pub header: Option<Header>,
    pub read: Option<Read>,
    pub cell: Option<CellView>,
    /// Contenu qui reste en place quand la ligne change.
    pub live: Option<LiveView>,
    pub sort_by: SortBy,
    pub compare: Option<Compare>,
    pub sort_desc_first: Option<bool>,
    pub empty_last: bool,
    pub matches: Option<Matches>,
    pub size: f64,
    pub min_size: Option<f64>,
    pub max_size: Option<f64>,
    pub sortable: bool,
    pub hideable: bool,
    pub resizable: bool,
    pub pinnable: bool,
    pub movable: bool,
    pub header_title: Option<String>,
    pub header_class: String,
    pub cell_class: String,
    pub skeleton: Option<StaticView>,
    pub expanded: Option<CellView>,
    pub auto_size: bool,
    pub fill_width: bool,
    pub cells_selectable: bool,
    pub edit: Option<Edit>,
}

/// Description d'une colonne pour des lignes de type `T`.
///
/// ```
/// # use rustui::DataColumn;
/// # #[derive(Clone, PartialEq)] struct User { name: String }
/// let column = DataColumn::new("name", |user: &User| user.name.clone()).header("Name").size(200.0);
/// ```
#[derive(Clone)]
pub struct DataColumn<T> {
    pub(super) definition: Definition,
    row: PhantomData<fn(T)>,
}

impl<T: Send + Sync + 'static> DataColumn<T> {
    /// Colonne qui lit une valeur dans la ligne : elle se trie, se filtre et s'affiche sans autre réglage.
    pub fn new<V: Into<CellValue>>(
        id: impl Into<String>,
        value: impl Fn(&T) -> V + Send + Sync + 'static,
    ) -> DataColumn<T> {
        let mut column = Self::display(id);
        column.definition.read = Some(Arc::new(move |row| value(row.original::<T>()).into()));
        column
    }

    /// Colonne sans valeur : case à cocher, boutons, poignée.
    pub fn display(id: impl Into<String>) -> Self {
        let definition = Definition {
            id: id.into(),
            header: None,
            read: None,
            cell: None,
            live: None,
            sort_by: SortBy::Auto,
            compare: None,
            sort_desc_first: None,
            empty_last: false,
            matches: None,
            size: DEFAULT_SIZE,
            min_size: None,
            max_size: None,
            sortable: true,
            hideable: true,
            resizable: true,
            pinnable: true,
            movable: true,
            header_title: None,
            header_class: String::new(),
            cell_class: String::new(),
            skeleton: None,
            expanded: None,
            auto_size: false,
            fill_width: false,
            cells_selectable: true,
            edit: None,
        };
        Self { definition, row: PhantomData }
    }

    /// Texte de l'en-tête.
    pub fn header(mut self, text: impl Into<String>) -> Self {
        self.definition.header = Some(Header::Text(text.into()));
        self
    }

    /// En-tête dessiné par l'appelant, le plus souvent avec `DataGridColumnHeader`.
    pub fn header_view<V: IntoView + 'static>(
        mut self,
        view: impl Fn(GridColumn) -> V + Send + Sync + 'static,
    ) -> Self {
        self.definition.header = Some(Header::View(Arc::new(move |column| view(column).into_any())));
        self
    }

    /// Contenu des cellules. Sans lui, la valeur est affichée telle quelle.
    pub fn cell<V: IntoView + 'static>(mut self, view: impl Fn(DataRow<T>) -> V + Send + Sync + 'static) -> Self {
        self.definition.cell = Some(Arc::new(move |row| view(DataRow::new(row)).into_any()));
        self
    }

    /// Contenu qui reste en place quand la ligne change, au lieu d'être reconstruit : une liste ou un calendrier y
    /// restent ouverts pendant une modification. Lire la ligne dans une fermeture ou un `Memo`.
    pub fn cell_live<V: IntoView + 'static>(
        mut self,
        view: impl Fn(Signal<DataRow<T>>) -> V + Send + Sync + 'static,
    ) -> Self {
        self.definition.live = Some(Arc::new(move |row: Signal<GridRow>| {
            view(Signal::derive(move || DataRow::new(row.get()))).into_any()
        }));
        self
    }

    /// Largeur en pixels, 150 par défaut.
    pub fn size(mut self, size: f64) -> Self {
        self.definition.size = size;
        self
    }

    pub fn min_size(mut self, size: f64) -> Self {
        self.definition.min_size = Some(size);
        self
    }

    pub fn max_size(mut self, size: f64) -> Self {
        self.definition.max_size = Some(size);
        self
    }

    pub fn sortable(mut self, sortable: bool) -> Self {
        self.definition.sortable = sortable;
        self
    }

    /// Comparaison des valeurs, devinée par défaut.
    pub fn sort_by(mut self, sort_by: SortBy) -> Self {
        self.definition.sort_by = sort_by;
        self
    }

    /// Ordre propre à la colonne, par exemple celui d'une priorité.
    pub fn sort_with(mut self, compare: impl Fn(&T, &T) -> Ordering + Send + Sync + 'static) -> Self {
        self.definition.compare = Some(Arc::new(move |a, b| compare(a.original::<T>(), b.original::<T>())));
        self
    }

    /// Vrai pour trier d'abord par ordre décroissant. Par défaut, c'est le cas de tout sauf du texte.
    pub fn sort_desc_first(mut self, desc: bool) -> Self {
        self.definition.sort_desc_first = Some(desc);
        self
    }

    /// Place les valeurs vides à la fin, dans les deux sens de tri.
    pub fn sort_empty_last(mut self) -> Self {
        self.definition.empty_last = true;
        self
    }

    /// Ligne gardée ou non selon la valeur du filtre. Sans cette fonction, filtrer la colonne n'a pas d'effet.
    pub fn filter_with(mut self, keep: impl Fn(&T, &CellValue) -> bool + Send + Sync + 'static) -> Self {
        self.definition.matches = Some(Arc::new(move |row, value| keep(row.original::<T>(), value)));
        self
    }

    pub fn hideable(mut self, hideable: bool) -> Self {
        self.definition.hideable = hideable;
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.definition.resizable = resizable;
        self
    }

    pub fn pinnable(mut self, pinnable: bool) -> Self {
        self.definition.pinnable = pinnable;
        self
    }

    /// Faux : la colonne n'a pas de poignée dans `DataGridTableDnd`.
    pub fn movable(mut self, movable: bool) -> Self {
        self.definition.movable = movable;
        self
    }

    /// Nom de la colonne dans les menus, si l'en-tête n'est pas un simple texte.
    pub fn header_title(mut self, title: impl Into<String>) -> Self {
        self.definition.header_title = Some(title.into());
        self
    }

    pub fn header_class(mut self, class: impl Into<String>) -> Self {
        self.definition.header_class = class.into();
        self
    }

    pub fn cell_class(mut self, class: impl Into<String>) -> Self {
        self.definition.cell_class = class.into();
        self
    }

    /// Contenu affiché à la place de chaque cellule pendant le chargement.
    pub fn skeleton<V: IntoView + 'static>(mut self, view: impl Fn() -> V + Send + Sync + 'static) -> Self {
        self.definition.skeleton = Some(Arc::new(move || view().into_any()));
        self
    }

    /// Détail affiché sous une ligne dépliée, sur toute la largeur.
    pub fn expanded_content<V: IntoView + 'static>(
        mut self,
        view: impl Fn(DataRow<T>) -> V + Send + Sync + 'static,
    ) -> Self {
        self.definition.expanded = Some(Arc::new(move |row| view(DataRow::new(row)).into_any()));
        self
    }

    /// La colonne prend la place libre au premier affichage, puis suit la largeur du tableau.
    /// Demande des colonnes redimensionnables.
    pub fn auto_size(mut self) -> Self {
        self.definition.auto_size = true;
        self
    }

    /// La colonne occupe en permanence la place libre à droite des colonnes redimensionnables.
    pub fn fill_width(mut self) -> Self {
        self.definition.fill_width = true;
        self
    }

    /// Faux : les cellules de la colonne restent hors de la sélection de cellules.
    pub fn cells_selectable(mut self, selectable: bool) -> Self {
        self.definition.cells_selectable = selectable;
        self
    }

    /// Rend les cellules modifiables dans un tableau à sélection de cellules.
    pub fn cell_edit(mut self, edit: CellEdit<T>) -> Self {
        self.definition.edit = Some(edit.edit);
        self
    }
}

/// Colonne d'un tableau. Ses méthodes suivent l'état du tableau.
#[derive(Clone)]
pub struct GridColumn {
    pub(crate) table: DataTable,
    pub(crate) definition: Arc<Definition>,
}

impl PartialEq for GridColumn {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.definition, &other.definition)
    }
}

impl GridColumn {
    pub fn id(&self) -> &str {
        &self.definition.id
    }

    pub fn table(&self) -> DataTable {
        self.table
    }

    /// Nom de la colonne : `header_title`, sinon le texte de l'en-tête, sinon l'identifiant.
    pub fn label(&self) -> String {
        match (&self.definition.header_title, &self.definition.header) {
            (Some(title), _) | (None, Some(Header::Text(title))) => title.clone(),
            _ => self.definition.id.clone(),
        }
    }

    // -------------------------------------------------------------- tri

    pub fn can_sort(&self) -> bool {
        self.definition.sortable && self.definition.read.is_some()
    }

    pub fn sorted(&self) -> Option<SortDirection> {
        self.table.sorting().with(|sorting| {
            let sort = sorting.iter().find(|sort| sort.id == self.definition.id)?;
            Some(if sort.desc { SortDirection::Descending } else { SortDirection::Ascending })
        })
    }

    /// Trie le tableau sur cette seule colonne.
    pub fn sort(&self, desc: bool) {
        self.table.sorting().set(vec![ColumnSort { id: self.definition.id.clone(), desc }]);
    }

    /// Ajoute cette colonne au tri en cours, ou y change son sens.
    pub fn sort_also(&self, desc: bool) {
        self.table.sorting().update(|sorting| match sorting.iter_mut().find(|sort| sort.id == self.definition.id) {
            Some(sort) => sort.desc = desc,
            None => sorting.push(ColumnSort { id: self.definition.id.clone(), desc }),
        });
    }

    pub fn clear_sorting(&self) {
        self.table.sorting().update(|sorting| sorting.retain(|sort| sort.id != self.definition.id));
    }

    /// Passe au tri suivant : premier sens, sens opposé, puis aucun tri.
    pub fn toggle_sorting(&self) {
        let first = self.definition.sort_desc_first.unwrap_or_else(|| self.table.sorts_desc_first(self));
        match self.sorted() {
            None => self.sort(first),
            Some(direction) if (direction == SortDirection::Descending) == first => self.sort(!first),
            Some(_) => self.clear_sorting(),
        }
    }

    // -------------------------------------------------------------- visibilité

    pub fn can_hide(&self) -> bool {
        self.definition.hideable
    }

    pub fn is_visible(&self) -> bool {
        self.table.column_visibility().with(|shown| shown.get(&self.definition.id).copied().unwrap_or(true))
    }

    pub fn set_visible(&self, visible: bool) {
        if self.can_hide() {
            self.table.column_visibility().update(|shown| {
                shown.insert(self.definition.id.clone(), visible);
            });
        }
    }

    // -------------------------------------------------------------- épinglage et place

    pub fn can_pin(&self) -> bool {
        self.definition.pinnable
    }

    pub fn pinned(&self) -> Option<PinSide> {
        self.table.column_pinning().with(|pinning| pinning.side(&self.definition.id))
    }

    pub fn pin(&self, side: Option<PinSide>) {
        let id = &self.definition.id;
        self.table.column_pinning().update(|pinning| {
            pinning.start.retain(|other| other != id);
            pinning.end.retain(|other| other != id);
            match side {
                Some(PinSide::Start) => pinning.start.push(id.clone()),
                Some(PinSide::End) => pinning.end.push(id.clone()),
                None => {}
            }
        });
    }

    // -------------------------------------------------------------- largeur

    pub fn can_resize(&self) -> bool {
        self.definition.resizable
    }

    /// Largeur en pixels.
    pub fn width(&self) -> f64 {
        let chosen = self.table.column_sizing().with(|sizes| sizes.get(&self.definition.id).copied());
        chosen.unwrap_or(self.definition.size).max(self.min_size()).min(self.max_size())
    }

    pub fn min_size(&self) -> f64 {
        self.definition.min_size.unwrap_or(DEFAULT_MIN_SIZE)
    }

    pub fn max_size(&self) -> f64 {
        self.definition.max_size.unwrap_or(DEFAULT_MAX_SIZE)
    }

    pub fn reset_size(&self) {
        self.table.column_sizing().update(|sizes| {
            sizes.remove(&self.definition.id);
        });
    }

    pub fn is_resizing(&self) -> bool {
        self.table.column_resizing().with(|drag| drag.as_ref().is_some_and(|drag| drag.column == self.definition.id))
    }

    // -------------------------------------------------------------- filtre

    pub fn filter_value(&self) -> Option<CellValue> {
        self.table
            .column_filters()
            .with(|filters| filters.iter().find(|filter| filter.id == self.definition.id).map(|f| f.value.clone()))
    }

    /// Filtre la colonne. Une valeur vide retire le filtre.
    pub fn set_filter(&self, value: impl Into<CellValue>) {
        let value = value.into();
        let id = &self.definition.id;
        let is_empty = match &value {
            CellValue::Empty => true,
            CellValue::Text(text) => text.is_empty(),
            _ => false,
        };
        self.table.column_filters().update(|filters| {
            if is_empty {
                filters.retain(|filter| filter.id != *id);
            } else if let Some(filter) = filters.iter_mut().find(|filter| filter.id == *id) {
                filter.value = value;
            } else {
                filters.push(super::ColumnFilter { id: id.clone(), value });
            }
        });
    }

    /// Nombre de lignes pour chaque valeur, les filtres des autres colonnes appliqués.
    pub fn value_counts(&self) -> Vec<(CellValue, usize)> {
        self.table.value_counts(self)
    }

    // -------------------------------------------------------------- contenu

    pub(crate) fn value(&self, row: &GridRow) -> CellValue {
        self.definition.read.as_ref().map(|read| read(row)).unwrap_or_default()
    }

    pub(crate) fn header_content(&self) -> AnyView {
        match &self.definition.header {
            Some(Header::Text(text)) => (!text.is_empty()).then(|| text.clone()).into_any(),
            Some(Header::View(view)) => view(self.clone()),
            None => ().into_any(),
        }
    }

    /// Contenu d'une cellule, qui suit les changements de sa ligne.
    pub(crate) fn live_content(&self, row: Signal<GridRow>) -> AnyView {
        match &self.definition.live {
            Some(view) => untrack(|| view(row)),
            None => self.cell_content(row.get()),
        }
    }

    pub(crate) fn cell_content(&self, row: GridRow) -> AnyView {
        match (&self.definition.cell, &self.definition.live) {
            (Some(view), _) => view(row),
            (None, Some(view)) => view(Signal::stored(row)),
            (None, None) => {
                let text = self.value(&row).to_string();
                (!text.is_empty()).then_some(text).into_any()
            }
        }
    }
}
