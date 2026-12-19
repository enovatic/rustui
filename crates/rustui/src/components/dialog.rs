//! Fenêtres modales : Dialog, AlertDialog et Sheet partagent la même mécanique.

use super::button::{Button, button_as};
use super::generated::{ButtonSize, ButtonVariant};
use crate::As;
use crate::behavior::{Controlled, flag};
use crate::icons::{Icon, lucide};
use crate::overlay::parts::{as_button, as_close, as_trigger, describes, merged, own_class, toggle_on_click};
use crate::overlay::{
    Dismiss, Focus, Forwarded, Outside, Popup, Press, Restore, Side, Slot, dismiss, focus_scope, inner_backdrop, portal,
};
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, KeyboardEvent, MouseEvent, TouchEvent};

/// Ce qui distingue les fenêtres entre elles.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Plain,
    /// Exige une réponse : un clic à l'extérieur ne la ferme pas.
    Alert,
    Drawer {
        /// Un appui à l'extérieur la laisse ouverte.
        sticky: bool,
    },
}

impl Kind {
    fn closes_outside(self) -> bool {
        matches!(self, Self::Plain | Self::Drawer { sticky: false })
    }
}

#[derive(Clone, Copy)]
pub(super) struct DialogContext {
    pub popup: Popup,
    pub modal: bool,
    kind: Kind,
    pub nested: bool,
    pub backdrop: Slot,
    inner: Slot,
    /// Fenêtres ouvertes par-dessus celle-ci.
    pub above: RwSignal<usize>,
    /// Tiroirs parmi elles.
    pub drawers_above: RwSignal<usize>,
}

impl DialogContext {
    pub fn new(
        open: MaybeProp<bool>,
        default_open: bool,
        on_open_change: Option<Callback<bool>>,
        modal: bool,
        kind: Kind,
    ) -> Self {
        let popup = Popup::new(Controlled::new(move || open.get(), default_open, on_open_change));
        let parent = use_context::<DialogContext>();
        let context = Self {
            popup,
            modal,
            kind,
            nested: parent.is_some(),
            backdrop: Slot::new(),
            inner: Slot::new(),
            above: RwSignal::new(0),
            drawers_above: RwSignal::new(0),
        };
        let is_drawer = matches!(kind, Kind::Drawer { .. });
        if let Some(parent) = parent {
            Effect::new(move |_| {
                let open = popup.open.get();
                let drawers = context.drawers_above.get() + usize::from(is_drawer);
                parent.above.set(if open { context.above.get() + 1 } else { 0 });
                parent.drawers_above.set(if open { drawers } else { 0 });
            });
            on_cleanup(move || {
                parent.above.try_set(0);
                parent.drawers_above.try_set(0);
            });
        }
        Effect::new(move |_| popup.escape.set(context.above.get() == 0));
        popup.lock_scroll(move || modal && popup.open.get());
        dismiss(
            popup,
            Dismiss {
                mouse: Press::Intentional,
                touch: if is_drawer && !modal { Press::Sloppy } else { Press::Intentional },
                accepts: Some(Callback::new(move |ev: Outside| context.accepts_outside(&ev))),
                outside: kind.closes_outside(),
            },
        );
        context
    }

    /// Seul un appui sur l'arrière-plan ferme une fenêtre modale.
    fn accepts_outside(self, ev: &Event) -> bool {
        if ev.dyn_ref::<MouseEvent>().is_some_and(|ev| ev.button() != 0)
            || ev.dyn_ref::<TouchEvent>().is_some_and(|ev| ev.touches().length() != 1)
            || self.above.get_untracked() != 0
        {
            return false;
        }
        if !self.modal {
            return true;
        }
        let Some(target) = crate::overlay::dom::target_of(ev) else { return false };
        let is = |slot: Slot| slot.peek().is_some_and(|el| *el == target);
        let surrounds = self.popup.surface.peek().is_some_and(|el| target.contains(Some(&el)));
        is(self.inner) || is(self.backdrop) || (surrounds && !target.has_attribute("data-base-ui-portal"))
    }

