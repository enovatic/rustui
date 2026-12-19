//! Textes du tableau de données : d'après `data-grid-i18n.tsx` (MIT, ReUI).

/// Tous les textes du tableau. Les textes qui contiennent une valeur sont des fonctions : chaque langue y place
/// les mots et le pluriel à sa façon.
///
/// ```
/// # use rustui::{DataGridI18n, DEFAULT_DATA_GRID_I18N};
/// static FRENCH: DataGridI18n = DataGridI18n {
///     rows_per_page: "Lignes par page",
///     pagination_info: |from, to, count| format!("{from} à {to} sur {count}"),
///     ..DEFAULT_DATA_GRID_I18N
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DataGridI18n {
    pub sort_ascending: &'static str,
    pub sort_descending: &'static str,
    pub pin_column_start: &'static str,
    pub pin_column_end: &'static str,
    pub move_column_start: &'static str,
    pub move_column_end: &'static str,
    pub columns_menu: &'static str,
    /// Reçoit le nom de la colonne.
    pub unpin_column: fn(&str) -> String,
    pub toggle_columns: &'static str,
    pub row_create: &'static str,
    pub pin_row: &'static str,
    pub unpin_row: &'static str,
    pub select_row: &'static str,
    pub select_all: &'static str,
    pub expand_row: &'static str,
    pub collapse_row: &'static str,
    pub drag_to_reorder: &'static str,
    pub drag_to_reorder_row: &'static str,
    pub reordering_unavailable: &'static str,
    pub loading: &'static str,
    pub empty: &'static str,
    pub all_rows_loaded: &'static str,
    pub rows_per_page: &'static str,
    /// Reçoit la première ligne, la dernière et le total.
    pub pagination_info: fn(usize, usize, usize) -> String,
    pub previous_page: &'static str,
    pub next_page: &'static str,
    pub go_to_page: fn(usize) -> String,
    pub pagination_ellipsis: &'static str,
    pub filter_selected_count: fn(usize) -> String,
    pub filter_no_results: &'static str,
    pub filter_clear: &'static str,
}

pub const DEFAULT_DATA_GRID_I18N: DataGridI18n = DataGridI18n {
    sort_ascending: "Asc",
    sort_descending: "Desc",
    pin_column_start: "Pin to left",
    pin_column_end: "Pin to right",
    move_column_start: "Move to left",
    move_column_end: "Move to right",
    columns_menu: "Columns",
    unpin_column: |title| format!("Unpin {title} column"),
    toggle_columns: "Toggle Columns",
    row_create: "Add row",
    pin_row: "Pin row",
    unpin_row: "Unpin row",
    select_row: "Select row",
    select_all: "Select all",
    expand_row: "Expand row",
    collapse_row: "Collapse row",
    drag_to_reorder: "Drag to reorder",
    drag_to_reorder_row: "Drag to reorder row",
    reordering_unavailable: "Reordering unavailable",
    loading: "Loading...",
    empty: "No data available",
    all_rows_loaded: "All records loaded",
    rows_per_page: "Rows per page",
    pagination_info: |from, to, count| format!("{from} - {to} of {count}"),
    previous_page: "Go to previous page",
    next_page: "Go to next page",
    go_to_page: |page| format!("Go to page {page}"),
    pagination_ellipsis: "...",
    filter_selected_count: |count| format!("{count} selected"),
    filter_no_results: "No results found.",
    filter_clear: "Clear filters",
};
