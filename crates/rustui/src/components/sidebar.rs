//! Barre latérale : panneau repliable, tiroir sur petit écran, raccourci Ctrl+B.

use super::{
    Button, ButtonSize, ButtonVariant, Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle,
    SidebarMenuButtonSize, SidebarMenuButtonVariant, Skeleton, Tooltip, TooltipContent, TooltipTrigger,
    sidebar_menu_button_variants,
};
use crate::behavior::{Controlled, flag, in_browser, use_is_mobile};
use crate::icons::{Icon, lucide};
use crate::overlay::parts::merged;
use crate::overlay::{Align, Forwarded, Side, Slot};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;

const WIDTH: &str = "16rem";
const WIDTH_MOBILE: &str = "18rem";
const WIDTH_ICON: &str = "3rem";
const SHORTCUT: &str = "b";
/// L'application peut lire ce cookie côté serveur, pour rendre la barre telle qu'on l'a laissée.
const COOKIE: &str = "sidebar_state";
const COOKIE_MAX_AGE: u32 = 60 * 60 * 24 * 7;

/// État et commandes de la barre, donnés par [`use_sidebar`].
#[derive(Clone, Copy)]
pub struct SidebarHandle {
    open: Controlled<bool>,
    open_mobile: RwSignal<bool>,
    is_mobile: Signal<bool>,
}

impl SidebarHandle {
    /// Ouverte sur grand écran. Le tiroir des petits écrans a son propre état.
    pub fn open(self) -> Signal<bool> {
        Signal::derive(move || self.open.get())
    }

    /// Ouvre ou replie la barre, et retient le choix pendant une semaine dans le cookie `sidebar_state`.
    pub fn set_open(self, open: bool) {
        self.open.set(open);
        if in_browser() {
            let cookie = format!("{COOKIE}={open}; path=/; max-age={COOKIE_MAX_AGE}");
            let _ = js_sys::Reflect::set(&document(), &"cookie".into(), &cookie.into());
        }
    }

    pub fn open_mobile(self) -> RwSignal<bool> {
        self.open_mobile
    }

    /// La fenêtre fait moins de 768 pixels de large : la barre devient un tiroir.
    pub fn is_mobile(self) -> Signal<bool> {
        self.is_mobile
    }

    /// Ouvre ou ferme la barre, ou le tiroir sur petit écran.
    pub fn toggle(self) {
        if self.is_mobile.get_untracked() {
            self.open_mobile.update(|open| *open = !*open);
        } else {
            self.set_open(!self.open.get_untracked());
        }
    }
}

/// État de la barre latérale, pour tout composant placé dans un [`SidebarProvider`].
pub fn use_sidebar() -> SidebarHandle {
    use_context().expect("use_sidebar doit être appelé dans un SidebarProvider")
}

/// Contient la barre et la page. Sans hauteur donnée, il occupe toute la fenêtre.
#[component]
pub fn SidebarProvider(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = true)] default_open: bool,
    /// État imposé. Sans cette prop, la barre gère son état elle-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Largeur de la barre ouverte, `16rem` sinon.
    #[prop(into, optional)]
    width: MaybeProp<String>,
    /// Largeur de la barre réduite aux icônes, `3rem` sinon.
    #[prop(into, optional)]
    width_icon: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let sidebar = SidebarHandle {
        open: Controlled::new(move || open.get(), default_open, on_open_change),
        open_mobile: RwSignal::new(false),
        is_mobile: use_is_mobile(),
    };
    Effect::new(move |_| {
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            if ev.key() == SHORTCUT && (ev.meta_key() || ev.ctrl_key()) {
                ev.prevent_default();
                sidebar.toggle();
            }
        });
        on_cleanup(move || keys.remove());
    });
    let style = move || {
        let (width, icon) = (width.get(), width_icon.get());
        format!(
            "--sidebar-width:{};--sidebar-width-icon:{}",
            width.as_deref().unwrap_or(WIDTH),
            icon.as_deref().unwrap_or(WIDTH_ICON)
        )
    };
    view! {
        <Provider value=sidebar>
            <div
                data-slot="sidebar-wrapper"
                style=style
                class=move || {
                    cn!(
                        "group/sidebar-wrapper flex min-h-svh w-full has-data-[variant=inset]:bg-sidebar",
                        class.get().unwrap_or_default()
                    )
                }
            >
                {children.map(|c| c())}
            </div>
        </Provider>
    }
}

