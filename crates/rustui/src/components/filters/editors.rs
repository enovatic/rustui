//! Éditeurs de valeur fournis. D'après `filters-editors.tsx` de ReUI (MIT).

use super::index::apply_filter_exclusive;
use super::labels::FilterLabels;
use super::menu::FilterMenu;
use super::options::FilterOptions;
use super::types::*;
use super::use_filters;
use crate::behavior::ElementSlot;
use crate::cn;
use crate::components::{Button, ButtonGroup, ButtonSize, ButtonVariant, Input};
use crate::icons::{Icon, lucide};
use leptos::prelude::*;
use leptos::web_sys::KeyboardEvent;
use std::collections::HashMap;
use std::sync::Arc;

/// Où l'éditeur est affiché.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterEditorHost {
    /// Une étape de création : valider fait avancer.
    Create,
    /// La valeur d'une règle déjà posée.
    #[default]
    Amend,
}

/// Ce que reçoit un éditeur. Il modifie un brouillon ; la règle ne change qu'à la validation.
#[derive(Clone)]
pub struct FilterEditorProps {
    pub field: Arc<FilterField>,
    pub operator: FilterOperator,
    /// Le brouillon.
    pub value: Signal<FilterValue>,
    pub host: FilterEditorHost,
    /// Options du champ : recherche, pages à distance, libellés.
    pub options: FilterOptions,
    pub labels: FilterLabels,
    pub(super) on_value_change: Callback<FilterValue>,
    /// Reçoit la valeur à retenir, ou rien pour le brouillon, et la fermeture demandée.
    pub(super) on_commit: Callback<(Option<FilterValue>, bool)>,
    pub(super) on_cancel: Callback<()>,
}

impl FilterEditorProps {
    /// Change le brouillon.
    pub fn set(&self, value: impl Into<FilterValue>) {
        self.on_value_change.run(value.into());
    }

    /// Retient le brouillon et ferme.
    pub fn commit(&self) {
        self.on_commit.run((None, true));
    }

    /// Retient cette valeur et ferme.
    pub fn commit_value(&self, value: impl Into<FilterValue>) {
        self.on_commit.run((Some(value.into()), true));
    }

    /// Retient cette valeur et laisse l'éditeur ouvert.
    pub fn commit_open(&self, value: impl Into<FilterValue>) {
        self.on_commit.run((Some(value.into()), false));
    }

    /// Ferme sans rien retenir.
    pub fn cancel(&self) {
        self.on_cancel.run(());
    }

    /// Entrée valide, Échap annule.
    fn keys(&self) -> impl Fn(KeyboardEvent) + Clone + 'static {
        let props = self.clone();
        move |ev: KeyboardEvent| match ev.key().as_str() {
            "Enter" if !ev.is_composing() => {
                ev.prevent_default();
                props.commit();
            }
            "Escape" => {
                ev.prevent_default();
                // Une fenêtre qui entoure le filtre ne doit pas se fermer avec lui.
                ev.stop_propagation();
                props.cancel();
            }
            _ => {}
        }
    }
}

/// Éditeurs fournis, par nom : `text`, `number`, `range`, `select`, `multiselect` et `boolean`.
pub fn default_filter_editors() -> HashMap<String, FilterEditor> {
    let editors: [(&str, fn(FilterEditorProps) -> AnyView); 6] = [
        ("text", filter_text_editor),
        ("number", filter_number_editor),
        ("range", filter_range_editor),
        ("select", filter_select_editor),
        ("multiselect", filter_multiselect_editor),
        ("boolean", filter_boolean_editor),
    ];
    editors.into_iter().map(|(name, editor)| (name.to_string(), Arc::new(editor) as FilterEditor)).collect()
}

/// Panneau d'un éditeur ; la classe du champ passe en dernier.
fn panel(base: &str, field: &FilterField, children: AnyView) -> AnyView {
    const PANEL: &str = "flex w-full flex-col gap-2 p-2 [--cascader-max-height:16rem]";
    let class = cn!(PANEL, base, field.class.as_deref().unwrap_or_default());
    view! { <div data-slot="filter-editor" class=class>{children}</div> }.into_any()
}

