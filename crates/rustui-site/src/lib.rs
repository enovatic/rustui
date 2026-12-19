//! Site de présentation des composants. Les pages sont pré-rendues en HTML par le binaire `rustui-site` ;
//! dans le navigateur, seules les parties interactives (`Island`) sont hydratées.

pub mod browser;
pub mod catalog;
pub mod chrome;
pub mod dashboards;
pub mod demo;
#[cfg(feature = "ssr")]
pub mod highlight;
pub mod home;
pub mod lang;
#[cfg(feature = "ssr")]
pub mod pages;

use lang::{Route, Text};
use leptos::prelude::*;

/// Pages principales, dans l'ordre du menu.
pub static SECTIONS: &[(Route, Text)] = &[
    (Route::Dashboards, Text { en: "Dashboards", fr: "Tableaux de bord" }),
    (Route::Components, Text { en: "Components", fr: "Composants" }),
    (Route::Installation, Text { en: "Installation", fr: "Installation" }),
    (Route::Mcp, Text { en: "MCP server", fr: "Serveur MCP" }),
];

/// Contenu d'une partie interactive. Le serveur et le navigateur doivent produire la même structure.
fn content(name: &str, arg: String) -> AnyView {
    match name {
        "toolbar" => view! { <chrome::Toolbar /> }.into_any(),
        "menu" => view! { <chrome::Menu current=arg /> }.into_any(),
        "nav" => view! { <chrome::Nav current=arg /> }.into_any(),
        "demo" => view! { <demo::Demo id=arg /> }.into_any(),
        "copy" => view! { <demo::CopySnippet target=arg /> }.into_any(),
        "toasts" => view! { <chrome::Toasts /> }.into_any(),
        "styles" => view! { <home::StylePicker /> }.into_any(),
        "showcase" => view! { <dashboards::Showcase /> }.into_any(),
        "preview" => view! { <dashboards::Preview slug=arg /> }.into_any(),
        "sample" => view! { <home::Sample /> }.into_any(),
        _ => ().into_any(),
    }
}

/// Partie interactive d'une page, rendue ici puis reprise par `start` dans le navigateur.
#[component]
pub fn Island(
    name: &'static str,
    #[prop(into, optional)] arg: String,
    #[prop(into, optional)] class: String,
    #[prop(into, optional)] id: Option<String>,
) -> impl IntoView {
    let content = content(name, arg.clone());
    view! {
        <div data-island=name data-arg=arg class=class id=id>
            {content}
        </div>
    }
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    use leptos::mount::hydrate_from;
    use leptos::wasm_bindgen::JsCast;

    console_error_panic_hook::set_once();
    let Ok(islands) = document().query_selector_all("[data-island]") else { return };
    for i in 0..islands.length() {
        let Some(el) = islands.item(i).and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok()) else { continue };
        let name = el.get_attribute("data-island").unwrap_or_default();
        let arg = el.get_attribute("data-arg").unwrap_or_default();
        hydrate_from(el, move || content(&name, arg)).forget();
    }
    // Repère pour les tests : les contrôles répondent.
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("data-ready", "");
    }
}
