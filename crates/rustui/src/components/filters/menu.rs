//! Liste à choisir, partagée par les conditions et les options d'un champ. D'après `FilterMenu` de ReUI (MIT).

use super::labels::FilterLabels;
use super::options::FilterOptions;
use super::types::{FilterOption, FilterSortSelected};
use crate::components::cascader::use_ctx;
use crate::components::{
    Cascader, CascaderAction, CascaderEmpty, CascaderFilter, CascaderFooter, CascaderInput, CascaderItemView,
    CascaderItems, CascaderLabels, CascaderList, CascaderNav, CascaderNode, CascaderPanel, CascaderStatus,
    DEFAULT_CASCADER_LABELS, cascader_matches_query,
};
use crate::icons::{Icon, lucide};
use leptos::prelude::*;
use std::cmp::Ordering;
use std::sync::Arc;

const CHECK_CLASS: &str = "style-vega:size-4 style-nova:size-4 style-maia:size-4 style-lyra:size-4 style-mira:size-3.5 style-luma:size-4 style-rhea:size-4 style-sera:size-4 pointer-events-none absolute end-[var(--cascader-row-inset,8px)]! flex items-center justify-center rtl:right-auto!";

/// Ordre alphabétique de la langue du navigateur.
fn by_label(a: &FilterOption, b: &FilterOption) -> Ordering {
    if crate::behavior::in_browser() {
        let order = js_sys::JsString::from(a.label.as_str()).locale_compare(
            &b.label,
            &js_sys::Array::new(),
            &js_sys::Object::new(),
        );
        return order.cmp(&0);
    }
    a.label.to_lowercase().cmp(&b.label.to_lowercase())
}

/// Lignes dans leur ordre d'affichage : les choix épinglés, les autres, puis les choix exclusifs.
#[derive(Clone)]
struct Partition {
    rows: Vec<FilterOption>,
    pinned: usize,
    /// Rang du premier choix exclusif.
    exclusive: Option<usize>,
}

fn partition(items: Vec<FilterOption>, pinned: &[String], by_name: bool) -> Partition {
    let (mut exclusive, values): (Vec<_>, Vec<_>) = items.into_iter().partition(|item| item.exclusive);
    let (mut chosen, mut rest): (Vec<_>, Vec<_>) = values.into_iter().partition(|item| pinned.contains(&item.value));
    if by_name {
        for group in [&mut chosen, &mut rest, &mut exclusive] {
            group.sort_by(by_label);
        }
    }
    let pinned = chosen.len();
    let at = pinned + rest.len();
    let first_exclusive = (!exclusive.is_empty()).then_some(at);
    chosen.append(&mut rest);
    chosen.append(&mut exclusive);
    Partition { rows: chosen, pinned, exclusive: first_exclusive }
}

