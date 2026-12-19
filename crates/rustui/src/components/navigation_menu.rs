//! Barre de navigation dont les entrées ouvrent une surface commune.

use super::generated::navigation_menu_trigger_style;
use super::misc::Orientation;
use crate::behavior::{ElementSlot, InGroup, Presence, Roving, flag};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::navigation_menu::{Navigation, Settings, Trigger, holds};
use crate::overlay::parts::{Text, fixed, mark, merged, own_class, positioner, truth};
use crate::overlay::position::{Anchor, Options};
use crate::overlay::{Align, Forwarded, Popup, Position, Reason, Side, portal};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::ev;
use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::web_sys::{FocusEvent, KeyboardEvent, MouseEvent, PointerEvent};
use std::sync::atomic::{AtomicU32, Ordering};

/// Valeur de l'entrée, partagée par son déclencheur et son contenu.
#[derive(Clone)]
struct ItemValue(String);

/// Groupe de liens et de déclencheurs parcouru avec les flèches : la barre, ou un contenu.
#[derive(Clone, Copy)]
struct Group(Roving);

#[component]
pub fn NavigationMenu(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Entrée ouverte, imposée. Sans cette prop, la barre gère son état elle-même.
    #[prop(into, optional)]
    value: Option<Signal<Option<String>>>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Option<String>>>,
    /// Attente avant l'ouverture au survol, en millisecondes.
    #[prop(default = 50.0)]
    delay: f64,
    /// Attente avant la fermeture au survol, en millisecondes.
    #[prop(default = 50.0)]
    close_delay: f64,
    #[prop(optional)] orientation: Orientation,
    /// Alignement de la surface sur le déclencheur ouvert.
    #[prop(into, default = Align::Start.into())]
    align: Signal<Align>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    const CLASS: &str =
        "cn-navigation-menu group/navigation-menu relative flex max-w-max flex-1 items-center justify-center";
    let vertical = orientation == Orientation::Vertical;
    let nav = Navigation::new(Settings { value, default_value, on_value_change, delay, close_delay, vertical });
    let open = nav.popup.open;
    let render = if nav.nested() { As::div() } else { As::nav() };
    let root = render
        .slot("navigation-menu")
        .class(merged(CLASS, class))
        .attrs([("data-open", mark(move || open.get())), ("data-nested", mark(move || nav.nested()))])
        .with(nav.root.capture());
    let content: Children = Box::new(move || {
        view! {
            <Provider value=nav>
                <Provider value=nav.popup>{children.map(|c| c())} {surface(nav, align)}</Provider>
            </Provider>
        }
        .into_any()
    });
    let target = ElementSlot::new();
    let root = root.with(target.capture());
    forward_attrs(target, move |attrs| attrs.into_iter().fold(root, As::with).view(Some(content)))
}

