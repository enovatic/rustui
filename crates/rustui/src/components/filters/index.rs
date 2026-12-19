//! Schéma à plat, chemins, recherche et choix exclusifs. D'après `filters-lib.tsx` de ReUI (MIT).

use super::operators::resolve_filter_operators;
use super::types::*;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Taille commune des menus d'une règle ou d'un groupe : aussi large que sa plus longue ligne, jusqu'à 24rem.
pub(super) const MENU_CLASS: &str =
    "w-max min-w-32 max-w-[min(24rem,calc(100vw-2rem))] [&_[data-slot=dropdown-menu-item]]:min-w-0";
pub(super) const MENU_LABEL_CLASS: &str = "min-w-0 truncate";
/// Panneau du sélecteur de champ, le même dans les deux habillages.
pub(super) const FIELD_PICKER_CLASS: &str = "w-auto min-w-56 p-0";

/// Sépare les segments d'un chemin : aucun identifiant ne contient ce caractère.
const PATH_SEPARATOR: &str = "\u{0}";

pub(super) fn join_path(path: &[String]) -> String {
    path.join(PATH_SEPARATOR)
}

pub(super) fn split_path(key: &str) -> Vec<String> {
    if key.is_empty() { Vec::new() } else { key.split(PATH_SEPARATOR).map(str::to_string).collect() }
}

/// Un champ et son chemin.
#[derive(Clone)]
pub struct FilterFieldEntry {
    pub field: Arc<FilterField>,
    pub path: Vec<String>,
}

/// Le schéma, avec un accès direct à chaque champ par son chemin. Entre voisins, un identifiant répété est ignoré.
#[derive(Clone, Default)]
pub struct FilterIndex {
    by_path: HashMap<String, Arc<FilterField>>,
    /// Tous les champs, en profondeur.
    pub all: Vec<FilterFieldEntry>,
    pub roots: Vec<Arc<FilterField>>,
}

impl FilterIndex {
    pub fn new(fields: &[FilterField]) -> Self {
        let fields: Vec<Arc<FilterField>> = fields.iter().cloned().map(Arc::new).collect();
        let mut index = Self::default();
        index.roots = index.walk(&fields, &[]);
        index
    }

    fn walk(&mut self, fields: &[Arc<FilterField>], parent: &[String]) -> Vec<Arc<FilterField>> {
        let mut accepted = Vec::with_capacity(fields.len());
        let mut seen = HashSet::new();
        for field in fields {
            if !seen.insert(field.id.as_str()) {
                continue;
            }
            let path: Vec<String> = parent.iter().cloned().chain([field.id.clone()]).collect();
            self.by_path.insert(join_path(&path), field.clone());
            self.all.push(FilterFieldEntry { field: field.clone(), path: path.clone() });
            accepted.push(field.clone());
            self.walk(&field.fields, &path);
        }
        accepted
    }

    pub fn field(&self, path: &[String]) -> Option<&Arc<FilterField>> {
        self.by_path.get(&join_path(path))
    }

    /// Les champs traversés, du premier niveau au champ lui-même.
    pub fn chain(&self, path: &[String]) -> Vec<Arc<FilterField>> {
        (1..=path.len()).map_while(|end| self.field(&path[..end]).cloned()).collect()
    }

    /// Le chemin en toutes lettres, par exemple « Nom > Prénom ».
    pub fn format_path(&self, path: &[String], separator: &str) -> String {
        let chain = self.chain(path);
        if chain.is_empty() {
            return path.join(separator);
        }
        chain.iter().map(|field| field.label.as_str()).collect::<Vec<_>>().join(separator)
    }

    /// Champs à choisir dont le libellé ou un mot-clé contient la recherche, à toute profondeur.
    pub fn search(&self, query: &str, limit: usize) -> Vec<FilterFieldEntry> {
        let query = normalize_query(query);
        if query.is_empty() {
            return Vec::new();
        }
        let usable = |field: &FilterField| !field.disabled && (!field.is_branch() || field.selectable);
        self.all
            .iter()
            .filter(|entry| usable(&entry.field) && matches(&entry.field.label, &entry.field.keywords, &query))
            .take(limit)
            .cloned()
            .collect()
    }
}

