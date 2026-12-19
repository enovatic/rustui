//! Arbre du sélecteur en cascade : index, recherche, chemins et sélection en cascade.
//! D'après `cascader-lib.tsx` de ReUI (MIT).

use leptos::prelude::ViewFn;
use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Clé du premier niveau dans `children_of`. Préfixée d'un NUL : aucune vraie valeur ne la rejoint.
pub const ROOT_KEY: &str = "\u{0}root";
/// Préfixe de la ligne « charger la suite » d'un niveau.
pub const MORE_PREFIX: &str = "\u{0}more:";

/// Un élément de l'arbre.
#[derive(Clone, Default)]
pub struct CascaderNode {
    /// Identifiant stable, et valeur choisie.
    pub value: String,
    pub label: String,
    pub icon: Option<ViewFn>,
    pub description: Option<String>,
    pub children: Vec<CascaderNode>,
    /// Annonce une branche avant le chargement de ses enfants.
    pub has_children: bool,
    /// Nombre affiché en fin de ligne ; par défaut, celui des enfants connus.
    pub count: Option<usize>,
    /// Présent mais jamais choisi ni ouvert ; pour une branche, tout ce qu'elle contient aussi.
    pub disabled: bool,
    pub keywords: Vec<String>,
    /// Lu sur un élément renvoyé par un chargement : son propre niveau a une suite.
    pub has_more: bool,
    pub data: Option<Arc<dyn Any + Send + Sync>>,
}