    pub fn portal(self, data_slot: &'static str, content: impl Fn() -> AnyView + Send + Sync + 'static) -> AnyView {
        let popup = self.popup;
        portal(popup, Some(data_slot), move || {
            let inner = self.modal.then(|| inner_backdrop(popup, self.inner, None));
            view! {
                {inner}
                {content()}
            }
            .into_any()
        })
    }

    fn overlay(self, data_slot: &'static str, class: Signal<String>) -> Option<AnyView> {
        let popup = self.popup;
        (!self.nested).then(|| {
            view! {
                <div
                    data-slot=data_slot
                    role="presentation"
                    data-open=move || flag(popup.open.get())
                    data-closed=move || flag(!popup.open.get())
                    data-starting-style=move || popup.is_starting()
                    data-ending-style=move || popup.is_ending()
                    class=move || class.get()
                    style="user-select:none;-webkit-user-select:none"
                    {..self.backdrop.capture()}
                ></div>
            }
            .into_any()
        })
    }

    /// La fenêtre elle-même, avec la gestion du focus.
    fn window(self, window: Window, children: AnyView) -> AnyView {
        let popup = self.popup;
        let Window { data_slot, class, side, size } = window;
        let surface = view! {
            <div
                {..popup.surface.capture()}
                {..popup.floating.capture()}
                data-slot=data_slot
                id=popup.surface_id
                role=if self.kind == Kind::Alert { "alertdialog" } else { "dialog" }
                tabindex="-1"
                data-base-ui-focusable=""
                aria-labelledby=popup.title_id
                aria-describedby=popup.description_id
                data-open=move || flag(popup.open.get())
                data-closed=move || flag(!popup.open.get())
                data-starting-style=move || popup.is_starting()
                data-ending-style=move || popup.is_ending()
                data-nested=flag(self.nested)
                data-nested-dialog-open=move || flag(self.above.get() > 0)
                data-side=move || side.map(|side| side.get().as_str())
                data-size=move || size.map(|size| size.get().as_str())
                class=move || class.get()
                style=move || format!("--nested-dialogs:{}", self.above.get())
                on:keydown=keep_arrows
            >
                {children}
            </div>
        }
        .into_any();
        self.focus_inside(None, surface)
    }

    /// Retient le focus dans la fenêtre. `first` le reçoit à l'ouverture, à la place du premier élément accessible.
    pub fn focus_inside(self, first: Option<Slot>, surface: AnyView) -> AnyView {
        let popup = self.popup;
        let focus = Focus {
            modal: Signal::stored(self.modal),
            disabled: Signal::derive(move || !popup.mounted.get()),
            target: first,
            close_on_focus_out: self.kind.closes_outside(),
            restore: Restore::Surface,
            ..Focus::default()
        };
        focus_scope(popup, focus, surface)
    }
}

struct Window {
    data_slot: &'static str,
    class: Signal<String>,
    side: Option<Signal<Side>>,
    size: Option<Signal<AlertDialogContentSize>>,
}

/// Les flèches tapées dans une fenêtre ne pilotent pas la liste ou les onglets qui l'ont ouverte.
pub(super) fn keep_arrows(ev: KeyboardEvent) {
    if matches!(ev.key().as_str(), "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Home" | "End") {
        ev.stop_propagation();
    }
}

pub(super) fn trigger(
    render: Option<As>,
    class: MaybeProp<String>,
    data_slot: &'static str,
    disabled: MaybeProp<bool>,
) -> As {
    let popup = expect_context::<DialogContext>().popup;
    let render = render.unwrap_or_else(As::button).slot(data_slot).class(own_class(class));
    let render = as_button(render, Signal::derive(move || disabled.get().unwrap_or(false)));
    as_trigger(popup, render, "dialog")
        .attr("data-base-ui-click-trigger", "")
        .on(ev::click, move |ev: MouseEvent| toggle_on_click(popup, &ev, true))
}

pub(super) fn close(render: Option<As>, class: MaybeProp<String>, data_slot: &'static str) -> As {
    let popup = expect_context::<DialogContext>().popup;
    as_close(popup, render.unwrap_or_else(As::button).slot(data_slot).class(own_class(class)))
}