/// Défauts d'un schéma : identifiants vides ou répétés, opérateur de départ inconnu. Signalés, jamais bloquants.
pub fn filter_schema_issues(fields: &[FilterField]) -> Vec<String> {
    fn walk<'a>(fields: impl Iterator<Item = &'a FilterField>, parent: &str, issues: &mut Vec<String>) {
        let mut seen = HashSet::new();
        for field in fields {
            let label = if parent.is_empty() { field.id.clone() } else { format!("{parent}.{}", field.id) };
            if field.id.is_empty() {
                issues.push(format!("every field needs a non-empty id: {label}"));
            } else if !seen.insert(field.id.as_str()) {
                issues.push(format!("duplicate sibling field ids are ignored after the first: {label}"));
            }
            if let Some(operator) = &field.default_operator {
                let offered = resolve_filter_operators(field, &[]);
                if !offered.iter().any(|entry| entry.value == *operator) {
                    issues.push(format!(
                        "default_operator names an operator the field does not offer: {label} -> {operator}"
                    ));
                }
            }
            walk(field.fields.iter().map(Arc::as_ref), &label, issues);
        }
    }
    let mut issues = Vec::new();
    walk(fields.iter(), "", &mut issues);
    issues
}

pub(super) fn normalize_query(query: &str) -> String {
    query.trim().to_lowercase()
}

fn matches(label: &str, keywords: &[String], query: &str) -> bool {
    label.to_lowercase().contains(query) || keywords.iter().any(|keyword| keyword.to_lowercase().contains(query))
}

/// Options dont le libellé ou un mot-clé contient la recherche.
pub fn search_filter_options(options: &[FilterOption], query: &str) -> Vec<FilterOption> {
    let query = normalize_query(query);
    options.iter().filter(|option| matches(&option.label, &option.keywords, &query)).cloned().collect()
}

/// Applique la règle d'un choix exclusif (« Aucun ») : il retire tous les autres, et un choix ordinaire le retire.
/// `None` quand il n'y a rien à changer. Un simple retrait ne change rien non plus.
pub fn apply_filter_exclusive(
    next: &[String],
    previous: &[String],
    is_exclusive: impl Fn(&str) -> bool,
) -> Option<Vec<String>> {
    let added: Vec<&String> = next.iter().filter(|value| !previous.contains(value)).collect();
    if added.is_empty() {
        return None;
    }
    let kept = match added.iter().rev().find(|value| is_exclusive(value)) {
        Some(arrived) => vec![(*arrived).clone()],
        None => next.iter().filter(|value| !is_exclusive(value)).cloned().collect(),
    };
    (kept != next).then_some(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema() -> Vec<FilterField> {
        vec![
            FilterField::new("name", "Name")
                .fields([FilterField::new("first", "First").keywords(["given"]), FilterField::new("last", "Last")]),
            FilterField::new("age", "Age").value_type(FilterValueType::Number),
            FilterField::new("age", "Twice"),
        ]
    }

    fn path(ids: &[&str]) -> Vec<String> {
        ids.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn fields_are_found_by_path() {
        let index = FilterIndex::new(&schema());
        assert_eq!(index.roots.len(), 2);
        assert_eq!(index.field(&path(&["name", "last"])).unwrap().label, "Last");
        assert_eq!(index.format_path(&path(&["name", "last"]), " > "), "Name > Last");
        assert_eq!(index.format_path(&path(&["gone", "x"]), " > "), "gone > x");
        assert_eq!(index.search("GIVEN", 10)[0].path, path(&["name", "first"]));
        assert_eq!(index.search("name", 10).len(), 0);
        assert_eq!(split_path(&join_path(&path(&["a", "b"]))), path(&["a", "b"]));
    }

    #[test]
    fn schema_defects_are_reported() {
        let mut fields = schema();
        fields[1].default_operator = Some("contains".into());
        let issues = filter_schema_issues(&fields);
        assert_eq!(issues.len(), 2, "{issues:?}");
    }

    #[test]
    fn an_exclusive_choice_stands_alone() {
        let exclusive = |value: &str| value == "none";
        let apply = |next: &[&str], previous: &[&str]| apply_filter_exclusive(&path(next), &path(previous), exclusive);
        assert_eq!(apply(&["a", "b", "none"], &["a", "b"]), Some(path(&["none"])));
        assert_eq!(apply(&["none", "a"], &["none"]), Some(path(&["a"])));
        assert_eq!(apply(&["a", "b"], &["a"]), None);
        assert_eq!(apply(&["none", "a"], &["none", "a", "b"]), None);
        assert_eq!(apply(&["none"], &[]), None);
    }
}
