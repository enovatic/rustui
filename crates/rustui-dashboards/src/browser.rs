//! Page d'un tableau de bord dans le navigateur : montage, puis suivi du style et du thème choisis sur le site.

use crate::DASHBOARDS;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let Some(root) = document().document_element() else { return };
    let Some(app) = document().get_element_by_id("app") else { return };
    let slug = app.get_attribute("data-dashboard").unwrap_or_default();
    let Some(dashboard) = DASHBOARDS.iter().find(|dashboard| dashboard.slug == slug) else { return };
    let view = if root.get_attribute("lang").as_deref() == Some("fr") { dashboard.fr } else { dashboard.en };
    // Le HTML reçu date du jour où le site a été construit : il laisse la place à la page vivante.
    app.set_inner_html("");
    leptos::mount::mount_to(app.unchecked_into::<web_sys::HtmlElement>(), view).forget();
    window_event_listener_untyped("storage", |_| follow_preferences());
    let _ = root.set_attribute("data-ready", "");
}

fn stored(key: &str) -> Option<String> {
    window().local_storage().ok()??.get_item(key).ok()?
}

/// Le site autour de l'aperçu a changé de style ou de thème.
fn follow_preferences() {
    let Some(root) = document().document_element() else { return };
    if let Some(theme) = stored("rustui-theme") {
        let _ = root.class_list().toggle_with_force("dark", theme == "dark");
    }
    let Some(style) = stored("rustui-style") else { return };
    let wanted = format!("style-{style}");
    if root.class_list().contains(&wanted) {
        return;
    }
    let (Some(head), Ok(link)) = (document().head(), document().create_element("link")) else { return };
    let link: web_sys::HtmlLinkElement = link.unchecked_into();
    link.set_rel("stylesheet");
    let base = option_env!("RUSTUI_BASE").unwrap_or_default();
    link.set_href(&format!("{base}/css/{style}.css"));
    let loaded = link.clone();
    let swap = Closure::once_into_js(move || {
        let classes = root.class_name();
        let others = classes.split_whitespace().filter(|class| !class.starts_with("style-"));
        root.set_class_name(&others.chain([wanted.as_str()]).collect::<Vec<_>>().join(" "));
        let Ok(sheets) = document().query_selector_all("link[rel=stylesheet][href^='/css/']") else { return };
        for i in 0..sheets.length() {
            if let Some(sheet) = sheets.item(i).filter(|sheet| !sheet.is_same_node(Some(&loaded))) {
                sheet.unchecked_into::<web_sys::Element>().remove();
            }
        }
    });
    link.set_onload(Some(swap.unchecked_ref()));
    let _ = head.append_child(&link);
}
