//! Tiroir : panneau attaché à un bord de l'écran, que l'on referme en le faisant glisser.

use super::dialog::{DialogContext, Kind, close, description, keep_arrows, title, trigger};
use super::generated::DrawerSwipeHandle;
use crate::As;
use crate::behavior::{Controlled, flag};
use crate::overlay::drawer::{Drawer as Engine, Settings, close_on_back};
use crate::overlay::parts::merged;
use crate::overlay::{Forwarded, SnapPoint, SwipeDirection};
use leptos::context::Provider;
use leptos::prelude::*;

const OVERLAY: &str = "cn-drawer-overlay fixed inset-0 z-50 min-h-dvh opacity-[max(var(--drawer-overlay-min-opacity,0),calc(1-var(--drawer-swipe-progress)))] transition-opacity duration-450 ease-[cubic-bezier(0.32,0.72,0,1)] select-none data-ending-style:pointer-events-none data-ending-style:opacity-0 data-ending-style:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-snap-points:[--drawer-overlay-min-opacity:0.5] data-starting-style:opacity-0 data-swiping:duration-0 supports-[-webkit-touch-callout:none]:absolute";
const VIEWPORT: &str = "pointer-events-none fixed inset-0 z-50 select-none data-[modal=true]:pointer-events-auto";
const CONTENT: &str = "cn-drawer-content-base flex min-h-0 flex-1 flex-col overflow-hidden overscroll-contain rounded-[inherit] transition-opacity duration-300 ease-[cubic-bezier(0.45,1.005,0,1.005)] select-text group-data-nested-drawer-open/drawer-popup:opacity-0 group-data-nested-drawer-swiping/drawer-popup:opacity-100 group-data-swiping/drawer-popup:select-none";
const SURFACE: [&str; 12] = [
    // Base
    "cn-drawer-popup group/drawer-popup pointer-events-auto fixed z-50 m-(--drawer-inset,0px) flex h-(--drawer-content-height) max-h-(--drawer-content-max-height,none) min-h-0 w-(--drawer-content-width,auto) transform-[translate3d(var(--translate-x,0px),var(--translate-y,0px),0)_scale(var(--stack-scale))] flex-col transition-[transform,height,opacity,filter] duration-450 ease-[cubic-bezier(0.22,1,0.36,1)] will-change-transform outline-none select-none [interpolate-size:allow-keywords]",
    // Tiroirs imbriqués
    "data-nested-drawer-open:overflow-hidden data-nested-drawer-open:brightness-95",
    // Débord, visible quand le tiroir est tiré au-delà de son bord
    "after:pointer-events-none after:absolute after:bg-(--drawer-bleed-background,var(--color-popover)) data-[swipe-axis=x]:after:inset-y-0 data-[swipe-axis=x]:after:w-(--bleed) data-[swipe-axis=y]:after:inset-x-0 data-[swipe-axis=y]:after:h-(--bleed) data-[swipe-direction=down]:after:top-full data-[swipe-direction=left]:after:right-full data-[swipe-direction=right]:after:left-full data-[swipe-direction=up]:after:bottom-full",
    // Dimensions
    "[--drawer-content-height:var(--drawer-height,auto)] data-[swipe-axis=x]:[--drawer-content-width:75%] data-[swipe-axis=y]:[--drawer-content-max-height:calc(100dvh-6rem)] data-[swipe-axis=y]:data-snap-points:[--drawer-content-height:100dvh] data-[swipe-axis=x]:sm:[--drawer-content-width:24rem]",
    // Empilement
    "[--bleed:3rem] [--peek:1rem] [--stack-height:var(--drawer-frontmost-height,var(--drawer-height,0px))] [--stack-peek-offset:max(0px,calc((var(--nested-drawers)-var(--stack-progress))*var(--peek)))] [--stack-progress:clamp(0,var(--drawer-swipe-progress),1)] [--stack-scale-base:max(0,calc(1-(var(--nested-drawers)*var(--stack-step))))] [--stack-scale:clamp(0,calc(var(--stack-scale-base)+(var(--stack-step)*var(--stack-progress))),1)] [--stack-shrink:calc(1-var(--stack-scale))] [--stack-step:0.05]",
    // Transitions
    "data-ending-style:transform-(--closed-transform) data-ending-style:opacity-[0.9999] data-ending-style:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-nested-drawer-swiping:duration-0 data-ending-style:data-nested-drawer-swiping:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-starting-style:transform-(--closed-transform) data-swiping:duration-0 data-ending-style:data-swiping:duration-[calc(var(--drawer-swipe-strength)*400ms)]",
    // Tiroir vertical
    "data-[swipe-axis=y]:inset-x-0 data-[swipe-axis=y]:data-nested-drawer-open:h-(--stack-height)",
    // Tiroir horizontal
    "data-[swipe-axis=x]:inset-y-0 data-[swipe-axis=x]:flex-row",
    // Attaché en bas
    "data-[swipe-direction=down]:bottom-0 data-[swipe-direction=down]:origin-bottom data-[swipe-direction=down]:[--closed-transform:translate3d(0,calc(100%+var(--drawer-inset,0px)+2px),0)] data-[swipe-direction=down]:[--translate-y:calc(var(--drawer-snap-point-offset,0px)+var(--drawer-swipe-movement-y)-var(--stack-peek-offset)-(var(--stack-shrink)*var(--stack-height)))]",
    // Attaché en haut
    "data-[swipe-direction=up]:top-0 data-[swipe-direction=up]:origin-top data-[swipe-direction=up]:[--closed-transform:translate3d(0,calc(-100%-var(--drawer-inset,0px)-2px),0)] data-[swipe-direction=up]:[--translate-y:calc(var(--drawer-snap-point-offset,0px)+var(--drawer-swipe-movement-y)+var(--stack-peek-offset)+(var(--stack-shrink)*var(--stack-height)))]",
    // Attaché à gauche
    "data-[swipe-direction=left]:left-0 data-[swipe-direction=left]:origin-left data-[swipe-direction=left]:[--closed-transform:translate3d(calc(-100%-var(--drawer-inset,0px)-2px),0,0)] data-[swipe-direction=left]:[--translate-x:calc(var(--drawer-swipe-movement-x)+var(--stack-peek-offset)+(var(--stack-shrink)*100%))]",
    // Attaché à droite
    "data-[swipe-direction=right]:right-0 data-[swipe-direction=right]:origin-right data-[swipe-direction=right]:[--closed-transform:translate3d(calc(100%+var(--drawer-inset,0px)+2px),0,0)] data-[swipe-direction=right]:[--translate-x:calc(var(--drawer-swipe-movement-x)-var(--stack-peek-offset)-(var(--stack-shrink)*100%))]",
];

