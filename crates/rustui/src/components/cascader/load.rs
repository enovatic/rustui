//! Niveaux chargés à la demande par `get_children`.
//! D'après `useCascaderLoader` de ReUI (MIT).

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::tree::{Node, ROOT_KEY};
use super::{CascaderNode, Idx};
use crate::overlay::dom::Timer;

/// Pourquoi un niveau est chargé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CascaderLoadReason {
    /// Le niveau s'affiche, ou une branche s'ouvre.
    Level,
    /// La page suivante d'un niveau.
    More,
    Prefetch,
    /// Nouvel essai après un échec.
    Retry,
    /// Le chemin d'une valeur choisie mais pas encore chargée, par `resolve_value`.
    Resolve,
    /// Une recherche par `on_search`.
    Search,
}

impl CascaderLoadReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::More => "more",
            Self::Prefetch => "prefetch",
            Self::Retry => "retry",
            Self::Resolve => "resolve",
            Self::Search => "search",
        }
    }
}

/// Ce que reçoit `get_children` avec l'élément dont il charge les enfants.
#[derive(Clone, Debug)]
pub struct CascaderLoadContext {
    /// Curseur rendu par la page précédente.
    pub cursor: Option<String>,
    pub reason: CascaderLoadReason,
    aborted: Arc<AtomicBool>,
}

impl CascaderLoadContext {
    /// La demande est remplacée par une autre, ou la liste s'est fermée : sa réponse sera ignorée.
    pub fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::Relaxed)
    }
}

/// Réponse de `get_children`. Une simple liste d'éléments s'y convertit.
#[derive(Clone, Default)]
pub struct CascaderLoadResult {
    pub items: Vec<CascaderNode>,
    /// Curseur de la page suivante.
    pub next_cursor: Option<String>,
    /// Par défaut, la présence d'un `next_cursor`.
    pub has_more: Option<bool>,
}

impl CascaderLoadResult {
    pub fn new(items: Vec<CascaderNode>) -> Self {
        Self { items, ..Self::default() }
    }

    pub fn next_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.next_cursor = Some(cursor.into());
        self
    }

    pub fn has_more(mut self, has_more: bool) -> Self {
        self.has_more = Some(has_more);
        self
    }
}

impl From<Vec<CascaderNode>> for CascaderLoadResult {
    fn from(items: Vec<CascaderNode>) -> Self {
        Self::new(items)
    }
}

/// Réponse attendue de `get_children` ; l'erreur est le message à rapporter.
pub type CascaderLoadFuture = Pin<Box<dyn Future<Output = Result<CascaderLoadResult, String>>>>;

/// Charge les enfants d'un élément, ou le premier niveau pour `None`.
pub type CascaderGetChildren =
    Arc<dyn Fn(Option<CascaderNode>, CascaderLoadContext) -> CascaderLoadFuture + Send + Sync>;

/// Ce que reçoit `on_search` avec le texte cherché.
#[derive(Clone, Debug)]
pub struct CascaderSearchContext {
    /// Niveau dans lequel on cherche ; vide quand la recherche couvre tout l'arbre.
    pub path: Vec<String>,
    aborted: Arc<AtomicBool>,
}

impl CascaderSearchContext {
    /// Un autre texte a été tapé, ou la liste s'est fermée : la réponse sera ignorée.
    pub fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::Relaxed)
    }
}

/// Cherche un texte à distance. Les éléments trouvés peuvent venir de n'importe quel niveau.
pub type CascaderOnSearch = Arc<dyn Fn(String, CascaderSearchContext) -> CascaderLoadFuture + Send + Sync>;

/// Chemin attendu de `resolve_value`, de la racine à l'élément compris.
pub type CascaderResolveFuture = Pin<Box<dyn Future<Output = Result<Vec<CascaderNode>, String>>>>;

/// Retrouve le chemin d'une valeur choisie qui n'est pas encore chargée.
pub type CascaderResolveValue = Arc<dyn Fn(String, CascaderLoadContext) -> CascaderResolveFuture + Send + Sync>;

/// État du chargement des enfants d'un élément. Un niveau jamais demandé n'en a pas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CascaderLoadState {
    pub loading: bool,
    pub error: bool,
    pub has_more: bool,
    /// Curseur rendu à `get_children` pour la page suivante.
    pub cursor: Option<String>,
}

