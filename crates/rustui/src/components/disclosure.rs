//! Onglets, accordéons et sections repliables.

use super::generated::{TabsListVariant, tabs_list_variants};
use super::misc::Orientation;
use crate::behavior::*;
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, KeyboardEvent};
use std::cmp::Ordering;
use std::collections::HashMap;

// ------------------------------------------------------------------ onglets

#[derive(Clone, Copy)]
struct TabsContext {
    value: Controlled<Option<String>>,
    /// Sens du dernier changement d'onglet, pour les animations.
    direction: RwSignal<&'static str>,
    roving: Roving,
    tab_ids: RwSignal<HashMap<String, String>>,
    panel_ids: RwSignal<HashMap<String, String>>,
}

impl TabsContext {
    fn is_active(self, value: &str) -> bool {
        self.value.get().as_deref() == Some(value)
    }

    fn travel(self, from: &str, to: &str, vertical: bool) -> &'static str {
        let (back, on) = if vertical { ("up", "down") } else { ("left", "right") };
        let tabs = self.roving.items.entries();
        let rect = |value: &str| tabs.iter().find(|(v, _)| v == value).map(|(_, el)| el.get_bounding_client_rect());
        let order = match (rect(from), rect(to)) {
            (Some(from), Some(to)) if vertical => to.top().partial_cmp(&from.top()),
            (Some(from), Some(to)) => to.left().partial_cmp(&from.left()),
            (None, None) => None,
            // Une valeur sans onglet se compare par son nom, comme chez Base UI.
            _ => Some(to.cmp(from)),
        };
        match order {
            Some(Ordering::Less) => back,
            Some(Ordering::Greater) => on,
            _ => "none",
        }
    }
}

#[component]
pub fn Tabs(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    /// Onglet imposé. Sans cette prop, le composant gère son état lui-même.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Onglet ouvert au départ. Sans valeur, le premier onglet utilisable s'ouvre.
    #[prop(into, optional)]
    default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = TabsContext {
        value: Controlled::optional(value, default_value, on_value_change),
        direction: RwSignal::new("none"),
        roving: Roving::new(true, false),
        tab_ids: RwSignal::new(HashMap::new()),
        panel_ids: RwSignal::new(HashMap::new()),
    };
    let view = view! {
        <div
            data-slot="tabs"
            data-orientation=move || orientation.get().unwrap_or_default().as_str()
            data-activation-direction=move || context.direction.get()
            class=move || cn!("cn-tabs group/tabs flex data-horizontal:flex-col", class.get().unwrap_or_default())
        >
            <Provider value=context>{children.map(|c| c())}</Provider>
        </div>
    };
    Effect::new(move |before: Option<Option<String>>| {
        let now = context.value.get();
        if let Some(before) = before
            && before != now
        {
            let direction = match (&before, &now) {
                (Some(from), Some(to)) => {
                    let vertical = untrack(|| orientation.get()) == Some(Orientation::Vertical);
                    untrack(|| context.travel(from, to, vertical))
                }
                _ => "none",
            };
            context.direction.set(direction);
            // Sans onglet pour la nouvelle valeur, le sens se mesure encore depuis la précédente, dès qu'il apparaît.
            let known = |value: &String| context.roving.items.entries().iter().any(|(tab, _)| tab == value);
            if before.is_some() && now.as_ref().is_some_and(|now| !known(now)) {
                return before;
            }
        }
        now
    });
    Effect::new(move |_| {
        let tabs = context.roving.items.entries();
        if context.value.is_controlled() || tabs.is_empty() {
            return;
        }
        let current = context.value.get_untracked();
        if !tabs.iter().any(|(v, _)| Some(v) == current.as_ref()) {
            let first = tabs.into_iter().find(|(_, el)| !is_disabled(el)).map(|(v, _)| v);
            if first != current {
                context.value.set(first);
            }
        }
    });
    view
}

#[component]
pub fn TabsList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<TabsListVariant>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<TabsContext>();
    let view = view! {
        <div
            role="tablist"
            data-slot="tabs-list"
            data-variant=move || variant.get().unwrap_or_default().as_str()
            data-orientation="horizontal"
            data-activation-direction=move || context.direction.get()
            class=move || cn!(tabs_list_variants(variant.get()), class.get().unwrap_or_default())
            on:keydown=move |ev| {
                // Comme l'original, qui ne transmet pas l'axe à la liste : les flèches restent horizontales.
                context.roving.keydown(&ev, Axis::Horizontal, false);
            }
        >
            {children.map(|c| c())}
        </div>
    };
    context.roving.start_on_active();
    view
}