/// Surface commune, rendue à la fin de la page et placée sous le déclencheur ouvert.
fn surface(nav: Navigation, align: Signal<Align>) -> AnyView {
    const POSITIONER: &str = "cn-navigation-menu-positioner isolate z-50 h-(--positioner-height) w-(--positioner-width) max-w-(--available-width) transition-[top,left,right,bottom] duration-[0.35s] data-instant:transition-none";
    const POPUP: &str = "cn-navigation-menu-popup data-[ending-style]:easing-[ease] xs:w-(--popup-width) relative h-(--popup-height) w-(--popup-width) origin-(--transform-origin) transition-[opacity,transform,width,height,scale,translate] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)]";
    let popup = nav.popup;
    portal(popup, None, move || {
        let position = Position::new(
            popup.floating,
            popup.side,
            move || nav.anchor.get().map(Anchor::Element),
            move || Options {
                side: Side::Bottom,
                align: align.get(),
                side_offset: 8.0,
                other_axis: nav.nested(),
                adaptive_origin: true,
                ..Options::default()
            },
        );
        // Accrochée par le bas ou par la droite, la surface grandit dans l'autre sens.
        let edge = move |name: &'static str| {
            let side = position.side.get();
            let on = match name {
                "bottom" => side == Side::Top,
                "right" => matches!(side, Side::Left | Side::InlineStart),
                "left" => side == Side::Top,
                "top" => matches!(side, Side::Left | Side::InlineStart),
                _ => matches!(side, Side::Top | Side::Left | Side::InlineStart),
            };
            on.then_some(if name == "position" { "absolute" } else { "0" })
        };
        let content = view! {
            <nav
                {..popup.surface.capture()}
                id=move || popup.surface_id.get()
                tabindex="-1"
                data-open=move || flag(popup.open.get())
                data-closed=move || flag(!popup.open.get())
                data-side=move || position.side_name()
                data-align=move || position.align.get().as_str()
                data-anchor-hidden=move || flag(position.hidden.get())
                data-starting-style=move || popup.is_starting()
                data-ending-style=move || popup.is_ending()
                class=cn!(POPUP)
                style:position=move || edge("position")
                style:top=move || edge("top")
                style:right=move || edge("right")
                style:bottom=move || edge("bottom")
                style:left=move || edge("left")
            >
                {nav.inner_guard(false)}
                <div
                    {..nav.viewport.capture()}
                    id=move || nav.viewport_id.get()
                    class="relative size-full overflow-hidden"
                ></div>
                {nav.inner_guard(true)}
            </nav>
        }
        .into_any();
        positioner(popup, position, POSITIONER, content)
    })
}

#[component]
pub fn NavigationMenuList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    const CLASS: &str = "cn-navigation-menu-list group flex flex-1 list-none items-center justify-center";
    let nav = expect_context::<Navigation>();
    let class = merged(CLASS, class);
    let keydown = move |ev: KeyboardEvent| {
        if !nav.nested() {
            let along = if nav.vertical { ["ArrowUp", "ArrowDown"] } else { ["ArrowLeft", "ArrowRight"] };
            if along.contains(&ev.key().as_str()) {
                ev.stop_propagation();
            }
            nav.roving.keydown(&ev, nav.axis(), false);
        }
    };
    // Dans un menu imbriqué, les flèches appartiennent au contenu qui le porte.
    let group = use_context::<Group>().filter(|_| nav.nested()).unwrap_or(Group(nav.roving));
    view! {
        <Provider value=group>
            <Provider value=InGroup>
            <ul
                {..nav.list.capture()}
                data-slot="navigation-menu-list"
                data-open=move || flag(nav.popup.open.get())
                class=move || class.get()
                on:keydown=keydown
            >
                {children.map(|c| c())}
            </ul>
            </Provider>
        </Provider>
    }
}

#[component]
pub fn NavigationMenuItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Désigne l'entrée dans `value`. Sans cette prop, une valeur unique est attribuée.
    #[prop(into, optional)]
    value: Option<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let value = ItemValue(value.unwrap_or_else(|| format!("rustui-item-{}", NEXT.fetch_add(1, Ordering::Relaxed))));
    let class = merged("cn-navigation-menu-item relative", class);
    view! {
        <Provider value=value>
            <li data-slot="navigation-menu-item" class=move || class.get()>
                {children.map(|c| c())}
            </li>
        </Provider>
    }
}

