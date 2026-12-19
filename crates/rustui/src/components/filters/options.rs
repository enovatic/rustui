//! Options d'un champ : recherche, pages à distance et libellés retrouvés.
//! D'après `useFilterOptions` et `useFilterValueResolution` de ReUI (MIT).

use super::context::{FiltersHandle, Resolution};
use super::index::{join_path, search_filter_options};
use super::types::*;
use crate::overlay::dom::Timer;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Attente après la dernière frappe avant d'interroger `load_options`.
const DEBOUNCE: f64 = 250.0;

#[derive(Clone, Default)]
struct Loaded {
    items: Vec<FilterOption>,
    loading: bool,
    error: bool,
    has_more: bool,
    cursor: Option<String>,
}

/// Options que reçoit un éditeur.
#[derive(Clone, Copy)]
pub struct FilterOptions {
    field: StoredValue<Arc<FilterField>>,
    key: StoredValue<String>,
    resolution: Resolution,
    query: RwSignal<String>,
    loaded: RwSignal<Loaded>,
    /// Demande en cours ; une plus récente la remplace.
    request: StoredValue<(usize, Arc<AtomicBool>)>,
}

/// Clé des libellés d'un champ : son chemin, qui survit à un nouveau schéma.
pub(super) fn field_key(filters: FiltersHandle, field: &Arc<FilterField>) -> String {
    let index = filters.index_untracked();
    let entry = index.all.iter().find(|entry| Arc::ptr_eq(&entry.field, field));
    entry.map_or_else(|| format!("#{}", field.id), |entry| join_path(&entry.path))
}

/// Option d'une valeur : celles du schéma d'abord, puis celles déjà chargées.
pub(super) fn resolve_option(
    resolution: Resolution,
    field: &FilterField,
    key: &str,
    value: &str,
) -> Option<FilterOption> {
    let declared = field.options.as_ref().and_then(|options| options.iter().find(|option| option.value == value));
    declared.cloned().or_else(|| resolution.get(key, value))
}

/// Options d'un champ, chargées tant que `enabled` est vrai. L'éditeur d'une règle les reçoit déjà ; à appeler
/// soi-même pour une liste posée ailleurs dans [`super::Filters`].
pub fn use_filter_options(field: Arc<FilterField>, enabled: Signal<bool>) -> FilterOptions {
    let filters = super::use_filters();
    let remote = field.load_options.is_some();
    let options = FilterOptions {
        key: StoredValue::new(field_key(filters, &field)),
        field: StoredValue::new(field),
        resolution: filters.resolution,
        query: RwSignal::new(String::new()),
        loaded: RwSignal::new(Loaded::default()),
        request: StoredValue::new((0, Arc::default())),
    };
    if remote {
        let delay = Timer::new();
        Effect::new(move |_| {
            let query = options.query.get();
            delay.clear();
            if enabled.get() {
                delay.start(DEBOUNCE, move || options.run(query, None, false));
            }
        });
        on_cleanup(move || {
            options.request.try_with_value(|(_, aborted)| aborted.store(true, Ordering::Relaxed));
        });
    }
    options
}

impl FilterOptions {
    /// Demande une page, ajoutée aux précédentes ou à leur place.
    fn run(self, query: String, cursor: Option<String>, append: bool) {
        let Some(load) = self.field.with_value(|field| field.load_options.clone()) else { return };
        let aborted = Arc::new(AtomicBool::new(false));
        let id = self.request.try_update_value(|request| {
            request.1.store(true, Ordering::Relaxed);
            *request = (request.0 + 1, aborted.clone());
            request.0
        });
        self.loaded.update(|loaded| {
            loaded.loading = true;
            loaded.error = false;
            if !append {
                loaded.items.clear();
            }
        });
        let answer = load(query, FilterLoadContext { cursor, aborted });
        spawn_local(async move {
            let answer = answer.await;
            // Une demande remplacée n'écrit rien.
            if self.request.try_with_value(|request| request.0) != id {
                return;
            }
            if let Ok(page) = &answer {
                let Some(key) = self.key.try_get_value() else { return };
                self.resolution.set(&key, &page.items);
            }
            self.loaded.update(|loaded| {
                loaded.loading = false;
                match answer {
                    Ok(page) => {
                        loaded.has_more = page.has_more.unwrap_or(page.next_cursor.is_some());
                        loaded.cursor = page.next_cursor;
                        loaded.items.extend(page.items);
                    }
                    Err(_) => {
                        loaded.error = true;
                        loaded.has_more = false;
                    }
                }
            });
        });
    }

    /// Options à montrer, déjà filtrées par la recherche.
    pub fn items(self) -> Vec<FilterOption> {
        let field = self.field.get_value();
        if field.load_options.is_some() {
            return self.loaded.with(|loaded| loaded.items.clone());
        }
        field.options.as_ref().map_or_else(Vec::new, |options| search_filter_options(options, &self.query.get()))
    }

    pub fn is_loading(self) -> bool {
        self.loaded.with(|loaded| loaded.loading)
    }

    pub fn has_failed(self) -> bool {
        self.loaded.with(|loaded| loaded.error)
    }

    pub fn has_more(self) -> bool {
        self.loaded.with(|loaded| loaded.has_more)
    }

    pub fn query(self) -> String {
        self.query.get()
    }

    pub fn set_query(self, query: String) {
        if self.query.with_untracked(|current| *current != query) {
            self.query.set(query);
        }
    }

    /// Demande la page suivante.
    pub fn load_more(self) {
        let next =
            self.loaded.with_untracked(|loaded| (loaded.has_more && !loaded.loading).then(|| loaded.cursor.clone()));
        if let Some(cursor) = next {
            self.run(self.query.get_untracked(), cursor, true);
        }
    }

    /// Reprend après un échec.
    pub fn retry(self) {
        self.run(self.query.get_untracked(), None, false);
    }

    /// Option d'une valeur, si elle a déjà été rencontrée.
    pub fn resolve(self, value: &str) -> Option<FilterOption> {
        self.resolution.track();
        self.key.with_value(|key| self.field.with_value(|field| resolve_option(self.resolution, field, key, value)))
    }
}

/// Retrouve, par `resolve_values`, les options de valeurs que la recherche n'a jamais rendues.
pub(super) fn resolve_missing(
    filters: FiltersHandle,
    field: Signal<Option<Arc<FilterField>>>,
    values: Signal<Vec<String>>,
) {
    let resolution = filters.resolution;
    Effect::new(move |_| {
        let values = values.get();
        let Some(field) = field.get() else { return };
        let Some(resolve) = field.resolve_values.clone().filter(|_| !values.is_empty()) else { return };
        let declared = |value: &String| {
            field.options.as_ref().is_some_and(|options| options.iter().any(|option| option.value == *value))
        };
        let key = field_key(filters, &field);
        let wanted = resolution.claim(&key, values.into_iter().filter(|value| !declared(value)).collect());
        if wanted.is_empty() {
            return;
        }
        let answer = resolve(wanted.clone());
        spawn_local(async move {
            match answer.await {
                Ok(options) => resolution.set(&key, &options),
                Err(_) => resolution.release(&key, &wanted),
            }
        });
    });
}
