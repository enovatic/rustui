//! Textes du sélecteur en cascade : d'après `cascader-i18n.tsx` (MIT, ReUI).

use super::CascaderMode;

/// Tous les textes du sélecteur, visibles ou lus par un lecteur d'écran. Les textes qui contiennent une valeur
/// sont des fonctions : chaque langue y place les mots et le pluriel à sa façon.
///
/// ```
/// # use rustui::{CascaderLabels, DEFAULT_CASCADER_LABELS};
/// static GERMAN: CascaderLabels = CascaderLabels {
///     back: "Zurück",
///     item_count: |count| format!("{count} {}", if count == 1 { "Land" } else { "Länder" }),
///     ..DEFAULT_CASCADER_LABELS
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct CascaderLabels {
    /// Champ de recherche ; reçoit le libellé du niveau ouvert, absent au premier niveau.
    pub search: fn(Option<&str>) -> String,
    pub back: &'static str,
    pub loading: &'static str,
    pub loading_more: &'static str,
    pub load_more: &'static str,
    pub error: &'static str,
    pub retry: &'static str,
    pub empty: &'static str,
    pub selected_count: fn(usize) -> String,
    pub breadcrumb_label: &'static str,
    pub chips_label: &'static str,
    pub remove_chip: fn(&str) -> String,
    pub path_separator: &'static str,
    pub root_level: &'static str,
    pub item_count: fn(usize) -> String,
    pub branch_affordance: &'static str,
    pub selected_state: &'static str,
    pub partially_selected_state: &'static str,
    pub columns_label: &'static str,
    pub actions_label: &'static str,
    pub submenu_affordance: &'static str,
    pub panel_label: &'static str,
    /// Reçoit le mode et `true` quand le texte s'écrit de droite à gauche : les flèches s'y inversent.
    pub keyboard_hint: fn(CascaderMode, bool) -> String,
    pub root_announcement: fn(usize) -> String,
    pub expanded_announcement: fn(&str, usize) -> String,
    pub collapsed_announcement: fn(&str) -> String,
    /// Reçoit le libellé du niveau, sa profondeur et son nombre d'éléments.
    pub level_announcement: fn(&str, usize, usize) -> String,
    pub results_announcement: fn(usize) -> String,
    pub max_reached_announcement: fn(usize) -> String,
    /// Reçoit le libellé, le nombre d'éléments suivis et `true` quand ils sont cochés.
    pub cascade_announcement: fn(&str, usize, bool) -> String,
    pub searching_announcement: &'static str,
}

const ROOT_LEVEL: &str = "Top level";

fn item_count(count: usize) -> String {
    format!("{count} {}", if count == 1 { "item" } else { "items" })
}

pub const DEFAULT_CASCADER_LABELS: CascaderLabels = CascaderLabels {
    search: |parent| parent.map_or_else(|| "Search...".to_string(), |parent| format!("Search {parent}...")),
    back: "Back",
    loading: "Loading...",
    loading_more: "Loading more...",
    load_more: "Load more",
    error: "Could not load items.",
    retry: "Retry",
    empty: "No results found.",
    selected_count: |count| format!("{count} selected"),
    breadcrumb_label: "Breadcrumb",
    chips_label: "Selected items",
    remove_chip: |label| format!("Remove {label}"),
    path_separator: "/",
    root_level: ROOT_LEVEL,
    item_count,
    branch_affordance: "submenu",
    selected_state: "selected",
    partially_selected_state: "partially selected",
    columns_label: "Levels",
    actions_label: "Actions",
    submenu_affordance: "opens a menu",
    panel_label: "Options",
    keyboard_hint: |mode, rtl| {
        let (open, back) = if rtl { ("Left", "Right") } else { ("Right", "Left") };
        match mode {
            CascaderMode::Tree => format!("Use the {open} Arrow key to expand and the {back} Arrow key to collapse."),
            CascaderMode::Columns => {
                format!("Use the {open} Arrow key to open the next column and the {back} Arrow key to go back.")
            }
            CascaderMode::Drill => {
                format!("Use the {open} Arrow key to open a branch and the {back} Arrow key to go back.")
            }
        }
    },
    root_announcement: |count| format!("{ROOT_LEVEL}, {}", item_count(count)),
    expanded_announcement: |label, count| format!("{label} expanded, {}", item_count(count)),
    collapsed_announcement: |label| format!("{label} collapsed"),
    level_announcement: |parent, depth, count| format!("{parent}, level {depth}, {}", item_count(count)),
    results_announcement: |count| if count == 1 { "1 result".to_string() } else { format!("{count} results") },
    max_reached_announcement: |max| format!("Selection limit of {max} reached"),
    cascade_announcement: |label, count, selecting| {
        format!("{label} {}, {} followed", if selecting { "selected" } else { "deselected" }, item_count(count))
    },
    searching_announcement: "Searching...",
};

impl Default for CascaderLabels {
    fn default() -> Self {
        DEFAULT_CASCADER_LABELS
    }
}