/// Aspect de la barre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    /// Collée au bord, séparée de la page par un filet.
    #[default]
    Sidebar,
    /// Détachée du bord, comme une carte.
    Floating,
    /// La page, rendue par [`SidebarInset`](super::SidebarInset), devient une carte posée sur le fond de la barre.
    Inset,
}

impl SidebarVariant {
    pub const ALL: &'static [Self] = &[Self::Sidebar, Self::Floating, Self::Inset];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar",
            Self::Floating => "floating",
            Self::Inset => "inset",
        }
    }
}

/// Ce que devient la barre quand on la replie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarCollapsible {
    /// Sort de l'écran.
    #[default]
    Offcanvas,
    /// Se réduit à ses icônes.
    Icon,
    /// Reste toujours ouverte, petits écrans compris.
    None,
}

impl SidebarCollapsible {
    pub const ALL: &'static [Self] = &[Self::Offcanvas, Self::Icon, Self::None];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Offcanvas => "offcanvas",
            Self::Icon => "icon",
            Self::None => "none",
        }
    }
}

/// Panneau de la barre. Les attributs reçus vont sur le panneau, pas sur l'espace qu'il réserve.
#[component]
pub fn Sidebar(
    /// Classes du panneau : `absolute h-full` le garde dans un cadre plus petit que la fenêtre.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Bord de l'écran, gauche ou droit.
    #[prop(into, default = Side::Left.into())]
    side: Signal<Side>,
    #[prop(into, optional)] variant: MaybeProp<SidebarVariant>,
    #[prop(default = SidebarCollapsible::Offcanvas)] collapsible: SidebarCollapsible,
    children: ChildrenFn,
) -> impl IntoView {
    let sidebar = use_sidebar();
    if collapsible == SidebarCollapsible::None {
        const FIXED: &str = "flex h-full w-(--sidebar-width) flex-col bg-sidebar text-sidebar-foreground";
        return view! {
            <div data-slot="sidebar" class=move || cn!(FIXED, class.get().unwrap_or_default())>
                {children()}
            </div>
        }
        .into_any();
    }
    let container = Slot::new();
    let forwarded = Forwarded::new();
    forwarded.onto(container);
    let variant = Signal::derive(move || variant.get().unwrap_or_default());
    let drawer = {
        let children = children.clone();
        move || {
            let children = StoredValue::new(children.clone());
            view! {
                <Sheet open=sidebar.open_mobile on_open_change=move |open: bool| sidebar.open_mobile.set(open)>
                    <SheetContent
                        class="w-(--sidebar-width) bg-sidebar p-0 text-sidebar-foreground [&>button]:hidden"
                        side=side
                        attr:data-sidebar="sidebar"
                        attr:data-slot="sidebar"
                        attr:data-mobile="true"
                        attr:style=format!("--sidebar-width:{WIDTH_MOBILE}")
                    >
                        <SheetHeader class="sr-only">
                            <SheetTitle>"Sidebar"</SheetTitle>
                            <SheetDescription>"Displays the mobile sidebar."</SheetDescription>
                        </SheetHeader>
                        <div class="flex h-full w-full flex-col">{children.with_value(|children| children())}</div>
                    </SheetContent>
                </Sheet>
            }
            .into_any()
        }
    };
    let panel = move || {
        let state = move || if sidebar.open.get() { "expanded" } else { "collapsed" };
        let spaced = move || variant.get() != SidebarVariant::Sidebar;
        view! {
            <div
                class="group peer hidden text-sidebar-foreground md:block"
                data-state=state
                data-collapsible=move || if sidebar.open.get() { "" } else { collapsible.as_str() }
                data-variant=move || variant.get().as_str()
                data-side=move || side.get().as_str()
                data-slot="sidebar"
            >
                <div
                    data-slot="sidebar-gap"
                    class=move || {
                        cn!(
                            "cn-sidebar-gap relative w-(--sidebar-width) bg-transparent",
                            "group-data-[collapsible=offcanvas]:w-0",
                            "group-data-[side=right]:rotate-180",
                            if spaced() {
                                "group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4)))]"
                            } else {
                                "group-data-[collapsible=icon]:w-(--sidebar-width-icon)"
                            }
                        )
                    }
                ></div>
                <div
                    data-slot="sidebar-container"
                    data-side=move || side.get().as_str()
                    class=move || {
                        cn!(
                            "fixed inset-y-0 z-10 hidden h-svh w-(--sidebar-width) transition-[left,right,width] duration-200 ease-linear data-[side=left]:left-0 data-[side=left]:group-data-[collapsible=offcanvas]:left-[calc(var(--sidebar-width)*-1)] data-[side=right]:right-0 data-[side=right]:group-data-[collapsible=offcanvas]:right-[calc(var(--sidebar-width)*-1)] md:flex",
                            if spaced() {
                                "p-2 group-data-[collapsible=icon]:w-[calc(var(--sidebar-width-icon)+(--spacing(4))+2px)]"
                            } else {
                                "group-data-[collapsible=icon]:w-(--sidebar-width-icon) group-data-[side=left]:border-r group-data-[side=right]:border-l"
                            },
                            class.get().unwrap_or_default()
                        )
                    }
                    {..container.capture()}
                >
                    <div data-sidebar="sidebar" data-slot="sidebar-inner" class="cn-sidebar-inner flex size-full flex-col">
                        {children()}
                    </div>
                </div>
            </div>
        }
        .into_any()
    };
    let shown = move || if sidebar.is_mobile.get() { drawer() } else { panel() };
    forwarded.wrap(view! { {shown} }.into_any()).into_any()
}

