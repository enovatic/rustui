//! Sélecteur en cascade : une liste à plusieurs niveaux, parcourue niveau par niveau, en colonnes ou en arbre.
//! D'après `cascader.tsx` de ReUI (MIT).

mod chips;
mod columns;
mod footer;
mod hooks;
mod item;
mod labels;
mod load;
mod parts;
mod tree;
mod windowed;

pub use chips::*;
pub use columns::*;
pub use footer::*;
pub use hooks::*;
pub use item::*;
pub use labels::*;
pub use load::{
    CascaderGetChildren, CascaderLoadContext, CascaderLoadError, CascaderLoadFuture, CascaderLoadReason,
    CascaderLoadResult, CascaderLoadState, CascaderOnSearch, CascaderResolveFuture, CascaderResolveValue,
    CascaderSearchContext,
};
pub use parts::*;
pub use tree::{
    CascaderCheckedStrategy, CascaderCollapse, CascaderFilter, CascaderFlatNode, CascaderIndex, CascaderNode,
    CascaderSelectable, matches_query as cascader_matches_query,
};
pub use windowed::*;

use super::select::serialized;
use crate::Choices;
use crate::behavior::{Controlled, VISUALLY_HIDDEN, VISUALLY_HIDDEN_INPUT, Values, auto_id};
use crate::overlay::combobox::{Combobox as State, ComboboxOptions};
use crate::overlay::dom::Timer;
use crate::overlay::popup::Reason;
use crate::overlay::select::single;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::Event;

/// Une colonne du mode colonnes : le niveau d'un élément du chemin.
#[derive(Clone)]
pub(crate) struct Column {
    pub depth: usize,
    /// Élément dont la colonne montre les enfants ; aucun pour la racine.
    pub parent: Option<Node>,
    /// Dernière colonne, celle que le clavier parcourt.
    pub active: bool,
}
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tree::Node;
pub(crate) use tree::{Segment, collapse_path};

/// Disposition du panneau.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CascaderMode {
    /// Un niveau à la fois : ouvrir une branche remplace la liste par ses enfants.
    #[default]
    Drill,
    /// Un niveau par colonne, côte à côte.
    Columns,
    /// Les branches s'ouvrent sur place.
    Tree,
}

impl CascaderMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Drill => "drill",
            Self::Columns => "columns",
            Self::Tree => "tree",
        }
    }
}

/// Geste qui ouvre une branche de la colonne parcourue, en colonnes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CascaderExpandTrigger {
    #[default]
    Click,
    /// Le pointeur se pose un instant sur la branche. Il ne choisit jamais rien.
    Hover,
}

/// Étendue de la recherche.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CascaderSearchScope {
    /// Le niveau ouvert.
    #[default]
    Level,
    /// Tout ce qui se trouve sous le niveau ouvert.
    Deep,
    /// Tout l'arbre.
    Global,
}

/// Nature d'un changement de sélection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CascaderChangeReason {
    Select,
    Deselect,
    Clear,
}

impl CascaderChangeReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::Deselect => "deselect",
            Self::Clear => "clear",
        }
    }
}

/// Changement de sélection, avec les éléments déjà résolus.
#[derive(Clone)]
pub struct CascaderChange {
    /// Toutes les valeurs choisies après le changement.
    pub values: Vec<String>,
    /// Élément choisi ou retiré ; absent quand la sélection est vidée.
    pub node: Option<CascaderNode>,
    /// Ancêtres de `node`, racine d'abord, `node` en dernier.
    pub path: Vec<CascaderNode>,
    /// Éléments choisis après le changement.
    pub nodes: Vec<CascaderNode>,
    pub reason: CascaderChangeReason,
}

/// Index partagé ; deux versions ne sont égales que si elles sont la même.
#[derive(Clone)]
pub(crate) struct Idx(pub Arc<CascaderIndex>);

impl PartialEq for Idx {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Lignes d'un niveau ; égales quand elles montrent les mêmes éléments.
#[derive(Clone, Default)]
pub(crate) struct Rows(pub Arc<Vec<Node>>);

impl PartialEq for Rows {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(other.0.iter()).all(|(a, b)| Arc::ptr_eq(a, b))
    }
}

/// Lignes visibles du mode arbre.
#[derive(Clone, Default)]
pub(crate) struct TreeRows(pub Arc<Vec<CascaderFlatNode>>);

impl PartialEq for TreeRows {
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self.0.iter().zip(other.0.iter()).all(|(a, b)| {
                Arc::ptr_eq(&a.node, &b.node)
                    && (a.depth, a.branch, a.expanded, a.set_size, a.pos_in_set)
                        == (b.depth, b.branch, b.expanded, b.set_size, b.pos_in_set)
            })
    }
}

/// Ce que la zone d'annonce doit lire au prochain changement.
#[derive(Clone, Default, PartialEq)]
struct Heard {
    seq: usize,
    toggled: Option<String>,
    notice: Option<String>,
}

