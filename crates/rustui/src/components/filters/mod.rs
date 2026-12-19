//! Filtres de ReUI : une rangée de puces ou un constructeur avec des groupes, sur une même requête.
//! D'après `filters.tsx` et ses voisins (MIT).

mod advanced;
mod builder;
mod chip;
mod context;
mod date;
mod display;
mod dnd;
mod draft;
mod editors;
mod index;
mod json;
mod labels;
mod menu;
mod operators;
mod options;
mod query;
mod rows;
mod surfaces;
mod types;

pub use advanced::*;
pub use builder::*;
pub use chip::*;
pub use context::*;
pub use date::*;
pub use draft::*;
pub use editors::*;
pub use index::*;
pub use labels::*;
pub use menu::*;
pub use operators::*;
pub use options::*;
pub use query::*;
pub use rows::{FilterAdvancedRow, FilterRowPosition};
pub use surfaces::{FilterOperatorPopover, FilterValuePopover};
pub use types::*;

use crate::behavior::ElementSlot;
use crate::cn;
use crate::components::cascader::{CascaderCollapse, is_rtl};
use crate::components::{Button, ButtonVariant};
use crate::overlay::Align;
use crate::overlay::dom::{Frame, query_all};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, KeyboardEvent};

/// Filtre une liste : l'utilisateur ajoute des conditions, votre code les lit dans la requête.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::*;
/// # fn demo() -> impl IntoView {
/// let query = RwSignal::new(FilterQuery::default());
/// let fields = vec![
///     FilterField::new("name", "Nom"),
///     FilterField::new("status", "État")
///         .value_type(FilterValueType::Select)
///         .options([FilterOption::new("open", "Ouvert"), FilterOption::new("closed", "Fermé")]),
/// ];
/// view! { <Filters fields=fields query=query on_query_change=move |change: FilterChange| query.set(change.query) /> }
/// # }
/// ```
#[component]
pub fn Filters(
    /// Champs proposés ; un champ qui en contient d'autres devient une branche.
    #[prop(into)]
    fields: Signal<Vec<FilterField>>,
    /// Requête imposée. Sans cette prop, le filtre la garde lui-même.
    #[prop(into, optional)]
    query: MaybeProp<FilterQuery>,
    #[prop(optional)] default_query: FilterQuery,
    /// Reçoit la nouvelle requête, la nature du changement et la règle concernée.
    #[prop(into, optional)]
    on_query_change: Option<Callback<FilterChange>>,
    /// Refuse un changement en rendant `false`.
    #[prop(into, optional)]
    on_before_query_change: Option<Callback<FilterChange, bool>>,
    #[prop(into, optional)] labels: Signal<FilterLabels>,
    /// Textes des opérateurs, par-dessus ceux d'origine : `&[("is", "est")]`.
    #[prop(into, optional)]
    operator_labels: Signal<FilterOperatorLabels>,
    /// Éditeurs ajoutés ou remplacés, par nom.
    #[prop(optional)]
    editors: Vec<(&'static str, FilterEditor)>,
    #[prop(into, optional)] size: Signal<FilterSize>,
    #[prop(into, optional)] disabled: Signal<bool>,
    /// Refuse toute modification, mais la barre se parcourt encore au clavier.
    #[prop(into, optional)]
    read_only: Signal<bool>,
    /// Classes des menus d'une règle.
    #[prop(into, optional)]
    menu_class: MaybeProp<String>,
    /// Classes du panneau de choix d'un champ.
    #[prop(into, optional)]
    field_picker_class: MaybeProp<String>,
    /// Ajoute « Convertir en filtre avancé » au menu de chaque puce.
    #[prop(into, optional)]
    on_convert_to_advanced: Option<Callback<()>>,
    /// Façon de raccourcir le chemin d'un champ imbriqué.
    #[prop(default = CascaderCollapse::None)]
    path_collapse: CascaderCollapse,
    /// Noms gardés dans un chemin raccourci.
    #[prop(default = 3)]
    max_path_segments: usize,
    /// Dessine la valeur de toute règle ; passe avant `render_value` d'un champ.
    #[prop(optional)]
    render_value: Option<FilterValueView>,
    /// Remplace les puces.
    #[prop(optional)]
    render_chip: Option<FilterChipView>,
    /// Remplace l'état vide du constructeur.
    #[prop(optional)]
    render_empty: Option<FilterEmptyView>,
    /// Bouton qui remplace « Ajouter un filtre ».
    #[prop(into, optional)]
    trigger: Option<FilterTrigger>,
    /// Affiche un bouton qui retire tout.
    #[prop(into, optional)]
    show_clear: Signal<bool>,
    /// Une rangée de puces, ou un constructeur avec des groupes.
    #[prop(into, optional)]
    variant: Signal<FiltersVariant>,
    /// Place du constructeur : derrière un bouton, ou dans la page.
    #[prop(optional)]
    advanced_mode: FiltersAdvancedMode,
    /// Alignement du panneau du constructeur sur son bouton.
    #[prop(into, default = Align::Start.into())]
    advanced_align: Signal<Align>,
    /// Permet de déplacer les lignes du constructeur, à la souris, au doigt ou avec Alt et les flèches.
    #[prop(into, optional)]
    reorderable: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace la barre : composer les pièces soi-même, avec [`use_filters`].
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let mut registry = default_filter_editors();
    registry.extend(editors.into_iter().map(|(name, editor)| (name.to_string(), editor)));
    let handle = FiltersHandle::new(Config {
        fields,
        query,
        default_query,
        on_change: on_query_change,
        on_before: on_before_query_change,
        labels,
        operator_labels,
        editors: registry,
        size,
        disabled,
        read_only,
        variant,
        menu_class,
        field_picker_class,
        convert: on_convert_to_advanced,
        path_collapse,
        max_path_segments,
        reorderable,
        renders: Renders { value: render_value, chip: render_chip, empty: render_empty },
    });
    let bar = move || match children {
        Some(children) => children(),
        None => (move || {
            let trigger = trigger.clone();
            match variant.get() {
                FiltersVariant::Basic => {
                    view! { <FiltersRow trigger=trigger show_clear=show_clear class=class /> }.into_any()
                }
                FiltersVariant::Advanced => {
                    view! { <FiltersAdvanced mode=advanced_mode align=advanced_align trigger=trigger class=class /> }
                        .into_any()
                }
            }
        })
        .into_any(),
    };
    view! { <Provider value=handle>{bar()}</Provider> }
}

fn bar_class(size: FilterSize) -> String {
    let gap = match size {
        FilterSize::Sm => "gap-1.5",
        FilterSize::Default => "gap-2",
    };
    format!("flex flex-wrap items-center {gap}")
}

/// La puce sur laquelle une touche a été pressée, et non une commande qu'elle contient.
fn pressed_chip(ev: &KeyboardEvent) -> Option<HtmlElement> {
    let target = ev.target()?.dyn_into::<HtmlElement>().ok()?;
    (target.get_attribute("data-slot").as_deref() == Some("filter-chip")).then_some(target)
}

/// La rangée de puces : une seule étape de tabulation, parcourue avec les flèches. Elle montre aussi, à plat, les
/// règles placées dans des groupes.
#[component]
pub fn FiltersRow(
    #[prop(optional_no_strip, into)] trigger: Option<FilterTrigger>,
    #[prop(into, optional)] show_clear: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let filters = use_filters();
    let root = ElementSlot::new();
    let frame = Frame::new();
    let ids = Memo::new(move |_| {
        filters.query.with(|query| query.flat_rules().iter().map(|rule| rule.id.clone()).collect::<Vec<_>>())
    });
    let empty = Memo::new(move |_| ids.with(Vec::is_empty));
    let chips = move || {
        let Some(root) = root.get() else { return Vec::new() };
        query_all(&root, "[data-slot=\"filter-chip\"]")
    };
    let resume = move |id: &str| {
        let Some(rule) = filters.query_untracked().find_rule(id).cloned() else { return };
        // Sans champ connu, aucune surface ne s'ouvrira : une autre puce dépenserait la demande.
        let Some(field) = filters.index_untracked().field(&rule.path).cloned() else { return };
        let operators = untrack(|| filters.operators(&field));
        let operator = find_filter_operator(&operators, &rule.operator);
        let wants_value = rule.is_complete() && operator.is_none_or(|operator| operator.arity != FilterArity::None);
        let segment = if wants_value { FilterSegment::Value } else { FilterSegment::Operator };
        filters.set_focus(id, Some(segment), true);
    };
    let on_key = move |ev: KeyboardEvent| {
        let Some(chip) = pressed_chip(&ev) else { return };
        let all = chips();
        let element: &Element = &chip;
        let Some(at) = all.iter().position(|other| AsRef::<Element>::as_ref(other) == element) else { return };
        let Some(id) = chip.get_attribute("data-rule-id") else { return };
        let (forward, backward) = if is_rtl(&chip) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let locked = filters.is_locked_untracked();
        let key = ev.key();
        let target = match key.as_str() {
            key if ev.alt_key() && (key == forward || key == backward) => {
                if !locked {
                    ev.prevent_default();
                    filters.move_by(&id, if key == forward { 1 } else { -1 });
                }
                return;
            }
            key if key == forward => (at + 1).min(all.len() - 1),
            key if key == backward => at.saturating_sub(1),
            "Home" => 0,
            "End" => all.len() - 1,
            "Backspace" | "Delete" if !locked => {
                ev.prevent_default();
                filters.remove(&id);
                // La puce voisine prend le focus : une suite de suppressions ne le perd pas.
                frame.request(move || {
                    let left = chips();
                    if let Some(next) = left.get(at.min(left.len().saturating_sub(1))) {
                        _ = next.focus();
                    }
                });
                return;
            }
            "Enter" | " " if !locked => {
                ev.prevent_default();
                return resume(&id);
            }
            _ => return,
        };
        ev.prevent_default();
        _ = all[target].focus();
    };
    let size = Signal::derive(move || filters.size.get().button());
    let clear = move || {
        (show_clear.get() && !empty.get()).then(|| {
            view! {
                <Button
                    variant=ButtonVariant::Outline
                    size=size
                    class="ms-auto"
                    disabled=filters.disabled
                    render=crate::As::button().attrs(filters.read_only_attrs())
                    on:click=move |_| filters.clear()
                >
                    {move || filters.labels.get().clear}
                </Button>
            }
        })
    };
    view! {
        <div
            {..root.capture()}
            data-slot="filters"
            data-empty=move || empty.get().then_some("true")
            data-readonly=move || filters.read_only.get().then_some("true")
            class=move || {
                let gap = if empty.get() { "gap-0" } else { "" };
                cn!(bar_class(filters.size.get()), gap, class.get().unwrap_or_default())
            }
        >
            <div
                role="toolbar"
                aria-label=move || filters.labels.get().filters_label
                aria-orientation="horizontal"
                aria-description=move || filters.read_only.get().then(|| filters.labels.get().read_only)
                class=move || bar_class(filters.size.get())
                on:keydown=on_key
            >
                <For each=move || ids.get() key=String::clone let:id>
                    <RuleChip id=id ids=ids />
                </For>
            </div>
            <FiltersBuilder trigger=trigger />
            {clear}
            <Announcer />
        </div>
    }
}

/// Dernière version connue d'une règle : sa puce peut encore la lire pendant qu'elle disparaît.
fn last_known(filters: FiltersHandle, id: String) -> Memo<FilterRule> {
    Memo::new(move |before: Option<&FilterRule>| {
        let rule = filters.query.with(|query| query.find_rule(&id).cloned());
        rule.or_else(|| before.cloned()).unwrap_or_default()
    })
}

#[component]
fn RuleChip(id: String, ids: Memo<Vec<String>>) -> impl IntoView {
    let rule = last_known(use_filters(), id.clone());
    let index = Memo::new(move |before: Option<&usize>| {
        ids.with(|ids| ids.iter().position(|other| *other == id)).or(before.copied()).unwrap_or_default()
    });
    view! { <FilterChip rule=rule index=index /> }
}

/// Zone d'annonce. Son texte est remplacé, et non modifié : une phrase répétée est relue.
#[component]
pub(super) fn Announcer() -> impl IntoView {
    let filters = use_filters();
    view! {
        <div aria-live="polite" role="status" class="sr-only">
            <For each=move || [filters.announced.get()] key=|(seq, _)| *seq let((_, text))>
                <span>{(!text.is_empty()).then_some(text)}</span>
            </For>
        </div>
    }
}