/// Bouton qui ouvre et replie la barre.
#[component]
pub fn SidebarTrigger(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let sidebar = use_sidebar();
    view! {
        <Button
            data_slot="sidebar-trigger"
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class=merged("cn-sidebar-trigger", class)
            attr:data-sidebar="trigger"
            on:click=move |_| sidebar.toggle()
        >
            <Icon icon=lucide::PANEL_LEFT_ICON class="cn-rtl-flip" />
            <span class="sr-only">"Toggle Sidebar"</span>
        </Button>
    }
}

/// Bord de la barre, sur lequel cliquer pour l'ouvrir ou la replier à la souris.
#[component]
pub fn SidebarRail(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let sidebar = use_sidebar();
    view! {
        <button
            data-sidebar="rail"
            data-slot="sidebar-rail"
            aria-label="Toggle Sidebar"
            tabindex="-1"
            title="Toggle Sidebar"
            class=move || {
                cn!(
                    "cn-sidebar-rail absolute inset-y-0 z-20 hidden w-4 transition-all ease-linear group-data-[side=left]:-right-4 group-data-[side=right]:left-0 after:absolute after:inset-y-0 after:start-1/2 after:w-[2px] sm:flex ltr:-translate-x-1/2 rtl:-translate-x-1/2",
                    "in-data-[side=left]:cursor-w-resize in-data-[side=right]:cursor-e-resize",
                    "[[data-side=left][data-state=collapsed]_&]:cursor-e-resize [[data-side=right][data-state=collapsed]_&]:cursor-w-resize",
                    "group-data-[collapsible=offcanvas]:translate-x-0 group-data-[collapsible=offcanvas]:after:left-full hover:group-data-[collapsible=offcanvas]:bg-sidebar",
                    "[[data-side=left][data-collapsible=offcanvas]_&]:-right-2",
                    "[[data-side=right][data-collapsible=offcanvas]_&]:-left-2", class.get().unwrap_or_default()
                )
            }
            on:click=move |_| sidebar.toggle()
        ></button>
    }
}

/// Apparence d'une entrée de menu, à passer à la prop `render` d'un déclencheur.
pub fn sidebar_menu_button_as(variant: SidebarMenuButtonVariant, size: SidebarMenuButtonSize) -> As {
    As::button()
        .base(Signal::stored(sidebar_menu_button_variants(Some(variant), Some(size))))
        .attr("data-sidebar", "menu-button")
        .attr("data-size", size.as_str())
}