#[derive(Clone, Copy)]
struct DrawerContext {
    dialog: DialogContext,
    engine: Engine,
    handle: bool,
    has_points: Signal<bool>,
}

/// Panneau attaché à un bord de l'écran. On le referme en le faisant glisser vers ce bord.
#[component]
pub fn Drawer(
    /// État imposé. Sans cette prop, le tiroir gère son état lui-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page derrière le tiroir.
    #[prop(default = true)]
    modal: bool,
    /// Affiche une poignée au bord du tiroir.
    #[prop(optional)]
    show_swipe_handle: bool,
    /// Sens du geste qui referme le tiroir. C'est aussi le bord auquel il est attaché.
    #[prop(into, default = SwipeDirection::Down.into())]
    swipe_direction: Signal<SwipeDirection>,
    /// Hauteurs auxquelles le tiroir peut s'arrêter, de la plus basse à la plus haute.
    #[prop(into, default = Signal::stored(Vec::new()))]
    snap_points: Signal<Vec<SnapPoint>>,
    /// Palier imposé. `None` : aucun.
    #[prop(into, optional)]
    snap_point: Option<Signal<Option<SnapPoint>>>,
    /// Palier de départ. Par défaut, le premier.
    #[prop(into, optional)]
    default_snap_point: Option<SnapPoint>,
    #[prop(into, optional)] on_snap_point_change: Option<Callback<Option<SnapPoint>>>,
    /// Un geste rapide n'avance que d'un palier à la fois.
    #[prop(optional)]
    snap_to_sequential_points: bool,
    /// Un appui en dehors du tiroir le laisse ouvert.
    #[prop(optional)]
    disable_pointer_dismissal: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let kind = Kind::Drawer { sticky: disable_pointer_dismissal };
    let dialog = DialogContext::new(open, default_open, on_open_change, modal, kind);
    let first = default_snap_point.or_else(|| snap_points.with_untracked(|points| points.first().copied()));
    let settings = Settings {
        direction: swipe_direction,
        points: snap_points,
        sequential: snap_to_sequential_points,
        active: Controlled::new(move || snap_point.map(|point| point.get()), first, on_snap_point_change),
        default: first,
    };
    let engine = Engine::new(dialog.popup, dialog.backdrop, dialog.nested, dialog.drawers_above.into(), settings);
    close_on_back(dialog.popup, Signal::derive(move || dialog.above.get() == 0));
    let context = DrawerContext {
        dialog,
        engine,
        handle: show_swipe_handle,
        has_points: Signal::derive(move || snap_points.with(|points| !points.is_empty())),
    };
    view! {
        <Provider value=dialog>
            <Provider value=engine>
                <Provider value=context>{children.map(|c| c())}</Provider>
            </Provider>
        </Provider>
    }
}