impl CascaderNode {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self { value: value.into(), label: label.into(), ..Self::default() }
    }

    pub fn icon(mut self, icon: impl Into<ViewFn>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = CascaderNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    pub fn has_children(mut self, has_children: bool) -> Self {
        self.has_children = has_children;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn keywords<S: Into<String>>(mut self, keywords: impl IntoIterator<Item = S>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    pub fn has_more(mut self, has_more: bool) -> Self {
        self.has_more = has_more;
        self
    }

    pub fn data<T: Any + Send + Sync>(mut self, data: T) -> Self {
        self.data = Some(Arc::new(data));
        self
    }

    /// Donnée attachée, si elle est du type demandé.
    pub fn data_as<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.data.as_deref().and_then(|data| data.downcast_ref())
    }

    /// Ligne « charger la suite » d'un niveau. Le libellé reste vide : aucune lettre tapée ne doit l'atteindre.
    pub(crate) fn more(parent_key: &str, loaded: usize) -> Self {
        Self { value: format!("{MORE_PREFIX}{parent_key}"), count: Some(loaded), ..Self::default() }
    }

    pub fn is_more(&self) -> bool {
        self.value.starts_with(MORE_PREFIX)
    }

    /// Niveau auquel appartient une ligne « charger la suite ».
    pub fn more_parent(&self) -> Option<&str> {
        self.value.strip_prefix(MORE_PREFIX)
    }
}

pub(crate) type Node = Arc<CascaderNode>;

/// Arbre normalisé, construit une fois par jeu d'éléments.
#[derive(Clone, Default)]
pub struct CascaderIndex {
    pub(crate) by_value: HashMap<String, Node>,
    pub(crate) children_of: HashMap<String, Vec<Node>>,
    pub(crate) parent_of: HashMap<String, Option<String>>,
    pub(crate) depth_of: HashMap<String, usize>,
    pub(crate) roots: Vec<Node>,
    /// Tous les éléments, en profondeur d'abord.
    pub(crate) all: Vec<Node>,
    /// Éléments d'une chaîne résolue, listés en dernier dans un niveau qui peut encore les renvoyer.
    pub(crate) pinned: HashSet<String>,
    /// Éléments d'une chaîne résolue que leur niveau, chargé en entier, ne contient pas.
    pub(crate) hidden: HashSet<String>,
}

impl CascaderIndex {
    pub fn get(&self, value: &str) -> Option<&CascaderNode> {
        self.by_value.get(value).map(|node| &**node)
    }

    pub fn parent(&self, value: &str) -> Option<&str> {
        self.parent_of.get(value).and_then(|parent| parent.as_deref())
    }

    pub fn depth(&self, value: &str) -> Option<usize> {
        self.depth_of.get(value).copied()
    }
}

/// Construit l'index d'un arbre imbriqué, ou d'une liste à plat dont `parent` donne le parent de chaque élément.
/// La première occurrence d'une valeur l'emporte.
pub(crate) fn build_index(
    items: &[CascaderNode],
    parent: Option<&dyn Fn(&CascaderNode) -> Option<String>>,
) -> CascaderIndex {
    let mut index = CascaderIndex::default();
    let push = |index: &mut CascaderIndex, key: &str, node: Node| {
        index.children_of.entry(key.to_string()).or_default().push(node);
    };
    if let Some(parent) = parent {
        for node in items {
            if index.by_value.contains_key(&node.value) {
                continue;
            }
            let node = Arc::new(node.clone());
            index.by_value.insert(node.value.clone(), node.clone());
            index.all.push(node);
        }
        for node in index.all.clone() {
            // Un parent inconnu fait de l'élément une racine plutôt que de le perdre.
            let found = parent(&node).filter(|value| index.by_value.contains_key(value));
            index.parent_of.insert(node.value.clone(), found.clone());
            push(&mut index, found.as_deref().unwrap_or(ROOT_KEY), node);
        }
        for node in index.all.clone() {
            let depth = depth_from(&index.parent_of, &node.value);
            index.depth_of.insert(node.value.clone(), depth);
        }
    } else {
        fn walk(index: &mut CascaderIndex, nodes: &[CascaderNode], parent: Option<&str>, depth: usize) {
            for node in nodes {
                if index.by_value.contains_key(&node.value) {
                    continue;
                }
                let shared = Arc::new(node.clone());
                index.by_value.insert(node.value.clone(), shared.clone());
                index.parent_of.insert(node.value.clone(), parent.map(str::to_string));
                index.depth_of.insert(node.value.clone(), depth);
                index.all.push(shared.clone());
                index.children_of.entry(parent.unwrap_or(ROOT_KEY).to_string()).or_default().push(shared);
                if !node.children.is_empty() {
                    walk(index, &node.children, Some(&node.value), depth + 1);
                }
            }
        }
        walk(&mut index, items, None, 0);
    }
    index.roots = index.children_of.get(ROOT_KEY).cloned().unwrap_or_default();
    index
}

/// Profondeur, protégée contre un cycle.
fn depth_from(parent_of: &HashMap<String, Option<String>>, value: &str) -> usize {
    let mut depth = 0;
    let mut seen = HashSet::from([value.to_string()]);
    let mut cursor = parent_of.get(value).cloned().flatten();
    while let Some(at) = cursor {
        if !seen.insert(at.clone()) {
            break;
        }
        depth += 1;
        cursor = parent_of.get(&at).cloned().flatten();
    }
    depth
}

/// Ajoute les pages chargées à l'index construit depuis les éléments donnés, pour qu'un nouveau jeu
/// d'éléments garde ce que l'utilisateur a ouvert. `detached` ne va que dans `by_value`.
///
/// Un élément d'une chaîne résolue (`links`) qu'aucune page n'a placé garde son parent : tant que son niveau
/// n'est pas chargé, il est cherchable sans être une ligne ; tant que ce niveau a une suite (`paging`), il y est
/// listé en dernier ; une fois le niveau chargé en entier sans lui, il est caché.
pub(crate) fn merge_index(
    base: &CascaderIndex,
    pages: &[(String, Vec<CascaderNode>)],
    detached: &[(String, CascaderNode)],
    links: &[(String, String)],
    paging: &HashSet<String>,
) -> CascaderIndex {
    if pages.is_empty() && detached.is_empty() {
        return base.clone();
    }
    let mut index = CascaderIndex {
        by_value: base.by_value.clone(),
        children_of: base.children_of.clone(),
        parent_of: base.parent_of.clone(),
        depth_of: base.depth_of.clone(),
        ..CascaderIndex::default()
    };
    fn insert(index: &mut CascaderIndex, key: &str, nodes: &[CascaderNode]) {
        for node in nodes {
            if index.by_value.contains_key(&node.value) {
                continue;
            }
            let shared = Arc::new(node.clone());
            index.by_value.insert(node.value.clone(), shared.clone());
            index.parent_of.insert(node.value.clone(), (key != ROOT_KEY).then(|| key.to_string()));
            index.children_of.entry(key.to_string()).or_default().push(shared);
            if !node.children.is_empty() {
                insert(index, &node.value, &node.children);
            }
        }
    }
    for (key, nodes) in pages {
        insert(&mut index, key, nodes);
    }
    let link_parents: HashSet<&str> = links.iter().map(|(_, parent)| parent.as_str()).collect();
    let loaded = |key: &str| pages.iter().any(|(page, _)| page == key) || base.children_of.contains_key(key);
    for (value, parent_key) in links {
        let Some((_, linked)) = detached.iter().find(|(detached, _)| detached == value) else { continue };
        if index.by_value.contains_key(value) {
            continue;
        }
        let mut node = linked.clone();
        if link_parents.contains(value.as_str()) {
            node.has_children = true;
        }
        let node = Arc::new(node);
        index.by_value.insert(value.clone(), node.clone());
        index.parent_of.insert(value.clone(), (parent_key != ROOT_KEY).then(|| parent_key.clone()));
        if paging.contains(parent_key) {
            index.children_of.entry(parent_key.clone()).or_default().push(node);
            index.pinned.insert(value.clone());
        } else if loaded(parent_key) {
            index.hidden.insert(value.clone());
        }
    }
    let values: Vec<String> = index.by_value.keys().cloned().collect();
    for value in values {
        if !index.depth_of.contains_key(&value) {
            let depth = depth_from(&index.parent_of, &value);
            index.depth_of.insert(value, depth);
        }
    }
    index.roots = index.children_of.get(ROOT_KEY).cloned().unwrap_or_default();
    // En profondeur sur l'arbre fusionné, pour que `all` garde l'ordre du document.
    let mut visited = HashSet::new();
    fn walk(index: &CascaderIndex, nodes: &[Node], visited: &mut HashSet<String>, all: &mut Vec<Node>) {
        for node in nodes {
            if !visited.insert(node.value.clone()) {
                continue;
            }
            all.push(node.clone());
            if let Some(children) = index.children_of.get(&node.value) {
                walk(index, children, visited, all);
            }
        }
    }
    let mut all = Vec::new();
    walk(&index, &index.roots, &mut visited, &mut all);
    // Une page dont le parent n'est jamais arrivé reste cherchable. L'ordre suit celui des insertions.
    let mut rest: Vec<&Node> = index
        .by_value
        .values()
        .filter(|node| !visited.contains(&node.value) && !index.hidden.contains(&node.value))
        .collect();
    rest.sort_by_key(|node| insertion_rank(base, pages, links, &node.value));
    all.extend(rest.into_iter().cloned());
    index.all = all;
    for (value, node) in detached {
        if !index.by_value.contains_key(value) {
            index.by_value.insert(value.clone(), Arc::new(node.clone()));
        }
    }
    index
}

/// Rang d'insertion d'une valeur dans la table de JavaScript, qui garde l'ordre d'ajout.
fn insertion_rank(
    base: &CascaderIndex,
    pages: &[(String, Vec<CascaderNode>)],
    links: &[(String, String)],
    value: &str,
) -> usize {
    if let Some(at) = base.all.iter().position(|node| node.value == value) {
        return at;
    }
    let mut rank = base.all.len();
    fn find(nodes: &[CascaderNode], value: &str, rank: &mut usize) -> bool {
        for node in nodes {
            if node.value == value {
                return true;
            }
            *rank += 1;
            if find(&node.children, value, rank) {
                return true;
            }
        }
        false
    }
    for (_, nodes) in pages {
        if find(nodes, value, &mut rank) {
            return rank;
        }
    }
    links.iter().position(|(link, _)| link == value).map_or(usize::MAX, |at| rank + at)
}

/// Valeurs atteintes depuis les racines : celles qu'un niveau peut montrer.
pub(crate) fn listed_values(index: &CascaderIndex) -> HashSet<String> {
    let mut seen = HashSet::new();
    fn walk(index: &CascaderIndex, nodes: &[Node], seen: &mut HashSet<String>) {
        for node in nodes {
            if seen.insert(node.value.clone())
                && let Some(children) = index.children_of.get(&node.value)
            {
                walk(index, children, seen);
            }
        }
    }
    walk(index, &index.roots, &mut seen);
    seen
}

/// Lignes d'un niveau et sa ligne « charger la suite », placée avant les lignes épinglées.
pub(crate) fn with_more_row(rows: &[Node], more: Node, pinned: &HashSet<String>) -> Vec<Node> {
    let at = if pinned.is_empty() { None } else { rows.iter().position(|row| pinned.contains(&row.value)) };
    let mut out = rows.to_vec();
    match at {
        Some(at) => out.insert(at, more),
        None => out.push(more),
    }
    out
}

/// Enfants de `parent`, ou premier niveau.
pub(crate) fn children(index: &CascaderIndex, parent: Option<&str>) -> Vec<Node> {
    index.children_of.get(parent.unwrap_or(ROOT_KEY)).cloned().unwrap_or_default()
}

/// Une branche a des enfants connus, ou en annonce avant leur chargement.
pub(crate) fn is_branch(index: &CascaderIndex, node: &CascaderNode) -> bool {
    node.has_children || index.children_of.get(&node.value).is_some_and(|children| !children.is_empty())
}

/// Nombre en fin de ligne. Un `count` donné l'emporte sur l'arbre.
pub(crate) fn count(index: &CascaderIndex, node: &CascaderNode) -> usize {
    node.count.unwrap_or_else(|| index.children_of.get(&node.value).map_or(0, Vec::len))
}

/// Désactivé par lui-même ou par un de ses ancêtres.
pub(crate) fn is_disabled(index: &CascaderIndex, node: &CascaderNode) -> bool {
    if node.disabled || index.by_value.get(&node.value).is_some_and(|own| own.disabled) {
        return true;
    }
    let mut seen = HashSet::from([node.value.clone()]);
    let mut cursor = index.parent(&node.value).map(str::to_string);
    while let Some(at) = cursor {
        if !seen.insert(at.clone()) {
            break;
        }
        if index.by_value.get(&at).is_some_and(|node| node.disabled) {
            return true;
        }
        cursor = index.parent(&at).map(str::to_string);
    }
    false
}

/// Éléments qui peuvent être choisis.
#[derive(Clone)]
pub enum CascaderSelectable {
    /// Les feuilles seulement.
    Leaf,
    /// Tout élément.
    Any,
    /// Selon la fonction donnée.
    When(Arc<dyn Fn(&CascaderNode) -> bool + Send + Sync>),
}

impl Default for CascaderSelectable {
    fn default() -> Self {
        Self::Leaf
    }
}

impl<F: Fn(&CascaderNode) -> bool + Send + Sync + 'static> From<F> for CascaderSelectable {
    fn from(when: F) -> Self {
        Self::When(Arc::new(when))
    }
}