/// Croix en haut de la fenêtre.
fn corner_close(popup: Popup, data_slot: &'static str, class: &'static str) -> AnyView {
    let children = || {
        view! {
            <Icon icon=lucide::XICON />
            <span class="sr-only">"Close"</span>
        }
        .into_any()
    };
    let button = button_as(ButtonVariant::Ghost, ButtonSize::IconSm).with_class(class).slot(data_slot);
    as_close(popup, button).view(Some(Box::new(children)))
}

pub(super) fn title(class: Signal<String>, data_slot: &'static str, children: Option<Children>) -> AnyView {
    let id = describes(expect_context::<DialogContext>().popup.title_id);
    view! { <h2 id=id data-slot=data_slot class=move || class.get()>{children.map(|c| c())}</h2> }.into_any()
}

pub(super) fn description(class: Signal<String>, data_slot: &'static str, children: Option<Children>) -> AnyView {
    let id = describes(expect_context::<DialogContext>().popup.description_id);
    view! { <p id=id data-slot=data_slot class=move || class.get()>{children.map(|c| c())}</p> }.into_any()
}

// ------------------------------------------------------------------ Dialog

#[component]
pub fn Dialog(
    /// État imposé. Sans cette prop, la fenêtre gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page derrière la fenêtre.
    #[prop(default = true)]
    modal: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = DialogContext::new(open, default_open, on_open_change, modal, Kind::Plain);
    view! { <Provider value=context>{children.map(|c| c())}</Provider> }
}

#[component]
pub fn DialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple [`button_as`] pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    trigger(render, class, "dialog-trigger", disabled).view(children)
}

/// Bouton qui ferme la fenêtre, à placer dans [`DialogContent`].
#[component]
pub fn DialogClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    close(render, class, "dialog-close").view(children)
}

#[component]
pub fn DialogContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Affiche la croix de fermeture.
    #[prop(default = true)]
    show_close_button: bool,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    const CLASS: &str =
        "cn-dialog-content fixed top-1/2 left-1/2 z-50 w-full -translate-x-1/2 -translate-y-1/2 outline-none";
    let context = expect_context::<DialogContext>();
    let forwarded = Forwarded::new();
    forwarded.onto(context.popup.surface);
    forwarded.wrap(context.portal("dialog-portal", move || {
        let window = Window { data_slot: "dialog-content", class: merged(CLASS, class), side: None, size: None };
        let children = children.clone();
        let inside = view! {
            {children.map(|c| c())}
            {show_close_button.then(|| corner_close(context.popup, "dialog-close", "cn-dialog-close"))}
        };
        view! {
            {context.overlay("dialog-overlay", Signal::stored("cn-dialog-overlay fixed inset-0 isolate z-50".into()))}
            {context.window(window, inside.into_any())}
        }
        .into_any()
    }))
}

#[component]
pub fn DialogFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Ajoute un bouton « Close » à la fin.
    #[prop(optional)]
    show_close_button: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    const CLASS: &str = "cn-dialog-footer flex flex-col-reverse gap-2 sm:flex-row sm:justify-end";
    let class = merged(CLASS, class);
    let button = move || {
        let popup = expect_context::<DialogContext>().popup;
        let button = button_as(ButtonVariant::Outline, ButtonSize::Default).slot("button");
        as_close(popup, button).view(Some(Box::new(|| "Close".into_any())))
    };
    view! {
        <div data-slot="dialog-footer" class=move || class.get()>
            {children.map(|c| c())}
            {show_close_button.then(button)}
        </div>
    }
}

#[component]
pub fn DialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    title(merged("cn-dialog-title cn-font-heading", class), "dialog-title", children)
}

#[component]
pub fn DialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    description(merged("cn-dialog-description", class), "dialog-description", children)
}

// ------------------------------------------------------------------ AlertDialog

/// Fenêtre qui exige une réponse : un clic à l'extérieur ne la ferme pas.
#[component]
pub fn AlertDialog(
    /// État imposé. Sans cette prop, la fenêtre gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = DialogContext::new(open, default_open, on_open_change, true, Kind::Alert);
    view! { <Provider value=context>{children.map(|c| c())}</Provider> }
}

#[component]
pub fn AlertDialogTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple [`button_as`] pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    trigger(render, class, "alert-dialog-trigger", disabled).view(children)
}

