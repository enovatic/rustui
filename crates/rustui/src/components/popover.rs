//! Popover : surface non modale ouverte au clic près de son déclencheur.

use crate::As;
use crate::behavior::{Controlled, ElementSlot};
use crate::forward::forward_attrs;
use crate::overlay::dom::Timer;
use crate::overlay::hover::{HoverOptions, after, hover};
use crate::overlay::parts::{
    Place, as_button, as_surface, as_trigger, describes, fixed, guarded_trigger, lock_behind, mark, merged,
    modal_backdrop, own_class, positioner, toggle_on_click,
};
use crate::overlay::position::Anchor;
use crate::overlay::{
    Align, Dismiss, Focus, Forwarded, Popup, Position, Press, Reason, Restore, Side, Slot, dismiss, focus_scope, portal,
};
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::{HtmlElement, MouseEvent};

/// Durée pendant laquelle un clic confirme une ouverture au survol au lieu de refermer.
const PATIENT_CLICK: f64 = 500.0;

#[derive(Clone, Copy)]
struct PopoverContext {
    popup: Popup,
    modal: Signal<bool>,
    backdrop: Slot,
    stick: StoredValue<bool>,
}

#[component]
pub fn Popover(
    /// État imposé. Sans cette prop, la surface gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page tant que la surface est ouverte.
    #[prop(optional)]
    modal: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let popup = Popup::new(Controlled::new(move || open.get(), default_open, on_open_change));
    let stick = StoredValue::new(true);
    let patience = Timer::new();
    popup.on_change(move |open, change| {
        if change.reason == Reason::Hover {
            stick.set_value(true);
            patience.start(PATIENT_CLICK, move || stick.set_value(false));
        }
        popup.instant.set(match change.reason {
            Reason::Press if change.keyboard_click => Some("click"),
            Reason::Escape if !open => Some("dismiss"),
            Reason::FocusOut => Some("focus"),
            _ => None,
        });
    });
    dismiss(popup, Dismiss { mouse: Press::Intentional, ..Dismiss::default() });
    let modal = Signal::derive(move || modal && popup.reason.get() != Some(Reason::Hover));
    lock_behind(popup, modal);
    let context = PopoverContext { popup, modal, backdrop: Slot::new(), stick };
    view! { <Provider value=context>{children.map(|c| c())}</Provider> }
}

#[component]
pub fn PopoverTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple [`button_as`](crate::button_as) pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Ouvre aussi au survol.
    #[prop(optional)]
    open_on_hover: bool,
    /// Attente avant l'ouverture au survol, en millisecondes.
    #[prop(default = 300.0)]
    delay: f64,
    /// Attente avant la fermeture au survol, en millisecondes.
    #[prop(optional)]
    close_delay: f64,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let PopoverContext { popup, stick, .. } = expect_context::<PopoverContext>();
    let pressed = move || popup.open.get() && popup.reason.get() == Some(Reason::Press);
    if open_on_hover {
        let tapped = move || popup.touch.get() && popup.reason.get() == Some(Reason::Press);
        hover(
            popup,
            HoverOptions {
                enabled: Signal::derive(move || !tapped()),
                rest: after(delay),
                close: after(close_delay),
                leave: after(close_delay),
                ..HoverOptions::default()
            },
        );
    }
    let render = render.unwrap_or_else(As::button).slot("popover-trigger").class(own_class(class));
    let render = as_button(render, Signal::derive(move || disabled.get().unwrap_or(false)));
    let control = ElementSlot::new();
    let trigger = as_trigger(popup, render, "dialog")
        .attr("data-base-ui-click-trigger", "")
        .attrs([("data-pressed", mark(pressed))])
        .on(ev::click, move |ev: MouseEvent| toggle_on_click(popup, &ev, stick.get_value()))
        .with(control.capture());
    forward_attrs(control, move |attrs| {
        let trigger = attrs.into_iter().fold(trigger, As::with);
        guarded_trigger(popup, popup.mounted.into(), trigger.view(children))
    })
}

#[component]
pub fn PopoverContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Center.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    /// Rend le focus au déclencheur à la fermeture. Lu au moment où elle a lieu.
    #[prop(into, default = true.into())]
    return_focus: Signal<bool>,
    /// Choisit, dans la surface reçue, l'élément qui prend le focus à l'ouverture. Par défaut, le premier accessible.
    #[prop(into, optional)]
    initial_focus: Option<Callback<HtmlElement, Option<HtmlElement>>>,
    /// Choisit l'élément qui prend le focus à la fermeture. Par défaut, le déclencheur.
    #[prop(into, optional)]
    final_focus: Option<Callback<(), Option<HtmlElement>>>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    const CLASS: &str =
        "cn-popover-content cn-popover-content-logical z-50 w-72 origin-(--transform-origin) outline-hidden";
    let PopoverContext { popup, modal, backdrop, .. } = expect_context::<PopoverContext>();
    let place = Place { side, align, side_offset, align_offset };
    let forwarded = Forwarded::new();
    forwarded.onto(popup.surface);
    forwarded.wrap(portal(popup, None, move || {
        let position = Position::new(
            popup.floating,
            popup.side,
            move || popup.trigger.get().map(Anchor::Element),
            move || place.options(),
        );
        let surface = As::div().slot("popover-content").class(merged(CLASS, class)).attrs([
            ("id", popup.surface_id),
            ("role", fixed("dialog")),
            ("aria-labelledby", popup.title_id.into()),
            ("aria-describedby", popup.description_id.into()),
        ]);
        let children = children.clone().map(|c| -> Children { Box::new(move || c()) });
        let focus = Focus {
            modal: Signal::stored(false),
            disabled: Signal::derive(move || !popup.mounted.get() || popup.reason.get() == Some(Reason::Hover)),
            back: return_focus,
            pick: initial_focus,
            pick_on_touch: initial_focus.is_some(),
            to: final_focus,
            restore: Restore::Surface,
            previous: Some(popup.trigger),
            next: Some(popup.guards.after_trigger),
            ..Focus::default()
        };
        let surface = focus_scope(popup, focus, as_surface(popup, position, surface).view(children));
        view! {
            {modal_backdrop(popup, position, modal, backdrop, Some(popup.trigger))}
            {positioner(popup, position, "isolate z-50", surface)}
        }
        .into_any()
    }))
}

#[component]
pub fn PopoverHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged("cn-popover-header", class);
    view! { <div data-slot="popover-header" class=move || class.get()>{children.map(|c| c())}</div> }
}

#[component]
pub fn PopoverTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let id = describes(expect_context::<PopoverContext>().popup.title_id);
    let class = merged("cn-popover-title", class);
    view! { <h2 id=id data-slot="popover-title" class=move || class.get()>{children.map(|c| c())}</h2> }
}

#[component]
pub fn PopoverDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let id = describes(expect_context::<PopoverContext>().popup.description_id);
    let class = merged("cn-popover-description", class);
    view! { <p id=id data-slot="popover-description" class=move || class.get()>{children.map(|c| c())}</p> }
}