pub(crate) fn is_selectable(index: &CascaderIndex, node: &CascaderNode, selectable: &CascaderSelectable) -> bool {
    if node.is_more() || is_disabled(index, node) {
        return false;
    }
    match selectable {
        CascaderSelectable::When(when) => when(node),
        CascaderSelectable::Any => true,
        CascaderSelectable::Leaf => !is_branch(index, node),
    }
}

/// Chaîne des ancêtres de `value`, racine d'abord, l'élément en dernier.
pub(crate) fn path(index: &CascaderIndex, value: &str) -> Vec<Node> {
    let mut chain = Vec::new();
    let mut seen = HashSet::new();
    let mut cursor = Some(value.to_string());
    while let Some(at) = cursor {
        if !seen.insert(at.clone()) {
            break;
        }
        let Some(node) = index.by_value.get(&at) else { break };
        chain.push(node.clone());
        cursor = index.parent(&at).map(str::to_string);
    }
    chain.reverse();
    chain
}

/// Les deux côtés passent par la même minuscule.
pub(crate) fn fold(text: &str) -> String {
    text.to_lowercase()
}

pub(crate) fn normalize_query(query: &str) -> String {
    fold(query.trim())
}

/// Recherche sans casse dans le libellé et les mots-clés ; `normalized` est déjà passé par `normalize_query`.
pub fn matches_query(node: &CascaderNode, normalized: &str) -> bool {
    normalized.is_empty()
        || fold(&node.label).contains(normalized)
        || node.keywords.iter().any(|keyword| fold(keyword).contains(normalized))
}

