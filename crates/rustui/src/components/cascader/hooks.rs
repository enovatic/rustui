//! Lecture de l'état du sélecteur depuis un composant placé à l'intérieur.
//! D'après `useCascaderSelection` et `useCascaderState` de ReUI (MIT).

use super::tree::{self, Node};
use super::{CascaderChangeReason, CascaderLoadState, CascaderNode, use_ctx};
use leptos::prelude::*;

/// Choix en cours, pour une action ou un affichage sur mesure placés dans le sélecteur.
#[derive(Clone, Copy)]
pub struct CascaderSelection {
    ctx: super::Ctx,
}

impl CascaderSelection {
    fn nodes(self) -> Vec<Node> {
        let index = self.ctx.idx();
        self.ctx.selected().iter().filter_map(|value| index.by_value.get(value).cloned()).collect()
    }

    /// Éléments choisis présents dans l'arbre.
    pub fn selected(self) -> Vec<CascaderNode> {
        self.nodes().into_iter().map(|node| (*node).clone()).collect()
    }

    /// Chemin de chaque choix, de la racine à l'élément.
    pub fn paths(self) -> Vec<Vec<CascaderNode>> {
        let index = self.ctx.idx();
        self.ctx
            .selected()
            .iter()
            .map(|value| tree::path(&index, value).into_iter().map(|node| (*node).clone()).collect())
            .collect()
    }

    pub fn first(self) -> Option<CascaderNode> {
        self.nodes().first().map(|node| (**node).clone())
    }

    pub fn first_path(self) -> Vec<CascaderNode> {
        self.paths().into_iter().next().unwrap_or_default()
    }

    pub fn count(self) -> usize {
        self.ctx.selected().len()
    }

    pub fn is_empty(self) -> bool {
        self.ctx.selected().is_empty()
    }

    pub fn multiple(self) -> bool {
        self.ctx.multiple
    }

    pub fn remove(self, value: &str) {
        let rest = self.ctx.selected().into_iter().filter(|entry| entry != value).collect();
        self.ctx.set_selection(rest, None);
    }

    pub fn clear(self) {
        self.ctx.set_selection(Vec::new(), Some(CascaderChangeReason::Clear));
    }
}

/// À appeler dans un composant placé à l'intérieur de [`super::Cascader`].
pub fn use_cascader_selection() -> CascaderSelection {
    CascaderSelection { ctx: use_ctx() }
}

/// Niveau affiché, pour une liste de lignes sur mesure.
#[derive(Clone, Copy)]
pub struct CascaderState {
    ctx: super::Ctx,
}

impl CascaderState {
    /// Lignes du niveau ouvert, ou résultats de la recherche.
    pub fn rendered_items(self) -> Vec<CascaderNode> {
        self.ctx.rendered.get().0.iter().map(|node| (**node).clone()).collect()
    }

    /// Branche ouverte ; `None` au premier niveau.
    pub fn current_parent(self) -> Option<CascaderNode> {
        self.ctx.current_parent().map(|node| (*node).clone())
    }

    pub fn query(self) -> String {
        self.ctx.query()
    }

    /// Vrai quand la liste montre des résultats pris dans tous les niveaux.
    pub fn deep_results(self) -> bool {
        self.ctx.deep.with(Option::is_some)
    }
}

impl CascaderState {
    /// Oublie les enfants chargés d'une branche, ou le premier niveau pour `None`. Un niveau affiché est redemandé.
    pub fn invalidate_level(self, parent: Option<&str>) {
        self.ctx.loader.invalidate_level(parent.unwrap_or(tree::ROOT_KEY));
    }
}

/// À appeler dans un composant placé à l'intérieur de [`super::Cascader`].
pub fn use_cascader_state() -> CascaderState {
    CascaderState { ctx: use_ctx() }
}

/// État du chargement des enfants de `parent`, ou du premier niveau pour `None` ; `None` tant que le niveau
/// n'a jamais été demandé.
pub fn use_cascader_load_state(parent: Option<String>) -> Signal<Option<CascaderLoadState>> {
    let ctx = use_ctx();
    Signal::derive(move || ctx.load_state(parent.as_deref()))
}