#[component]
pub fn TabsTrigger(
    /// Valeur du panneau à ouvrir.
    #[prop(into)]
    value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Identifiant de ce que l'onglet commande, quand ce n'est pas un [`TabsContent`].
    #[prop(into, optional)]
    controls: MaybeProp<String>,
    #[prop(default = "tabs-trigger")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<TabsContext>();
    let slot = ElementSlot::new();
    let member = context.roving.items.join(slot, value.clone());
    let off = Signal::derive(move || disabled.get().unwrap_or(false));
    let own = value.clone();
    let active = Signal::derive(move || context.is_active(&own));
    let id = auto_id(MaybeProp::default());
    let own = value.clone();
    Effect::new(move |_| {
        if let Some(id) = id.get() {
            context.tab_ids.update(|ids| {
                ids.insert(own.clone(), id);
            });
        }
    });
    // Le point d'entrée au clavier suit l'onglet actif, sauf pendant une navigation dans la liste.
    Effect::new(move |_| {
        let (true, Some(index)) = (active.get(), member.index()) else { return };
        let navigating = slot
            .get()
            .and_then(|el| el.parent_element())
            .zip(document().active_element())
            .is_some_and(|(list, focused)| list.contains(Some(&focused)));
        if !navigating && !off.get_untracked() {
            context.roving.highlighted.set(index);
        }
    });
    let own = value.clone();
    let controls = move || controls.get().or_else(|| context.panel_ids.with(|ids| ids.get(&own).cloned()));
    view! {
        <button
            type="button"
            role="tab"
            data-slot=data_slot
            id=move || id.get()
            tabindex=move || context.roving.tabindex(member)
            aria-selected=move || if active.get() { "true" } else { "false" }
            aria-controls=controls
            aria-disabled=move || if off.get() { "true" } else { "false" }
            data-active=move || flag(active.get())
            data-composite-item-active=move || flag(active.get())
            data-disabled=move || flag(off.get())
            data-orientation="horizontal"
            class=move || {
                cn!(
                    "cn-tabs-trigger relative inline-flex h-[calc(100%-1px)] flex-1 items-center justify-center whitespace-nowrap text-foreground/60 transition-all group-data-vertical/tabs:w-full group-data-vertical/tabs:justify-start hover:text-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1 focus-visible:outline-ring disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 dark:text-muted-foreground dark:hover:text-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0",
                    "group-data-[variant=line]/tabs-list:bg-transparent group-data-[variant=line]/tabs-list:data-active:bg-transparent dark:group-data-[variant=line]/tabs-list:data-active:border-transparent dark:group-data-[variant=line]/tabs-list:data-active:bg-transparent",
                    "data-active:bg-background data-active:text-foreground dark:data-active:border-input dark:data-active:bg-input/30 dark:data-active:text-foreground",
                    "after:absolute after:bg-foreground after:opacity-0 after:transition-opacity group-data-horizontal/tabs:after:inset-x-0 group-data-horizontal/tabs:after:bottom-[-5px] group-data-horizontal/tabs:after:h-0.5 group-data-vertical/tabs:after:inset-y-0 group-data-vertical/tabs:after:-right-1 group-data-vertical/tabs:after:w-0.5 group-data-[variant=line]/tabs-list:data-active:after:opacity-100",
                    class.get().unwrap_or_default()
                )
            }
            on:click=move |_| {
                if !active.get_untracked() && !off.get_untracked() {
                    context.value.set(Some(value.clone()));
                }
            }
            on:focus=move |_| {
                if !off.get_untracked() {
                    context.roving.on_focus(member);
                }
            }
            on:keydown=move |ev| space_clicks(&ev)
            on:keyup=move |ev| swallow_space(&ev)
            {..slot.capture()}
        >
            {children.map(|c| c())}
        </button>
    }
}