/// État partagé par toutes les pièces du sélecteur.
#[derive(Clone, Copy)]
pub(crate) struct Ctx {
    pub combobox: State,
    pub index: Memo<Idx>,
    pub mode: CascaderMode,
    pub expand_trigger: CascaderExpandTrigger,
    pub multiple: bool,
    pub cascade: bool,
    selectable: StoredValue<CascaderSelectable>,
    pub branches_selectable: bool,
    pub indicator: bool,
    pub labels: CascaderLabels,
    /// Nom du premier niveau, à la place de `labels.root_level`.
    root_label: MaybeProp<String>,
    pub scope: CascaderSearchScope,
    filter: StoredValue<Option<CascaderFilter>>,
    close_on_select: bool,
    max: Option<usize>,
    pub max_height: Option<Signal<String>>,
    pub inline: bool,
    pub form: MaybeProp<String>,
    pub invalid: Signal<bool>,
    pub base_id: Signal<Option<String>>,
    pub path: Controlled<Vec<String>>,
    pub expanded: Controlled<Vec<String>>,
    signal: RwSignal<Heard>,
    /// Résultats d'une recherche dans les niveaux inférieurs, absents hors recherche.
    pub deep: Memo<Option<Rows>>,
    pub rendered: Memo<Rows>,
    pub tree_rows: Memo<TreeRows>,
    pub descendants: Memo<Arc<HashMap<String, usize>>>,
    indeterminate: Memo<Option<Arc<HashSet<String>>>>,
    pub announcement: RwSignal<String>,
    on_change: Option<Callback<CascaderChange>>,
    /// Éléments choisis déjà vus, pour nommer un choix sorti de l'arbre.
    seen: StoredValue<HashMap<String, Node>>,
    pub(crate) render_item: StoredValue<Option<CascaderItemView>>,
    pub(crate) render_label: StoredValue<Option<CascaderItemView>>,
    /// Rendus fenêtrés montés : sans eux, la liste reste entière.
    pub virtual_renderers: RwSignal<usize>,
    /// Le niveau affiché ne rend qu'une fenêtre de ses lignes.
    pub virtualized: Memo<bool>,
    pub estimate_row_size: f64,
    pub overscan: usize,
    pub(crate) loader: load::Loader,
    /// Ouverture d'une branche qui attend ses enfants.
    pending: RwSignal<Option<Pending>>,
}

/// Ouverture différée jusqu'à l'arrivée des enfants de `value`.
#[derive(Clone, PartialEq)]
struct Pending {
    value: String,
    kind: PendingKind,
}

#[derive(Clone, PartialEq)]
enum PendingKind {
    Push,
    At(usize),
    Trail(Vec<String>),
    Expand,
}

/// Une ligne « charger la suite » termine le niveau tant qu'il a une suite, charge ou a échoué.
fn needs_more_row(loader: load::Loader, mode: CascaderMode, key: &str, count: usize) -> bool {
    loader.store.with(|store| {
        store.states.get(key).is_some_and(|state| {
            if count > 0 {
                state.has_more || state.loading || state.error
            } else {
                mode == CascaderMode::Tree && (state.loading || state.error)
            }
        })
    })
}

/// Parent d'un élément d'un arbre donné à plat.
pub type CascaderGetParent = Arc<dyn Fn(&CascaderNode) -> Option<String> + Send + Sync>;

pub(crate) fn use_ctx() -> Ctx {
    expect_context::<Ctx>()
}

impl Ctx {
    pub fn idx(self) -> Arc<CascaderIndex> {
        self.index.with(|index| index.0.clone())
    }

    pub fn idx_untracked(self) -> Arc<CascaderIndex> {
        self.index.with_untracked(|index| index.0.clone())
    }

    pub fn query(self) -> String {
        self.combobox.text.get()
    }

    pub fn set_query(self, text: &str) {
        self.combobox.write(text.to_string());
    }

    pub fn selected(self) -> Vec<String> {
        self.combobox.chosen.get()
    }

    /// Colonnes du chemin ouvert, de la racine au niveau parcouru.
    pub(crate) fn columns(self) -> Vec<Column> {
        if self.mode != CascaderMode::Columns {
            return Vec::new();
        }
        let path = self.path.get();
        let index = self.idx();
        (0..=path.len())
            .map(|depth| {
                let parent = depth.checked_sub(1).and_then(|at| index.by_value.get(&path[at]).cloned());
                Column { depth, parent, active: depth == path.len() }
            })
            .collect()
    }

    pub fn current_parent(self) -> Option<Node> {
        let path = self.path.get();
        let last = path.last()?;
        self.index.with(|index| index.0.by_value.get(last).cloned())
    }

    /// Élément d'une valeur, même sorti de l'arbre.
    pub fn resolve(self, value: &str) -> Node {
        self.index
            .with_untracked(|index| index.0.by_value.get(value).cloned())
            .or_else(|| self.seen.with_value(|seen| seen.get(value).cloned()))
            .unwrap_or_else(|| Arc::new(CascaderNode::new(value, value)))
    }

    pub fn is_branch(self, node: &CascaderNode) -> bool {
        self.index.with(|index| tree::is_branch(&index.0, node))
    }

    pub fn is_disabled(self, node: &CascaderNode) -> bool {
        self.index.with(|index| tree::is_disabled(&index.0, node))
    }

    pub fn is_selectable(self, node: &CascaderNode) -> bool {
        self.index.with(|index| self.selectable.with_value(|rule| tree::is_selectable(&index.0, node, rule)))
    }

    pub fn is_selected(self, node: &CascaderNode) -> bool {
        self.combobox.is_chosen(&node.value)
    }

    pub fn is_indeterminate(self, node: &CascaderNode) -> bool {
        self.indeterminate.with(|set| set.as_ref().is_some_and(|set| set.contains(&node.value)))
    }

    pub fn selected_descendants(self, node: &CascaderNode) -> usize {
        self.descendants.with(|counts| counts.get(&node.value).copied().unwrap_or(0))
    }

    /// Élément en surbrillance.
    pub fn highlighted(self) -> Option<Node> {
        let active = self.combobox.list.active.get_untracked()?;
        if self.mode == CascaderMode::Tree {
            return self.tree_rows.with_untracked(|rows| rows.0.get(active).map(|row| row.node.clone()));
        }
        self.rendered.with_untracked(|rows| rows.0.get(active).cloned())
    }

    fn bump(self, toggled: Option<String>) {
        self.signal.update(|signal| *signal = Heard { seq: signal.seq + 1, toggled, notice: None });
    }

    fn notice(self, notice: String) {
        self.signal.update(|signal| *signal = Heard { seq: signal.seq + 1, toggled: None, notice: Some(notice) });
    }

    fn set_path(self, path: Vec<String>) {
        if self.path.get_untracked() != path {
            self.path.set(path);
        }
    }

    pub fn push_level(self, value: &str) {
        let mut path = self.path.get_untracked();
        path.push(value.to_string());
        self.set_path(path);
        self.set_query("");
        self.bump(None);
    }

    pub fn pop_level(self) {
        let mut path = self.path.get_untracked();
        path.pop();
        self.set_path(path);
        self.set_query("");
        self.bump(None);
    }

