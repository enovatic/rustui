//! Textes du filtre : d'après `filters-i18n.tsx` de ReUI (MIT).

use super::draft::FilterDraftStep;

/// Tous les textes du filtre, visibles ou lus par un lecteur d'écran, sauf ceux des opérateurs. Les textes qui
/// contiennent une valeur sont des fonctions : chaque langue y place les mots et le pluriel à sa façon.
///
/// ```
/// # use rustui::{DEFAULT_FILTER_LABELS, FilterLabels};
/// static FRENCH: FilterLabels = FilterLabels {
///     add_filter: "Ajouter un filtre",
///     value_count: |count| format!("{count} choisis"),
///     ..DEFAULT_FILTER_LABELS
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct FilterLabels {
    pub add_filter: &'static str,
    pub advanced_filter: &'static str,
    /// Titre pour votre propre panneau ; l'habillage fourni ne l'affiche pas.
    pub show_records: &'static str,
    pub builder_empty: &'static str,
    pub builder_empty_hint: &'static str,
    pub add_condition: &'static str,
    pub add_condition_group: &'static str,
    pub add_to_group: &'static str,
    pub remove_group: &'static str,
    pub wrap_in_group: &'static str,
    pub ungroup: &'static str,
    pub move_to_top_level: &'static str,
    pub move_to_group: fn(usize) -> String,
    pub reorder: &'static str,
    pub reorder_hint: &'static str,
    pub group_all: &'static str,
    pub group_any: &'static str,
    pub group_placeholder: &'static str,
    /// Reçoit la condition et sa profondeur.
    pub row_label: fn(&str, usize) -> String,
    pub group_label: fn(&str, usize) -> String,
    /// Reçoit `true` pour un ajout, `false` pour un retrait.
    pub group_announcement: fn(bool) -> String,
    /// Reçoit le libellé, la position et le nombre d'éléments du groupe.
    pub reorder_announcement: fn(&str, usize, usize) -> String,
    /// Reçoit le libellé, la destination, la position et le nombre d'éléments.
    pub move_announcement: fn(&str, &str, usize, usize) -> String,
    pub clear_all: &'static str,
    pub group_menu: &'static str,
    pub search_fields: &'static str,
    pub search_operators: &'static str,
    pub search_options: &'static str,
    pub back: &'static str,
    pub clear: &'static str,
    pub apply: &'static str,
    pub discard: &'static str,
    pub empty: &'static str,
    pub loading: &'static str,
    pub loading_more: &'static str,
    pub load_more: &'static str,
    pub error: &'static str,
    pub retry: &'static str,
    /// « Où », devant la première condition.
    pub where_word: &'static str,
    pub and: &'static str,
    pub or: &'static str,
    pub combinator: &'static str,
    pub combinator_label: fn(&str) -> String,
    pub duplicate: &'static str,
    pub negate: &'static str,
    pub convert_to_advanced: &'static str,
    pub remove: &'static str,
    pub chip_menu: fn(&str) -> String,
    pub filters_label: &'static str,
    pub filter_label: fn(&str) -> String,
    pub read_only: &'static str,
    pub path_separator: &'static str,
    pub value_placeholder: &'static str,
    pub select_placeholder: &'static str,
    pub no_value: &'static str,
    pub select_condition: &'static str,
    pub incomplete: &'static str,
    pub branch_affordance: &'static str,
    pub exclusive_hint: &'static str,
    /// Reçoit l'option choisie et le nombre de choix qu'elle a retirés.
    pub exclusive_announcement: fn(&str, usize) -> String,
    pub item_count: fn(usize) -> String,
    pub fields_label: &'static str,
    pub results_announcement: fn(usize) -> String,
    pub actions_label: &'static str,
    /// Pour un assistant composé à la main ; l'habillage fourni ne l'annonce pas.
    pub step_announcement: fn(FilterDraftStep, &str) -> String,
    pub count_announcement: fn(usize) -> String,
    pub value_count: fn(usize) -> String,
    /// Reçoit le résumé et la liste complète des valeurs.
    pub value_detail: fn(&str, &[String]) -> String,
    pub value_range: fn(&str, &str) -> String,
    pub range_from: fn(&str) -> String,
    pub range_to: fn(&str) -> String,
    pub range_separator: &'static str,
    pub negated: fn(&str) -> String,
    pub issue_operator: &'static str,
    pub issue_value: &'static str,
    pub issue_range: &'static str,
    pub issue_range_order: &'static str,
    pub issue_empty_group: &'static str,
    pub issue_summary: fn(usize) -> String,
}