/// Échec d'un chargement, rapporté à `on_load_error`.
#[derive(Clone, Debug)]
pub struct CascaderLoadError {
    pub message: String,
    /// Élément dont les enfants n'ont pas pu être chargés ; `None` pour le premier niveau.
    pub parent: Option<String>,
    pub reason: CascaderLoadReason,
}

/// Pages reçues, dans l'ordre de leur première arrivée, et état de chaque niveau.
#[derive(Clone, Default)]
pub(crate) struct Store {
    pub pages: Vec<(String, Vec<CascaderNode>)>,
    pub states: HashMap<String, CascaderLoadState>,
    /// Éléments trouvés par une recherche ou résolus, qui n'appartiennent à aucun niveau.
    pub detached: Vec<(String, CascaderNode)>,
    /// Parent de chaque élément d'un chemin résolu.
    pub links: Vec<(String, String)>,
}

fn put<T>(entries: &mut Vec<(String, T)>, key: &str, value: T) {
    match entries.iter_mut().find(|(other, _)| other == key) {
        Some(entry) => entry.1 = value,
        None => entries.push((key.to_string(), value)),
    }
}

impl Store {
    pub fn page_len(&self, key: &str) -> usize {
        self.pages.iter().find(|(page, _)| page == key).map_or(0, |(_, items)| items.len())
    }

    fn set_state(&mut self, key: &str, update: impl FnOnce(&mut CascaderLoadState)) {
        update(self.states.entry(key.to_string()).or_default());
    }

    fn add_page(&mut self, key: &str, items: Vec<CascaderNode>, append: bool, has_more: bool, cursor: Option<String>) {
        let at = self.pages.iter().position(|(page, _)| page == key);
        let mut merged = match at {
            Some(at) if append => std::mem::take(&mut self.pages[at].1),
            _ => Vec::new(),
        };
        for item in items {
            if !merged.iter().any(|seen| seen.value == item.value) {
                merged.push(item);
            }
        }
        match at {
            Some(at) => self.pages[at].1 = merged,
            None => self.pages.push((key.to_string(), merged)),
        }
        self.states.insert(key.to_string(), CascaderLoadState { loading: false, error: false, has_more, cursor });
    }
}

#[derive(Clone)]
struct Search {
    query: String,
    results: Vec<Node>,
    loading: bool,
    error: bool,
}

/// Repos du pointeur ou du clavier sur une branche avant de charger ses enfants à l'avance.
const PREFETCH_DELAY: f64 = 150.0;

pub(crate) struct Sources {
    pub get_children: Option<CascaderGetChildren>,
    pub on_search: Option<CascaderOnSearch>,
    pub resolve_value: Option<CascaderResolveValue>,
    pub on_error: Option<Callback<CascaderLoadError>>,
}

struct Flight {
    signature: String,
    aborted: Arc<AtomicBool>,
}

#[derive(Clone, Copy)]
pub(crate) struct Loader {
    get_children: StoredValue<Option<CascaderGetChildren>>,
    on_search: StoredValue<Option<CascaderOnSearch>>,
    resolve_value: StoredValue<Option<CascaderResolveValue>>,
    on_error: Option<Callback<CascaderLoadError>>,
    base: Memo<Idx>,
    pub store: RwSignal<Store>,
    flights: StoredValue<HashMap<String, Flight>>,
    requests: StoredValue<HashMap<String, u32>>,
    more_latch: StoredValue<HashMap<String, String>>,
    known: StoredValue<HashMap<String, CascaderNode>>,
    search: RwSignal<Option<Search>>,
    searching: StoredValue<Option<Arc<AtomicBool>>>,
    /// Valeurs déjà demandées à `resolve_value`, et leur demande en cours.
    resolves: StoredValue<HashMap<String, Arc<AtomicBool>>>,
    failed: StoredValue<HashSet<String>>,
    prefetch: Timer,
    /// Change quand tout est oublié.
    pub epoch: RwSignal<u32>,
}

fn abort_all<'a>(flags: impl IntoIterator<Item = &'a Arc<AtomicBool>>) {
    for flag in flags {
        flag.store(true, Ordering::Relaxed);
    }
}