/// Liste à choisir, seule ou avec sa recherche. Elle suit le clavier, l'épinglage des choix et les pages à charger.
#[component]
pub fn FilterMenu(
    #[prop(into)] items: Signal<Vec<FilterOption>>,
    /// Valeurs choisies.
    #[prop(into)]
    selected: Signal<Vec<String>>,
    #[prop(optional)] multiple: bool,
    /// Reçoit toute la sélection suivante.
    #[prop(into)]
    on_selection_change: Callback<Vec<String>>,
    labels: FilterLabels,
    /// Nom de la liste et de sa recherche.
    #[prop(into)]
    label: String,
    #[prop(into, optional)] search_placeholder: MaybeProp<String>,
    /// Montre le champ de recherche. Caché, il garde le clavier.
    #[prop(default = true)]
    searchable: bool,
    /// Hauteur maximale de la liste : `"320px"`… Vide, elle suit `--cascader-max-height`.
    #[prop(into, optional)]
    max_height: Signal<String>,
    /// Monte les choix en tête, sous un filet.
    #[prop(optional)]
    pin_selected: bool,
    #[prop(optional)] sort_selected: FilterSortSelected,
    /// Options d'un champ : leur recherche et leurs pages remplacent celles de la liste.
    #[prop(optional)]
    options: Option<FilterOptions>,
) -> impl IntoView {
    let own_query = RwSignal::new(String::new());
    let query = Signal::derive(move || options.map_or_else(|| own_query.get(), FilterOptions::query));
    let set_query = move |text: String| match options {
        Some(options) => options.set_query(text),
        None => own_query.set(text),
    };
    let opened_with = StoredValue::new(selected.get_untracked());
    let pinned = Memo::new(move |_| match (pin_selected, sort_selected) {
        (false, _) => Vec::new(),
        (true, FilterSortSelected::Snapshot) => opened_with.get_value(),
        (true, _) => selected.get(),
    });
    let parts = Signal::derive(move || {
        items.with(|items| partition(items.clone(), &pinned.get(), sort_selected == FilterSortSelected::Label))
    });
    // Filets au-dessus d'une ligne : seulement entre deux groupes, et celui des choix épinglés hors recherche.
    let dividers = Memo::new(move |_| {
        let searching = !query.get().trim().is_empty();
        parts.with(|parts| {
            let pin = (parts.pinned > 0 && !searching).then_some(parts.pinned);
            let marks = [pin, parts.exclusive].into_iter().flatten();
            marks.filter(|at| *at > 0).filter_map(|at| Some(parts.rows.get(at)?.value.clone())).collect::<Vec<_>>()
        })
    });
    let nodes = Memo::new_with_compare(
        move |_| {
            let rows = parts.with(|parts| parts.rows.clone());
            let nodes = rows.into_iter().map(|row| CascaderNode {
                value: row.value,
                label: row.label,
                icon: row.icon,
                description: row.description,
                keywords: row.keywords,
                disabled: row.disabled,
                data: row.exclusive.then(|| Arc::new(true) as _),
                ..CascaderNode::default()
            });
            nodes.collect::<Vec<_>>()
        },
        |_, _| true,
    );
    let order =
        Memo::new(move |_| parts.with(|parts| parts.rows.iter().map(|row| row.value.clone()).collect::<Vec<_>>()));

    let render_item: CascaderItemView = Arc::new(move |node, _| {
        let value = StoredValue::new(node.value.clone());
        let divider = move || {
            dividers.with(|marks| value.with_value(|value| marks.contains(value))).then(|| {
                view! {
                    <span
                        data-slot="filter-menu-divider"
                        aria-hidden="true"
                        class="bg-border absolute inset-x-[calc(var(--cascader-list-pad,4px)*-1)] -top-1 h-px"
                    />
                }
            })
        };
        let check = move || {
            selected.with(|selected| value.with_value(|value| selected.contains(value))).then(|| {
                view! {
                    <span data-slot="filter-menu-check" class=CHECK_CLASS>
                        <Icon icon=lucide::CHECK_ICON class="text-foreground! **:text-foreground!" />
                    </span>
                }
            })
        };
        let icon = node.icon.clone().map(|icon| {
            view! {
                <span
                    data-slot="filter-menu-icon"
                    class="text-muted-foreground flex shrink-0 items-center justify-center"
                >
                    {icon.run()}
                </span>
            }
        });
        let description = node.description.clone().map(|description| {
            view! { <span class="text-muted-foreground w-full truncate text-start text-xs">{description}</span> }
        });
        let hint = (node.data.is_some() && !labels.exclusive_hint.is_empty()).then(|| {
            view! {
                <span data-slot="filter-menu-exclusive-hint" class="sr-only">
                    {format!(", {}", labels.exclusive_hint)}
                </span>
            }
        });
        Some(
            view! {
                {divider}
                {icon}
                <span class="flex min-w-0 flex-1 flex-col items-start gap-0.5">
                    <span class="w-full truncate text-start">{node.label.clone()}</span>
                    {description}
                </span>
                {hint}
                {check}
            }
            .into_any(),
        )
    });

    let cascader_labels = CascaderLabels {
        empty: labels.empty,
        loading: labels.loading,
        loading_more: labels.loading_more,
        load_more: labels.load_more,
        error: labels.error,
        retry: labels.retry,
        // La liste n'a qu'un niveau : pas de touches de branche à expliquer.
        keyboard_hint: |_, _| String::new(),
        results_announcement: labels.results_announcement,
        actions_label: labels.actions_label,
        ..DEFAULT_CASCADER_LABELS
    };
    // Les options d'un champ arrivent déjà filtrées.
    let filter: CascaderFilter =
        Arc::new(move |node: &CascaderNode, query: &str| options.is_some() || cascader_matches_query(node, query));
    let root_label = label.clone();
    let placeholder =
        Signal::derive(move || search_placeholder.get().unwrap_or_else(|| labels.search_options.to_string()));
    let empty = move || match options {
        Some(options) if options.has_failed() => labels.error,
        Some(options) if options.is_loading() => labels.loading,
        _ => labels.empty,
    };
    let footer = move || {
        let options = options?;
        let retry = options.has_failed();
        (retry || options.has_more()).then(|| {
            let text = move || match (retry, options.is_loading()) {
                (true, _) => labels.retry,
                (_, true) => labels.loading_more,
                _ => labels.load_more,
            };
            let act = move |()| if retry { options.retry() } else { options.load_more() };
            view! {
                <CascaderFooter>
                    <CascaderAction disabled=Signal::derive(move || !retry && options.is_loading()) on_select=act>
                        {text}
                    </CascaderAction>
                </CascaderFooter>
            }
        })
    };
    let single = Signal::derive(move || selected.with(|selected| selected.first().cloned().unwrap_or_default()));
    view! {
        <Cascader
            inline=true
            open=true
            items=nodes
            multiple=multiple
            value=single
            values=selected
            on_value_change=move |value: String| {
                on_selection_change.run(if value.is_empty() { Vec::new() } else { vec![value] });
            }
            on_values_change=on_selection_change
            input_value=query
            on_input_value_change=set_query
            max_height=max_height
            render_item=render_item
            labels=cascader_labels
            root_label=root_label
            filter=filter
        >
            <CascaderPanel>
                <CascaderNav class=if searchable { "border-border" } else { "border-border sr-only" }>
                    <CascaderInput placeholder=placeholder aria_label=label.clone() />
                </CascaderNav>
                <CascaderEmpty>{empty}</CascaderEmpty>
                <CascaderList class="[&>[data-slot=cascader-item]:has([data-slot=filter-menu-divider])]:mt-2">
                    <CascaderItems />
                </CascaderList>
                {footer}
                <CascaderStatus />
                {(pin_selected && sort_selected != FilterSortSelected::Snapshot)
                    .then(|| view! { <PinKeeper order=order /> })}
            </CascaderPanel>
        </Cascader>
    }
}

/// Garde la surbrillance sur la même option quand l'épinglage déplace les lignes.
#[component]
fn PinKeeper(order: Memo<Vec<String>>) -> impl IntoView {
    let active = use_ctx().combobox.list.active;
    Effect::new(move |before: Option<Vec<String>>| {
        let now = order.get();
        let moved = before.filter(|before| {
            *before != now && before.len() == now.len() && before.iter().all(|value| now.contains(value))
        });
        // D'autres données (une page, une recherche) ne sont pas un déplacement.
        if let Some(before) = moved
            && let Some(value) = active.get_untracked().and_then(|at| before.get(at))
        {
            active.set(now.iter().position(|other| other == value));
        }
        now
    });
}