/// Le champ de saisie et, à son bord, ses deux boutons.
fn field_group(props: &FilterEditorProps, input: AnyView) -> AnyView {
    let buttons = (props.host == FilterEditorHost::Amend).then(|| {
        let (apply, discard) = (props.clone(), props.clone());
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label=props.labels.apply
                on:click=move |_| apply.commit()
            >
                <Icon icon=lucide::CHECK_ICON />
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label=props.labels.discard
                on:click=move |_| discard.cancel()
            >
                <Icon icon=lucide::XICON />
            </Button>
        }
    });
    view! {
        <ButtonGroup class="w-full style-sera:*:border-transparent style-sera:*:border-b-input">
            {input} {buttons}
        </ButtonGroup>
    }
    .into_any()
}

pub fn filter_text_editor(props: FilterEditorProps) -> AnyView {
    let placeholder = props.field.placeholder.clone().unwrap_or_else(|| props.labels.value_placeholder.to_string());
    let value = props.value;
    let text = move || value.with(|value| value.as_str().unwrap_or_default().to_string());
    let (change, keys) = (props.clone(), props.keys());
    let input = view! {
        <Input
            attr:value=untrack(text)
            prop:value=text
            attr:placeholder=placeholder
            attr:aria-label=props.field.label.clone()
            on:input=move |ev| change.set(event_target_value(&ev))
            on:keydown=keys
        />
    };
    let group = field_group(&props, input.into_any());
    panel("w-72 max-w-[calc(100vw-2rem)] min-w-0", &props.field, group)
}

/// Nombre saisi ; rien pour un champ vide ou illisible.
fn typed_number(text: &str) -> Option<f64> {
    text.trim().parse().ok()
}

/// Champ numérique qui laisse la frappe en cours intacte : « 1. » ne redevient pas « 1 ».
fn number_input(
    value: Signal<Option<f64>>,
    label: String,
    placeholder: Option<String>,
    on_change: impl Fn(Option<f64>) + 'static,
    keys: impl Fn(KeyboardEvent) + 'static,
) -> AnyView {
    let slot = ElementSlot::new();
    let text = |value: Option<f64>| value.map(|value| value.to_string()).unwrap_or_default();
    Effect::new(move |_| {
        let value = value.get();
        if let Some(input) = slot.input()
            && typed_number(&input.value()) != value
        {
            input.set_value(&text(value));
        }
    });
    view! {
        <Input
            {..slot.capture()}
            r#type="number"
            attr:value=text(value.get_untracked())
            attr:placeholder=placeholder
            attr:aria-label=label
            on:input=move |ev| on_change(typed_number(&event_target_value(&ev)))
            on:keydown=keys
        />
    }
    .into_any()
}

fn number_or_empty(value: Option<f64>) -> FilterValue {
    value.map_or(FilterValue::Empty, FilterValue::Number)
}

pub fn filter_number_editor(props: FilterEditorProps) -> AnyView {
    let value = props.value;
    let number = Signal::derive(move || value.with(FilterValue::as_number));
    let change = props.clone();
    let input = number_input(
        number,
        props.field.label.clone(),
        props.field.placeholder.clone(),
        move |value| change.set(number_or_empty(value)),
        props.keys(),
    );
    let group = field_group(&props, input);
    panel("w-56 min-w-0", &props.field, group)
}