    pub fn go_to_depth(self, depth: usize) {
        let mut path = self.path.get_untracked();
        path.truncate(depth);
        self.set_path(path);
        self.set_query("");
        self.bump(None);
    }

    fn go_to_level_at(self, value: &str, depth: usize) {
        let mut path = self.path.get_untracked();
        path.truncate(depth);
        path.push(value.to_string());
        self.set_path(path);
        self.set_query("");
        self.bump(None);
    }

    fn go_to_trail(self, trail: Vec<String>) {
        if trail == self.path.get_untracked() {
            self.combobox.list.active.set(None);
        } else {
            self.set_path(trail);
        }
        self.set_query("");
        self.bump(None);
    }

    pub fn toggle_expanded(self, value: &str) {
        let mut expanded = self.expanded.get_untracked();
        match expanded.iter().position(|other| other == value) {
            Some(at) => drop(expanded.remove(at)),
            None => expanded.push(value.to_string()),
        }
        self.expanded.set(expanded);
        self.bump(Some(value.to_string()));
    }

    /// Les enfants de la branche restent à charger : jamais demandés, en route ou en échec.
    fn needs_children(self, node: &CascaderNode) -> bool {
        if !self.loader.active() {
            return false;
        }
        match self.loader.store.with_untracked(|store| store.states.get(&node.value).cloned()) {
            Some(state) => state.loading || state.error,
            None => !self.loader_base_has(&node.value),
        }
    }

    fn loader_base_has(self, value: &str) -> bool {
        self.loader.base_has(value)
    }

    fn request_children(self, node: &CascaderNode, kind: PendingKind) {
        self.pending.set(Some(Pending { value: node.value.clone(), kind }));
        self.loader.retry_level(&node.value);
        self.loader.ensure_level(&node.value, CascaderLoadReason::Level);
        self.bump(None);
    }

    /// Ouvre une branche : son niveau, sa colonne, ou ses enfants dans l'arbre.
    pub fn navigate(self, node: &CascaderNode) {
        if untrack(|| self.is_disabled(node)) {
            return;
        }
        if self.mode == CascaderMode::Tree {
            let closed = !self.expanded.get_untracked().contains(&node.value);
            if closed && self.needs_children(node) {
                return self.request_children(node, PendingKind::Expand);
            }
            self.toggle_expanded(&node.value);
            return;
        }
        if self.deep.with_untracked(Option::is_some) {
            let trail: Vec<String> = self.index.with_untracked(|index| {
                tree::path(&index.0, &node.value).iter().map(|entry| entry.value.clone()).collect()
            });
            if self.needs_children(node) {
                return self.request_children(node, PendingKind::Trail(trail));
            }
            self.go_to_trail(trail);
            return;
        }
        if self.needs_children(node) {
            return self.request_children(node, PendingKind::Push);
        }
        self.push_level(&node.value);
    }

    /// Ouvre une branche d'une colonne donnée.
    pub fn navigate_at(self, node: &CascaderNode, depth: usize) {
        if untrack(|| self.is_disabled(node)) {
            return;
        }
        if self.mode == CascaderMode::Tree {
            self.toggle_expanded(&node.value);
            return;
        }
        if self.needs_children(node) {
            return self.request_children(node, PendingKind::At(depth));
        }
        self.go_to_level_at(&node.value, depth);
    }

    /// État du chargement des enfants de `parent`, ou du premier niveau.
    pub fn load_state(self, parent: Option<&str>) -> Option<CascaderLoadState> {
        self.loader.state(parent.unwrap_or(tree::ROOT_KEY))
    }

    /// Clé du niveau affiché.
    pub(crate) fn level_key(self) -> String {
        self.path.get().last().cloned().unwrap_or_else(|| tree::ROOT_KEY.to_string())
    }

    /// Charge la page suivante d'un niveau.
    pub fn load_more(self, key: &str) {
        self.loader.load_more(key);
    }

    /// Recharge un niveau en échec.
    pub fn retry_level(self, key: &str) {
        self.loader.retry_level(key);
    }

    pub fn run_search(self, text: String) {
        let path = if self.scope == CascaderSearchScope::Global { Vec::new() } else { self.path.get_untracked() };
        self.loader.run_search(text, path);
    }

    /// État de ce que la liste montre : la recherche à distance en cours, sinon le niveau.
    pub fn shown_state(self) -> Option<CascaderLoadState> {
        self.loader.search_state(&self.query()).or_else(|| self.loader.state(&self.level_key()))
    }

    /// Redemande ce que la liste n'a pas pu montrer.
    pub fn retry_shown(self) {
        untrack(|| {
            let query = self.query();
            match self.loader.search_state(&query) {
                Some(state) if state.error => self.run_search(query.trim().to_string()),
                _ => self.retry_level(&self.level_key()),
            }
        });
    }

    /// Lignes d'une colonne quittée, avec la ligne « charger la suite » si son niveau en a une.
    pub(crate) fn column_rows(self, parent: Option<&str>) -> Vec<Node> {
        let key = parent.unwrap_or(tree::ROOT_KEY);
        let (rows, pinned) = self.index.with(|index| (tree::children(&index.0, parent), index.0.pinned.clone()));
        if !needs_more_row(self.loader, self.mode, key, rows.len()) {
            return rows;
        }
        tree::with_more_row(&rows, Arc::new(CascaderNode::more(key, rows.len())), &pinned)
    }

    fn emit(self, next: Vec<String>, node: Option<Node>, reason: CascaderChangeReason) {
        let current = self.combobox.chosen.get_untracked();
        if next == current {
            return;
        }
        let stored = if self.multiple { next.clone() } else { next.first().cloned().into_iter().collect() };
        self.combobox.chosen.set(stored);
        let Some(on_change) = self.on_change else { return };
        let index = self.idx_untracked();
        let path = node.as_ref().map_or_else(Vec::new, |node| {
            let chain = tree::path(&index, &node.value);
            if chain.is_empty() { vec![node.clone()] } else { chain }
        });
        on_change.run(CascaderChange {
            nodes: next.iter().map(|value| (*self.resolve(value)).clone()).collect(),
            values: next,
            node: node.map(|node| (*node).clone()),
            path: path.into_iter().map(|node| (*node).clone()).collect(),
            reason,
        });
    }

