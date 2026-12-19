//! Une règle en puce, et le menu de ses actions. D'après `filters-chip.tsx` de ReUI (MIT).

use super::context::{FilterSegment, FiltersHandle, FiltersVariant, sized_button, use_filters};
use super::display::RuleView;
use super::index::{MENU_CLASS, MENU_LABEL_CLASS};
use super::labels::FilterLabels;
use super::rows::PanelContext;
use super::surfaces::{OperatorSurface, TriggerView, ValueSurface};
use super::types::*;
use crate::components::{
    Button, ButtonGroup, ButtonGroupText, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuTrigger, MenuItemVariant,
};
use crate::icons::{Icon, IconData, lucide};
use crate::overlay::Align;
use crate::{As, cn};
use leptos::ev;
use leptos::prelude::*;
use std::sync::Arc;

/// Base de `ButtonGroupText`, pour les parties rendues comme déclencheurs.
const TEXT: &str = "cn-button-group-text flex items-center [&_svg]:pointer-events-none";
/// Fond commun aux parties d'une puce.
const SEGMENT: &str = "hover:bg-accent bg-background dark:bg-input/30 cursor-default";

// ------------------------------------------------------------------ menu d'une règle

#[component]
pub(super) fn MenuRow(
    icon: IconData,
    #[prop(into)] label: Signal<String>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(optional)] variant: MenuItemVariant,
    on_select: impl Fn() + 'static,
) -> impl IntoView {
    view! {
        <DropdownMenuItem variant=variant disabled=disabled on:click=move |_| on_select()>
            <Icon icon=icon />
            <span class=MENU_LABEL_CLASS>{move || label.get()}</span>
        </DropdownMenuItem>
    }
}

/// Groupe où déplacer un élément.
struct Destination {
    id: String,
    label: String,
    size: usize,
}

/// Groupes offerts à un élément, numérotés dans l'ordre de lecture ; lui-même et ce qu'il contient sont écartés.
fn destinations(filters: FiltersHandle, node_id: &str) -> Vec<Destination> {
    fn visit<'a>(group: &'a FilterGroup, inside: bool, node_id: &str, out: &mut Vec<(&'a FilterGroup, bool)>) {
        for child in group.rules.iter().filter_map(FilterNode::as_group) {
            let inside = inside || child.id == node_id;
            out.push((child, inside));
            visit(child, inside, node_id, out);
        }
    }
    let query = filters.query_untracked();
    let labels = filters.labels.get_untracked();
    let Some(parent) = query.find(node_id).and_then(|found| found.parent).map(|parent| &parent.id) else {
        return Vec::new();
    };
    let mut groups = Vec::new();
    visit(&query, false, node_id, &mut groups);
    let top = (*parent != query.id).then(|| Destination {
        id: query.id.clone(),
        label: labels.move_to_top_level.to_string(),
        size: query.rules.len(),
    });
    let others = groups.into_iter().enumerate().filter(|(_, (group, inside))| !inside && group.id != *parent);
    top.into_iter()
        .chain(others.map(|(at, (group, _))| Destination {
            id: group.id.clone(),
            label: (labels.move_to_group)(at + 1),
            size: group.rules.len(),
        }))
        .collect()
}

/// Déplacement vers un autre groupe, au clavier. Absent quand le filtre ne se réordonne pas.
#[component]
pub fn FilterMoveToMenuItems(#[prop(into)] node_id: String) -> impl IntoView {
    let filters = use_filters();
    let locked = Signal::derive(move || filters.is_locked());
    let reorderable = use_context::<PanelContext>().is_some() && filters.reorderable.get_untracked();
    let places = if reorderable { destinations(filters, &node_id) } else { Vec::new() };
    let node_id = StoredValue::new(node_id);
    places
        .into_iter()
        .map(|place| {
            let go = move || node_id.with_value(|id| filters.move_to(id, &place.id, place.size));
            view! { <MenuRow icon=lucide::CORNER_DOWN_RIGHT_ICON label=place.label disabled=locked on_select=go /> }
        })
        .collect_view()
}

