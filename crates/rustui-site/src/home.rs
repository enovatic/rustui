//! Parties vivantes de l'accueil.

#[rustfmt::skip]
mod sample_en;
#[rustfmt::skip]
mod sample_fr;

use crate::browser::{self, STYLES};
use crate::lang::{Lang, lang, t};
use leptos::prelude::*;
use rustui::*;

/// Code de l'exemple affiché à côté de son résultat.
pub fn sample_code() -> &'static str {
    t(include_str!("home/sample_en.rs"), include_str!("home/sample_fr.rs"))
}

#[component]
pub fn Sample() -> impl IntoView {
    match lang() {
        Lang::En => sample_en::Seats().into_any(),
        Lang::Fr => sample_fr::Seats().into_any(),
    }
}

/// Choix du style visuel, avec ce qui distingue chacun.
#[component]
pub fn StylePicker() -> impl IntoView {
    let style = browser::style();
    let (value, traits) = (style.clone(), style);
    view! {
        <fieldset class="flex flex-col">
            <legend class="mb-2.5 text-sm">
                {t("Visual style of the whole page: ", "Style visuel de toute la page : ")}
                <span aria-live="polite">
                    {move || {
                        let current = traits.get();
                        STYLES.iter().find(|s| s.slug == current).map(|s| s.traits.get().to_lowercase())
                    }}
                </span>
            </legend>
            <ToggleGroup
                variant=ToggleVariant::Outline
                spacing=1.0
                class="w-full flex-wrap"
                value=Signal::derive(move || Some(vec![value.get()]))
                on_value_change=Callback::new(|picked: Vec<String>| {
                    if let Some(slug) = picked.into_iter().next() {
                        browser::choose_style(slug);
                    }
                })
            >
                {STYLES
                    .iter()
                    .map(|s| {
                        view! {
                            <ToggleGroupItem
                                value=s.slug
                                class="aria-pressed:bg-foreground! aria-pressed:text-background! min-w-14 bg-transparent! px-2.5"
                            >
                                {s.name}
                            </ToggleGroupItem>
                        }
                    })
                    .collect_view()}
            </ToggleGroup>
        </fieldset>
    }
}
