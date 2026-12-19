//! Note en étoiles : d'après le composant `rating` de ReUI (MIT, Keenthemes Inc).

use crate::cn;
use crate::icons::{Icon, lucide};
use leptos::prelude::*;

/// Taille des étoiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RatingSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl RatingSize {
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Default, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }

    const fn gap(self) -> &'static str {
        match self {
            Self::Sm => "gap-2",
            Self::Default => "gap-2.5",
            Self::Lg => "gap-3",
        }
    }

    const fn star(self) -> &'static str {
        match self {
            Self::Sm => "w-4 h-4",
            Self::Default => "w-5 h-5",
            Self::Lg => "w-6 h-6",
        }
    }

    const fn text(self) -> &'static str {
        match self {
            Self::Sm => "text-xs",
            Self::Default => "text-sm",
            Self::Lg => "text-base",
        }
    }
}

/// Note affichée en étoiles, partielles si la note n'est pas entière.
#[component]
pub fn Rating(
    #[prop(into)] rating: Signal<f64>,
    /// Nombre d'étoiles.
    #[prop(default = 5)]
    max_rating: i32,
    #[prop(into, optional)] size: MaybeProp<RatingSize>,
    /// Affiche la note en chiffres à côté des étoiles.
    #[prop(optional)]
    show_value: bool,
    /// Classes de la note en chiffres.
    #[prop(into, optional)]
    value_class: MaybeProp<String>,
    /// Laisse choisir une note d'un clic. Le survol montre la note qui serait donnée.
    #[prop(into, optional)]
    editable: MaybeProp<bool>,
    #[prop(into, optional)] on_rating_change: Option<Callback<i32>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let size = move || size.get().unwrap_or_default();
    let editable = move || editable.get().unwrap_or(false);
    let hovered = RwSignal::new(None::<i32>);
    let shown = move || hovered.get().filter(|_| editable()).map_or_else(|| rating.get(), f64::from);
    let hover = move |star: Option<i32>| {
        if untrack(editable) {
            hovered.set(star);
        }
    };
    let star = move |index: i32| {
        // Part de l'étoile à colorer.
        let width = move || match shown() - f64::from(index - 1) {
            part if part >= 1.0 => "width:100%".to_string(),
            part => format!("width:{}%", part.max(0.0) * 100.0),
        };
        view! {
            <div
                class=move || if editable() { "relative cursor-pointer" } else { "relative" }
                on:click=move |_| {
                    if let Some(callback) = on_rating_change.filter(|_| untrack(editable)) {
                        callback.run(index);
                    }
                }
                on:mouseenter=move |_| hover(Some(index))
                on:mouseleave=move |_| hover(None)
            >
                <Icon
                    icon=lucide::STAR_ICON
                    attr:data-slot="rating-star-empty"
                    class=Signal::derive(move || cn!(size().star(), "text-muted-foreground/30"))
                />
                <div class="absolute inset-0 overflow-hidden" style=width>
                    <Icon
                        icon=lucide::STAR_ICON
                        attr:data-slot="rating-star-filled"
                        class=Signal::derive(move || cn!(size().star(), "fill-yellow-400 text-yellow-400"))
                    />
                </div>
            </div>
        }
    };
    view! {
        <div
            data-slot="rating"
            class=move || cn!("flex items-center", size().gap(), class.get().unwrap_or_default())
        >
            <div class="flex items-center">{(1..=max_rating).map(star).collect_view()}</div>
            {show_value
                .then(|| {
                    view! {
                        <span
                            data-slot="rating-value"
                            class=move || {
                                cn!(
                                    "text-muted-foreground w-5",
                                    size().text(),
                                    value_class.get().unwrap_or_default()
                                )
                            }
                        >
                            {move || format!("{:.1}", shown())}
                        </span>
                    }
                })}
        </div>
    }
}
