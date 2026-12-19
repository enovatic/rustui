//! Surfaces d'une règle : le menu de ses conditions et l'éditeur de sa valeur. D'après `filters-chip.tsx` de
//! ReUI (MIT).

use super::builder::FilterTrigger;
use super::context::{FieldRef, FilterSegment, FiltersHandle, use_filters};
use super::display::RuleView;
use super::editors::{FilterEditorHost, FilterEditorProps};
use super::menu::FilterMenu;
use super::operators::*;
use super::options::use_filter_options;
use super::types::*;
use crate::components::{Popover, PopoverContent, PopoverTrigger};
use crate::overlay::Align;
use crate::{As, cn};
use leptos::prelude::*;
use std::sync::Arc;

/// Élément qui ouvre une surface, sans son contenu.
pub(super) type TriggerView = Arc<dyn Fn() -> As + Send + Sync>;

/// Vrai quand la barre demande l'ouverture de cette partie de la règle.
pub(super) fn auto_opens(filters: FiltersHandle, id: &str, segment: FilterSegment) -> Memo<bool> {
    let id = id.to_string();
    Memo::new(move |_| {
        filters.focus.with(|focus| focus.auto_open && focus.segment == Some(segment) && focus.id.as_ref() == Some(&id))
    })
}

/// La condition d'une règle, dans un menu ouvert par l'élément de votre choix. Au premier choix, il se ferme et demande
/// l'ouverture du [`FilterValuePopover`] de la même règle. À placer dans [`Filters`](super::Filters).
#[component]
pub fn FilterOperatorPopover(
    #[prop(into)] rule: Signal<FilterRule>,
    /// Élément qui ouvre le menu. Par défaut, un bouton nu.
    #[prop(into, optional)]
    render: Option<As>,
    /// Classes du panneau.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Contenu de l'élément, en général le nom de la condition.
    children: Children,
) -> impl IntoView {
    let view = RuleView::new(use_filters(), Memo::new(move |_| rule.get()));
    view! {
        <OperatorSurface view=view trigger=render.unwrap_or_else(As::button) class=class>
            {children()}
        </OperatorSurface>
    }
}

/// La valeur d'une règle, dans l'éditeur qui convient à son champ et à sa condition. Si la condition n'attend pas de
/// valeur, l'élément s'affiche sans rien ouvrir. À placer dans [`Filters`](super::Filters).
#[component]
pub fn FilterValuePopover(
    #[prop(into)] rule: Signal<FilterRule>,
    /// Élément qui ouvre l'éditeur, et son contenu.
    trigger: FilterTrigger,
    /// Classes du panneau.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let view = RuleView::new(use_filters(), Memo::new(move |_| rule.get()));
    let FilterTrigger { render, children } = trigger;
    view! {
        <ValueSurface view=view trigger=render idle_slot="button" class=class>
            {children.run()}
        </ValueSurface>
    }
}

/// Éditeur de la valeur, dans une surface posée sous la partie « valeur ».
#[component]
pub(super) fn ValueSurface(
    view: RuleView,
    trigger: TriggerView,
    /// Nom de la partie quand il n'y a rien à ouvrir.
    #[prop(default = "button-group-text")]
    idle_slot: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let filters = use_filters();
    let id = StoredValue::new(view.id());
    let open = RwSignal::new(false);
    let auto = auto_opens(filters, &view.id(), FilterSegment::Value);
    let settle = move || id.with_value(|id| filters.set_focus(id, Some(FilterSegment::Value), false));
    // La demande est consommée même quand la barre est verrouillée : sinon une autre puce la dépenserait plus tard.
    Effect::new(move |_| {
        if auto.get() && !open.get() {
            if !filters.is_locked_untracked() {
                open.set(true);
            }
            settle();
        }
    });
    let editable = Memo::new(move |_| {
        let Some(FieldRef(field)) = view.field.get() else { return false };
        view.operator.with(|operator| operator.is_some() && filters.editor(&field, operator.as_ref()).is_some())
    });
    let close = move || {
        open.set(false);
        settle();
    };
    move || {
        let (label, trigger) = (children.clone(), trigger());
        if !editable.get() {
            let off = Signal::derive(move || filters.disabled.get().then(String::new));
            let render = trigger.slot(idle_slot).attrs([("disabled", off)]);
            return render.attrs(filters.read_only_attrs()).view(Some(Box::new(move || label()))).into_any();
        }
        view! {
            <Popover
                open=open
                on_open_change=move |next: bool| {
                    if !(next && filters.is_locked_untracked()) {
                        open.set(next);
                    }
                }
            >
                <PopoverTrigger render=trigger.attrs(filters.read_only_attrs()) disabled=filters.disabled>
                    {label()}
                </PopoverTrigger>
                <PopoverContent
                    align=Align::Start
                    class=Signal::derive(move || cn!("w-auto p-0", class.get().unwrap_or_default()))
                >
                    <ValueEditor view=view open=open on_close=close />
                </PopoverContent>
            </Popover>
        }
        .into_any()
    }
}