/// Les textes anglais d'origine.
pub const DEFAULT_FILTER_LABELS: FilterLabels = FilterLabels {
    add_filter: "Add filter",
    advanced_filter: "Advanced filter",
    show_records: "In this view, show records",
    builder_empty: "No filters yet",
    builder_empty_hint: "Add a filter to narrow down what you see.",
    add_condition: "Add filter",
    add_condition_group: "Add group",
    add_to_group: "Add filter to this group",
    remove_group: "Remove group",
    wrap_in_group: "Wrap in group",
    ungroup: "Ungroup",
    move_to_top_level: "Move to top",
    move_to_group: |position| format!("Move to group {position}"),
    reorder: "Reorder",
    reorder_hint: "Press Alt with Arrow Up or Arrow Down to reorder",
    group_all: "All of the following are true...",
    group_any: "Any of the following are true...",
    group_placeholder: "Drag filters here",
    row_label: |condition, depth| format!("{condition}, level {depth}"),
    group_label: |description, depth| format!("{description} level {depth}"),
    group_announcement: |added| if added { "Group added" } else { "Group removed" }.to_string(),
    reorder_announcement: |label, position, total| format!("{label} moved to position {position} of {total}"),
    move_announcement: |label, destination, position, total| {
        format!("{label} moved into {destination}, position {position} of {total}")
    },
    clear_all: "Clear all",
    group_menu: "Group options",
    search_fields: "Search attributes...",
    search_operators: "Search operators...",
    search_options: "Search...",
    back: "Back",
    clear: "Clear",
    apply: "Apply",
    discard: "Discard changes",
    empty: "No results",
    loading: "Loading...",
    loading_more: "Loading more...",
    load_more: "Load more",
    error: "Could not load",
    retry: "Retry",
    where_word: "Where",
    and: "And",
    or: "Or",
    combinator: "Change combinator",
    combinator_label: |word| format!("{word}, change combinator"),
    duplicate: "Duplicate",
    negate: "Negate",
    convert_to_advanced: "Advanced editor",
    remove: "Remove",
    chip_menu: |field| format!("{field} filter options"),
    filters_label: "Filters",
    filter_label: |condition| condition.to_string(),
    read_only: "Read only. These filters cannot be changed.",
    path_separator: " > ",
    value_placeholder: "enter text...",
    select_placeholder: "Select...",
    no_value: "no value",
    select_condition: "Select condition",
    incomplete: "incomplete filter",
    branch_affordance: "opens a list",
    exclusive_hint: "cannot be combined with the other options",
    exclusive_announcement: |label, cleared| {
        if cleared == 1 {
            format!("{label} selected. 1 other selection cleared.")
        } else {
            format!("{label} selected. {cleared} other selections cleared.")
        }
    },
    item_count: |count| format!("{count} items"),
    fields_label: "Attributes",
    results_announcement: |count| if count == 1 { "1 result".to_string() } else { format!("{count} results") },
    actions_label: "Actions",
    step_announcement: |step, label| match step {
        FilterDraftStep::Field => format!("Choose an attribute. {label}"),
        FilterDraftStep::Operator => format!("Choose a condition for {label}"),
        FilterDraftStep::Value => format!("Enter a value for {label}"),
    },
    count_announcement: |count| {
        if count == 1 { "1 filter applied".to_string() } else { format!("{count} filters applied") }
    },
    value_count: |count| format!("{count} selected"),
    value_detail: |summary, values| format!("{summary}: {}", values.join(", ")),
    value_range: |from, to| format!("{from} to {to}"),
    range_from: |field| format!("{field} from"),
    range_to: |field| format!("{field} to"),
    range_separator: "to",
    negated: |operator| format!("not {operator}"),
    issue_operator: "Choose a condition",
    issue_value: "Enter a value",
    issue_range: "Enter both ends of the range",
    issue_range_order: "The end of the range comes before its start",
    issue_empty_group: "This group has no conditions yet",
    issue_summary: |count| {
        if count == 1 { "1 row needs attention".to_string() } else { format!("{count} rows need attention") }
    },
};

impl Default for FilterLabels {
    fn default() -> Self {
        DEFAULT_FILTER_LABELS
    }
}

impl FilterLabels {
    /// Texte d'attente du panneau d'une étape.
    pub fn step_placeholder(&self, step: FilterDraftStep) -> &'static str {
        match step {
            FilterDraftStep::Field => self.search_fields,
            FilterDraftStep::Operator => self.search_operators,
            FilterDraftStep::Value => self.search_options,
        }
    }
}
