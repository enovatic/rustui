//! Sélection de cellules : d'après `cellSelectionFeature` de TanStack Table 9 (MIT, Tanner Linsley).

use super::{CellValue, DataTable, GridColumn, GridRow, PinSide};
use leptos::prelude::*;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::Arc;

/// Cellule d'un tableau, désignée par sa ligne et sa colonne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridCell {
    pub row: String,
    pub column: String,
}

impl GridCell {
    pub fn new(row: impl Into<String>, column: impl Into<String>) -> Self {
        Self { row: row.into(), column: column.into() }
    }
}

/// Plage de cellules, d'un coin au coin opposé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellRange {
    /// Coin de départ. Celui de la dernière plage est la cellule active.
    pub anchor: GridCell,
    pub focus: GridCell,
    /// Vrai si la plage retire ses cellules des plages précédentes.
    pub excluded: bool,
}

impl CellRange {
    pub fn new(anchor: GridCell, focus: GridCell) -> Self {
        Self { anchor, focus, excluded: false }
    }

    pub fn one(cell: GridCell) -> Self {
        Self::new(cell.clone(), cell)
    }
}

/// Rectangle de cellules, bords compris. Les lignes se comptent sur toutes les pages, dans l'ordre affiché.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CellBounds {
    pub top: usize,
    pub left: usize,
    pub bottom: usize,
    pub right: usize,
}

impl CellBounds {
    pub(crate) fn between(a: (usize, usize), b: (usize, usize)) -> Self {
        Self { top: a.0.min(b.0), left: a.1.min(b.1), bottom: a.0.max(b.0), right: a.1.max(b.1) }
    }

    pub fn contains(&self, row: usize, column: usize) -> bool {
        (self.top..=self.bottom).contains(&row) && (self.left..=self.right).contains(&column)
    }

    fn meet(&self, other: &Self) -> Option<Self> {
        let meet = Self {
            top: self.top.max(other.top),
            left: self.left.max(other.left),
            bottom: self.bottom.min(other.bottom),
            right: self.right.min(other.right),
        };
        (meet.top <= meet.bottom && meet.left <= meet.right).then_some(meet)
    }

    /// Morceaux de ce rectangle qui restent hors de l'autre.
    fn without(&self, other: &Self) -> Vec<Self> {
        let Some(hole) = self.meet(other) else { return vec![*self] };
        let mut rest = Vec::with_capacity(4);
        if self.top < hole.top {
            rest.push(Self { bottom: hole.top - 1, ..*self });
        }
        if hole.bottom < self.bottom {
            rest.push(Self { top: hole.bottom + 1, ..*self });
        }
        if self.left < hole.left {
            rest.push(Self { left: self.left, right: hole.left - 1, ..hole });
        }
        if hole.right < self.right {
            rest.push(Self { left: hole.right + 1, right: self.right, ..hole });
        }
        rest
    }

    /// Réunion de deux rectangles qui se touchent par un côté entier.
    fn joined(&self, other: &Self) -> Option<Self> {
        let rows = self.top == other.top && self.bottom == other.bottom;
        let columns = self.left == other.left && self.right == other.right;
        let beside = self.right + 1 == other.left || other.right + 1 == self.left;
        let stacked = self.bottom + 1 == other.top || other.bottom + 1 == self.top;
        (rows && beside || columns && stacked).then(|| Self {
            top: self.top.min(other.top),
            left: self.left.min(other.left),
            bottom: self.bottom.max(other.bottom),
            right: self.right.max(other.right),
        })
    }
}

fn join_all(mut bounds: Vec<CellBounds>) -> Vec<CellBounds> {
    'again: loop {
        for i in 0..bounds.len() {
            for j in i + 1..bounds.len() {
                if let Some(joined) = bounds[i].joined(&bounds[j]) {
                    bounds.remove(j);
                    bounds[i] = joined;
                    continue 'again;
                }
            }
        }
        bounds.sort();
        return bounds;
    }
}

/// Rectangles sans recouvrement qui résultent des plages, ajoutées ou retirées l'une après l'autre.
fn resolve(operations: impl IntoIterator<Item = (CellBounds, bool)>) -> Vec<CellBounds> {
    let mut selected: Vec<CellBounds> = Vec::new();
    for (bounds, excluded) in operations {
        if excluded {
            selected = join_all(selected.iter().flat_map(|kept| kept.without(&bounds)).collect());
            continue;
        }
        let mut added = vec![bounds];
        for kept in &selected {
            added = added.iter().flat_map(|part| part.without(kept)).collect();
        }
        if !added.is_empty() {
            selected.append(&mut added);
            selected = join_all(selected);
        }
    }
    selected.sort();
    selected
}

/// Sens d'un déplacement d'une cellule à l'autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellStep {
    Up,
    Down,
    Left,
    Right,
}