impl Loader {
    pub fn new(sources: Sources, base: Memo<Idx>) -> Self {
        let loader = Self {
            get_children: StoredValue::new(sources.get_children),
            on_search: StoredValue::new(sources.on_search),
            resolve_value: StoredValue::new(sources.resolve_value),
            on_error: sources.on_error,
            base,
            store: RwSignal::new(Store::default()),
            flights: StoredValue::new(HashMap::new()),
            requests: StoredValue::new(HashMap::new()),
            more_latch: StoredValue::new(HashMap::new()),
            known: StoredValue::new(HashMap::new()),
            search: RwSignal::new(None),
            searching: StoredValue::new(None),
            resolves: StoredValue::new(HashMap::new()),
            failed: StoredValue::new(HashSet::new()),
            prefetch: Timer::new(),
            epoch: RwSignal::new(0),
        };
        on_cleanup(move || loader.abort_everything());
        loader
    }

    fn abort_everything(self) {
        self.flights.try_update_value(|flights| {
            abort_all(flights.values().map(|flight| &flight.aborted));
            flights.clear();
        });
        self.resolves.try_update_value(|resolves| {
            abort_all(resolves.values());
            resolves.clear();
        });
        self.abort_search();
        self.prefetch.clear();
    }

    /// La source des données a changé : pages, états et chemins résolus sont oubliés.
    pub fn reset(self) {
        self.abort_everything();
        self.more_latch.update_value(HashMap::clear);
        self.failed.update_value(HashSet::clear);
        self.known.update_value(HashMap::clear);
        self.search.set(None);
        self.store.set(Store::default());
        self.epoch.update(|epoch| *epoch += 1);
    }

    /// Oublie un niveau ; il est redemandé aussitôt s'il est affiché.
    pub fn invalidate_level(self, key: &str) {
        self.abort(key);
        self.more_latch.update_value(|latch| {
            latch.remove(key);
        });
        self.store.update(|store| {
            store.states.remove(key);
            store.pages.retain(|(page, _)| page != key);
        });
    }

    /// Charge bientôt les enfants d'une branche en surbrillance.
    pub fn prefetch_node(self, node: &CascaderNode) {
        let asked = self.store.with_untracked(|store| store.states.contains_key(&node.value));
        if !self.active() || node.is_more() || !node.has_children || asked {
            return;
        }
        let value = node.value.clone();
        self.prefetch.start(PREFETCH_DELAY, move || self.ensure_level(&value, CascaderLoadReason::Prefetch));
    }

    pub fn has_search(self) -> bool {
        self.on_search.with_value(Option::is_some)
    }

    /// Résultats de la recherche à distance ; vides tant que la réponse à ce texte n'est pas demandée.
    pub fn search_results(self, query: &str) -> Option<Vec<Node>> {
        let query = query.trim();
        if !self.has_search() || query.is_empty() {
            return None;
        }
        Some(self.search.with(|search| {
            search
                .as_ref()
                .filter(|search| search.query == query)
                .map(|search| search.results.clone())
                .unwrap_or_default()
        }))
    }

    pub fn search_state(self, query: &str) -> Option<CascaderLoadState> {
        let query = query.trim();
        if !self.has_search() || query.is_empty() {
            return None;
        }
        let (loading, error) =
            self.search.with(|search| match search.as_ref().filter(|search| search.query == query) {
                Some(search) => (search.loading, search.error),
                None => (true, false),
            });
        Some(CascaderLoadState { loading, error, ..CascaderLoadState::default() })
    }

    pub fn abort_search(self) {
        if let Some(aborted) = self.searching.try_update_value(Option::take).flatten() {
            aborted.store(true, Ordering::Relaxed);
        }
    }

    pub fn clear_search(self) {
        self.abort_search();
        if self.search.with_untracked(Option::is_some) {
            self.search.set(None);
        }
    }

    pub fn run_search(self, text: String, path: Vec<String>) {
        let Some(on_search) = self.on_search.get_value() else { return };
        self.abort_search();
        let aborted = Arc::new(AtomicBool::new(false));
        self.searching.set_value(Some(aborted.clone()));
        let previous = self.search.with_untracked(|search| search.as_ref().map(|search| search.results.clone()));
        let search = Search { query: text.clone(), results: previous.unwrap_or_default(), loading: true, error: false };
        self.search.set(Some(search));
        let context = CascaderSearchContext { path, aborted: aborted.clone() };
        spawn_local(async move {
            let result = on_search(text, context).await;
            if aborted.load(Ordering::Relaxed) {
                return;
            }
            self.searching.try_set_value(None);
            match result {
                Ok(result) => {
                    self.remember(&result.items);
                    let results = result.items.iter().cloned().map(Arc::new).collect();
                    self.store.try_update(|store| {
                        for item in result.items {
                            let value = item.value.clone();
                            put(&mut store.detached, &value, item);
                        }
                    });
                    self.search.try_update(|search| {
                        if let Some(search) = search {
                            search.results = results;
                            search.loading = false;
                        }
                    });
                }
                Err(message) => {
                    self.search.try_update(|search| {
                        if let Some(search) = search {
                            search.loading = false;
                            search.error = true;
                        }
                    });
                    self.report(message, None, CascaderLoadReason::Search);
                }
            }
        });
    }

