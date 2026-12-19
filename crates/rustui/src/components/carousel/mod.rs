//! Carrousel : d'après `carousel.tsx` de shadcn/ui (MIT), sur un portage d'Embla Carousel 8.6.0 (MIT, David Jerleke).

mod api;
mod autoplay;
mod drag;
mod engine;
mod measure;
mod options;
mod plugin;

pub use api::{CarouselApi, CarouselEvent, CarouselListener};
pub use autoplay::{CarouselAutoplay, CarouselAutoplayOptions, CarouselDelay};
pub use options::*;
pub use plugin::{CarouselPlugin, CarouselPlugins};

use super::button::Button;
use super::generated::{ButtonSize, ButtonVariant};
use super::misc::Orientation;
use crate::cn;
use crate::icons::{Icon, IconData, lucide};
use crate::overlay::dom::{Slot, hold, listen};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::KeyboardEvent;

#[derive(Clone, Copy)]
struct Ctx {
    api: CarouselApi,
    orientation: Signal<Orientation>,
    viewport: Slot,
    bare: bool,
}

fn ctx() -> Ctx {
    use_context().expect("à placer dans un Carousel")
}

impl Ctx {
    /// Choix entre les classes d'un carrousel horizontal et celles d'un vertical.
    fn pick(self, horizontal: &'static str, vertical: &'static str) -> &'static str {
        if self.orientation.get() == Orientation::Horizontal { horizontal } else { vertical }
    }
}

/// Commande du carrousel, à l'intérieur d'un [`Carousel`].
pub fn use_carousel() -> CarouselApi {
    ctx().api
}

/// Diapositives qui défilent au bouton, à la souris, au doigt et avec les flèches gauche et droite.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::*;
/// # fn demo() -> impl IntoView {
/// let options = CarouselOptions { align: CarouselAlign::Start, r#loop: true, ..Default::default() };
/// view! {
///     <Carousel opts=options class="w-full max-w-xs">
///         <CarouselContent>
///             <CarouselItem>"Première"</CarouselItem>
///             <CarouselItem>"Deuxième"</CarouselItem>
///         </CarouselContent>
///         <CarouselPrevious label="Précédente" />
///         <CarouselNext label="Suivante" />
///     </Carousel>
/// }
/// # }
/// ```
#[component]
pub fn Carousel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Vertical, la zone visible doit avoir une hauteur : la donner à [`CarouselContent`].
    #[prop(into, optional)]
    orientation: Signal<Orientation>,
    /// Réglages du défilement. En changer refait les mesures sans perdre la position.
    #[prop(into, optional)]
    opts: Signal<CarouselOptions>,
    /// Comportements ajoutés, par exemple [`CarouselAutoplay`].
    #[prop(into, optional)]
    plugins: CarouselPlugins,
    /// Sans rôles ARIA ni flèches du clavier, pour faire défiler un composant qui a déjà les siens.
    #[prop(optional)]
    bare: bool,
    /// Commande le carrousel depuis l'extérieur.
    #[prop(optional)]
    api: Option<CarouselApi>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let api = api.unwrap_or_default();
    let viewport = Slot::new();
    let root = Slot::new();
    let settings = Memo::new(move |_| (opts.get(), orientation.get() == Orientation::Vertical));

    Effect::new(move |_| {
        let Some(viewport) = viewport.get() else { return };
        let (options, vertical) = settings.get_untracked();
        api.attach(viewport, options, vertical, plugins.0.clone());
        on_cleanup(move || api.detach());
    });
    Effect::new(move |before: Option<()>| {
        let next = settings.get();
        if before.is_some() {
            api.rebuild(Some(next));
        }
    });
    // Au départ de l'évènement : les flèches commandent le carrousel avant ce qu'il contient.
    Effect::new(move |_| {
        let Some(root) = root.get().filter(|_| !bare) else { return };
        hold(listen(&root, "keydown", true, move |ev: KeyboardEvent| match ev.key().as_str() {
            "ArrowLeft" => {
                ev.prevent_default();
                api.scroll_prev();
            }
            "ArrowRight" => {
                ev.prevent_default();
                api.scroll_next();
            }
            _ => {}
        }));
    });

    view! {
        <Provider value=Ctx { api, orientation, viewport, bare }>
            <div
                class=move || cn!("relative", class.get().unwrap_or_default())
                role=(!bare).then_some("region")
                aria-roledescription=(!bare).then_some("carousel")
                data-slot="carousel"
                {..root.capture()}
            >
                {children.map(|children| children())}
            </div>
        </Provider>
    }
}