/// Lignes et colonnes dans l'ordre affiché, avec la place de chacune.
#[derive(Clone, PartialEq)]
pub(crate) struct Places {
    pub rows: Arc<Vec<GridRow>>,
    pub columns: Arc<Vec<GridColumn>>,
    row_at: HashMap<String, usize>,
    column_at: HashMap<String, usize>,
}

impl Places {
    pub(super) fn read(table: DataTable) -> Self {
        let rows = table.open(table.sorted_rows().get()).0;
        let sides = [Some(PinSide::Start), None, Some(PinSide::End)];
        let columns: Vec<_> = sides.into_iter().flat_map(|side| table.columns_at(side)).collect();
        Self {
            row_at: rows.iter().enumerate().map(|(at, row)| (row.id().to_string(), at)).collect(),
            column_at: columns.iter().enumerate().map(|(at, column)| (column.id().to_string(), at)).collect(),
            rows,
            columns: Arc::new(columns),
        }
    }

    pub fn row(&self, id: &str) -> Option<usize> {
        self.row_at.get(id).copied()
    }

    pub fn column(&self, id: &str) -> Option<usize> {
        self.column_at.get(id).copied()
    }

    pub fn of(&self, cell: &GridCell) -> Option<(usize, usize)> {
        Some((self.row(&cell.row)?, self.column(&cell.column)?))
    }

    pub fn selectable(&self) -> impl Iterator<Item = &GridColumn> {
        self.columns.iter().filter(|column| column.can_select_cells())
    }
}

/// Aspect d'une cellule : son état et les bords où la sélection s'arrête.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CellLook {
    pub selected: bool,
    pub focused: bool,
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
    pub left: bool,
}

impl DataTable {
    /// Plages choisies, dans l'ordre. La dernière porte la cellule active.
    pub fn cell_selection(self) -> RwSignal<Vec<CellRange>> {
        self.state().cell_selection
    }

    pub(crate) fn places(self) -> Memo<Places> {
        self.state().places
    }

    /// Rectangles sélectionnés, sans recouvrement, de haut en bas.
    pub fn cell_bounds(self) -> Vec<CellBounds> {
        self.state().cell_bounds.get()
    }

    pub(super) fn read_cell_bounds(self) -> Vec<CellBounds> {
        self.cell_selection().with(|ranges| {
            if ranges.is_empty() {
                return Vec::new();
            }
            self.places().with(|places| {
                resolve(ranges.iter().filter_map(|range| {
                    let bounds = CellBounds::between(places.of(&range.anchor)?, places.of(&range.focus)?);
                    Some((bounds, range.excluded))
                }))
            })
        })
    }

    /// Cellule active, si sa ligne et sa colonne existent encore.
    pub fn focused_cell(self) -> Option<(GridRow, GridColumn)> {
        let cell = self.cell_selection().with(|ranges| ranges.last().map(|range| range.anchor.clone()))?;
        Some((self.row(&cell.row)?, self.column(&cell.column)?))
    }

    /// Ne garde que cette cellule.
    pub fn focus_cell(self, cell: GridCell) {
        self.cell_selection().set(vec![CellRange::one(cell)]);
    }

    /// Remplace la sélection par cette plage.
    pub fn select_cells(self, range: CellRange) {
        self.cell_selection().set(vec![range]);
    }

    pub fn select_all_cells(self) {
        let range = untrack(|| {
            self.places().with(|places| {
                let first = GridCell::new(places.rows.first()?.id(), places.selectable().next()?.id());
                let last = GridCell::new(places.rows.last()?.id(), places.selectable().last()?.id());
                Some(CellRange::new(first, last))
            })
        });
        if let Some(range) = range {
            self.select_cells(range);
        }
    }

    pub fn clear_cells(self) {
        self.cell_selection().set(Vec::new());
    }

    /// Nombre de cellules sélectionnées, sur toutes les pages.
    pub fn selected_cell_count(self) -> usize {
        let bounds = self.cell_bounds();
        self.places().with(|places| {
            let count = |bound: &CellBounds| {
                let columns = places.columns.iter().take(bound.right + 1).skip(bound.left);
                (bound.bottom - bound.top + 1) * columns.filter(|column| column.can_select_cells()).count()
            };
            bounds.iter().map(count).sum()
        })
    }

    /// Appui sur une cellule. `extend` agrandit la plage active ; `add` en commence une autre, ou retire la cellule
    /// si elle est déjà choisie.
    pub(crate) fn press_cell(self, cell: GridCell, extend: bool, add: bool) {
        let selected = add && untrack(|| self.cell_look(&cell).selected);
        self.cell_selection().update(|ranges| {
            if let Some(active) = ranges.last_mut().filter(|_| extend) {
                active.focus = cell;
                return;
            }
            if !add {
                ranges.clear();
            }
            ranges.push(CellRange { excluded: selected, ..CellRange::one(cell) });
        });
    }