/// L'éditeur et son brouillon, sans surface.
#[component]
fn ValueEditor(
    view: RuleView,
    open: RwSignal<bool>,
    on_close: impl Fn() + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let filters = use_filters();
    let FieldRef(field) = view.field.get_untracked()?;
    let operator = view.operator.get_untracked()?;
    let editor = filters.editor(&field, Some(&operator))?;
    let stored = Memo::new(move |_| view.rule.with(|rule| rule.value.clone()));
    let draft = RwSignal::new(stored.get_untracked());
    Effect::new(move |_| {
        let value = stored.get();
        if open.get() {
            draft.set(value);
        }
    });
    Some(editor(FilterEditorProps {
        options: use_filter_options(field.clone(), open.into()),
        field,
        operator,
        value: draft.into(),
        host: FilterEditorHost::Amend,
        labels: filters.labels.get_untracked(),
        on_value_change: Callback::new(move |value| draft.set(value)),
        on_commit: Callback::new(move |(value, close): (Option<FilterValue>, bool)| {
            let value = value.unwrap_or_else(|| draft.get_untracked());
            filters.set_rule_value(&view.id(), value);
            if close {
                on_close();
            }
        }),
        on_cancel: Callback::new(move |()| on_close()),
    }))
}

/// Menu des conditions. Au premier choix, la main passe à la surface de la valeur, une fois ce menu retiré.
#[component]
pub(super) fn OperatorSurface(
    view: RuleView,
    trigger: As,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let filters = use_filters();
    let id = StoredValue::new(view.id());
    let open = RwSignal::new(false);
    // La fermeture en cours est celle qui passe la main.
    let handoff = StoredValue::new(false);
    let auto = auto_opens(filters, &view.id(), FilterSegment::Operator);
    let settle = move || id.with_value(|id| filters.set_focus(id, Some(FilterSegment::Operator), false));
    Effect::new(move |_| {
        if auto.get() && !open.get() {
            handoff.set_value(false);
            if !filters.is_locked_untracked() {
                open.set(true);
            }
            settle();
        }
    });
    let close = move || {
        handoff.set_value(false);
        open.set(false);
        settle();
    };
    let release = move || {
        let Some(id) = id.try_get_value().filter(|_| handoff.try_get_value() == Some(true)) else { return };
        // La puce elle-même a pu disparaître avec son menu.
        if filters.query.try_with_untracked(|query| query.find(&id).is_some()) == Some(true) {
            filters.set_focus(&id, Some(FilterSegment::Value), true);
        }
    };
    let select = move |values: Vec<String>| {
        let Some(value) = values.into_iter().next() else { return close() };
        let operators = view.operators.get_untracked();
        let rule = view.rule.get_untracked();
        let chosen = find_filter_operator(&operators, &value);
        let wants_value = arity_of(chosen) != FilterArity::None;
        let next = coerce_filter_value(rule.value.clone(), find_filter_operator(&operators, &rule.operator), chosen);
        // La valeur suit la condition seulement à la création ; ensuite, changer la condition ne change qu'elle.
        let building = !rule.is_complete();
        filters.set_rule_operator(&rule.id, value, next);
        if building && wants_value {
            handoff.set_value(true);
            open.set(false);
        } else {
            close();
        }
    };
    let items = Signal::derive(move || {
        view.operators.with(|operators| {
            let visible = operators.iter().filter(|operator| !operator.hidden);
            visible.map(|operator| FilterOption::new(&operator.value, &operator.label)).collect::<Vec<_>>()
        })
    });
    let selected = Signal::derive(move || {
        view.rule.with(|rule| rule.is_complete().then(|| rule.operator.clone()).into_iter().collect::<Vec<_>>())
    });
    let menu = move || {
        on_cleanup(release);
        let labels = filters.labels.get_untracked();
        view! {
            <FilterMenu
                items=items
                selected=selected
                on_selection_change=select
                labels=labels
                label=untrack(|| view.field_label())
                search_placeholder=labels.search_operators
                searchable=false
                max_height="320px"
            />
        }
    };
    view! {
        <Popover
            open=open
            on_open_change=move |next: bool| {
                if next && filters.is_locked_untracked() {
                    return;
                }
                if next {
                    handoff.set_value(false);
                }
                open.set(next);
            }
        >
            <PopoverTrigger render=trigger.attrs(filters.read_only_attrs()) disabled=filters.disabled>
                {children()}
            </PopoverTrigger>
            <PopoverContent
                align=Align::Start
                return_focus=Signal::derive(move || !handoff.get_value())
                class=Signal::derive(move || cn!("w-auto min-w-40 p-0", class.get().unwrap_or_default()))
            >
                {menu()}
            </PopoverContent>
        </Popover>
    }
}