#[component]
pub fn TabsContent(
    /// Valeur de l'onglet qui ouvre ce panneau.
    #[prop(into)]
    value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<TabsContext>();
    let slot = ElementSlot::new();
    let own = value.clone();
    let open = Signal::derive(move || context.is_active(&own));
    let presence = Presence::new(open, slot);
    // Base UI ne numérote que le panneau ouvert au montage ; les autres gardent -1.
    let first = open.get_untracked();
    let numbered = RwSignal::new(false);
    Effect::new(move |_| numbered.set(first));
    let value = StoredValue::new(value);
    move || {
        presence.mounted.get().then(|| {
            let id = auto_id(MaybeProp::default());
            Effect::new(move |_| {
                if let Some(id) = id.get() {
                    context.panel_ids.update(|ids| {
                        ids.insert(value.get_value(), id);
                    });
                }
            });
            on_cleanup(move || {
                if let Some(value) = value.try_get_value() {
                    context.panel_ids.try_update(|ids| ids.remove(&value));
                }
            });
            view! {
                <div
                    role="tabpanel"
                    data-slot="tabs-content"
                    id=move || id.get()
                    tabindex=move || if open.get() { "0" } else { "-1" }
                    inert=move || !open.get()
                    aria-labelledby=move || context.tab_ids.with(|ids| ids.get(&value.get_value()).cloned())
                    data-index=move || if numbered.get() { "0" } else { "-1" }
                    data-orientation="horizontal"
                    data-activation-direction=move || context.direction.get()
                    data-starting-style=move || presence.starting()
                    data-ending-style=move || presence.ending()
                    class=move || cn!("cn-tabs-content flex-1 outline-none", class.get().unwrap_or_default())
                    {..slot.capture()}
                >
                    {children()}
                </div>
            }
        })
    }
}

// ------------------------------------------------------------------ accordéon

#[derive(Clone, Copy)]
struct AccordionContext {
    value: Controlled<Vec<String>>,
    multiple: bool,
    disabled: Signal<bool>,
    orientation: Orientation,
    items: Collection,
}

#[derive(Clone, Copy)]
struct AccordionItemContext {
    open: Signal<bool>,
    disabled: Signal<bool>,
    value: StoredValue<String>,
    member: Member,
    panel: Panel,
    panel_slot: ElementSlot,
    trigger_id: Signal<Option<String>>,
    panel_id: Signal<Option<String>>,
}

impl AccordionItemContext {
    fn hidden(self) -> Option<&'static str> {
        flag(!self.open.get() && !self.panel.presence.mounted.get())
    }

    fn index(self) -> String {
        self.member.index().map_or_else(|| "-1".to_string(), |i| i.to_string())
    }
}

#[component]
pub fn Accordion(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Autorise plusieurs sections ouvertes à la fois.
    #[prop(optional)]
    multiple: bool,
    #[prop(default = Orientation::Vertical)] orientation: Orientation,
    /// Sections ouvertes imposées. Sans cette prop, l'accordéon gère son état lui-même.
    #[prop(into, optional)]
    value: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_value: Values,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = AccordionContext {
        value: Controlled::new(move || value.get(), default_value.0, on_value_change),
        multiple,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        orientation,
        items: Collection::new(),
    };
    view! {
        <div
            dir="ltr"
            role="region"
            data-slot="accordion"
            data-orientation=orientation.as_str()
            data-disabled=move || flag(context.disabled.get())
            class=move || cn!("cn-accordion flex w-full flex-col", class.get().unwrap_or_default())
        >
            <Provider value=context>{children.map(|c| c())}</Provider>
        </div>
    }
}

#[component]
pub fn AccordionItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = expect_context::<AccordionContext>();
    let (slot, panel_slot) = (ElementSlot::new(), ElementSlot::new());
    let own = value.clone();
    let open = Signal::derive(move || root.value.get().contains(&own));
    let item = AccordionItemContext {
        open,
        disabled: Signal::derive(move || root.disabled.get() || disabled.get().unwrap_or(false)),
        member: root.items.join(slot, value.clone()),
        value: StoredValue::new(value),
        panel: Panel::new(open, panel_slot),
        panel_slot,
        trigger_id: auto_id(MaybeProp::default()),
        panel_id: auto_id(MaybeProp::default()),
    };
    view! {
        <div
            data-slot="accordion-item"
            data-orientation=root.orientation.as_str()
            data-index=move || item.index()
            data-open=move || flag(open.get())
            data-closed=move || flag(!open.get())
            data-hidden=move || item.hidden()
            data-disabled=move || flag(item.disabled.get())
            class=move || cn!("cn-accordion-item", class.get().unwrap_or_default())
            {..slot.capture()}
        >
            <Provider value=item>{children.map(|c| c())}</Provider>
        </div>
    }
}

