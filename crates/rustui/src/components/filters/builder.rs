//! Choix d'un champ, et panneau « Ajouter un filtre ». D'après `filters-builder.tsx` de ReUI (MIT).

use super::context::{FiltersHandle, sized_button, use_filters};
use super::draft::FilterDraftAction;
use super::index::{FIELD_PICKER_CLASS, join_path, split_path};
use super::operators::default_filter_operator;
use super::types::FilterField;
use crate::components::{
    ButtonVariant, Cascader, CascaderBreadcrumb, CascaderEmpty, CascaderFooter, CascaderInput, CascaderLabels,
    CascaderList, CascaderNav, CascaderNode, CascaderPanel, CascaderSearchScope, CascaderStatus, CascaderVirtualItems,
    DEFAULT_CASCADER_LABELS, Popover, PopoverContent, PopoverTrigger,
};
use crate::icons::{Icon, lucide};
use crate::overlay::Align;
use crate::{As, cn};
use leptos::prelude::*;
use std::sync::Arc;

/// Les champs, en arbre pour le sélecteur ; la valeur d'un nœud est son chemin entier.
fn nodes(fields: &[Arc<FilterField>], parent: &[String]) -> Vec<CascaderNode> {
    let node = |field: &Arc<FilterField>| {
        let path = [parent, &[field.id.clone()]].concat();
        CascaderNode {
            value: join_path(&path),
            label: field.label.clone(),
            icon: field.icon.clone(),
            description: field.description.clone(),
            keywords: field.keywords.clone(),
            disabled: field.disabled,
            count: field.is_branch().then(|| field.count.unwrap_or(field.fields.len())),
            children: nodes(&field.fields, &path),
            data: Some(field.clone()),
            ..CascaderNode::default()
        }
    };
    fields.iter().map(node).collect()
}

/// Choix d'un champ dans le schéma, avec sa recherche. Entièrement piloté par l'appelant.
#[component]
pub fn FilterFieldPicker(
    /// Niveau ouvert, et non le champ choisi.
    #[prop(into)]
    path: Signal<Vec<String>>,
    #[prop(into)] on_path_change: Callback<Vec<String>>,
    #[prop(into)] query: Signal<String>,
    #[prop(into)] on_query_change: Callback<String>,
    /// Reçoit le chemin du champ choisi et son opérateur de départ.
    #[prop(into)]
    on_select: Callback<(Vec<String>, Option<String>)>,
    /// Hauteur maximale de la liste.
    #[prop(into, default = Signal::stored("260px".to_string()))]
    max_height: Signal<String>,
    /// Remplace les libellés de la liste, tirés sinon de ceux du filtre.
    #[prop(optional)]
    labels: Option<CascaderLabels>,
    /// Actions sous la liste, par exemple « Créer un champ ».
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let filters = use_filters();
    let texts = filters.labels.get_untracked();
    let separator = match texts.path_separator.trim() {
        "" => "/",
        separator => separator,
    };
    let labels = labels.unwrap_or(CascaderLabels {
        back: texts.back,
        empty: texts.empty,
        path_separator: separator,
        item_count: texts.item_count,
        branch_affordance: texts.branch_affordance,
        root_level: texts.fields_label,
        panel_label: texts.fields_label,
        results_announcement: texts.results_announcement,
        actions_label: texts.actions_label,
        ..DEFAULT_CASCADER_LABELS
    });
    let select = move |value: String| {
        let path = split_path(&value);
        let Some(field) = filters.index_untracked().field(&path).cloned() else { return };
        let operator = default_filter_operator(&field, &untrack(|| filters.operators(&field)));
        on_select.run((path, operator));
    };
    view! {
        <Cascader
            inline=true
            open=true
            items=Signal::derive(move || nodes(&filters.index().roots, &[]))
            search_scope=CascaderSearchScope::Deep
            indicator=false
            path=path
            on_path_change=on_path_change
            input_value=query
            on_input_value_change=on_query_change
            value=""
            on_value_change=select
            labels=labels
            max_height=max_height
        >
            <CascaderPanel>
                <CascaderNav>
                    <CascaderInput placeholder=texts.search_fields />
                </CascaderNav>
                <CascaderBreadcrumb />
                <CascaderEmpty />
                <CascaderList>
                    <CascaderVirtualItems />
                </CascaderList>
                {children.map(|children| view! { <CascaderFooter>{children()}</CascaderFooter> })}
                <CascaderStatus />
            </CascaderPanel>
        </Cascader>
    }
}

