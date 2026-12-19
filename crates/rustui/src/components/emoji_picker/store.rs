//! Emojis récents et teinte, gardés dans le navigateur et partagés par tous les sélecteurs, d'un onglet à l'autre.

use crate::overlay::dom::listen;
use leptos::prelude::*;
use leptos::web_sys::{Storage, StorageEvent};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// Un emoji utilisé récemment. `count` sert au classement par fréquence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmojiPickerRecentEntry {
    pub id: String,
    pub count: u32,
}

type Stored = ArcRwSignal<Option<String>>;

thread_local! {
    static STORED: RefCell<HashMap<String, Stored>> = RefCell::default();
    static WATCHING: Cell<bool> = const { Cell::new(false) };
}

fn storage() -> Option<Storage> {
    window().local_storage().ok().flatten()
}

fn read(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

/// Suit les écritures des autres onglets. `key` est absente quand tout a été effacé.
fn watch_other_tabs() {
    if WATCHING.replace(true) {
        return;
    }
    std::mem::forget(listen(&window(), "storage", false, |ev: StorageEvent| {
        let changed = ev.key();
        let all: Vec<_> = STORED.with_borrow(|stored| stored.clone().into_iter().collect());
        for (key, value) in all.into_iter().filter(|(key, _)| changed.as_ref().is_none_or(|changed| changed == key)) {
            value.set(read(&key));
        }
    }));
}

/// Texte enregistré sous `key`. Si le navigateur refuse d'enregistrer, il reste en mémoire le temps de la page.
pub(super) fn stored(key: &str) -> Stored {
    watch_other_tabs();
    STORED
        .with_borrow_mut(|stored| stored.entry(key.to_string()).or_insert_with(|| ArcRwSignal::new(read(key))).clone())
}

pub(super) fn write(key: &str, value: String) {
    let signal = stored(key);
    if let Some(storage) = storage() {
        let _ = storage.set_item(key, &value);
    }
    signal.set(Some(value));
}

pub(super) fn parse_recent(raw: &str) -> Option<Vec<EmojiPickerRecentEntry>> {
    let Ok(Value::Array(list)) = serde_json::from_str(raw) else { return None };
    let entry = |entry: &Value| {
        let count = entry["count"].as_u64().and_then(|count| u32::try_from(count).ok()).unwrap_or(1);
        Some(EmojiPickerRecentEntry { id: entry["id"].as_str()?.to_string(), count: count.max(1) })
    };
    Some(list.iter().filter_map(entry).collect())
}

pub(super) fn write_recent(entries: &[EmojiPickerRecentEntry]) -> String {
    let entries: Vec<_> = entries
        .iter()
        .map(|entry| format!(r#"{{"id":{},"count":{}}}"#, Value::from(&*entry.id), entry.count))
        .collect();
    format!("[{}]", entries.join(","))
}

pub(super) fn parse_tone(raw: &str) -> Option<u8> {
    raw.trim().parse().ok().filter(|tone| *tone <= 5)
}