/// Correspondance utilisée par la recherche.
pub type CascaderFilter = Arc<dyn Fn(&CascaderNode, &str) -> bool + Send + Sync>;

fn matcher(filter: Option<&CascaderFilter>) -> impl Fn(&CascaderNode, &str) -> bool + '_ {
    move |node, normalized| filter.map_or_else(|| matches_query(node, normalized), |filter| filter(node, normalized))
}

/// Filtre un niveau en gardant son ordre.
pub(crate) fn filter_level(nodes: Vec<Node>, query: &str, filter: Option<&CascaderFilter>) -> Vec<Node> {
    let normalized = normalize_query(query);
    if normalized.is_empty() {
        return nodes;
    }
    let matches = matcher(filter);
    nodes.into_iter().filter(|node| matches(node, &normalized)).collect()
}

/// Cherche dans tout l'arbre, ou sous `within`, en un passage sur `all`.
pub(crate) fn search_deep(
    index: &CascaderIndex,
    query: &str,
    within: Option<&str>,
    filter: Option<&CascaderFilter>,
) -> Vec<Node> {
    const LIMIT: usize = 200;
    let normalized = normalize_query(query);
    if normalized.is_empty() {
        return Vec::new();
    }
    let matches = matcher(filter);
    let mut ancestry: HashMap<String, bool> = HashMap::new();
    let mut is_within = |node: &CascaderNode| {
        let Some(within) = within else { return true };
        let mut trail = Vec::new();
        let mut answer = false;
        let mut cursor = index.parent(&node.value).map(str::to_string);
        while let Some(at) = cursor {
            if at == within {
                answer = true;
                break;
            }
            if let Some(cached) = ancestry.get(&at) {
                answer = *cached;
                break;
            }
            ancestry.insert(at.clone(), false);
            trail.push(at.clone());
            cursor = index.parent(&at).map(str::to_string);
        }
        if answer {
            for value in trail {
                ancestry.insert(value, true);
            }
        }
        answer
    };
    let mut results = Vec::new();
    for node in &index.all {
        if results.len() >= LIMIT {
            break;
        }
        if matches(node, &normalized) && is_within(node) {
            results.push(node.clone());
        }
    }
    results
}

