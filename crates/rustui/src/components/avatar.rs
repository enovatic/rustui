use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, closure::Closure};
use leptos::web_sys::HtmlImageElement;

/// Taille d'un avatar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AvatarSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl AvatarSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

/// Vrai une fois l'image de l'avatar chargée : le contenu de repli disparaît alors.
#[derive(Clone, Copy)]
struct ImageLoaded(RwSignal<bool>);

const AVATAR: &str = "cn-avatar group/avatar relative flex shrink-0 select-none after:absolute after:inset-0 after:border after:border-border after:mix-blend-darken dark:after:mix-blend-lighten";

#[component]
pub fn Avatar(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<AvatarSize>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let loaded = ImageLoaded(RwSignal::new(false));
    view! {
        <span
            data-slot="avatar"
            data-size=move || size.get().unwrap_or_default().as_str()
            class=move || {
                cn!(AVATAR, class.get().unwrap_or_default())
            }
        >
            <Provider value=loaded>{children.map(|c| c())}</Provider>
        </span>
    }
}

/// Apparence d'un avatar, à passer à la prop `render` d'un autre composant.
pub fn avatar_as(size: AvatarSize) -> As {
    As::span().base(Signal::stored(AVATAR.to_string())).attr("data-size", size.as_str()).around(|children| {
        view! { <Provider value=ImageLoaded(RwSignal::new(false))>{children()}</Provider> }.into_any()
    })
}

/// Image de l'avatar. Comme dans Base UI, elle n'apparaît qu'une fois chargée, donc jamais côté serveur.
#[component]
pub fn AvatarImage(
    #[prop(into)] src: Signal<String>,
    #[prop(into, optional)] alt: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let loaded = use_context::<ImageLoaded>().map_or_else(|| RwSignal::new(false), |c| c.0);
    Effect::new(move |_| {
        let src = src.get();
        loaded.set(false);
        let Ok(image) = HtmlImageElement::new() else { return };
        let done = Closure::once_into_js(move || {
            loaded.try_set(true);
        });
        image.set_onload(Some(done.unchecked_ref()));
        image.set_src(&src);
    });
    move || {
        loaded.get().then(|| {
            view! {
                <img
                    data-slot="avatar-image"
                    src=move || src.get()
                    alt=move || alt.get()
                    class=move || {
                        cn!("cn-avatar-image aspect-square size-full object-cover", class.get().unwrap_or_default())
                    }
                />
            }
        })
    }
}

#[component]
pub fn AvatarFallback(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let loaded = use_context::<ImageLoaded>();
    move || {
        let children = children.clone();
        (!loaded.is_some_and(|l| l.0.get())).then(|| {
            view! {
                <span
                    data-slot="avatar-fallback"
                    class=move || {
                        cn!(
                            "cn-avatar-fallback flex size-full items-center justify-center text-sm group-data-[size=sm]/avatar:text-xs",
                            class.get().unwrap_or_default()
                        )
                    }
                >
                    {children.map(|c| c())}
                </span>
            }
        })
    }
}