pub fn filter_range_editor(props: FilterEditorProps) -> AnyView {
    let value = props.value;
    let size = use_filters().size;
    let bound = move |at: usize| {
        Signal::derive(move || {
            value.with(|value| value.as_list().and_then(|bounds| bounds.get(at)).and_then(FilterValue::as_number))
        })
    };
    let bounds = [bound(0), bound(1)];
    let input = |at: usize, label: String| {
        let change = props.clone();
        let update = move |typed: Option<f64>| {
            let mut next = bounds.map(|bound| bound.get_untracked());
            next[at] = typed;
            change.set(FilterValue::List(next.map(number_or_empty).to_vec()));
        };
        number_input(bounds[at], label, None, update, props.keys())
    };
    let labels = props.labels;
    let footer = (props.host == FilterEditorHost::Amend).then(|| {
        let (apply, discard) = (props.clone(), props.clone());
        let size = Signal::derive(move || size.get().button());
        view! {
            <div class="flex items-center justify-end gap-1.5 pt-1">
                <Button variant=ButtonVariant::Ghost size=size on:click=move |_| discard.cancel()>
                    {labels.discard}
                </Button>
                <Button size=size on:click=move |_| apply.commit()>
                    {labels.apply}
                </Button>
            </div>
        }
    });
    let children = view! {
        <div class="flex items-center gap-1.5">
            {input(0, (labels.range_from)(&props.field.label))}
            <span class="text-muted-foreground text-xs">{labels.range_separator}</span>
            {input(1, (labels.range_to)(&props.field.label))}
        </div>
        {footer}
    };
    // Comme l'original, cet éditeur ignore la classe du champ.
    panel("", &FilterField::default(), children.into_any())
}

pub fn filter_select_editor(props: FilterEditorProps) -> AnyView {
    option_editor(props, false)
}

pub fn filter_multiselect_editor(props: FilterEditorProps) -> AnyView {
    option_editor(props, true)
}

fn option_editor(props: FilterEditorProps, multiple: bool) -> AnyView {
    let filters = use_filters();
    let (value, options, labels, field) = (props.value, props.options, props.labels, props.field.clone());
    let selected = Signal::derive(move || value.with(FilterValue::to_strings));
    let change = props.clone();
    let on_selection_change = move |raw: Vec<String>| {
        let before = selected.get_untracked();
        let exclusive = |value: &str| untrack(|| options.resolve(value)).is_some_and(|option| option.exclusive);
        let picked = raw.len();
        let ruled = apply_filter_exclusive(&raw, &before, exclusive);
        let intervened = ruled.is_some();
        let values = ruled.unwrap_or(raw);
        // Le focus n'a pas bougé et les choix retirés sont ailleurs dans la liste : rien d'autre ne le dirait.
        if intervened
            && picked > values.len()
            && let Some(arrived) = values.iter().find(|value| !before.contains(value))
        {
            let label = untrack(|| options.resolve(arrived)).map_or_else(|| arrived.clone(), |option| option.label);
            filters.announce((labels.exclusive_announcement)(&label, picked - values.len()));
        }
        if multiple {
            let values = FilterValue::from(values);
            change.set(values.clone());
            change.commit_open(values);
            return;
        }
        // Désélectionner la ligne retenue ne laisserait rien à filtrer.
        match values.into_iter().next() {
            Some(value) => {
                change.set(value.clone());
                change.commit_value(value);
            }
            None => change.cancel(),
        }
    };
    let menu = view! {
        <FilterMenu
            items=Signal::derive(move || options.items())
            selected=selected
            multiple=multiple
            on_selection_change=on_selection_change
            labels=labels
            label=field.label.clone()
            search_placeholder=field.placeholder.clone()
            searchable=field.searchable
            pin_selected=field.pin_selected
            sort_selected=field.sort_selected
            options=options
        />
    };
    panel("w-48 min-w-0 gap-0 p-0", &field, menu.into_any())
}

pub fn filter_boolean_editor(props: FilterEditorProps) -> AnyView {
    let value = props.value;
    let selected = Signal::derive(move || {
        value.with(|value| value.as_bool().map(|value| value.to_string()).into_iter().collect::<Vec<_>>())
    });
    let change = props.clone();
    let on_selection_change = move |values: Vec<String>| {
        if let Some(value) = values.first() {
            let value = value == "true";
            change.set(value);
            change.commit_value(value);
        }
    };
    let menu = view! {
        <FilterMenu
            items=vec![FilterOption::new("true", "True"), FilterOption::new("false", "False")]
            selected=selected
            on_selection_change=on_selection_change
            labels=props.labels
            label=props.field.label.clone()
            searchable=false
        />
    };
    panel("w-40 min-w-0 gap-0 p-0", &props.field, menu.into_any())
}