/// Ligne visible du mode arbre.
#[derive(Clone)]
pub struct CascaderFlatNode {
    pub(crate) node: Node,
    pub depth: usize,
    pub branch: bool,
    pub expanded: bool,
    pub set_size: usize,
    pub pos_in_set: usize,
}

impl CascaderFlatNode {
    pub fn node(&self) -> &CascaderNode {
        &self.node
    }
}

/// Lignes visibles du mode arbre. Une ligne « charger la suite » compte parmi ses voisines.
pub(crate) fn flatten_tree(
    index: &CascaderIndex,
    expanded: &HashSet<String>,
    sentinels: Option<&HashSet<String>>,
) -> Vec<CascaderFlatNode> {
    fn walk(
        index: &CascaderIndex,
        expanded: &HashSet<String>,
        sentinels: Option<&HashSet<String>>,
        nodes: &[Node],
        key: &str,
        depth: usize,
        rows: &mut Vec<CascaderFlatNode>,
    ) {
        let items = if sentinels.is_some_and(|keys| keys.contains(key)) {
            with_more_row(nodes, Arc::new(CascaderNode::more(key, nodes.len())), &index.pinned)
        } else {
            nodes.to_vec()
        };
        let set_size = items.len();
        for (i, node) in items.iter().enumerate() {
            if node.is_more() {
                rows.push(CascaderFlatNode {
                    node: node.clone(),
                    depth,
                    branch: false,
                    expanded: false,
                    set_size,
                    pos_in_set: i + 1,
                });
                continue;
            }
            let branch = is_branch(index, node);
            let open = branch && expanded.contains(&node.value);
            rows.push(CascaderFlatNode {
                node: node.clone(),
                depth,
                branch,
                expanded: open,
                set_size,
                pos_in_set: i + 1,
            });
            if open {
                let children = index.children_of.get(&node.value).cloned().unwrap_or_default();
                walk(index, expanded, sentinels, &children, &node.value, depth + 1, rows);
            }
        }
    }
    let mut rows = Vec::new();
    walk(index, expanded, sentinels, &index.roots, ROOT_KEY, 0, &mut rows);
    rows
}