/// Actions d'une règle, sans leur déclencheur. `allow_grouping` ajoute la mise en groupe et les déplacements.
#[component]
pub fn FilterRuleMenuItems(#[prop(into)] rule_id: String, #[prop(optional)] allow_grouping: bool) -> impl IntoView {
    let filters = use_filters();
    let locked = Signal::derive(move || filters.is_locked());
    let label =
        move |pick: fn(&FilterLabels) -> &'static str| Signal::derive(move || pick(&filters.labels.get()).to_string());
    let id = StoredValue::new(rule_id);
    let grouping = allow_grouping.then(|| {
        let wrap = move || id.with_value(|id| filters.wrap(id, FilterCombinator::And));
        view! {
            <MenuRow icon=lucide::LAYERS_ICON label=label(|l| l.wrap_in_group) disabled=locked on_select=wrap />
            <FilterMoveToMenuItems node_id=id.get_value() />
        }
    });
    let convert = move || {
        let convert = filters.convert.filter(|_| filters.variant.get() != FiltersVariant::Advanced)?;
        Some(view! {
            <MenuRow
                icon=lucide::SLIDERS_HORIZONTAL_ICON
                label=label(|l| l.convert_to_advanced)
                disabled=false
                on_select=move || convert.run(())
            />
        })
    };
    view! {
        <MenuRow
            icon=lucide::COPY_ICON
            label=label(|l| l.duplicate)
            disabled=locked
            on_select=move || id.with_value(|id| filters.duplicate(id))
        />
        <MenuRow
            icon=lucide::ARROW_LEFT_RIGHT_ICON
            label=label(|l| l.negate)
            disabled=locked
            on_select=move || id.with_value(|id| filters.negate(id))
        />
        {grouping}
        {convert}
        <MenuRow
            icon=lucide::TRASH2_ICON
            label=label(|l| l.remove)
            disabled=locked
            variant=MenuItemVariant::Destructive
            on_select=move || id.with_value(|id| filters.remove(id))
        />
    }
}

/// Un menu d'actions et son bouton. Il refuse de s'ouvrir tant que la barre est verrouillée.
#[component]
pub(super) fn ActionsMenu(trigger: As, icon: IconData, children: ChildrenFn) -> impl IntoView {
    let filters = use_filters();
    let open = RwSignal::new(false);
    view! {
        <DropdownMenu
            open=open
            on_open_change=move |next: bool| {
                if !(next && filters.is_locked_untracked()) {
                    open.set(next);
                }
            }
        >
            <DropdownMenuTrigger render=trigger.attrs(filters.read_only_attrs()) disabled=filters.disabled>
                <Icon icon=icon />
            </DropdownMenuTrigger>
            <DropdownMenuContent
                align=Align::End
                class=Signal::derive(move || cn!(MENU_CLASS, filters.menu_class.get().unwrap_or_default()))
            >
                {children()}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

// ------------------------------------------------------------------ la puce

/// Une règle, en puce : son champ, sa condition, sa valeur et son menu.
#[component]
pub fn FilterChip(
    #[prop(into)] rule: Signal<FilterRule>,
    /// Rang dans la barre : la première puce reçoit le focus tant qu'aucune ne l'a eu.
    #[prop(into)]
    index: Signal<usize>,
) -> impl IntoView {
    let filters = use_filters();
    let rule = Memo::new(move |_| rule.get());
    let view = RuleView::new(filters, rule);
    let known = Memo::new(move |_| view.field.with(Option::is_some));
    let custom = filters.renders.with_value(|renders| renders.chip.clone());
    move || match (known.get(), &custom) {
        (false, _) => view! { <UnknownChip view=view index=index /> }.into_any(),
        (true, Some(render)) => render(rule.get()),
        (true, None) => view! { <KnownChip view=view index=index /> }.into_any(),
    }
}

/// Place d'une puce dans le parcours au clavier.
#[derive(Clone, Copy)]
struct Roving {
    filters: FiltersHandle,
    focused: Memo<bool>,
    stop: Memo<bool>,
    id: StoredValue<String>,
}

impl Roving {
    fn new(filters: FiltersHandle, id: String, index: Signal<usize>) -> Self {
        let key = id.clone();
        let focused = Memo::new(move |_| filters.focus.with(|focus| focus.id.as_ref() == Some(&key)));
        let free = move || filters.focus.with(|focus| focus.id.is_none());
        let stop = Memo::new(move |_| focused.get() || (index.get() == 0 && free()));
        Self { filters, focused, stop, id: StoredValue::new(id) }
    }

    fn tabindex(self) -> &'static str {
        if self.stop.get() { "0" } else { "-1" }
    }

    fn mark(self) -> Option<&'static str> {
        self.focused.get().then_some("true")
    }

    fn enter(self) {
        if !self.focused.get_untracked() {
            self.id.with_value(|id| self.filters.set_focus(id, None, false));
        }
    }

    fn aim(self, segment: FilterSegment) {
        self.id.with_value(|id| self.filters.set_focus(id, Some(segment), false));
    }
}

