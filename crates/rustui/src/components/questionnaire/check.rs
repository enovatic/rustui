//! Avertissements de mise au point : écarts entre les questions annoncées et celles affichées.

use super::engine::{Item, QuestionnaireEntry, Root};
use leptos::prelude::*;
use std::collections::HashSet;

/// Signale chaque écart une fois dans la console, seulement en développement.
pub(super) fn warn_of_gaps(root: Root) {
    let Some(entries) = root.entries.filter(|_| cfg!(debug_assertions)) else { return };
    let seen = StoredValue::new(HashSet::<String>::new());
    Effect::new(move |_| {
        // Les questions s'inscrivent une à une : on juge l'ensemble une fois l'arbre en place.
        if root.form.get().is_none() || root.items.with(Vec::is_empty) {
            return;
        }
        let entries = entries.get();
        let mut found = definition(&entries, root.default.get_value().as_deref());
        found.extend(rendering(&entries, &root.items.get(), root.shortcuts.is_some()));
        for message in found {
            if seen.try_update_value(|seen| seen.insert(message.clone())) == Some(true) {
                leptos::logging::warn!("[Questionnaire] {message}");
            }
        }
    });
}

fn definition(entries: &[QuestionnaireEntry], default: Option<&str>) -> Vec<String> {
    let mut found = Vec::new();
    let mut names = HashSet::new();
    for entry in entries {
        let name = &entry.name;
        if !names.insert(name) {
            found.push(format!("Item name \"{name}\" is defined more than once."));
        }
        let mut values = HashSet::new();
        for value in entry.choices.iter().map(|choice| &choice.value) {
            if !values.insert(value) {
                found.push(format!("Choice value \"{value}\" is defined more than once in item \"{name}\"."));
            }
        }
    }
    if let Some(name) = default
        && !entries.iter().any(|entry| entry.name == name && !entry.disabled)
    {
        found.push(format!(
            "default_item \"{name}\" does not identify an enabled item. The first enabled item will be used instead."
        ));
    }
    found
}

fn rendering(entries: &[QuestionnaireEntry], items: &[Item], shortcuts: bool) -> Vec<String> {
    let mut found = Vec::new();
    for entry in entries {
        let name = &entry.name;
        let Some(item) = items.iter().find(|item| item.name.with_value(|own| own == name)) else {
            if !entry.disabled {
                found.push(format!("Item \"{name}\" is defined but has no rendered QuestionnaireItem."));
            }
            continue;
        };
        if item.disabled.get() != entry.disabled {
            found.push(format!("Item \"{name}\" has different disabled values in items and QuestionnaireItem."));
        }
        if item.required.get() != entry.required {
            found.push(format!("Item \"{name}\" has different required values in items and QuestionnaireItem."));
        }
        let rendered = item.controls.get();
        let choices: Vec<(String, bool)> = rendered
            .iter()
            .filter_map(|control| Some((control.value?.get_value(), control.own_disabled.get())))
            .collect();
        for choice in &entry.choices {
            let value = &choice.value;
            match choices.iter().find(|(own, _)| own == value) {
                None => found.push(format!(
                    "Choice \"{value}\" is defined for item \"{name}\" but has no rendered QuestionnaireChoice."
                )),
                Some((_, disabled)) if *disabled != choice.disabled => found.push(format!(
                    "Choice \"{value}\" in item \"{name}\" has different disabled values in items and QuestionnaireChoice."
                )),
                _ => {}
            }
        }
        if !shortcuts {
            continue;
        }
        for (value, _) in &choices {
            if !entry.choices.iter().any(|choice| choice.value == *value) {
                found.push(format!(
                    "Rendered choice \"{value}\" in item \"{name}\" is missing from items and will not receive a shortcut."
                ));
            }
        }
    }
    for item in items.iter().filter(|item| !item.disabled.get()) {
        let name = item.name.get_value();
        if !entries.iter().any(|entry| entry.name == name) {
            found.push(format!(
                "Rendered item \"{name}\" is missing from items and is excluded from the questionnaire collection."
            ));
        }
    }
    found
}