/// Valeurs de `AlertDialogContentSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlertDialogContentSize {
    #[default]
    Default,
    Sm,
}

impl AlertDialogContentSize {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Sm];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

#[component]
pub fn AlertDialogContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: Signal<AlertDialogContentSize>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    const CLASS: &str = "cn-alert-dialog-content group/alert-dialog-content fixed top-1/2 left-1/2 z-50 grid w-full -translate-x-1/2 -translate-y-1/2 outline-none";
    const OVERLAY: &str = "cn-alert-dialog-overlay fixed inset-0 isolate z-50";
    let context = expect_context::<DialogContext>();
    let forwarded = Forwarded::new();
    forwarded.onto(context.popup.surface);
    forwarded.wrap(context.portal("alert-dialog-portal", move || {
        let window =
            Window { data_slot: "alert-dialog-content", class: merged(CLASS, class), side: None, size: Some(size) };
        let children = children.clone();
        view! {
            {context.overlay("alert-dialog-overlay", Signal::stored(OVERLAY.into()))}
            {context.window(window, children.map(|c| c()).into_any())}
        }
        .into_any()
    }))
}

#[component]
pub fn AlertDialogTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    title(merged("cn-alert-dialog-title cn-font-heading", class), "alert-dialog-title", children)
}

#[component]
pub fn AlertDialogDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    description(merged("cn-alert-dialog-description", class), "alert-dialog-description", children)
}

/// Bouton d'action. Il ne ferme pas la fenêtre de lui-même : c'est à l'action de le décider.
#[component]
pub fn AlertDialogAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<ButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged("cn-alert-dialog-action", class);
    view! {
        <Button data_slot="alert-dialog-action" class=class variant=variant size=size disabled=disabled>
            {children.map(|c| c())}
        </Button>
    }
}

/// Bouton qui referme la fenêtre sans rien faire.
#[component]
pub fn AlertDialogCancel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Default)] size: ButtonSize,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged("cn-alert-dialog-cancel", class);
    let popup = expect_context::<DialogContext>().popup;
    as_close(popup, button_as(variant, size).slot("alert-dialog-cancel").class(class)).view(children)
}

// ------------------------------------------------------------------ Sheet

/// Panneau modal attaché à un bord de l'écran.
#[component]
pub fn Sheet(
    /// État imposé. Sans cette prop, le panneau gère son état lui-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page derrière le panneau.
    #[prop(default = true)]
    modal: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = DialogContext::new(open, default_open, on_open_change, modal, Kind::Plain);
    view! { <Provider value=context>{children.map(|c| c())}</Provider> }
}

#[component]
pub fn SheetTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple [`button_as`] pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    trigger(render, class, "sheet-trigger", disabled).view(children)
}

/// Bouton qui ferme le panneau, à placer dans [`SheetContent`].
#[component]
pub fn SheetClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    close(render, class, "sheet-close").view(children)
}

#[component]
pub fn SheetContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Bord de l'écran d'où vient le panneau.
    #[prop(into, default = Side::Right.into())]
    side: Signal<Side>,
    /// Affiche la croix de fermeture.
    #[prop(default = true)]
    show_close_button: bool,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    const CLASS: &str = "cn-sheet-content data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:data-ending-style:translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] data-[side=right]:data-ending-style:translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem]";
    const OVERLAY: &str = "cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0";
    let context = expect_context::<DialogContext>();
    let forwarded = Forwarded::new();
    forwarded.onto(context.popup.surface);
    forwarded.wrap(context.portal("sheet-portal", move || {
        let window = Window { data_slot: "sheet-content", class: merged(CLASS, class), side: Some(side), size: None };
        let children = children.clone();
        let inside = view! {
            {children.map(|c| c())}
            {show_close_button.then(|| corner_close(context.popup, "sheet-close", "cn-sheet-close"))}
        };
        view! {
            {context.overlay("sheet-overlay", Signal::stored(OVERLAY.into()))}
            {context.window(window, inside.into_any())}
        }
        .into_any()
    }))
}

#[component]
pub fn SheetTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    title(merged("cn-sheet-title cn-font-heading", class), "sheet-title", children)
}

#[component]
pub fn SheetDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    description(merged("cn-sheet-description", class), "sheet-description", children)
}