#[component]
pub fn AccordionTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let root = expect_context::<AccordionContext>();
    let item = expect_context::<AccordionItemContext>();
    let toggle = move || {
        if item.disabled.get_untracked() {
            return;
        }
        let value = item.value.get_value();
        let mut values = root.value.get_untracked();
        if values.contains(&value) {
            values.retain(|v| *v != value);
        } else if root.multiple {
            values.push(value);
        } else {
            values = vec![value];
        }
        root.value.set(values);
    };
    let keydown = move |ev: KeyboardEvent| {
        let key = ev.key();
        if !matches!(key.as_str(), "ArrowDown" | "ArrowUp" | "ArrowLeft" | "ArrowRight" | "Home" | "End") {
            return space_clicks(&ev);
        }
        ev.prevent_default();
        ev.stop_propagation();
        let triggers: Vec<HtmlElement> = root
            .items
            .elements()
            .into_iter()
            .filter_map(|item| item.query_selector("[type=button],[role=button]").ok().flatten())
            .filter(|trigger| !is_disabled(trigger))
            .filter_map(|trigger| trigger.dyn_into().ok())
            .collect();
        let here = ev.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok());
        let Some(at) = triggers.iter().position(|t| Some(t) == here.as_ref()) else { return };
        let count = triggers.len();
        let vertical = root.orientation == Orientation::Vertical;
        let next = match key.as_str() {
            "ArrowDown" if vertical => (at + 1) % count,
            "ArrowRight" if !vertical => (at + 1) % count,
            "ArrowUp" if vertical => (at + count - 1) % count,
            "ArrowLeft" if !vertical => (at + count - 1) % count,
            "Home" => 0,
            "End" => count - 1,
            _ => return,
        };
        let _ = triggers[next].focus();
    };
    let slot = ElementSlot::new();
    forward_attrs(slot, move |attrs| {
        view! {
            <h3
                class="flex"
                data-orientation=root.orientation.as_str()
                data-index=move || item.index()
                data-open=move || flag(item.open.get())
                data-closed=move || flag(!item.open.get())
                data-hidden=move || item.hidden()
                data-disabled=move || flag(item.disabled.get())
            >
                <button
                    type="button"
                    tabindex="0"
                    data-slot="accordion-trigger"
                    id=move || item.trigger_id.get()
                    aria-expanded=move || if item.open.get() { "true" } else { "false" }
                    aria-controls=move || item.open.get().then(|| item.panel_id.get()).flatten()
                    aria-disabled=move || if item.disabled.get() { "true" } else { "false" }
                    data-value=move || root.value.get().join(",")
                    data-orientation=root.orientation.as_str()
                    // Base UI omet les états « faux » à cet endroit, et l'index 0 en fait partie.
                    data-index=move || Some(item.index()).filter(|i| i != "0")
                    data-panel-open=move || flag(item.open.get())
                    data-hidden=move || item.hidden()
                    data-disabled=move || flag(item.disabled.get())
                    class=move || {
                        cn!(
                            "cn-accordion-trigger group/accordion-trigger relative flex flex-1 items-start justify-between border border-transparent transition-all outline-none aria-disabled:pointer-events-none aria-disabled:opacity-50",
                            class.get().unwrap_or_default()
                        )
                    }
                    on:click=move |_| toggle()
                    on:keydown=keydown
                    on:keyup=move |ev| swallow_space(&ev)
                    {..attrs}
                    {..slot.capture()}
                >
                    {children.map(|c| c())}
                    <Icon
                        icon=lucide::CHEVRON_DOWN_ICON
                        attr:data-slot="accordion-trigger-icon"
                        class="cn-accordion-trigger-icon pointer-events-none shrink-0 group-aria-expanded/accordion-trigger:hidden"
                    />
                    <Icon
                        icon=lucide::CHEVRON_UP_ICON
                        attr:data-slot="accordion-trigger-icon"
                        class="cn-accordion-trigger-icon pointer-events-none hidden shrink-0 group-aria-expanded/accordion-trigger:inline"
                    />
                </button>
            </h3>
        }
        .into_any()
    })
}