    /// Étend la plage active jusqu'à cette cellule.
    pub(crate) fn drag_cells_to(self, cell: GridCell) {
        let moved = self.cell_selection().with_untracked(|ranges| ranges.last().is_some_and(|last| last.focus != cell));
        if moved {
            self.cell_selection().update(|ranges| {
                if let Some(active) = ranges.last_mut() {
                    active.focus = cell;
                }
            });
        }
    }

    /// Cellule voisine dans la page affichée.
    fn cell_beside(self, from: &GridCell, step: CellStep) -> Option<GridCell> {
        let rows = self.page_rows();
        self.places().with(|places| {
            let columns = &places.columns;
            let row = rows.iter().position(|row| row.id() == from.row)?;
            let column = places.column(&from.column)?;
            let selectable = |at: &usize| columns[*at].can_select_cells();
            let (row, column) = match step {
                CellStep::Up => (row.checked_sub(1)?, column),
                CellStep::Down => (row + 1, column),
                CellStep::Left => (row, (0..column).rev().find(selectable)?),
                CellStep::Right => (row, (column + 1..columns.len()).find(selectable)?),
            };
            let near = |distance: usize| {
                let before = column.checked_sub(distance);
                before.into_iter().chain([column + distance]).filter(|at| *at < columns.len()).find(selectable)
            };
            let column = (0..columns.len()).find_map(near)?;
            Some(GridCell::new(rows.get(row)?.id(), columns[column].id()))
        })
    }

    /// Déplace la cellule active, ou choisit la première cellule s'il n'y en a pas.
    pub fn move_cell(self, step: CellStep) {
        let next = untrack(|| match self.cell_selection().with(|ranges| ranges.last().cloned()) {
            Some(active) => self.cell_beside(&active.anchor, step),
            None => {
                let row = self.page_rows().into_iter().next()?;
                self.places().with(|places| Some(GridCell::new(row.id(), places.selectable().next()?.id())))
            }
        });
        if let Some(next) = next {
            self.focus_cell(next);
        }
    }

    /// Agrandit ou réduit la plage active d'une cellule.
    pub fn extend_cells(self, step: CellStep) {
        let Some(active) = self.cell_selection().with_untracked(|ranges| ranges.last().cloned()) else {
            return self.move_cell(step);
        };
        if let Some(next) = untrack(|| self.cell_beside(&active.focus, step)) {
            self.cell_selection().update(|ranges| {
                if let Some(active) = ranges.last_mut() {
                    active.focus = next;
                }
            });
        }
    }

    pub(crate) fn cell_look(self, cell: &GridCell) -> CellLook {
        let focused = self.cell_selection().with(|ranges| ranges.last().is_some_and(|range| range.anchor == *cell));
        let bounds = self.state().cell_bounds;
        let place = || {
            let (row, column) = self.places().with(|places| {
                let at = places.of(cell)?;
                places.columns[at.1].can_select_cells().then_some(at)
            })?;
            bounds.with(|bounds| {
                let holds = |row: Option<usize>, column: Option<usize>| {
                    row.zip(column).is_some_and(|(row, column)| bounds.iter().any(|bound| bound.contains(row, column)))
                };
                let (here, there) = (Some(row), Some(column));
                holds(here, there).then(|| CellLook {
                    selected: true,
                    focused,
                    top: !holds(row.checked_sub(1), there),
                    right: !holds(here, Some(column + 1)),
                    bottom: !holds(Some(row + 1), there),
                    left: !holds(here, column.checked_sub(1)),
                })
            })
        };
        let empty = bounds.with(Vec::is_empty);
        (!empty).then(place).flatten().unwrap_or(CellLook { focused, ..CellLook::default() })
    }
}

// ------------------------------------------------------------------ modification

/// Champ de saisie ouvert sur une cellule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellEditor {
    /// Une seule ligne.
    Text,
    /// Le champ s'allonge vers le bas quand le texte passe à la ligne.
    TextArea,
}

type Editable = Arc<dyn Fn(&GridRow) -> bool + Send + Sync>;
type Parse = Arc<dyn Fn(&str, &GridRow) -> Option<CellValue> + Send + Sync>;
type Format = Arc<dyn Fn(&CellValue, &GridRow) -> String + Send + Sync>;

#[derive(Clone, Default)]
pub(crate) struct Edit {
    pub editor: Option<CellEditor>,
    editable: Option<Editable>,
    parse: Option<Parse>,
    format: Option<Format>,
    pub cleared: CellValue,
}

