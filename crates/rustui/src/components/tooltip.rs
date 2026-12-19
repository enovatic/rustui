//! Infobulle et carte d'aperçu : surfaces ouvertes au survol ou au focus clavier.

use crate::As;
use crate::behavior::{Controlled, Phase, auto_id, flag};
use crate::overlay::dom::{Timer, target_of};
use crate::overlay::hover::{HoverOptions, hover, open_on_focus};
use crate::overlay::parts::{Place, as_surface, mark, merged, own_class, positioner};
use crate::overlay::position::{Anchor, LinePoint};
use crate::overlay::{Align, Change, Dismiss, Forwarded, Outside, Popup, Position, Reason, Side, dismiss, portal};
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::{Element, Event, FocusEvent, MouseEvent, PointerEvent};

// ------------------------------------------------------------------ délais partagés

/// Infobulles voisines : une fois la première ouverte, les suivantes s'affichent sans attente.
#[derive(Clone, Copy)]
struct TooltipGroup {
    delay: Signal<f64>,
    close_delay: MaybeProp<f64>,
    timeout: f64,
    current: StoredValue<Option<(Popup, RwSignal<bool>)>>,
    /// L'ouverture est immédiate tant que le groupe est actif.
    warm: StoredValue<bool>,
    cooling: Timer,
}

impl TooltipGroup {
    fn follow(self, popup: Popup, instant: RwSignal<bool>) {
        Effect::new(move |_| {
            let open = popup.open.get();
            let current = self.current.get_value();
            let ours = current.is_some_and(|(p, _)| p.id == popup.id);
            if open {
                self.cooling.clear();
                self.current.set_value(Some((popup, instant)));
                self.warm.set_value(true);
                let other = current.filter(|_| !ours);
                instant.set(other.is_some());
                if let Some((other, phase)) = other {
                    phase.try_set(true);
                    other.close(Reason::Other);
                }
            } else if ours {
                instant.set(false);
                self.cooling.start(self.timeout, move || {
                    if popup.open.try_get_untracked() != Some(true) {
                        self.cool(popup);
                    }
                });
            }
        });
        on_cleanup(move || {
            if self.current.try_get_value().flatten().is_some_and(|(p, _)| p.id == popup.id) {
                self.current.set_value(None);
            }
        });
    }

    fn cool(self, popup: Popup) {
        let Some(current) = self.current.try_get_value() else { return };
        if current.is_some_and(|(p, _)| p.id != popup.id) {
            return;
        }
        self.current.set_value(None);
        self.warm.set_value(false);
    }
}

/// Règle les délais des infobulles qu'il contient.
#[component]
pub fn TooltipProvider(
    /// Attente avant l'ouverture, en millisecondes.
    #[prop(into, optional)]
    delay: MaybeProp<f64>,
    /// Attente avant la fermeture, en millisecondes.
    #[prop(into, optional)]
    close_delay: MaybeProp<f64>,
    /// Temps pendant lequel une autre infobulle s'ouvre sans attente après la fermeture de la précédente.
    #[prop(default = 400.0)]
    timeout: f64,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let group = TooltipGroup {
        delay: Signal::derive(move || delay.get().unwrap_or(0.0)),
        close_delay,
        timeout,
        current: StoredValue::new(None),
        warm: StoredValue::new(false),
        cooling: Timer::new(),
    };
    view! { <Provider value=group>{children.map(|c| c())}</Provider> }
}

// ------------------------------------------------------------------ Tooltip

#[derive(Clone, Copy)]
struct TooltipContext {
    popup: Popup,
    disabled: Signal<bool>,
    close_delay: StoredValue<f64>,
}

/// Attribut `data-instant` selon la cause du changement.
fn instant_for(popup: Popup, open: bool, change: &Change) {
    if change.pending_only {
        return;
    }
    match change.reason {
        Reason::Focus if open => popup.instant.set(Some("focus")),
        Reason::Press | Reason::Escape if !open => popup.instant.set(Some("dismiss")),
        Reason::Hover => popup.instant.set(None),
        _ => {}
    }
}