#[component]
pub fn AccordionContent(
    /// Classes du contenu, à l'intérieur du panneau animé.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let root = expect_context::<AccordionContext>();
    let item = expect_context::<AccordionItemContext>();
    let presence = item.panel.presence;
    move || {
        presence.mounted.get().then(|| {
            view! {
                <div
                    role="region"
                    data-slot="accordion-content"
                    id=move || item.panel_id.get()
                    aria-labelledby=move || item.trigger_id.get()
                    data-orientation=root.orientation.as_str()
                    data-index=move || item.index()
                    data-open=move || flag(item.open.get())
                    data-closed=move || flag(!item.open.get())
                    data-disabled=move || flag(item.disabled.get())
                    data-starting-style=move || presence.starting()
                    data-ending-style=move || presence.ending()
                    style=move || item.panel.style("accordion")
                    class="cn-accordion-content overflow-hidden"
                    {..item.panel_slot.capture()}
                >
                    <div class=move || {
                        cn!(
                            "cn-accordion-content-inner h-(--accordion-panel-height) data-ending-style:h-0 data-starting-style:h-0 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground [&_p:not(:last-child)]:mb-4",
                            class.get().unwrap_or_default()
                        )
                    }>{children()}</div>
                </div>
            }
        })
    }
}

// ------------------------------------------------------------------ section repliable

#[derive(Clone, Copy)]
struct CollapsibleContext {
    state: Controlled<bool>,
    disabled: Signal<bool>,
    panel: Panel,
    panel_slot: ElementSlot,
    /// Identifiant du panneau, fixé par `CollapsibleContent`.
    panel_id: RwSignal<Option<String>>,
}

#[component]
pub fn Collapsible(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "collapsible")] data_slot: &'static str,
    /// État imposé. Sans cette prop, la section gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let state = Controlled::new(move || open.get(), default_open, on_open_change);
    let is_open = Signal::derive(move || state.get());
    let panel_slot = ElementSlot::new();
    let context = CollapsibleContext {
        state,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        panel: Panel::new(is_open, panel_slot),
        panel_slot,
        panel_id: RwSignal::new(None),
    };
    view! {
        <div
            data-slot=data_slot
            data-open=move || flag(is_open.get())
            data-closed=move || flag(!is_open.get())
            data-disabled=move || flag(context.disabled.get())
            class=move || class.get().unwrap_or_default()
        >
            <Provider value=context>{children.map(|c| c())}</Provider>
        </div>
    }
}

#[component]
pub fn CollapsibleTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "collapsible-trigger")] data_slot: &'static str,
    /// Élément à rendre, par exemple [`button_as`](crate::button_as) pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<CollapsibleContext>();
    let open = Signal::derive(move || context.state.get());
    let mark = |on: Signal<bool>| Signal::derive(move || on.get().then(String::new));
    let truth = |on: Signal<bool>| Signal::derive(move || Some(on.get().to_string()));
    render
        .unwrap_or_else(As::button)
        .slot(data_slot)
        .class(Signal::derive(move || class.get().unwrap_or_default()))
        .attrs([
            ("type", Signal::stored(Some("button".to_string()))),
            ("tabindex", Signal::stored(Some("0".to_string()))),
            ("aria-expanded", truth(open)),
            ("aria-controls", Signal::derive(move || open.get().then(|| context.panel_id.get()).flatten())),
            ("aria-disabled", truth(context.disabled)),
            ("data-panel-open", mark(open)),
            ("data-disabled", mark(context.disabled)),
        ])
        .on_click(move || {
            if !context.disabled.get_untracked() {
                context.state.set(!context.state.get_untracked());
            }
        })
        .view(children)
}

#[component]
pub fn CollapsibleContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "collapsible-content")] data_slot: &'static str,
    #[prop(into, optional)] id: MaybeProp<String>,
    /// Garde le contenu dans la page, masqué, quand la section est repliée.
    #[prop(optional)]
    keep_mounted: bool,
    children: ChildrenFn,
) -> impl IntoView {
    let context = expect_context::<CollapsibleContext>();
    let presence = context.panel.presence;
    let id = auto_id(id);
    Effect::new(move |_| context.panel_id.set(id.get()));
    let shown = Memo::new(move |_| keep_mounted || presence.mounted.get());
    move || {
        shown.get().then(|| {
            view! {
                <div
                    data-slot=data_slot
                    id=move || id.get()
                    hidden=move || !context.state.get() && !presence.mounted.get()
                    data-open=move || flag(context.state.get())
                    data-closed=move || flag(!context.state.get())
                    data-disabled=move || flag(context.disabled.get())
                    data-starting-style=move || presence.starting()
                    data-ending-style=move || presence.ending()
                    style=move || context.panel.style("collapsible")
                    class=move || class.get().unwrap_or_default()
                    {..context.panel_slot.capture()}
                >
                    {children()}
                </div>
            }
        })
    }
}
