//! Catalogue embarqué dans le binaire, produit par `tools/codegen/registry.mjs`.

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Registry {
    pub components: Vec<Component>,
    pub examples: Vec<Example>,
    pub missing: Vec<Missing>,
    pub dashboards: Vec<Dashboard>,
}

/// Écran complet, dans les deux langues.
#[derive(Deserialize)]
pub struct Dashboard {
    pub name: String,
    pub about: String,
    pub uses: Vec<String>,
    pub en: String,
    pub fr: String,
}

#[derive(Deserialize)]
pub struct Component {
    pub name: String,
    pub file: String,
    pub props: Vec<Prop>,
    pub source: String,
    pub examples: Vec<String>,
    /// Rôle du composant, en anglais.
    #[serde(default)]
    pub doc_en: String,
}

#[derive(Deserialize)]
pub struct Prop {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default)]
    pub values: Vec<String>,
    #[serde(default)]
    pub doc_en: String,
    /// Valeur par défaut, si ce n'est pas celle du type.
    pub default: Option<String>,
}

#[derive(Deserialize)]
pub struct Example {
    pub id: String,
    pub category: String,
    pub title: String,
    pub description: String,
    pub best_for: String,
    pub uses: Vec<String>,
    /// DOM identique à l'exemple React d'origine, vérifié automatiquement.
    pub dom_identical: bool,
    pub source: String,
}

/// Exemple de ReUI qui n'est pas encore porté.
#[derive(Deserialize)]
pub struct Missing {
    pub id: String,
    pub category: String,
    pub title: String,
    pub reason: String,
}

impl Registry {
    pub fn load() -> serde_json::Result<Self> {
        serde_json::from_str(include_str!("../data/registry.json"))
    }

    pub fn component(&self, name: &str) -> Option<&Component> {
        let wanted = normalize(name);
        self.components.iter().find(|c| normalize(&c.name) == wanted)
    }

    /// Composants qui vont avec celui-ci : ceux de la même catégorie d'exemples.
    pub fn family(&self, component: &Component) -> Vec<&str> {
        let home = |name: &str| {
            let name = normalize(name);
            let all = self.examples.iter().map(|e| &e.category).chain(self.missing.iter().map(|m| &m.category));
            all.map(|category| normalize(category)).filter(|c| name.starts_with(stem(c))).max_by_key(String::len)
        };
        let Some(own) = home(&component.name) else { return Vec::new() };
        let others = self.components.iter().map(|c| c.name.as_str()).filter(|n| *n != component.name);
        others.filter(|n| home(n).as_ref() == Some(&own)).collect()
    }

    pub fn example(&self, id: &str) -> Option<&Example> {
        self.examples.iter().find(|e| e.id.eq_ignore_ascii_case(id.trim()))
    }

    pub fn missing(&self, id: &str) -> Option<&Missing> {
        self.missing.iter().find(|m| m.id.eq_ignore_ascii_case(id.trim()))
    }

    /// Exemples classés par pertinence. Chaque mot de la requête doit apparaître quelque part.
    pub fn search(&self, query: &str, category: Option<&str>) -> Vec<&Example> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        let mut found: Vec<(usize, &Example)> = self
            .examples
            .iter()
            .filter(|e| category.is_none_or(|c| e.category.eq_ignore_ascii_case(c)))
            .filter_map(|e| score(e, &words).map(|s| (s, e)))
            .collect();
        // Tri stable : à score égal, l'ordre de ReUI est conservé.
        found.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
        found.into_iter().map(|(_, e)| e).collect()
    }
}

/// `button-group`, `button_group` et `ButtonGroup` désignent le même composant.
fn normalize(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Début commun aux pièces d'une catégorie : celles de `filters` sont au singulier, `FilterMenu`.
fn stem(category: &str) -> &str {
    if category == "filters" { "filter" } else { category }
}

fn score(example: &Example, words: &[String]) -> Option<usize> {
    let fields = [
        (8, example.category.to_lowercase()),
        (5, example.title.to_lowercase()),
        (4, example.uses.join(" ").to_lowercase()),
        (3, example.best_for.to_lowercase()),
        (2, example.description.to_lowercase()),
        (8, example.id.to_lowercase()),
    ];
    words
        .iter()
        .map(|w| {
            let s: usize = fields.iter().filter(|(_, text)| text.contains(w.as_str())).map(|(weight, _)| weight).sum();
            (s > 0).then_some(s)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_lisible_et_coherent() {
        let r = Registry::load().unwrap();
        assert!(r.component("button-group").is_some());
        assert!(r.component("ButtonGroup").is_some());
        for e in &r.examples {
            for used in &e.uses {
                assert!(r.component(used).is_some(), "{} utilise {used}, absent du catalogue", e.id);
            }
        }
    }

    #[test]
    fn un_composant_est_documente_avec_sa_famille() {
        let r = Registry::load().unwrap();
        let combobox = r.component("combobox").unwrap();
        assert!(!combobox.doc_en.is_empty());
        let filters = r.component("filters").unwrap();
        assert!(filters.doc_en.starts_with("Filters a list") && !filters.props.is_empty());
        assert!(r.family(filters).contains(&"FilterMenu"));
        assert!(combobox.props.iter().any(|p| p.name == "items" && !p.doc_en.is_empty()));
        assert!(r.family(r.component("ComboboxItem").unwrap()).contains(&"ComboboxList"));
        assert!(!r.family(r.component("AlertTitle").unwrap()).contains(&"AlertDialog"));
        let drawer = r.component("drawer").unwrap();
        let side = drawer.props.iter().find(|p| p.name == "swipe_direction").unwrap();
        assert!(side.values.iter().any(|v| v == "SwipeDirection::Left"));
    }

    #[test]
    fn la_recherche_exige_tous_les_mots() {
        let r = Registry::load().unwrap();
        let found = r.search("alert success", None);
        assert_eq!(found[0].category, "alert");
        assert!(r.search("alert motintrouvable", None).is_empty());
    }
}