/// Façon de raccourcir un chemin trop long.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CascaderCollapse {
    /// Garde la racine et la fin.
    #[default]
    Middle,
    /// Garde la fin.
    Start,
    None,
}

/// Morceau d'un chemin affiché.
#[derive(Clone)]
pub(crate) enum Segment<T = Node> {
    Node(T),
    Ellipsis(Vec<T>),
}

/// Raccourcit un chemin ; les points de suspension portent les éléments cachés.
pub(crate) fn collapse_path<T: Clone>(path: &[T], max_segments: usize, collapse: CascaderCollapse) -> Vec<Segment<T>> {
    let nodes = |nodes: &[T]| nodes.iter().cloned().map(Segment::Node).collect::<Vec<_>>();
    if collapse == CascaderCollapse::None || max_segments == 0 || path.len() <= max_segments {
        return nodes(path);
    }
    if collapse == CascaderCollapse::Start {
        let cut = path.len() - max_segments;
        let mut out = vec![Segment::Ellipsis(path[..cut].to_vec())];
        out.extend(nodes(&path[cut..]));
        return out;
    }
    let tail = max_segments - 1;
    let hidden = &path[1..path.len() - tail];
    if hidden.is_empty() {
        return nodes(path);
    }
    let mut out = nodes(&path[..1]);
    out.push(Segment::Ellipsis(hidden.to_vec()));
    out.extend(nodes(&path[path.len() - tail..]));
    out
}

// ------------------------------------------------------------------ sélection en cascade

/// Enfants par parent, d'après `parent_of` : contient aussi un élément d'une chaîne résolue dont le niveau
/// n'est pas chargé. Un élément caché en est exclu. L'ordre suit celui des insertions dans `parent_of`.
fn selection_children(index: &CascaderIndex) -> HashMap<String, Vec<Node>> {
    let mut map: HashMap<String, Vec<Node>> = HashMap::new();
    for node in &index.all {
        let Some(parent) = index.parent_of.get(&node.value) else { continue };
        if index.hidden.contains(&node.value) {
            continue;
        }
        map.entry(parent.clone().unwrap_or_else(|| ROOT_KEY.to_string())).or_default().push(node.clone());
    }
    map
}