impl Edit {
    /// Valeur écrite par un texte, ou `None` si la colonne le refuse.
    pub fn parse(&self, raw: &str, row: &GridRow) -> Option<CellValue> {
        match &self.parse {
            Some(parse) => parse(raw, row),
            None => Some(raw.into()),
        }
    }

    pub fn has_parse(&self) -> bool {
        self.parse.is_some()
    }

    pub fn accepts(&self, row: &GridRow) -> bool {
        self.editable.as_ref().is_none_or(|editable| editable(row))
    }
}

/// Façon de modifier les cellules d'une colonne : saisie, collage, recopie et effacement.
///
/// ```
/// # use rustui::{CellEdit, DataColumn};
/// # #[derive(Clone, PartialEq)] struct Product { stock: u32 }
/// let stock = DataColumn::new("stock", |product: &Product| product.stock)
///     .cell_edit(CellEdit::text().parse(|raw, _| raw.trim().parse::<u32>().ok()).clear_value(0));
/// ```
pub struct CellEdit<T> {
    pub(super) edit: Edit,
    row: PhantomData<fn(T)>,
}

impl<T: 'static> Default for CellEdit<T> {
    fn default() -> Self {
        Self { edit: Edit::default(), row: PhantomData }
    }
}

impl<T: 'static> CellEdit<T> {
    /// Cellules modifiables dont l'appelant fournit la saisie.
    pub fn new() -> Self {
        Self::default()
    }

    /// Saisie sur une ligne, ouverte par le tableau.
    pub fn text() -> Self {
        Self { edit: Edit { editor: Some(CellEditor::Text), ..Edit::default() }, row: PhantomData }
    }

    /// Saisie sur plusieurs lignes, ouverte par le tableau.
    pub fn text_area() -> Self {
        Self { edit: Edit { editor: Some(CellEditor::TextArea), ..Edit::default() }, row: PhantomData }
    }

    /// Lignes dont la cellule peut changer. Toutes, par défaut.
    pub fn editable(mut self, editable: impl Fn(&T) -> bool + Send + Sync + 'static) -> Self {
        self.edit.editable = Some(Arc::new(move |row| editable(row.original::<T>())));
        self
    }

    /// Valeur d'un texte saisi ou collé. `None` refuse le texte.
    pub fn parse<V: Into<CellValue>>(mut self, parse: impl Fn(&str, &T) -> Option<V> + Send + Sync + 'static) -> Self {
        self.edit.parse = Some(Arc::new(move |raw, row| parse(raw, row.original::<T>()).map(Into::into)));
        self
    }

    /// Texte d'une valeur, pour la saisie et la copie.
    pub fn format(mut self, format: impl Fn(&CellValue, &T) -> String + Send + Sync + 'static) -> Self {
        self.edit.format = Some(Arc::new(move |value, row| format(value, row.original::<T>())));
        self
    }

    /// Valeur d'une cellule effacée. Vide, par défaut.
    pub fn clear_value(mut self, value: impl Into<CellValue>) -> Self {
        self.edit.cleared = value.into();
        self
    }
}

impl GridColumn {
    pub(crate) fn can_select_cells(&self) -> bool {
        self.definition.cells_selectable
    }

    /// Réglages de modification, si la cellule de cette ligne peut changer.
    pub(crate) fn writable(&self, row: &GridRow) -> Option<&Edit> {
        self.definition.edit.as_ref().filter(|edit| edit.accepts(row))
    }

    /// Texte d'une cellule pour la saisie et la copie.
    pub(crate) fn cell_text(&self, row: &GridRow) -> String {
        let value = self.value(row);
        match self.definition.edit.as_ref().and_then(|edit| edit.format.as_ref()) {
            Some(format) => format(&value, row),
            None => value.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(top: usize, left: usize, bottom: usize, right: usize) -> CellBounds {
        CellBounds { top, left, bottom, right }
    }

    #[test]
    fn ranges_add_up_without_overlap() {
        assert_eq!(resolve([(area(0, 0, 1, 1), false), (area(1, 1, 2, 2), false)]).len(), 3);
        assert_eq!(resolve([(area(0, 0, 1, 0), false), (area(0, 1, 1, 3), false)]), [area(0, 0, 1, 3)]);
        assert_eq!(resolve([(area(0, 0, 4, 4), false), (area(1, 1, 2, 2), false)]), [area(0, 0, 4, 4)]);
    }

    #[test]
    fn an_excluded_range_leaves_a_hole() {
        let around = resolve([(area(0, 0, 2, 2), false), (area(1, 1, 1, 1), true)]);
        assert_eq!(around, [area(0, 0, 0, 2), area(1, 0, 1, 0), area(1, 2, 1, 2), area(2, 0, 2, 2)]);
        assert_eq!(resolve([(area(1, 1, 1, 1), false), (area(0, 0, 2, 2), true)]), []);
    }
}
