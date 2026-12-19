//! Niveaux chargés à la demande par `get_children`.
//! D'après `useCascaderLoader` de ReUI (MIT).

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use leptos::prelude::*;
use leptos::task::spawn_local;

use super::tree::ROOT_KEY;
use super::{CascaderNode, Idx};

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
    Resolve,
}

impl CascaderLoadReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::More => "more",
            Self::Prefetch => "prefetch",
            Self::Retry => "retry",
            Self::Resolve => "resolve",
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

struct Flight {
    signature: String,
    aborted: Arc<AtomicBool>,
}

#[derive(Clone, Copy)]
pub(crate) struct Loader {
    get_children: StoredValue<Option<CascaderGetChildren>>,
    on_error: Option<Callback<CascaderLoadError>>,
    base: Memo<Idx>,
    pub store: RwSignal<Store>,
    flights: StoredValue<HashMap<String, Flight>>,
    requests: StoredValue<HashMap<String, u32>>,
    more_latch: StoredValue<HashMap<String, String>>,
    known: StoredValue<HashMap<String, CascaderNode>>,
}

impl Loader {
    pub fn new(
        get_children: Option<CascaderGetChildren>,
        on_error: Option<Callback<CascaderLoadError>>,
        base: Memo<Idx>,
    ) -> Self {
        let loader = Self {
            get_children: StoredValue::new(get_children),
            on_error,
            base,
            store: RwSignal::new(Store::default()),
            flights: StoredValue::new(HashMap::new()),
            requests: StoredValue::new(HashMap::new()),
            more_latch: StoredValue::new(HashMap::new()),
            known: StoredValue::new(HashMap::new()),
        };
        on_cleanup(move || {
            loader.flights.try_update_value(|flights| {
                for flight in flights.values() {
                    flight.aborted.store(true, Ordering::Relaxed);
                }
                flights.clear();
            });
        });
        loader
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
                    if let Some(on_error) = self.on_error {
                        let parent = (key != ROOT_KEY).then(|| key.clone());
                        on_error.run(CascaderLoadError { message, parent, reason });
                    }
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