    /// Demande le chemin des valeurs choisies que rien n'a encore chargées, une seule fois chacune.
    pub fn resolve_missing(self, values: &[String]) {
        let Some(resolve_value) = self.resolve_value.get_value() else { return };
        for value in values {
            let known = self.base.with_untracked(|base| base.0.by_value.contains_key(value))
                || self.known.with_value(|known| known.contains_key(value));
            if value.is_empty() || known || self.resolves.with_value(|resolves| resolves.contains_key(value)) {
                continue;
            }
            let aborted = Arc::new(AtomicBool::new(false));
            self.resolves.update_value(|resolves| {
                resolves.insert(value.clone(), aborted.clone());
            });
            let reason = CascaderLoadReason::Resolve;
            let context = CascaderLoadContext { cursor: None, reason, aborted: aborted.clone() };
            let (value, answer) = (value.clone(), resolve_value(value.clone(), context));
            spawn_local(async move {
                let result = answer.await;
                if aborted.load(Ordering::Relaxed) {
                    return;
                }
                match result {
                    Ok(chain) if chain.is_empty() => {}
                    Ok(chain) => {
                        self.remember(&chain);
                        self.store.try_update(|store| {
                            let mut parent = ROOT_KEY.to_string();
                            for node in chain {
                                let value = node.value.clone();
                                put(&mut store.detached, &value, node);
                                put(&mut store.links, &value, std::mem::replace(&mut parent, value.clone()));
                            }
                        });
                    }
                    Err(message) => {
                        self.failed.try_update_value(|failed| failed.insert(value));
                        self.report(message, None, reason);
                    }
                }
            });
        }
    }

    /// L'ouverture de la liste redemande les chemins qui avaient échoué.
    pub fn forgive(self) {
        let failed = self.failed.try_update_value(std::mem::take).unwrap_or_default();
        self.resolves.update_value(|resolves| resolves.retain(|value, _| !failed.contains(value)));
    }

    fn report(self, message: String, parent: Option<String>, reason: CascaderLoadReason) {
        if let Some(on_error) = self.on_error {
            on_error.run(CascaderLoadError { message, parent, reason });
        }
    }

    /// Le niveau vient de l'arbre donné au sélecteur.
    pub fn base_has(self, value: &str) -> bool {
        self.base.with_untracked(|base| base.0.children_of.contains_key(value))
    }

    pub fn active(self) -> bool {
        self.get_children.with_value(Option::is_some)
    }

    pub fn state(self, key: &str) -> Option<CascaderLoadState> {
        self.store.with(|store| store.states.get(key).cloned())
    }

    fn remember(self, nodes: &[CascaderNode]) {
        fn walk(known: &mut HashMap<String, CascaderNode>, nodes: &[CascaderNode]) {
            for node in nodes {
                known.insert(node.value.clone(), node.clone());
                walk(known, &node.children);
            }
        }
        self.known.update_value(|known| walk(known, nodes));
    }

    fn abort(self, key: &str) {
        if let Some(flight) = self.flights.try_update_value(|flights| flights.remove(key)).flatten() {
            flight.aborted.store(true, Ordering::Relaxed);
        }
    }