#[component]
pub fn NavigationMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre à la place du bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let nav = expect_context::<Navigation>();
    let ItemValue(value) = expect_context::<ItemValue>();
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let trigger = Trigger::new(nav, value, disabled);
    let active = trigger.active;
    let target = ElementSlot::new();
    let member = expect_context::<Group>().0.items.join(target, String::new());
    let roving = expect_context::<Group>().0;
    let render = render.unwrap_or_else(As::button);
    let native = render.is_native_button();
    let only = |on: bool, value: Text| if on { value } else { Signal::stored(None) };
    let class = Signal::derive(move || cn!(navigation_menu_trigger_style(), "group", class.get().unwrap_or_default()));
    let button = render
        .slot("navigation-menu-trigger")
        .class(class)
        .attrs([
            ("type", only(native, fixed("button"))),
            ("role", only(!native, fixed("button"))),
            ("tabindex", fixed("0")),
            ("aria-disabled", truth(move || disabled.get())),
            ("aria-expanded", truth(move || active.get())),
            ("aria-controls", Signal::derive(move || if active.get() { nav.popup.surface_id.get() } else { None })),
            ("data-popup-open", mark(move || active.get())),
            ("data-pressed", mark(move || active.get())),
            ("data-base-ui-navigation-menu-trigger", fixed("")),
        ])
        .on(ev::pointerenter, move |ev: PointerEvent| trigger.pointed(&ev))
        .on(ev::pointerdown, move |ev: PointerEvent| trigger.pressed(&ev))
        .on(ev::mouseenter, move |ev: MouseEvent| trigger.entered(&ev))
        .on(ev::mousemove, move |_: MouseEvent| trigger.moved())
        .on(ev::click, move |ev: MouseEvent| trigger.clicked(&ev))
        .on(ev::keydown, move |ev: KeyboardEvent| trigger.key_down(&ev))
        .on(ev::keyup, move |ev: KeyboardEvent| trigger.key_up(&ev))
        .on(ev::focus, move |_: FocusEvent| roving.on_focus(member))
        .on(ev::blur, move |ev: FocusEvent| nav.close_if_left(&ev))
        .with(trigger.element.capture())
        .with(target.capture())
        .keyboard_click();
    let content: Children = Box::new(move || {
        view! {
            {children.map(|c| c())}
            " "
            <Icon icon=lucide::CHEVRON_DOWN_ICON class="cn-navigation-menu-trigger-icon" attr:aria-hidden="true" />
        }
        .into_any()
    });
    forward_attrs(target, move |attrs| {
        let button = attrs.into_iter().fold(button, As::with);
        view! {
            {button.view(Some(content))}
            {move || active.get().then(|| nav.outer_guards())}
        }
        .into_any()
    })
}

#[component]
pub fn NavigationMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    const CLASS: &str = "cn-navigation-menu-content data-ending-style:data-activation-direction=left:translate-x-[50%] data-ending-style:data-activation-direction=right:translate-x-[-50%] data-starting-style:data-activation-direction=left:translate-x-[-50%] data-starting-style:data-activation-direction=right:translate-x-[50%] h-full w-auto transition-[opacity,transform,translate] duration-[0.35s] data-ending-style:opacity-0 data-starting-style:opacity-0 **:data-[slot=navigation-menu-link]:focus:ring-0 **:data-[slot=navigation-menu-link]:focus:outline-none";
    let nav = expect_context::<Navigation>();
    let ItemValue(value) = expect_context::<ItemValue>();
    let class = merged(CLASS, class);
    let element = crate::overlay::Slot::new();
    let target = ElementSlot::new();
    let open = Memo::new(move |_| nav.popup.mounted.get() && nav.value.get().as_ref() == Some(&value));
    let presence = Presence::new(open.into(), target);
    let shown = Memo::new(move |_| presence.mounted.get());
    let focused = RwSignal::new(false);
    let forwarded = Forwarded::new();
    forwarded.onto(element);
    Effect::new(move |_| {
        if !nav.popup.mounted.get() {
            presence.mounted.set(false);
            presence.phase.set(None);
        }
    });
    Effect::new(move |_| {
        if open.get()
            && let Some(el) = element.get()
        {
            nav.show_content(el);
        }
    });
    Effect::new(move |_| {
        let Some(viewport) = nav.viewport.get().filter(|_| shown.get()) else { return };
        focused.set(false);
        let children = children.clone();
        let content = move || {
            let roving = Roving::new(false, true);
            provide_context(Group(roving));
            provide_context(InGroup);
            provide_context::<Popup>(nav.popup);
            let leaving = move || !open.get();
            let keydown = move |ev: KeyboardEvent| {
                if roving.keydown(&ev, crate::behavior::Axis::Both, false) {
                    ev.stop_propagation();
                } else if !nav.nested() {
                    nav.roving.keydown(&ev, nav.axis(), false);
                }
            };
            view! {
                <div
                    {..element.capture()}
                    {..target.capture()}
                    data-slot="navigation-menu-content"
                    data-open=move || flag(open.get())
                    data-closed=move || flag(leaving())
                    data-starting-style=move || presence.starting()
                    data-ending-style=move || presence.ending()
                    data-activation-direction=move || nav.direction.get()
                    class=move || class.get()
                    style:position=move || leaving().then_some("absolute")
                    style:top=move || leaving().then_some("0")
                    style:left=move || leaving().then_some("0")
                    inert=move || leaving() && !focused.get()
                    on:focusin=move |ev: FocusEvent| {
                        let target = crate::overlay::dom::target_of(&ev);
                        if !target.is_some_and(|el| el.has_attribute(crate::overlay::dom::FOCUS_GUARD)) {
                            focused.set(true);
                        }
                    }
                    on:focusout=move |ev: FocusEvent| {
                        if !element.peek().is_some_and(|el| holds(&el, &ev)) {
                            focused.set(false);
                        }
                    }
                    on:keydown=keydown
                >
                    {children.as_ref().map(|c| c())}
                </div>
            }
        };
        crate::overlay::dom::hold(mount_to(viewport, move || untrack(content)));
    });
    forwarded.wrap(().into_any())
}