    /// Remplace la sélection ; la raison se déduit de ce qui change.
    pub fn set_selection(self, values: Vec<String>, reason: Option<CascaderChangeReason>) {
        let current = self.combobox.chosen.get_untracked();
        if reason == Some(CascaderChangeReason::Clear) {
            return self.emit(values, None, CascaderChangeReason::Clear);
        }
        if let Some(added) = values.iter().find(|value| !current.contains(value)) {
            let node = self.resolve(added);
            return self.emit(values, Some(node), reason.unwrap_or(CascaderChangeReason::Select));
        }
        if let Some(removed) = current.iter().find(|value| !values.contains(value)) {
            let node = self.resolve(removed);
            return self.emit(values, Some(node), reason.unwrap_or(CascaderChangeReason::Deselect));
        }
        self.emit(values, None, reason.unwrap_or(CascaderChangeReason::Select));
    }

    /// Choisit ou retire un élément, puis ferme la liste d'un choix unique.
    pub fn commit(self, node: &Node, ev: Option<&Event>) {
        let current = self.combobox.chosen.get_untracked();
        let selecting = !self.multiple || !current.contains(&node.value);
        if selecting && untrack(|| self.is_disabled(node)) {
            return;
        }
        if !self.multiple {
            self.emit(vec![node.value.clone()], Some(node.clone()), CascaderChangeReason::Select);
            if self.close_on_select {
                match ev {
                    Some(ev) => self.combobox.request(false, Reason::Item, ev),
                    None => self.combobox.popup.close(Reason::Item),
                }
            } else {
                self.set_query("");
            }
            return;
        }
        let max_reached = |labels: CascaderLabels, max: usize| (labels.max_reached_announcement)(max);
        if self.cascade {
            let index = self.idx_untracked();
            let rule = self.selectable.get_value();
            let selectable = |node: &CascaderNode| tree::is_selectable(&index, node, &rule);
            let next = tree::apply_cascade(&index, &current, &node.value, selecting, &selectable);
            if let Some(max) = self.max.filter(|max| selecting && next.len() > *max && next.len() > current.len()) {
                self.notice(max_reached(self.labels, max));
                return;
            }
            let reason = if selecting { CascaderChangeReason::Select } else { CascaderChangeReason::Deselect };
            self.emit(next.clone(), Some(node.clone()), reason);
            let swept = if selecting {
                next.iter().filter(|value| **value != node.value && !current.contains(value)).count()
            } else {
                current.iter().filter(|value| **value != node.value && !next.contains(value)).count()
            };
            if swept > 0 {
                self.notice((self.labels.cascade_announcement)(&node.label, swept, selecting));
            }
            self.set_query("");
            return;
        }
        if current.contains(&node.value) {
            let next = current.iter().filter(|value| **value != node.value).cloned().collect();
            self.emit(next, Some(node.clone()), CascaderChangeReason::Deselect);
        } else if self.max.is_none_or(|max| current.len() < max) {
            let mut next = current;
            next.push(node.value.clone());
            self.emit(next, Some(node.clone()), CascaderChangeReason::Select);
        } else if let Some(max) = self.max {
            self.notice(max_reached(self.labels, max));
        }
        self.set_query("");
    }

    /// Élément pressé dans la liste : ouvre une branche, ou choisit.
    fn choose(self, value: String, ev: Event) {
        let node = self.resolve(&value);
        let current = self.combobox.chosen.get_untracked();
        let adding = !self.multiple || !current.contains(&value);
        if node.is_more() || (adding && untrack(|| self.is_disabled(&node))) {
            return;
        }
        if adding && untrack(|| !self.is_selectable(&node) && self.is_branch(&node)) {
            // Relâcher sur une branche après un appui ailleurs ne l'ouvre pas.
            if ev.type_() != "mouseup" {
                self.navigate(&node);
            }
            return;
        }
        if !self.multiple || self.cascade {
            return self.commit(&node, Some(&ev));
        }
        if adding && self.max.is_some_and(|max| current.len() + 1 > max) {
            if let Some(max) = self.max {
                self.notice((self.labels.max_reached_announcement)(max));
            }
            return;
        }
        let next = if adding {
            current.into_iter().chain([value]).collect()
        } else {
            current.into_iter().filter(|other| *other != value).collect()
        };
        self.set_selection(next, None);
        self.set_query("");
    }

    /// Ouverture ou fermeture de la liste.
    fn opening(self, open: bool, reveal: bool) {
        if !open {
            self.set_query("");
            return;
        }
        if !reveal {
            return;
        }
        self.set_query("");
        if self.mode == CascaderMode::Tree {
            return;
        }
        let first = self.combobox.chosen.get_untracked().into_iter().next();
        let path = first.map_or_else(Vec::new, |first| {
            let chain = self.index.with_untracked(|index| tree::path(&index.0, &first));
            chain.iter().take(chain.len().saturating_sub(1)).map(|node| node.value.clone()).collect()
        });
        self.set_path(path);
    }