/// Zone visible et bande de diapositives. `class` va sur la bande.
#[component]
pub fn CarouselContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    view! {
        <div class="overflow-hidden" data-slot="carousel-content" {..ctx.viewport.capture()}>
            <div class=move || {
                cn!("flex", ctx.pick("-ml-4", "-mt-4 flex-col"), class.get().unwrap_or_default())
            }>{children.map(|children| children())}</div>
        </div>
    }
}

/// Une diapositive. Sa largeur se règle avec `class="basis-1/2"`.
#[component]
pub fn CarouselItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    view! {
        <div
            role=(!ctx.bare).then_some("group")
            aria-roledescription=(!ctx.bare).then_some("slide")
            data-slot="carousel-item"
            class=move || {
                cn!(
                    "min-w-0 shrink-0 grow-0 basis-full", ctx.pick("pl-4", "pt-4"), class.get().unwrap_or_default()
                )
            }
        >
            {children.map(|children| children())}
        </div>
    }
}

/// Bouton vers la diapositive précédente, désactivé au début.
#[component]
pub fn CarouselPrevious(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    /// Texte lu par les lecteurs d'écran.
    #[prop(into, default = "Previous slide".into())]
    label: Signal<String>,
) -> impl IntoView {
    let ctx = ctx();
    let place = move || {
        cn!(
            "cn-carousel-previous absolute touch-manipulation",
            ctx.pick("inset-y-0 -left-12 my-auto", "-top-12 left-1/2 -translate-x-1/2 rotate-90"),
            class.get().unwrap_or_default()
        )
    };
    view! {
        <Arrow
            data_slot="carousel-previous"
            class=Signal::derive(place)
            variant
            size
            label
            icon=lucide::CHEVRON_LEFT_ICON
            usable=Signal::derive(move || ctx.api.can_scroll_prev())
            on:click=move |_| ctx.api.scroll_prev()
        />
    }
}

/// Bouton vers la diapositive suivante, désactivé à la fin.
#[component]
pub fn CarouselNext(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    /// Texte lu par les lecteurs d'écran.
    #[prop(into, default = "Next slide".into())]
    label: Signal<String>,
) -> impl IntoView {
    let ctx = ctx();
    let place = move || {
        cn!(
            "cn-carousel-next absolute touch-manipulation",
            ctx.pick("inset-y-0 -right-12 my-auto", "-bottom-12 left-1/2 -translate-x-1/2 rotate-90"),
            class.get().unwrap_or_default()
        )
    };
    view! {
        <Arrow
            data_slot="carousel-next"
            class=Signal::derive(place)
            variant
            size
            label
            icon=lucide::CHEVRON_RIGHT_ICON
            usable=Signal::derive(move || ctx.api.can_scroll_next())
            on:click=move |_| ctx.api.scroll_next()
        />
    }
}

#[component]
fn Arrow(
    data_slot: &'static str,
    class: Signal<String>,
    variant: Signal<ButtonVariant>,
    size: Signal<ButtonSize>,
    label: Signal<String>,
    icon: IconData,
    usable: Signal<bool>,
) -> impl IntoView {
    view! {
        <Button data_slot variant size class disabled=Signal::derive(move || !usable.get())>
            <Icon icon class="cn-rtl-flip" />
            <span class="sr-only">{move || label.get()}</span>
        </Button>
    }
}