#[component]
pub fn NavigationMenuLink(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple `As::a().attr("href", "/docs")`.
    #[prop(into, optional)]
    render: Option<As>,
    /// Le lien mène à la page affichée.
    #[prop(into, optional)]
    active: MaybeProp<bool>,
    /// Ferme la surface au clic.
    #[prop(optional)]
    close_on_click: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let nav = expect_context::<Navigation>();
    let active = move || active.get().unwrap_or(false);
    let target = ElementSlot::new();
    let roving = use_context::<Group>().map(|group| (group.0, group.0.items.join(target, String::new())));
    let link = render
        .unwrap_or_else(As::a)
        .slot("navigation-menu-link")
        .base(Signal::stored("cn-navigation-menu-link".to_string()))
        .class(own_class(class))
        .attrs([
            ("aria-current", Signal::derive(move || active().then(|| "page".to_string()))),
            ("data-active", mark(active)),
        ])
        .on(ev::click, move |_: MouseEvent| {
            if close_on_click {
                nav.choose(None, Reason::Item);
            }
        })
        .on(ev::focus, move |_: FocusEvent| {
            if let Some((roving, member)) = roving {
                roving.on_focus(member);
            }
        })
        .on(ev::blur, move |ev: FocusEvent| nav.close_if_left(&ev))
        .with(target.capture());
    forward_attrs(target, move |attrs| attrs.into_iter().fold(link, As::with).view(children))
}

/// Repère placé sous une entrée, qui signale son ouverture.
#[component]
pub fn NavigationMenuIndicator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    const CLASS: &str = "cn-navigation-menu-indicator top-full z-1 flex h-1.5 items-end justify-center overflow-hidden";
    let nav = expect_context::<Navigation>();
    let ItemValue(value) = expect_context::<ItemValue>();
    let class = merged(CLASS, class);
    view! {
        <span
            aria-hidden="true"
            data-slot="navigation-menu-indicator"
            data-popup-open=move || flag(nav.value.get().as_ref() == Some(&value))
            class=move || class.get()
        >
            <div class="cn-navigation-menu-indicator-arrow relative top-[60%] h-2 w-2 rotate-45"></div>
        </span>
    }
}
