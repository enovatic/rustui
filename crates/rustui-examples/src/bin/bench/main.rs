//! Monte dans le navigateur l'exemple désigné par l'ancre de l'URL (bancs de `tools/parity`).
mod fixtures;

use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use rustui::{ToastPosition, Toaster};

fn main() {
    std::panic::set_hook(Box::new(|info| leptos::logging::error!("{info}")));
    let id = window().location().hash().unwrap_or_default();
    let id = id.trim_start_matches('#');
    let example = rustui_examples::EXAMPLES.iter().find(|(name, ..)| *name == id).map(|(.., view)| *view);
    let fixture = || fixtures::FIXTURES.iter().find(|(name, _)| *name == id).map(|(_, view)| *view);
    let Some(view) = example.or_else(fixture) else { return };
    // Même conteneur que du côté React, pour que les surfaces ajoutées à <body> restent distinctes de l'exemple.
    let root: leptos::web_sys::HtmlElement = document().create_element("div").expect("div").unchecked_into();
    root.set_attribute("style", "display: contents;").expect("style");
    document().body().expect("body").append_child(&root).expect("montage");
    let has_toasts = window().location().search().unwrap_or_default() == "?toasts";
    let toaster = move || has_toasts.then(|| view! { <Toaster position=ToastPosition::TopCenter /> });
    mount_to(root, move || view! { {view()} {toaster()} }).forget();
}