/// Règle dont le champ n'existe plus : la taire laisserait un filtre invisible.
#[component]
fn UnknownChip(view: RuleView, index: Signal<usize>) -> impl IntoView {
    let filters = use_filters();
    let roving = Roving::new(filters, view.id(), index);
    let path = move || view.rule.with(|rule| rule.path.join(filters.labels.get().path_separator));
    let id = view.id();
    view! {
        <ButtonGroup
            data_slot="filter-chip"
            attr:data-unknown=""
            attr:aria-label=move || (filters.labels.get().filter_label)(&path())
            attr:data-focused=move || roving.mark()
            attr:data-rule-id=view.id()
            attr:data-index=move || index.get().to_string()
            attr:tabindex=move || roving.tabindex()
            on:focusin=move |_| roving.enter()
        >
            <ButtonGroupText class="bg-background dark:bg-input/30 text-muted-foreground">{path}</ButtonGroupText>
            <Button
                variant=ButtonVariant::Outline
                size=Signal::derive(move || filters.size.get().icon())
                class="bg-background dark:bg-input/30"
                disabled=filters.disabled
                render=As::button().attrs(filters.read_only_attrs())
                attr:aria-label=move || filters.labels.get().remove
                on:click=move |_| filters.remove(&id)
            >
                <Icon icon=lucide::XICON />
            </Button>
        </ButtonGroup>
    }
}

#[component]
fn KnownChip(view: RuleView, index: Signal<usize>) -> impl IntoView {
    let filters = use_filters();
    let roving = Roving::new(filters, view.id(), index);
    let name = move || {
        let labels = filters.labels.get();
        let mut name = view.sentence();
        if view.is_incomplete() {
            name = format!("{name}, {}", labels.incomplete);
        }
        (labels.filter_label)(&name)
    };
    let segment = |class: Signal<String>| {
        As::button().attr("type", "button").base(Signal::stored(TEXT.to_string())).with_class(class)
    };
    let operator = segment(Signal::derive(move || {
        cn!(SEGMENT, if view.is_incomplete() { "text-foreground" } else { "text-muted-foreground" })
    }))
    .on(ev::pointerdown, move |_| roving.aim(FilterSegment::Operator));
    let value: TriggerView = Arc::new(move || {
        let spoken = move || if filters.is_locked() { view.value_full.get() } else { view.value_text.get() };
        let full = move || Some(view.value_full.get()).filter(|full| *full != view.value_text.get());
        segment(Signal::derive(move || cn!(SEGMENT, if view.value_empty.get() { "text-muted-foreground" } else { "" })))
            .attr("aria-label", Signal::derive(spoken))
            .attrs([("title", Signal::derive(full))])
            .on(ev::pointerdown, move |_| roving.aim(FilterSegment::Value))
    });
    let takes_value = Memo::new(move |_| view.takes_value());
    let value_segment = move || {
        takes_value.get().then(|| {
            view! {
                <ValueSurface view=view trigger=value.clone()>
                    {move || view.value_label()}
                </ValueSurface>
            }
        })
    };
    let kebab = As::button()
        .base(sized_button(ButtonVariant::Outline, move || filters.size.get().icon()))
        .with_class("bg-background dark:bg-input/30")
        .attr("aria-label", Signal::derive(move || (filters.labels.get().chip_menu)(&view.field_label())))
        .on(ev::pointerdown, move |_| roving.aim(FilterSegment::Menu));
    let id = StoredValue::new(view.id());
    view! {
        <ButtonGroup
            data_slot="filter-chip"
            class="style-sera:*:border-transparent style-sera:*:border-b-input style-sera:*:rounded-none"
            attr:aria-label=name
            attr:data-focused=move || roving.mark()
            attr:data-incomplete=move || view.is_incomplete().then_some("true")
            attr:data-rule-id=view.id()
            attr:data-index=move || index.get().to_string()
            attr:tabindex=move || roving.tabindex()
            on:focusin=move |_| roving.enter()
        >
            <ButtonGroupText
                class="bg-background dark:bg-input/30 cursor-default gap-1.5"
                attr:title=move || (!view.path_collapsed.get()).then(|| view.path_text.get())
            >
                {move || view.field_icon()}
                <span class="flex items-center">{move || view.path_label()}</span>
            </ButtonGroupText>
            <OperatorSurface view=view trigger=operator>
                {move || view.operator_label.get()}
            </OperatorSurface>
            {value_segment}
            <ActionsMenu trigger=kebab icon=lucide::ELLIPSIS_VERTICAL_ICON>
                <FilterRuleMenuItems rule_id=id.get_value() />
            </ActionsMenu>
        </ButtonGroup>
    }
}