/// Tous les éléments connus sous `value`, lui d'abord.
pub(crate) fn subtree(index: &CascaderIndex, value: &str) -> Vec<Node> {
    let Some(root) = index.by_value.get(value) else { return Vec::new() };
    let children = selection_children(index);
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    fn walk(node: &Node, children: &HashMap<String, Vec<Node>>, seen: &mut HashSet<String>, out: &mut Vec<Node>) {
        if !seen.insert(node.value.clone()) {
            return;
        }
        out.push(node.clone());
        if let Some(below) = children.get(&node.value) {
            for child in below {
                walk(child, children, seen, out);
            }
        }
    }
    walk(root, &children, &mut seen, &mut out);
    out
}

/// Ensemble ordonné comme un `Set` JavaScript : l'ordre d'ajout est gardé.
#[derive(Default)]
struct Ordered(Vec<String>);

impl Ordered {
    fn add(&mut self, value: &str) {
        if !self.has(value) {
            self.0.push(value.to_string());
        }
    }
    fn delete(&mut self, value: &str) {
        self.0.retain(|other| other != value);
    }
    fn has(&self, value: &str) -> bool {
        self.0.iter().any(|other| other == value)
    }
}

/// Coche ou décoche `value` avec ses descendants connus, puis met à jour ses ancêtres : une branche est choisie
/// exactement quand tous ses enfants qui peuvent l'être le sont.
pub(crate) fn apply_cascade(
    index: &CascaderIndex,
    selected: &[String],
    value: &str,
    select: bool,
    selectable: &dyn Fn(&CascaderNode) -> bool,
) -> Vec<String> {
    let mut next = Ordered(selected.to_vec());
    let below = subtree(index, value);
    if below.is_empty() {
        if select { next.add(value) } else { next.delete(value) }
    }
    for node in &below {
        if node.value != value && !selectable(node) {
            continue;
        }
        if select { next.add(&node.value) } else { next.delete(&node.value) }
    }
    let children = selection_children(index);
    let mut seen = HashSet::from([value.to_string()]);
    let mut cursor = index.parent(value).map(str::to_string);
    while let Some(at) = cursor {
        if !seen.insert(at.clone()) {
            break;
        }
        let parent = index.by_value.get(&at);
        let candidates: Vec<&Node> =
            children.get(&at).map(|c| c.iter().filter(|child| selectable(child)).collect()).unwrap_or_default();
        let full = !candidates.is_empty()
            && candidates.iter().all(|child| next.has(&child.value))
            && parent.is_some_and(|parent| selectable(parent));
        if full {
            next.add(&at)
        } else {
            next.delete(&at)
        }
        cursor = index.parent(&at).map(str::to_string);
    }
    next.0
}

/// Nombre d'éléments choisis sous chaque valeur, elle exclue.
pub(crate) fn selected_descendants(index: &CascaderIndex, selected: &[String]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for value in selected {
        let mut seen = HashSet::from([value.clone()]);
        let mut cursor = index.parent(value).map(str::to_string);
        while let Some(at) = cursor {
            if !seen.insert(at.clone()) {
                break;
            }
            *counts.entry(at.clone()).or_insert(0) += 1;
            cursor = index.parent(&at).map(str::to_string);
        }
    }
    counts
}

/// Valeurs choisies en partie.
pub(crate) fn indeterminate_from(counts: &HashMap<String, usize>, selected: &[String]) -> HashSet<String> {
    counts
        .iter()
        .filter(|(value, count)| **count > 0 && !selected.contains(value))
        .map(|(value, _)| value.clone())
        .collect()
}

/// Façon de résumer une sélection en cascade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CascaderCheckedStrategy {
    /// Toutes les valeurs.
    #[default]
    All,
    /// Une branche choisie en entier remplace ses descendants.
    Parent,
    /// Les plus profondes seulement.
    Child,
}