#[component]
pub fn DrawerTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple [`button_as`](crate::button_as) pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    trigger(render, class, "drawer-trigger", disabled).view(children)
}

/// Bouton qui ferme le tiroir, à placer dans [`DrawerContent`].
#[component]
pub fn DrawerClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    close(render, class, "drawer-close").view(children)
}

#[component]
pub fn DrawerContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let context = expect_context::<DrawerContext>();
    let forwarded = Forwarded::new();
    forwarded.onto(context.dialog.popup.surface);
    let class = Signal::derive(move || crate::cn!(SURFACE.join(" "), class.get().unwrap_or_default()));
    forwarded.wrap(context.dialog.portal("drawer-portal", move || {
        context.engine.follow_surface();
        view! {
            {context.dialog.modal.then(|| context.overlay())}
            {context.viewport(class, children.clone())}
        }
        .into_any()
    }))
}

impl DrawerContext {
    /// Un tiroir ouvert depuis une autre fenêtre partage l'arrière-plan de celle-ci.
    fn overlay(self) -> Option<AnyView> {
        let popup = self.dialog.popup;
        (!self.dialog.nested).then(|| {
            view! {
                <div
                    data-slot="drawer-overlay"
                    role="presentation"
                    data-snap-points=move || flag(self.has_points.get())
                    data-open=move || flag(popup.open.get())
                    data-closed=move || flag(!popup.open.get())
                    data-starting-style=move || popup.is_starting()
                    data-ending-style=move || popup.is_ending()
                    class=OVERLAY
                    style="user-select:none;-webkit-user-select:none;--drawer-swipe-progress:0;--drawer-swipe-strength:1"
                    style:pointer-events=move || (!popup.open.get()).then_some("none")
                    {..self.dialog.backdrop.capture()}
                ></div>
            }
            .into_any()
        })
    }

    /// Zone qui couvre l'écran et suit les gestes autour du tiroir.
    fn viewport(self, class: Signal<String>, children: Option<ChildrenFn>) -> AnyView {
        let popup = self.dialog.popup;
        view! {
            <div
                {..self.engine.viewport.capture()}
                data-slot="drawer-viewport"
                role="presentation"
                data-modal=if self.dialog.modal { "true" } else { "false" }
                data-open=move || flag(popup.open.get())
                data-closed=move || flag(!popup.open.get())
                data-nested=flag(self.dialog.nested)
                data-starting-style=move || popup.is_starting()
                data-ending-style=move || popup.is_ending()
                class=VIEWPORT
                style:pointer-events=move || (!popup.open.get()).then_some("none")
            >
                {self.surface(class, children)}
            </div>
        }
        .into_any()
    }

    fn surface(self, class: Signal<String>, children: Option<ChildrenFn>) -> AnyView {
        let Self { dialog, engine, .. } = self;
        let popup = dialog.popup;
        let surface = view! {
            <div
                {..popup.surface.capture()}
                {..popup.floating.capture()}
                data-slot="drawer-popup"
                id=popup.surface_id
                role="dialog"
                tabindex="-1"
                data-base-ui-focusable=""
                aria-labelledby=popup.title_id
                aria-describedby=popup.description_id
                data-open=move || flag(popup.open.get())
                data-closed=move || flag(!popup.open.get())
                data-starting-style=move || popup.is_starting()
                data-ending-style=move || popup.is_ending()
                data-nested=flag(dialog.nested)
                data-nested-drawer-open=move || flag(engine.above.get() > 0)
                data-nested-drawer-swiping=move || flag(engine.child_swiping.get())
                data-swiping=move || flag(engine.swiping.get())
                data-swipe-direction=move || engine.direction.get().as_str()
                data-swipe-axis=move || if engine.direction.get().is_vertical() { "y" } else { "x" }
                data-snap-points=move || flag(self.has_points.get())
                data-expanded=move || flag(engine.is_expanded())
                class=move || class.get()
                on:keydown=keep_arrows
            >
                {self.handle.then(|| view! { <DrawerSwipeHandle /> })}
                <div data-slot="drawer-content" data-drawer-content="" class=CONTENT>
                    {children.map(|c| c())}
                </div>
            </div>
        };
        dialog.focus_inside(Some(popup.surface), surface.into_any())
    }
}

#[component]
pub fn DrawerTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    title(merged("cn-drawer-title cn-font-heading", class), "drawer-title", children)
}

#[component]
pub fn DrawerDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    description(merged("cn-drawer-description text-balance", class), "drawer-description", children)
}
