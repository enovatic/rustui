//! Accès au navigateur : préférences, chargement de fichiers et presse-papiers.

use crate::lang::{BASE, Text};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

/// Style visuel et ce qui le distingue, mesuré dans sa feuille de style.
pub struct Style {
    pub slug: &'static str,
    pub name: &'static str,
    pub traits: Text,
}

const fn s(slug: &'static str, name: &'static str, en: &'static str, fr: &'static str) -> Style {
    Style { slug, name, traits: Text { en, fr } }
}

pub static STYLES: &[Style] = &[
    s("nova", "Nova", "32 px buttons, tight spacing", "Boutons de 32 px, marges resserrées"),
    s("vega", "Vega", "36 px buttons, generous spacing", "Boutons de 36 px, marges larges"),
    s("maia", "Maia", "Pill buttons, airy cards", "Boutons en pilule, cartes aérées"),
    s("lyra", "Lyra", "Sharp corners, 12 px text", "Angles vifs, texte de 12 px"),
    s("mira", "Mira", "28 px buttons, dense interfaces", "Boutons de 28 px, interfaces denses"),
    s("luma", "Luma", "Very round, shadowed cards", "Très arrondi, cartes ombrées"),
    s("sera", "Sera", "Spaced capitals, underlined fields", "Capitales espacées, champs soulignés"),
    s("rhea", "Rhea", "16 px corners, filled fields", "Coins de 16 px, champs pleins"),
];

pub const DEFAULT_STYLE: &str = "nova";

thread_local! {
    static STYLE: ArcRwSignal<String> = ArcRwSignal::new(DEFAULT_STYLE.to_string());
    static DARK: ArcRwSignal<bool> = ArcRwSignal::new(false);
}

/// Style affiché, partagé par toutes les parties interactives de la page.
pub fn style() -> ArcRwSignal<String> {
    STYLE.with(Clone::clone)
}

pub fn dark() -> ArcRwSignal<bool> {
    DARK.with(Clone::clone)
}

fn root() -> Option<web_sys::Element> {
    window().document()?.document_element()
}

fn remember(key: &str, value: &str) {
    if let Ok(Some(storage)) = window().local_storage() {
        // Stockage refusé ou plein : le choix reste valable pour cette page.
        let _ = storage.set_item(key, value);
    }
}

/// Reprend le style et le thème posés avant l'affichage par le script d'en-tête.
pub fn adopt_preferences() {
    let Some(root) = root() else { return };
    let current = STYLES.iter().find(|s| root.class_list().contains(&format!("style-{}", s.slug)));
    style().set(current.map_or(DEFAULT_STYLE, |s| s.slug).to_string());
    dark().set(root.class_list().contains("dark"));
}

/// Charge la feuille du style, puis bascule la page d'un coup.
pub fn choose_style(slug: String) {
    let known = STYLES.iter().any(|s| s.slug == slug);
    if !known || style().get_untracked() == slug {
        return;
    }
    style().set(slug.clone());
    remember("rustui-style", &slug);
    let document = document();
    let (Some(head), Ok(link)) = (document.head(), document.create_element("link")) else { return };
    let link: web_sys::HtmlLinkElement = link.unchecked_into();
    link.set_rel("stylesheet");
    link.set_href(&format!("{BASE}/css/{slug}.css"));
    let loaded = link.clone();
    let on_load = wasm_bindgen::closure::Closure::once_into_js(move || {
        // Un choix plus récent a pu arriver pendant le chargement.
        if style().get_untracked() != slug {
            loaded.remove();
            return;
        }
        if let Some(root) = root() {
            let classes = root.class_list();
            for s in STYLES {
                let _ = classes.toggle_with_force(&format!("style-{}", s.slug), s.slug == slug);
            }
        }
        let Ok(sheets) = leptos::prelude::document().query_selector_all("link[rel=stylesheet][href^='/css/']") else {
            return;
        };
        for i in 0..sheets.length() {
            if let Some(sheet) = sheets.item(i).filter(|s| !s.is_same_node(Some(&loaded))) {
                sheet.unchecked_into::<web_sys::Element>().remove();
            }
        }
    });
    link.set_onload(Some(on_load.unchecked_ref()));
    let _ = head.append_child(&link);
}

pub fn choose_dark(on: bool) {
    dark().set(on);
    remember("rustui-theme", if on { "dark" } else { "light" });
    if let Some(root) = root() {
        let _ = root.class_list().toggle_with_force("dark", on);
    }
}

/// Texte d'un fichier du site, ou `None` si le réseau ou le serveur a échoué.
pub async fn fetch_text(url: &str) -> Option<String> {
    let response = JsFuture::from(window().fetch_with_str(url)).await.ok()?;
    let response: web_sys::Response = response.dyn_into().ok()?;
    if !response.ok() {
        return None;
    }
    JsFuture::from(response.text().ok()?).await.ok()?.as_string()
}

pub async fn copy(text: &str) -> bool {
    // Absent hors HTTPS et localhost.
    let clipboard = window().navigator().clipboard();
    if clipboard.is_undefined() {
        return false;
    }
    JsFuture::from(clipboard.write_text(text)).await.is_ok()
}