#[component]
pub fn Tooltip(
    /// État imposé. Sans cette prop, l'infobulle gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let mut popup = Popup::new(Controlled::new(move || open.get(), default_open, on_open_change));
    popup.linked = false;
    popup.on_change(move |open, change| instant_for(popup, open, &change));
    dismiss(popup, Dismiss::default());
    Effect::new(move |_| {
        if disabled.get() && popup.open.get() {
            popup.close(Reason::Other);
        }
    });
    if let Some(group) = use_context::<TooltipGroup>() {
        let instant = RwSignal::new(false);
        group.follow(popup, instant);
        let before = StoredValue::new(None::<Option<&'static str>>);
        Effect::new(move |_| {
            let ending = popup.phase.get() == Some(Phase::Ending);
            let own = popup.instant.get();
            if (ending && popup.reason.get() == Some(Reason::Other)) || (!ending && instant.get()) {
                if own != Some("delay") {
                    before.set_value(Some(own));
                    popup.instant.set(Some("delay"));
                }
            } else if let Some(own) = before.get_value() {
                popup.instant.set(own);
                before.set_value(None);
            }
        });
    }
    let context = TooltipContext { popup, disabled, close_delay: StoredValue::new(0.0) };
    view! { <Provider value=context>{children.map(|c| c())}</Provider> }
}

const TOOLTIP_TRIGGER: &str = "data-base-ui-tooltip-trigger";

/// Un déclencheur imbriqué dans celui-ci est-il visé ?
fn aims_at_nested(popup: Popup, ev: &Event) -> bool {
    let nearest: Option<Element> =
        target_of(ev).and_then(|el| el.closest(&format!("[{TOOLTIP_TRIGGER}]")).ok().flatten());
    match (popup.trigger.peek(), nearest) {
        (Some(trigger), Some(nearest)) => *trigger != nearest && trigger.contains(Some(&nearest)),
        _ => false,
    }
}

#[component]
pub fn TooltipTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple [`button_as`](crate::button_as) pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    /// Attente avant l'ouverture, en millisecondes. L'emporte sur celle de [`TooltipProvider`].
    #[prop(into, optional)]
    delay: MaybeProp<f64>,
    #[prop(into, optional)] close_delay: MaybeProp<f64>,
    /// Un clic sur le déclencheur ferme l'infobulle.
    #[prop(default = true)]
    close_on_click: bool,
    /// Ouvre aussi l'infobulle quand le clavier atteint le déclencheur.
    #[prop(default = true)]
    open_on_focus: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let options = TooltipArea { delay, close_delay, close_on_click, disabled, open_on_focus };
    let render = render.unwrap_or_else(|| As::button().attr("type", "button")).class(own_class(class));
    tooltip_area(render, options).view(children)
}

/// Comportement d'un déclencheur d'infobulle.
pub(crate) struct TooltipArea {
    pub delay: MaybeProp<f64>,
    pub close_delay: MaybeProp<f64>,
    pub close_on_click: bool,
    pub disabled: MaybeProp<bool>,
    pub open_on_focus: bool,
}

impl TooltipArea {
    /// Infobulle réservée au survol : le focus qui revient sur l'élément ne l'ouvre pas.
    pub fn hover() -> Self {
        let none = MaybeProp::default;
        Self {
            delay: none(),
            close_delay: none(),
            close_on_click: true,
            disabled: MaybeProp::default(),
            open_on_focus: false,
        }
    }
}