/// Apparence d'une action de menu, à passer à la prop `render` d'un déclencheur.
/// Avec `show_on_hover`, elle n'apparaît qu'au survol de la ligne, sauf sur petit écran.
pub fn sidebar_menu_action_as(show_on_hover: bool) -> As {
    const ACTION: &str = "cn-sidebar-menu-action flex items-center justify-center outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 md:after:hidden [&>svg]:shrink-0";
    const ON_HOVER: &str = "group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 peer-data-active/menu-button:text-sidebar-accent-foreground aria-expanded:opacity-100 md:opacity-0";
    let class = cn!(ACTION, if show_on_hover { ON_HOVER } else { "" });
    As::button().base(Signal::stored(class.to_string())).attr("data-sidebar", "menu-action")
}

/// Apparence d'un titre de groupe, à passer à la prop `render` d'un déclencheur qui replie le groupe.
pub fn sidebar_group_label_as() -> As {
    const LABEL: &str = "cn-sidebar-group-label flex shrink-0 items-center outline-hidden [&>svg]:shrink-0";
    As::button().slot("sidebar-group-label").base(Signal::stored(LABEL.to_string())).attr("data-sidebar", "group-label")
}

/// Entrée de menu. Pour une entrée qui ouvre un menu déroulant, voir [`sidebar_menu_button_as`].
#[component]
pub fn SidebarMenuButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<SidebarMenuButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<SidebarMenuButtonSize>,
    /// Page affichée.
    #[prop(into, optional)]
    is_active: MaybeProp<bool>,
    /// Nom affiché au survol quand la barre est réduite aux icônes.
    #[prop(into, optional)]
    tooltip: Option<String>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let sidebar = use_sidebar();
    let surface = render
        .unwrap_or_else(As::button)
        .slot("sidebar-menu-button")
        .class(Signal::derive(move || {
            cn!(sidebar_menu_button_variants(variant.get(), size.get()), class.get().unwrap_or_default())
        }))
        .attrs([
            ("data-sidebar", Signal::stored(Some("menu-button".to_string()))),
            ("data-size", Signal::derive(move || Some(size.get().unwrap_or_default().as_str().to_string()))),
            ("data-active", Signal::derive(move || flag(is_active.get().unwrap_or(false)).map(str::to_string))),
        ]);
    let Some(tooltip) = tooltip else { return surface.view(children) };
    let tooltip = StoredValue::new(tooltip);
    let hidden = move || flag(sidebar.open.get() || sidebar.is_mobile.get());
    view! {
        <Tooltip>
            <TooltipTrigger render=surface>{children.map(|c| c())}</TooltipTrigger>
            <TooltipContent side=Side::Right align=Align::Center attr:hidden=hidden>
                {tooltip.get_value()}
            </TooltipContent>
        </Tooltip>
    }
    .into_any()
}

/// Ligne en attente de son contenu, de largeur variable d'une ligne à l'autre.
#[component]
pub fn SidebarMenuSkeleton(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Ajoute la place d'une icône.
    #[prop(optional)]
    show_icon: bool,
) -> impl IntoView {
    // Entre 50 et 90 %.
    let width = if in_browser() { (js_sys::Math::random() * 40.0).floor() + 50.0 } else { 70.0 };
    view! {
        <div
            data-slot="sidebar-menu-skeleton"
            data-sidebar="menu-skeleton"
            class=move || cn!("cn-sidebar-menu-skeleton flex items-center", class.get().unwrap_or_default())
        >
            {show_icon
                .then(|| {
                    view! { <Skeleton class="cn-sidebar-menu-skeleton-icon" attr:data-sidebar="menu-skeleton-icon" /> }
                })}
            <Skeleton
                class="cn-sidebar-menu-skeleton-text max-w-(--skeleton-width) flex-1"
                attr:data-sidebar="menu-skeleton-text"
                attr:style=format!("--skeleton-width:{width}%")
            />
        </div>
    }
}
