//! Rendu des icônes SVG.

#[rustfmt::skip]
pub mod lucide;

use leptos::prelude::*;

/// Tracé d'une icône : ses classes d'identification et le contenu de son `<svg>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconData {
    pub class: &'static str,
    pub body: &'static str,
}

impl IconData {
    pub const fn new(class: &'static str, body: &'static str) -> Self {
        Self { class, body }
    }
}

/// Affiche une icône, par exemple `<Icon icon=lucide::INFO_ICON class="text-info" />`.
#[component]
pub fn Icon(
    #[prop(into)] icon: Signal<IconData>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = "2".into())] stroke_width: Signal<String>,
    /// Côté du dessin en pixels, quand aucune classe ne fixe sa taille.
    #[prop(default = 24)]
    size: u32,
    /// Masque l'icône aux lecteurs d'écran. À désactiver si on lui donne un rôle ou un libellé.
    #[prop(default = true)]
    decorative: bool,
) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width=move || stroke_width.get()
            stroke-linecap="round"
            stroke-linejoin="round"
            class=move || {
                let extra = class.get().unwrap_or_default();
                let base = icon.get().class;
                if extra.is_empty() { base.to_string() } else { format!("{base} {extra}") }
            }
            aria-hidden=decorative.then_some("true")
            inner_html=move || icon.get().body
        />
    }
}