/// Fait d'un élément le déclencheur de l'infobulle qui l'entoure.
pub(crate) fn tooltip_area(render: As, options: TooltipArea) -> As {
    const OPEN_DELAY: f64 = 600.0;
    let TooltipArea { delay, close_delay, close_on_click, disabled, open_on_focus: focusable } = options;
    let context = expect_context::<TooltipContext>();
    let popup = context.popup;
    let group = use_context::<TooltipGroup>();
    let off = Signal::derive(move || disabled.get().unwrap_or_else(|| context.disabled.get()));
    let open_delay = Callback::new(move |()| match group {
        Some(group) if group.warm.get_value() => 0.0,
        Some(group) => delay.get_untracked().unwrap_or_else(|| group.delay.get_untracked()),
        None => delay.get_untracked().unwrap_or(OPEN_DELAY),
    });
    let on_nested = StoredValue::new(false);
    Effect::new(move |_| context.close_delay.set_value(close_delay.get().unwrap_or(0.0)));
    let hovering = hover(
        popup,
        HoverOptions {
            enabled: Signal::derive(move || !off.get()),
            rest: open_delay,
            close: Callback::new(move |()| {
                let shared = || group.and_then(|group| group.close_delay.get_untracked());
                close_delay.get_untracked().or_else(shared).unwrap_or(0.0)
            }),
            leave: Callback::new(move |()| context.close_delay.get_value()),
            should_open: Some(Callback::new(move |()| !on_nested.get_value())),
            surface: Signal::derive(move || !context.disabled.get()),
            ..HoverOptions::default()
        },
    );
    let nested = Callback::new(move |ev: Outside| aims_at_nested(popup, &ev));
    open_on_focus(popup, Signal::derive(move || focusable && !off.get()), 0.0, Some(nested));

    let pointer = StoredValue::new(String::new());
    let later = Timer::new();
    let over = move |ev: MouseEvent| {
        let now = aims_at_nested(popup, &ev);
        let before = on_nested.try_update_value(|on| std::mem::replace(on, now)).unwrap_or(false);
        if now {
            hovering.cancel_timers();
            later.clear();
            if popup.is_open() && popup.reason.get_untracked() == Some(Reason::Hover) {
                popup.set(false, Change::from(Reason::Hover, &ev));
            }
            return;
        }
        let by_mouse = matches!(pointer.get_value().as_str(), "mouse" | "pen");
        if !before || off.get_untracked() || popup.is_open() || !by_mouse {
            return;
        }
        let open = move || {
            if !on_nested.get_value() && !off.get_untracked() && !popup.is_open() {
                popup.set(true, Change::from(Reason::Hover, &ev));
            }
        };
        match open_delay.run(()) {
            0.0 => {
                later.clear();
                open();
            }
            delay => later.start(delay, open),
        }
    };
    // Un appui ferme l'infobulle ouverte, ou renonce à celle qui allait s'ouvrir.
    let press = move |ev: &Event| {
        if !close_on_click {
        } else if popup.is_open() {
            popup.set(false, Change::from(Reason::Press, ev));
        } else {
            popup.cancel_pending(ev);
        }
    };
    render
        .slot("tooltip-trigger")
        .attrs([
            ("id", auto_id(MaybeProp::default())),
            ("data-trigger-disabled", mark(move || off.get())),
            (TOOLTIP_TRIGGER, mark(move || !off.get())),
            ("data-popup-open", mark(move || popup.open.get())),
        ])
        .on(ev::mouseover, over)
        .on(ev::mouseleave, move |_: MouseEvent| {
            on_nested.set_value(false);
            later.clear();
            pointer.set_value(String::new());
        })
        .on(ev::pointerenter, move |ev: PointerEvent| pointer.set_value(ev.pointer_type()))
        .on(ev::pointerdown, move |ev: PointerEvent| {
            pointer.set_value(ev.pointer_type());
            press(&ev);
        })
        .on(ev::click, move |ev: MouseEvent| press(&ev))
        .with(popup.trigger.capture())
}

#[component]
pub fn TooltipContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Top.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Center.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    const CLASS: &str = "cn-tooltip-content cn-tooltip-content-logical z-50 w-fit max-w-xs origin-(--transform-origin) bg-foreground text-background";
    const ARROW: &str = "cn-tooltip-arrow cn-tooltip-arrow-logical z-50 bg-foreground fill-foreground data-[side=bottom]:top-1 data-[side=left]:top-1/2! data-[side=left]:-right-1 data-[side=left]:-translate-y-1/2 data-[side=right]:top-1/2! data-[side=right]:-left-1 data-[side=right]:-translate-y-1/2 data-[side=top]:-bottom-2.5";
    let popup = expect_context::<TooltipContext>().popup;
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
        let children = children.clone();
        let inside = move || {
            view! {
                {children.map(|c| c())}
                <div
                    {..position.arrow.capture()}
                    aria-hidden="true"
                    data-open=move || flag(popup.open.get())
                    data-closed=move || flag(!popup.open.get())
                    data-side=move || position.side.get().as_str()
                    data-align=move || position.align.get().as_str()
                    data-uncentered=move || flag(position.uncentered.get())
                    data-instant=move || popup.instant.get()
                    class=ARROW
                ></div>
            }
            .into_any()
        };
        let surface = As::div().slot("tooltip-content").class(merged(CLASS, class));
        let surface = as_surface(popup, position, surface).view(Some(Box::new(inside)));
        positioner(popup, position, "isolate z-50", surface)
    }))
}