    fn run(self, key: &str, reason: CascaderLoadReason, cursor: Option<String>, append: bool) {
        let Some(get_children) = self.get_children.get_value() else { return };
        let signature = format!("{}:{}", if append { "1" } else { "0" }, cursor.as_deref().unwrap_or(""));
        if self.flights.with_value(|flights| flights.get(key).is_some_and(|flight| flight.signature == signature)) {
            return;
        }
        self.abort(key);
        let aborted = Arc::new(AtomicBool::new(false));
        self.flights.update_value(|flights| {
            flights.insert(key.to_string(), Flight { signature: signature.clone(), aborted: aborted.clone() });
        });
        let id = self
            .requests
            .try_update_value(|requests| {
                let id = requests.get(key).copied().unwrap_or(0) + 1;
                requests.insert(key.to_string(), id);
                id
            })
            .unwrap_or(0);
        let node = (key != ROOT_KEY).then(|| {
            self.base
                .with_untracked(|base| base.0.by_value.get(key).map(|node| (**node).clone()))
                .or_else(|| self.known.with_value(|known| known.get(key).cloned()))
                .unwrap_or_else(|| CascaderNode::new(key, key))
        });
        self.store.update(|store| {
            store.set_state(key, |state| {
                state.loading = true;
                state.error = false;
            })
        });
        let context = CascaderLoadContext { cursor: cursor.clone(), reason, aborted: aborted.clone() };
        let key = key.to_string();
        spawn_local(async move {
            let result = get_children(node, context).await;
            self.flights.try_update_value(|flights| {
                if flights.get(&key).is_some_and(|flight| Arc::ptr_eq(&flight.aborted, &aborted)) {
                    flights.remove(&key);
                }
            });
            let current = self.requests.try_with_value(|requests| requests.get(&key).copied()).flatten();
            if aborted.load(Ordering::Relaxed) || current != Some(id) {
                return;
            }
            match result {
                Ok(result) => {
                    let has_more = result.has_more.unwrap_or(result.next_cursor.is_some());
                    if !append {
                        self.more_latch.try_update_value(|latch| latch.remove(&key));
                    }
                    self.remember(&result.items);
                    self.store.try_update(|store| {
                        store.add_page(&key, result.items, append, has_more, result.next_cursor);
                    });
                }
                Err(message) => {
                    self.store.try_update(|store| {
                        store.set_state(&key, |state| {
                            state.loading = false;
                            state.error = true;
                        })
                    });
                    self.report(message, (key != ROOT_KEY).then_some(key), reason);
                }
            }
        });
    }

    /// Charge un niveau jamais demandé, sauf s'il vient déjà de l'arbre donné.
    pub fn ensure_level(self, key: &str, reason: CascaderLoadReason) {
        if !self.active()
            || self.store.with_untracked(|store| store.states.contains_key(key))
            || self.base.with_untracked(|base| base.0.children_of.contains_key(key))
        {
            return;
        }
        self.run(key, reason, None, false);
    }

    pub fn load_more(self, key: &str) {
        let Some(state) = self.store.with_untracked(|store| store.states.get(key).cloned()) else { return };
        if !self.active() || state.loading || !state.has_more {
            return;
        }
        let loaded = self.store.with_untracked(|store| store.page_len(key));
        let signature = format!("{loaded}:{}", state.cursor.as_deref().unwrap_or(""));
        if self.more_latch.with_value(|latch| latch.get(key) == Some(&signature)) {
            return;
        }
        self.more_latch.update_value(|latch| {
            latch.insert(key.to_string(), signature);
        });
        self.run(key, CascaderLoadReason::More, state.cursor, true);
    }

    pub fn retry_level(self, key: &str) {
        let Some(state) = self.store.with_untracked(|store| store.states.get(key).cloned()) else { return };
        if !self.active() || !state.error {
            return;
        }
        let loaded = self.store.with_untracked(|store| store.page_len(key)) > 0;
        self.more_latch.update_value(|latch| {
            latch.remove(key);
        });
        self.run(key, CascaderLoadReason::Retry, if loaded { state.cursor } else { None }, loaded);
    }

    /// La liste se ferme : les demandes en cours sont abandonnées, un niveau sans page redevient jamais demandé.
    pub fn cancel_panel(self) {
        self.prefetch.clear();
        let keys: Vec<String> = self
            .flights
            .try_update_value(|flights| {
                for flight in flights.values() {
                    flight.aborted.store(true, Ordering::Relaxed);
                }
                flights.drain().map(|(key, _)| key).collect()
            })
            .unwrap_or_default();
        if keys.is_empty() {
            return;
        }
        self.store.update(|store| {
            for key in keys {
                if !store.states.get(&key).is_some_and(|state| state.loading) {
                    continue;
                }
                if store.page_len(&key) > 0 {
                    store.set_state(&key, |state| state.loading = false);
                } else {
                    store.states.remove(&key);
                }
            }
        });
    }

    pub fn in_flight(self) -> bool {
        self.flights.with_value(|flights| !flights.is_empty())
    }
}