/// Classes du panneau de choix d'un champ ; `own` passe en dernier.
pub(super) fn picker_class(filters: FiltersHandle, extra: &str, own: &str) -> String {
    cn!(FIELD_PICKER_CLASS, extra, filters.field_picker_class.get().unwrap_or_default(), own)
}

/// Bouton de remplacement pour ouvrir le filtre.
#[derive(Clone)]
pub struct FilterTrigger {
    pub(super) render: Arc<dyn Fn() -> As + Send + Sync>,
    pub(super) children: ViewFn,
}

impl FilterTrigger {
    /// L'élément, par exemple `|| button_as(ButtonVariant::Ghost, ButtonSize::Sm)`, et son contenu.
    pub fn new(render: impl Fn() -> As + Send + Sync + 'static, children: impl Into<ViewFn>) -> Self {
        Self { render: Arc::new(render), children: children.into() }
    }
}

/// Le bouton « Ajouter un filtre » et son panneau. Choisir un champ pose la règle ; la suite se passe sur sa puce.
#[component]
pub fn FiltersBuilder(
    #[prop(optional_no_strip, into)] trigger: Option<FilterTrigger>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    const INSTANT: &str = "data-ending-style:animate-none data-ending-style:transition-none data-[state=closed]:animate-none data-[state=closed]:transition-none";
    let filters = use_filters();
    let open = Memo::new(move |_| filters.draft().is_some_and(|draft| draft.rule_id.is_none()));
    // Réduit à son icône dès que des puces l'accompagnent.
    let compact = Memo::new(move |_| filters.rule_count() > 0);
    let (render, children) = match trigger {
        Some(FilterTrigger { render, children }) => (render(), children),
        None => {
            let size = move || if compact.get() { filters.size.get().icon() } else { filters.size.get().button() };
            let name = move || compact.get().then(|| filters.labels.get().add_filter.to_string());
            let render = As::button()
                .base(sized_button(ButtonVariant::Outline, size))
                .with_class("transition-[color,background-color,border-color,box-shadow]")
                .attrs([("aria-label", Signal::derive(name))]);
            let children = ViewFn::from(move || {
                view! {
                    <Icon icon=lucide::LIST_FILTER_PLUS_ICON />
                    {move || (!compact.get()).then(|| filters.labels.get().add_filter)}
                }
            });
            (render, children)
        }
    };
    let class = Signal::derive(move || {
        let instant = if filters.instant_exit.get() { INSTANT } else { "" };
        picker_class(filters, instant, &class.get().unwrap_or_default())
    });
    view! {
        <Popover
            open=open
            on_open_change=move |next: bool| if next { filters.open_create() } else { filters.close_draft() }
        >
            <PopoverTrigger render=render.attrs(filters.read_only_attrs()) disabled=filters.disabled>
                {children.run()}
            </PopoverTrigger>
            <PopoverContent align=Align::Start class=class>
                <FieldStep />
            </PopoverContent>
        </Popover>
    }
}

/// Le choix du champ, piloté par le filtre en cours de création.
#[component]
fn FieldStep() -> impl IntoView {
    let filters = use_filters();
    view! {
        <FilterFieldPicker
            path=Signal::derive(move || filters.draft().map(|draft| draft.browse).unwrap_or_default())
            on_path_change=move |path| filters.dispatch_draft(FilterDraftAction::Browse(path))
            query=Signal::derive(move || filters.draft().map(|draft| draft.query).unwrap_or_default())
            on_query_change=move |query| filters.dispatch_draft(FilterDraftAction::Query(query))
            on_select=move |(path, default_operator)| {
                filters.dispatch_draft(FilterDraftAction::SelectField { path, default_operator });
            }
        />
    }
}