// ------------------------------------------------------------------ HoverCard

#[derive(Clone, Copy)]
struct HoverCardContext {
    popup: Popup,
    /// Ligne du déclencheur que le pointeur touchait à l'ouverture.
    line: StoredValue<Option<LinePoint>>,
}

#[component]
pub fn HoverCard(
    /// État imposé. Sans cette prop, la carte gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let popup = Popup::new(Controlled::new(move || open.get(), default_open, on_open_change));
    popup.on_change(move |open, change| instant_for(popup, open, &change));
    dismiss(popup, Dismiss::default());
    let line = StoredValue::new(None);
    Effect::new(move |_| {
        if !popup.mounted.get() {
            line.set_value(None);
        }
    });
    let context = HoverCardContext { popup, line };
    view! { <Provider value=context>{children.map(|c| c())}</Provider> }
}

#[component]
pub fn HoverCardTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace le lien rendu par défaut.
    #[prop(into, optional)]
    render: Option<As>,
    /// Attente avant l'ouverture, en millisecondes.
    #[prop(default = 600.0)]
    delay: f64,
    /// Attente avant la fermeture, en millisecondes.
    #[prop(default = 300.0)]
    close_delay: f64,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    use crate::overlay::hover::after;
    let HoverCardContext { popup, line } = expect_context::<HoverCardContext>();
    hover(
        popup,
        HoverOptions {
            open: after(delay),
            close: after(close_delay),
            leave: after(close_delay),
            ..HoverOptions::default()
        },
    );
    open_on_focus(popup, Signal::stored(true), delay, None);
    let note = move |ev: &MouseEvent| {
        if let Some(trigger) = popup.trigger.peek().filter(|_| !popup.is_open()) {
            line.set_value(LinePoint::on(&trigger, ev.client_x().into(), ev.client_y().into()));
        }
    };
    render
        .unwrap_or_else(As::a)
        .slot("hover-card-trigger")
        .class(own_class(class))
        .attrs([("id", auto_id(MaybeProp::default())), ("data-popup-open", mark(move || popup.open.get()))])
        .on(ev::focus, move |_: FocusEvent| line.set_value(None))
        .on(ev::mouseenter, move |ev: MouseEvent| note(&ev))
        .on(ev::mousemove, move |ev: MouseEvent| note(&ev))
        .with(popup.trigger.capture())
        .view(children)
}

#[component]
pub fn HoverCardContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Center.into())] align: Signal<Align>,
    #[prop(into, default = 4.0.into())] align_offset: Signal<f64>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    const CLASS: &str =
        "cn-hover-card-content cn-hover-card-content-logical z-50 origin-(--transform-origin) outline-hidden";
    let HoverCardContext { popup, line } = expect_context::<HoverCardContext>();
    let place = Place { side, align, side_offset, align_offset };
    let forwarded = Forwarded::new();
    forwarded.onto(popup.surface);
    forwarded.wrap(portal(popup, Some("hover-card-portal"), move || {
        let position = Position::new(
            popup.floating,
            popup.side,
            move || popup.trigger.get().map(|el| Anchor::Inline(el, line.get_value())),
            move || place.options(),
        );
        Effect::new(move |before: Option<bool>| {
            let open = popup.open.get();
            if open && before == Some(false) {
                position.refresh();
            }
            open
        });
        let children = children.clone().map(|c| -> Children { Box::new(move || c()) });
        let surface = As::div().slot("hover-card-content").class(merged(CLASS, class));
        positioner(popup, position, "isolate z-50", as_surface(popup, position, surface).view(children))
    }))
}