pub(crate) fn checked_values(
    index: &CascaderIndex,
    selected: &[String],
    strategy: CascaderCheckedStrategy,
) -> Vec<String> {
    match strategy {
        CascaderCheckedStrategy::All => selected.to_vec(),
        CascaderCheckedStrategy::Parent => selected
            .iter()
            .filter(|value| index.parent(value).is_none_or(|parent| !selected.iter().any(|other| other == parent)))
            .cloned()
            .collect(),
        CascaderCheckedStrategy::Child => {
            let with_child: HashSet<&str> = selected
                .iter()
                .filter(|value| !index.hidden.contains(*value))
                .filter_map(|value| index.parent(value))
                .collect();
            selected.iter().filter(|value| !with_child.contains(value.as_str())).cloned().collect()
        }
    }
}

/// Valeurs dont le libellé en rejoint un autre : leur étiquette doit montrer le chemin.
pub(crate) fn ambiguous_labels(nodes: &[Node]) -> HashSet<String> {
    let mut first: HashMap<&str, &str> = HashMap::new();
    let mut ambiguous = HashSet::new();
    for node in nodes {
        match first.get(node.label.as_str()) {
            None => {
                first.insert(&node.label, &node.value);
            }
            Some(other) => {
                ambiguous.insert(node.value.clone());
                ambiguous.insert((*other).to_string());
            }
        }
    }
    ambiguous
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<CascaderNode> {
        vec![
            CascaderNode::new("a", "Alpha").children([
                CascaderNode::new("a1", "One"),
                CascaderNode::new("a2", "Two").children([CascaderNode::new("a2x", "Deep")]),
            ]),
            CascaderNode::new("b", "Beta").keywords(["second"]),
        ]
    }

    fn values(nodes: &[Node]) -> Vec<&str> {
        nodes.iter().map(|node| node.value.as_str()).collect()
    }

    #[test]
    fn index_keeps_depth_first_order() {
        let index = build_index(&tree(), None);
        assert_eq!(values(&index.all), ["a", "a1", "a2", "a2x", "b"]);
        assert_eq!(index.depth("a2x"), Some(2));
        assert_eq!(values(&path(&index, "a2x")), ["a", "a2", "a2x"]);
    }

    #[test]
    fn flat_input_finds_parents() {
        let flat = vec![CascaderNode::new("c", "Child"), CascaderNode::new("p", "Parent")];
        let parent = |node: &CascaderNode| (node.value == "c").then(|| "p".to_string());
        let index = build_index(&flat, Some(&parent));
        assert_eq!(values(&index.roots), ["p"]);
        assert_eq!(index.depth("c"), Some(1));
    }

    #[test]
    fn search_reads_labels_and_keywords() {
        let index = build_index(&tree(), None);
        assert_eq!(values(&search_deep(&index, "SECOND", None, None)), ["b"]);
        assert_eq!(values(&search_deep(&index, "e", Some("a"), None)), ["a1", "a2x"]);
    }

    #[test]
    fn cascade_promotes_full_branches() {
        let index = build_index(&tree(), None);
        let any = |_: &CascaderNode| true;
        let next = apply_cascade(&index, &[], "a2", true, &any);
        assert_eq!(next, ["a2", "a2x"]);
        let next = apply_cascade(&index, &next, "a1", true, &any);
        assert_eq!(next, ["a2", "a2x", "a1", "a"]);
        assert_eq!(checked_values(&index, &next, CascaderCheckedStrategy::Parent), ["a"]);
        assert_eq!(checked_values(&index, &next, CascaderCheckedStrategy::Child), ["a2x", "a1"]);
    }

    #[test]
    fn middle_collapse_keeps_root_and_tail() {
        let index = build_index(&tree(), None);
        let chain = path(&index, "a2x");
        let segments = collapse_path(&chain, 2, CascaderCollapse::Middle);
        assert!(
            matches!(&segments[..], [Segment::Node(_), Segment::Ellipsis(hidden), Segment::Node(_)] if hidden.len() == 1)
        );
    }
}