    /// Texte que la zone d'annonce doit lire, et s'il attend la fin de la frappe.
    fn announcement_target(self) -> (String, bool) {
        let open = self.combobox.popup.open.get();
        if !open && !self.inline {
            return (String::new(), false);
        }
        let signal = self.signal.get();
        let marker = "\u{2060}".repeat(signal.seq % 2);
        if let Some(notice) = signal.notice {
            return (format!("{notice}{marker}"), false);
        }
        let labels = self.labels;
        let query = self.query();
        let rendered = self.rendered_nodes();
        let index = self.idx();
        let expanded = self.expanded.get();
        let toggled = (self.mode == CascaderMode::Tree)
            .then_some(signal.toggled)
            .flatten()
            .and_then(|value| index.by_value.get(&value).cloned());
        let pending = self.pending.get();
        let pending_state = pending.as_ref().and_then(|pending| self.loader.state(&pending.value));
        let searching = !query.trim().is_empty();
        // Sans recherche à distance, un texte tapé n'a pas d'état de chargement.
        let level_state =
            if searching { self.loader.search_state(&query) } else { self.loader.state(&self.level_key()) };
        let has_rows = rendered.iter().any(|node| !node.is_more());
        let (text, defer) = if pending_state.as_ref().is_some_and(|state| state.error) {
            (labels.error.to_string(), false)
        } else if pending.is_some() {
            (labels.loading.to_string(), false)
        } else if level_state.as_ref().is_some_and(|state| state.error) {
            (labels.error.to_string(), false)
        } else if level_state.as_ref().is_some_and(|state| state.loading) {
            let text = match (searching, has_rows) {
                (true, _) => labels.searching_announcement,
                (false, true) => labels.loading_more,
                (false, false) => labels.loading,
            };
            (text.to_string(), false)
        } else if searching {
            let matches = match self.deep.get() {
                Some(Rows(deep)) => deep.len(),
                None => {
                    let normalized = tree::normalize_query(&query);
                    self.filter.with_value(|filter| {
                        rendered
                            .iter()
                            .filter(|node| {
                                !node.is_more()
                                    && filter.as_ref().map_or_else(
                                        || tree::matches_query(node, &normalized),
                                        |filter| filter(node, &normalized),
                                    )
                            })
                            .count()
                    })
                }
            };
            let text = if matches == 0 { labels.empty.to_string() } else { (labels.results_announcement)(matches) };
            (text, true)
        } else if let Some(toggled) = toggled {
            let text = if expanded.contains(&toggled.value) {
                (labels.expanded_announcement)(&toggled.label, tree::count(&index, &toggled))
            } else {
                (labels.collapsed_announcement)(&toggled.label)
            };
            (text, false)
        } else if let Some(parent) = self.current_parent() {
            ((labels.level_announcement)(&parent.label, self.path.get().len() + 1, rendered.len()), false)
        } else {
            ((labels.root_announcement)(rendered.len()), false)
        };
        (format!("{text}{marker}"), defer)
    }

    /// Lignes montrées, dans l'ordre : celles de l'arbre en mode arbre.
    pub fn rendered_nodes(self) -> Vec<Node> {
        if self.mode == CascaderMode::Tree {
            return self.tree_rows.with(|rows| rows.0.iter().map(|row| row.node.clone()).collect());
        }
        self.rendered.with(|rows| rows.0.to_vec())
    }

    fn root_name(self) -> String {
        self.root_label.get().unwrap_or_else(|| self.labels.root_level.to_string())
    }

    /// Le niveau ouvert est-il nommé par l'arbre entier ?
    pub fn list_name(self) -> String {
        if self.scope == CascaderSearchScope::Global && self.deep.with(Option::is_some) {
            return self.root_name();
        }
        self.current_parent().map_or_else(|| self.root_name(), |parent| parent.label.clone())
    }

    /// Chemin raccourci, avec les éléments cachés derrière les points de suspension.
    pub(crate) fn segments(self, chain: &[Node], max: usize, collapse: CascaderCollapse) -> Vec<Segment> {
        collapse_path(chain, max, collapse)
    }
}

/// Sélecteur en cascade.
///
/// ```ignore
/// let value = RwSignal::new(String::new());
/// <Cascader items=items value=value on_value_change=move |v| value.set(v)>
///     <CascaderTrigger attr:aria-label="Attribut" render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
///         <CascaderValue placeholder="Choisir un attribut" />
///     </CascaderTrigger>
///     <CascaderContent>
///         <CascaderPanel>
///             <CascaderNav><CascaderInput /></CascaderNav>
///             <CascaderBreadcrumb />
///             <CascaderEmpty />
///             <CascaderList><CascaderItems /></CascaderList>
///             <CascaderStatus />
///         </CascaderPanel>
///     </CascaderContent>
/// </Cascader>
/// ```
#[component]
pub fn Cascader(
    /// L'arbre, imbriqué par `children`.
    #[prop(into)]
    items: Signal<Vec<CascaderNode>>,
    /// Valeur imposée d'un choix unique, vide pour aucun choix.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] default_value: String,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    /// Permet plusieurs choix, à lire dans `values`.
    #[prop(optional)]
    multiple: bool,
    #[prop(into, optional)] values: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_values: Values,
    #[prop(into, optional)] on_values_change: Option<Callback<Vec<String>>>,
    /// Prévenu de chaque changement, avec les éléments résolus.
    #[prop(into, optional)]
    on_change: Option<Callback<CascaderChange>>,
    /// Éléments qui peuvent être choisis ; les feuilles par défaut.
    #[prop(into, optional)]
    selectable: CascaderSelectable,
    /// Affiche la coche d'un élément choisi.
    #[prop(default = true)]
    indicator: bool,
    /// Avec `multiple`, choisir une branche choisit tout ce qu'elle contient.
    #[prop(optional)]
    cascade: bool,
    /// Nombre maximal de choix, avec `multiple`.
    #[prop(into, optional)]
    max: Option<usize>,
    #[prop(optional)] mode: CascaderMode,
    /// En colonnes, geste qui ouvre une branche de la colonne parcourue.
    #[prop(optional)]
    expand_trigger: CascaderExpandTrigger,
    /// Niveau ouvert : valeurs des branches traversées.
    #[prop(into, optional)]
    path: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_path: Vec<String>,
    #[prop(into, optional)] on_path_change: Option<Callback<Vec<String>>>,
    /// Branches ouvertes du mode arbre.
    #[prop(into, optional)]
    expanded: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_expanded: Vec<String>,
    #[prop(into, optional)] on_expanded_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Ferme la liste après un choix unique.
    #[prop(default = true)]
    close_on_select: bool,
    /// Texte recherché imposé.
    #[prop(into, optional)]
    input_value: MaybeProp<String>,
    #[prop(into, optional)] default_input_value: String,
    /// Prévenu de chaque changement du texte recherché.
    #[prop(into, optional)]
    on_input_value_change: Option<Callback<String>>,
    #[prop(optional)] search_scope: CascaderSearchScope,
    /// Remplace la recherche dans les libellés et les mots-clés ; reçoit la recherche en minuscules.
    #[prop(into, optional)]
    filter: Option<CascaderFilter>,
    /// À l'ouverture, ouvre le niveau du premier choix.
    #[prop(default = true)]
    reveal_selected: bool,
    /// Hauteur maximale de la liste : `"20rem"`, `"240px"`…
    #[prop(into, optional)]
    max_height: Option<Signal<String>>,
    #[prop(optional)] labels: Option<CascaderLabels>,
    /// Nom du premier niveau quand il n'est connu qu'à l'exécution ; remplace `labels.root_level`.
    #[prop(into, optional)]
    root_label: MaybeProp<String>,
    /// Lit le parent de chaque élément quand l'arbre arrive à plat ; `None` en fait une racine.
    #[prop(into, optional)]
    get_parent: Option<CascaderGetParent>,
    /// Remplace tout le contenu de chaque ligne.
    #[prop(into, optional)]
    render_item: Option<CascaderItemView>,
    /// Remplace le libellé et la description de chaque ligne ; compte, chevron et coche restent.
    #[prop(into, optional)]
    render_label: Option<CascaderItemView>,
    /// Fenêtre les niveaux longs ; `None` le décide d'après `virtualize_threshold`.
    /// Il faut un [`CascaderVirtualItems`] dans la liste.
    #[prop(into, optional)]
    virtualize: Option<bool>,
    /// Nombre de lignes à partir duquel un niveau est fenêtré.
    #[prop(default = 100)]
    virtualize_threshold: usize,
    /// Hauteur estimée d'une ligne pas encore mesurée, en pixels.
    #[prop(default = 32.0)]
    estimate_row_size: f64,
    /// Lignes rendues en plus de part et d'autre de la fenêtre.
    #[prop(default = 8)]
    overscan: usize,
    /// Charge à la demande les enfants d'un élément, ou le premier niveau pour `None`.
    #[prop(into, optional)]
    get_children: Option<CascaderGetChildren>,
    /// Charge les enfants d'une branche dès que la surbrillance s'y arrête.
    #[prop(optional)]
    prefetch: bool,
    /// Cherche à distance le texte tapé, à la place des éléments chargés. Sans effet en arbre.
    #[prop(into, optional)]
    on_search: Option<CascaderOnSearch>,
    /// Attente après la dernière frappe avant d'appeler `on_search`, en millisecondes.
    #[prop(default = 250.0)]
    search_debounce: f64,
    /// Retrouve le chemin d'une valeur choisie qui n'est pas encore chargée, même liste fermée.
    #[prop(into, optional)]
    resolve_value: Option<CascaderResolveValue>,
    /// Identifie la source des données : quand elle change, tout ce qui a été chargé est oublié.
    #[prop(into, optional)]
    load_key: MaybeProp<String>,
    /// Prévenu de chaque chargement en échec.
    #[prop(into, optional)]
    on_load_error: Option<Callback<CascaderLoadError>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] read_only: MaybeProp<bool>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    #[prop(into, optional)] invalid: MaybeProp<bool>,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du formulaire, quand le sélecteur est posé en dehors.
    #[prop(into, optional)]
    form: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    /// Panneau posé dans la page, sans liste à ouvrir.
    #[prop(optional)]
    inline: bool,
    children: Children,
) -> impl IntoView {
    let on = |prop: MaybeProp<bool>| Signal::derive(move || prop.get().unwrap_or(false));
    let labels = labels.unwrap_or_default();
    let base = Memo::new(move |_| {
        let parent = get_parent.as_ref().map(|f| f.as_ref() as &dyn Fn(&CascaderNode) -> Option<String>);
        Idx(Arc::new(tree::build_index(&items.get(), parent)))
    });
    let on_search = on_search.filter(|_| mode != CascaderMode::Tree);
    let sources = load::Sources { get_children, on_search, resolve_value, on_error: on_load_error };
    let loader = load::Loader::new(sources, base);
    // Niveaux qui ont une suite : un élément résolu à part y reste listé en dernier.
    let paging = Memo::new(move |_| {
        let mut keys: Vec<String> = loader.store.with(|store| {
            store.states.iter().filter(|(_, state)| state.has_more).map(|(key, _)| key.clone()).collect()
        });
        keys.sort();
        keys
    });
    let index = Memo::new(move |_| {
        let base = base.get();
        loader.store.with(|store| {
            if store.pages.is_empty() && store.detached.is_empty() {
                return base;
            }
            let paging: HashSet<String> = paging.get().into_iter().collect();
            Idx(Arc::new(tree::merge_index(&base.0, &store.pages, &store.detached, &store.links, &paging)))
        })
    });
    let chosen = if multiple {
        let values = move || values.get().map(|values| values.into_iter().filter(|v| !v.is_empty()).collect());
        Controlled::new(values, default_values.0, on_values_change)
    } else {
        let notify = on_value_change
            .map(|f| Callback::new(move |chosen: Vec<String>| f.run(chosen.into_iter().next().unwrap_or_default())));
        Controlled::new(move || value.get().map(single), single(default_value), notify)
    };
    let path = Controlled::new(move || path.get(), default_path, on_path_change);
    let expanded = Controlled::new(move || expanded.get(), default_expanded, on_expanded_change);
    let filter = StoredValue::new(filter);
    let text = RwSignal::new(input_value.get_untracked().unwrap_or(default_input_value));
    // Un texte imposé remplace celui du champ dès qu'il change.
    Effect::new(move |_| {
        if let Some(imposed) = input_value.get()
            && text.get_untracked() != imposed
        {
            text.set(imposed);
        }
    });
    let query = move || text.get();
    let deep = Memo::new(move |_| {
        let query = query();
        if let Some(found) = loader.search_results(&query) {
            return Some(Rows(Arc::new(found)));
        }
        let searching = matches!(search_scope, CascaderSearchScope::Deep | CascaderSearchScope::Global)
            && !query.trim().is_empty()
            && mode != CascaderMode::Tree;
        if !searching {
            return None;
        }
        let within = (search_scope != CascaderSearchScope::Global).then(|| path.get().last().cloned()).flatten();
        let index = index.with(|index| index.0.clone());
        let found = filter.with_value(|filter| tree::search_deep(&index, &query, within.as_deref(), filter.as_ref()));
        Some(Rows(Arc::new(found)))
    });
    let rendered = Memo::new(move |_| {
        if let Some(deep) = deep.get() {
            return deep;
        }
        let parent = path.get().last().cloned();
        let (level, pinned) = index.with(|index| (tree::children(&index.0, parent.as_deref()), index.0.pinned.clone()));
        let rows = filter.with_value(|filter| tree::filter_level(level, &query(), filter.as_ref()));
        let key = parent.unwrap_or_else(|| tree::ROOT_KEY.to_string());
        if !needs_more_row(loader, mode, &key, rows.len()) {
            return Rows(Arc::new(rows));
        }
        let more = Arc::new(CascaderNode::more(&key, rows.len()));
        Rows(Arc::new(tree::with_more_row(&rows, more, &pinned)))
    });
    let tree_rows = Memo::new(move |_| {
        if mode != CascaderMode::Tree {
            return TreeRows::default();
        }
        let index = index.with(|index| index.0.clone());
        let open: HashSet<String> = expanded.get().into_iter().collect();
        let sentinels: HashSet<String> = std::iter::once(tree::ROOT_KEY.to_string())
            .chain(open.iter().cloned())
            .filter(|key| needs_more_row(loader, mode, key, index.children_of.get(key).map_or(0, Vec::len)))
            .collect();
        let rows = tree::flatten_tree(&index, &open, (!sentinels.is_empty()).then_some(&sentinels));
        let normalized = tree::normalize_query(&query());
        if normalized.is_empty() {
            return TreeRows(Arc::new(rows));
        }
        let listed = tree::listed_values(&index);
        let mut keep = HashSet::new();
        filter.with_value(|filter| {
            for node in index.all.iter().filter(|node| listed.contains(&node.value)) {
                let hit = filter
                    .as_ref()
                    .map_or_else(|| tree::matches_query(node, &normalized), |filter| filter(node, &normalized));
                if hit {
                    keep.extend(tree::path(&index, &node.value).iter().map(|ancestor| ancestor.value.clone()));
                }
            }
        });
        let open = open.union(&keep).cloned().collect();
        let rows = tree::flatten_tree(&index, &open, None).into_iter().filter(|row| keep.contains(&row.node.value));
        TreeRows(Arc::new(rows.collect()))
    });
    let shown = Signal::derive(move || {
        if mode == CascaderMode::Tree {
            tree_rows.with(|rows| rows.0.iter().map(|row| row.node.value.clone()).collect::<Vec<_>>())
        } else {
            rendered.with(|rows| rows.0.iter().map(|node| node.value.clone()).collect())
        }
    });
    let choices = Signal::derive(move || {
        let label = |node: &Node| (node.value.clone(), node.label.clone());
        if mode == CascaderMode::Tree {
            Choices(tree_rows.with(|rows| rows.0.iter().map(|row| label(&row.node)).collect()))
        } else {
            Choices(rendered.with(|rows| rows.0.iter().map(label).collect()))
        }
    });
    let descendants = Memo::new(move |_| {
        let selected = chosen.get();
        Arc::new(index.with(|index| tree::selected_descendants(&index.0, &selected)))
    });
    let indeterminate = Memo::new(move |_| {
        (cascade && multiple)
            .then(|| Arc::new(descendants.with(|counts| tree::indeterminate_from(counts, &chosen.get()))))
    });
    let base_id = auto_id(MaybeProp::default());
    let chooser = StoredValue::new(None::<Callback<(String, Event)>>);
    let combobox = State::new(ComboboxOptions {
        state: Controlled::new(move || open.get(), default_open, on_open_change),
        chosen,
        multiple,
        modal: false,
        inline,
        auto_highlight: false,
        choices,
        on_text: on_input_value_change,
        id,
        disabled: on(disabled),
        read_only: on(read_only),
        required: on(required),
        filtered: Some(shown),
        chooser: Some(Callback::new(move |(value, ev)| {
            if let Some(chooser) = chooser.get_value() {
                chooser.run((value, ev));
            }
        })),
        // En colonnes, la liste parcourue est la dernière colonne du chemin.
        list_id: Some(Signal::derive(move || {
            let depth = if mode == CascaderMode::Columns { path.get().len() } else { 0 };
            base_id.get().map(|id| format!("{id}-column-{depth}"))
        })),
        text: Some(Controlled::over(text)),
        free: false,
        tracked: true,
    });
    let virtual_renderers = RwSignal::new(0usize);
    // Un niveau fenêtré le reste jusqu'au changement de niveau, même si la recherche le raccourcit.
    let latch = StoredValue::new((None::<String>, false));
    let virtualized = Memo::new(move |_| {
        let level = path.get().last().cloned();
        let wants = virtualize.unwrap_or_else(|| rendered.with(|rows| rows.0.len()) >= virtualize_threshold);
        if virtual_renderers.get() == 0 {
            latch.set_value((level, false));
            return false;
        }
        let on = latch.with_value(|(key, on)| if *key == level { *on || wants } else { wants });
        latch.set_value((level, on));
        on
    });
    Effect::new(move |_| combobox.list.windowed.set(virtualized.get()));
    let ctx = Ctx {
        combobox,
        index,
        mode,
        expand_trigger,
        multiple,
        cascade,
        branches_selectable: !matches!(selectable, CascaderSelectable::Leaf),
        selectable: StoredValue::new(selectable),
        indicator,
        labels,
        root_label,
        scope: search_scope,
        filter,
        close_on_select,
        max,
        max_height,
        inline,
        form,
        invalid: on(invalid),
        base_id,
        path,
        expanded,
        signal: RwSignal::new(Heard::default()),
        deep,
        rendered,
        tree_rows,
        descendants,
        indeterminate,
        announcement: RwSignal::new(String::new()),
        on_change,
        seen: StoredValue::new(HashMap::new()),
        render_item: StoredValue::new(render_item),
        render_label: StoredValue::new(render_label),
        virtual_renderers,
        virtualized,
        estimate_row_size,
        overscan,
        loader,
        pending: RwSignal::new(None),
    };
    chooser.set_value(Some(Callback::new(move |(value, ev)| ctx.choose(value, ev))));
    let enabled = move || combobox.popup.open.get() || inline;
    Effect::new(move |before: Option<Option<String>>| {
        let key = load_key.get();
        if before.is_some_and(|before| before != key) {
            loader.reset();
        }
        key
    });
    // Le bouton montre le choix même liste fermée : son chemin se résout dès l'affichage.
    Effect::new(move |before: Option<bool>| {
        let enabled = enabled();
        loader.epoch.track();
        base.track();
        if enabled && before == Some(false) {
            loader.forgive();
        }
        let values = chosen.get();
        untrack(|| loader.resolve_missing(&values));
        enabled
    });
    if loader.has_search() {
        let debounce = Timer::new();
        let asked = Memo::new(move |_| {
            enabled().then(|| text.with(|text| text.trim().to_string())).filter(|text| !text.is_empty())
        });
        Effect::new(move |_| {
            debounce.clear();
            match asked.get() {
                Some(text) => {
                    loader.abort_search();
                    debounce.start(search_debounce, move || ctx.run_search(text));
                }
                None => loader.clear_search(),
            }
        });
    }
    if prefetch {
        Effect::new(move |_| {
            combobox.list.active.track();
            if let Some(node) = ctx.highlighted() {
                loader.prefetch_node(&node);
            }
        });
    }
    // Les niveaux affichés se chargent tant que la liste est ouverte.
    Effect::new(move |_| {
        if !enabled() || !loader.active() {
            return;
        }
        loader.store.track();
        let root = || std::iter::once(tree::ROOT_KEY.to_string());
        let levels: Vec<String> = match mode {
            CascaderMode::Tree => root().chain(expanded.get()).collect(),
            CascaderMode::Columns => root().chain(path.get()).collect(),
            _ => vec![path.get().last().cloned().unwrap_or_else(|| tree::ROOT_KEY.to_string())],
        };
        for key in levels {
            loader.ensure_level(&key, CascaderLoadReason::Level);
        }
    });
    Effect::new(move |_| {
        if !enabled() && loader.in_flight() {
            loader.cancel_panel();
        }
    });
    // Les enfants attendus sont arrivés : l'ouverture demandée a lieu.
    Effect::new(move |_| {
        let Some(pending) = ctx.pending.get() else { return };
        let Some(state) = loader.state(&pending.value) else { return };
        if state.loading || state.error {
            return;
        }
        ctx.pending.set(None);
        let target = index.with(|index| index.0.by_value.get(&pending.value).cloned());
        untrack(|| {
            if target.is_some_and(|target| ctx.is_disabled(&target)) {
                return;
            }
            match pending.kind {
                PendingKind::Expand => ctx.toggle_expanded(&pending.value),
                PendingKind::Trail(trail) => ctx.go_to_trail(trail),
                PendingKind::At(depth) => ctx.go_to_level_at(&pending.value, depth),
                PendingKind::Push => ctx.push_level(&pending.value),
            }
        });
    });
    Effect::new(move |_| {
        if !enabled() {
            ctx.pending.set(None);
        }
    });
    // Rendu côté serveur, la zone d'annonce d'une liste en ligne dit déjà le niveau ouvert.
    if inline {
        let (text, defer) = untrack(|| ctx.announcement_target());
        if !defer {
            ctx.announcement.set(text);
        }
    }
    Effect::new(move |_| {
        let selected = chosen.get();
        index.with(|index| {
            ctx.seen.update_value(|seen| {
                for value in &selected {
                    if let Some(node) = index.0.by_value.get(value) {
                        seen.insert(value.clone(), node.clone());
                    }
                }
            });
        });
    });
    combobox.popup.on_change(move |open, change| {
        if !change.pending_only {
            ctx.opening(open, reveal_selected);
        }
    });
    // Un autre niveau s'affiche : la surbrillance repart de rien.
    Effect::new(move |before: Option<Option<String>>| {
        let level = path.get().last().cloned();
        if before.is_some_and(|before| before != level) {
            combobox.list.go(None);
        }
        level
    });
    let (timer, announced) = (Timer::new(), ctx.announcement);
    // Le délai ne repart que si le texte à annoncer change.
    let target = Memo::new(move |_| ctx.announcement_target());
    Effect::new(move |_| {
        let (text, defer) = target.get();
        timer.clear();
        if !defer {
            if announced.get_untracked() != text {
                announced.set(text);
            }
        } else {
            timer.start(150.0, move || announced.set(text));
        }
    });
    let field = move || if multiple { String::new() } else { serialized(&chosen.get(), false) };
    let extra = move || {
        let name = name.get().filter(|_| multiple)?;
        let fields = chosen
            .get()
            .into_iter()
            .map(|value| view! { <input type="hidden" form=move || form.get() name=name.clone() value=value /> });
        Some(fields.collect_view())
    };
    view! {
        <Provider value=ctx>
            <Provider value=combobox>{children()}</Provider>
        </Provider>
        <input
            id=move || combobox.id.get().filter(|_| multiple || name.get().is_none()).map(|id| format!("{id}-hidden-input"))
            form=move || form.get()
            name=move || name.get().filter(|_| !multiple)
            prop:value=field
            value=field
            disabled=move || combobox.disabled.get()
            required=move || combobox.required.get() && !(multiple && !chosen.get().is_empty())
            readonly=move || combobox.read_only.get()
            style=move || if name.get().is_some() && !multiple { VISUALLY_HIDDEN_INPUT } else { VISUALLY_HIDDEN }
            tabindex="-1"
            aria-hidden="true"
            on:focus=move |_| combobox.take_focus()
        />
        {extra}
    }
}
