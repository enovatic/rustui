//! Navigation qui suit le défilement : d'après `scrollspy.tsx` de ReUI (MIT, Keenthemes Inc).

use crate::overlay::dom::{Slot, hold, html, listen, node_of, query_all};
use leptos::html::ElementType;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Element, Event, HtmlElement, MouseEvent, ScrollBehavior, ScrollToOptions};
use std::sync::Arc;
use std::time::Duration;

const VIEWPORT: &str = "[data-slot=\"scroll-area-viewport\"]";

type Find = dyn Fn() -> Option<HtmlElement> + Send + Sync;

/// Ce qui défile : la page, ou l'élément d'un `NodeRef`. S'il contient une `ScrollArea`, c'est elle qui est suivie.
#[derive(Clone, Default)]
pub struct ScrollTarget(Option<Arc<Find>>);

impl<E> From<NodeRef<E>> for ScrollTarget
where
    E: ElementType + 'static,
    E::Output: JsCast + Clone + 'static,
{
    fn from(node: NodeRef<E>) -> Self {
        Self(Some(Arc::new(move || node.try_get_untracked().flatten()?.dyn_into().ok())))
    }
}

impl ScrollTarget {
    /// Élément donné par l'appelant, ou celui de la page.
    fn element(&self) -> Option<HtmlElement> {
        self.0.as_ref().map_or_else(|| Some(html()), |find| find())
    }

    /// Élément qui défile vraiment.
    fn scroller(&self) -> Option<HtmlElement> {
        let element = self.element()?;
        let inner = element.query_selector(VIEWPORT).ok().flatten().and_then(|inner| inner.dyn_into().ok());
        Some(inner.unwrap_or(element))
    }
}

/// Entoure des liens ou des boutons qui portent `data-scrollspy-anchor="id-de-la-section"`. Celui de la section
/// visible reçoit `data-active="true"`. `data-scrollspy-offset` remplace `offset` pour une ancre.
#[component]
pub fn Scrollspy(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Par défaut, la page.
    #[prop(into, optional)]
    target: ScrollTarget,
    #[prop(into, optional)] on_update: Option<Callback<String>>,
    /// Distance en pixels sous le haut du défilement où une section devient active.
    #[prop(optional)]
    offset: i32,
    #[prop(default = true)] smooth: bool,
    /// Nom de l'attribut, pour imbriquer plusieurs navigations : `data-{nom}-anchor`.
    #[prop(into, default = "scrollspy".into())]
    data_attribute: String,
    /// Écrit la section active dans l'adresse de la page.
    #[prop(default = true)]
    history: bool,
    children: Children,
) -> impl IntoView {
    let root = Slot::new();
    let anchor_name = format!("data-{data_attribute}-anchor");
    let offset_name = format!("data-{data_attribute}-offset");
    let spy = Spy {
        root,
        target,
        on_update,
        offset,
        smooth,
        anchor_name,
        offset_name,
        history,
        active: StoredValue::new(None),
    };
    let spy = StoredValue::new(spy);
    Effect::new(move |_| {
        let Some(el) = root.get() else { return };
        hold(listen(&el, "click", false, move |ev: MouseEvent| {
            spy.with_value(|spy| {
                let from = ev.target().and_then(|target| target.dyn_into::<Element>().ok());
                let anchor = from.and_then(|from| from.closest(&format!("[{}]", spy.anchor_name)).ok().flatten());
                if let Some(anchor) = anchor {
                    ev.prevent_default();
                    spy.go_to(&anchor);
                }
            });
        }));
        hold(listen(&window(), "scroll", true, move |ev: Event| {
            spy.with_value(|spy| {
                let Some(element) = spy.target.element() else { return };
                if spy.target.0.is_none() || element.contains(node_of(ev.target()).as_ref()) {
                    spy.follow();
                }
            });
        }));
        // Laisse la page prendre sa hauteur avant de rejoindre la section de l'adresse.
        let first = set_timeout_with_handle(
            move || {
                spy.with_value(|spy| {
                    spy.go_to_hash();
                    spy.follow();
                });
            },
            Duration::from_millis(100),
        );
        if let Ok(first) = first {
            on_cleanup(move || first.clear());
        }
    });
    view! {
        <div data-slot="scrollspy" class=move || class.get() {..root.capture()}>
            {children()}
        </div>
    }
}

struct Spy {
    root: Slot,
    target: ScrollTarget,
    on_update: Option<Callback<String>>,
    offset: i32,
    smooth: bool,
    anchor_name: String,
    offset_name: String,
    history: bool,
    active: StoredValue<Option<String>>,
}

impl Spy {
    fn anchors(&self) -> Vec<HtmlElement> {
        self.root.peek().map(|root| query_all(&root, &format!("[{}]", self.anchor_name))).unwrap_or_default()
    }

    /// Position de défilement où la section d'une ancre devient active.
    fn place(&self, anchor: &Element) -> Option<f64> {
        let section = document().get_element_by_id(&anchor.get_attribute(&self.anchor_name)?)?;
        let section: HtmlElement = section.dyn_into().ok()?;
        let offset = anchor.get_attribute(&self.offset_name).and_then(|offset| offset.parse().ok());
        Some(f64::from(section.offset_top() - offset.unwrap_or(self.offset)))
    }

    fn activate(&self, section: &str, force: bool) {
        for anchor in self.anchors() {
            let _ = if anchor.get_attribute(&self.anchor_name).as_deref() == Some(section) {
                anchor.set_attribute("data-active", "true")
            } else {
                anchor.remove_attribute("data-active")
            };
        }
        if let Some(on_update) = self.on_update {
            on_update.run(section.to_string());
        }
        if self.history && (force || self.active.with_value(|active| active.as_deref() != Some(section))) {
            let history = window().history();
            let _ = history.map(|history| {
                history.replace_state_with_url(&JsValue::from(js_sys::Object::new()), "", Some(&format!("#{section}")))
            });
        }
        self.active.set_value(Some(section.to_string()));
    }

    /// Active la dernière section dont le haut est passé, ou la dernière tout en bas.
    fn follow(&self) {
        let anchors = self.anchors();
        let Some(scroller) = self.target.scroller().filter(|_| !anchors.is_empty()) else { return };
        let top = f64::from(scroller.scroll_top());
        let is_at_end = top + f64::from(scroller.client_height()) >= f64::from(scroller.scroll_height() - 2);
        let mut active = 0;
        let mut nearest = f64::INFINITY;
        for (index, anchor) in anchors.iter().enumerate() {
            if let Some(place) = self.place(anchor).filter(|place| *place <= top && top - place < nearest) {
                nearest = top - place;
                active = index;
            }
        }
        let anchor = if is_at_end { anchors.last() } else { anchors.get(active) };
        if let Some(section) =
            anchor.and_then(|anchor| anchor.get_attribute(&self.anchor_name)).filter(|id| !id.is_empty())
        {
            self.activate(&section, false);
        }
    }

    fn go_to(&self, anchor: &Element) {
        let Some(place) = self.place(anchor) else { return };
        let options = ScrollToOptions::new();
        options.set_top(place);
        options.set_left(0.0);
        options.set_behavior(if self.smooth { ScrollBehavior::Smooth } else { ScrollBehavior::Auto });
        if let Some(scroller) = self.target.scroller() {
            scroller.scroll_to_with_scroll_to_options(&options);
        }
        self.activate(&anchor.get_attribute(&self.anchor_name).unwrap_or_default(), true);
    }

    fn go_to_hash(&self) {
        let hash = window().location().hash().unwrap_or_default().replace('#', "");
        let anchor =
            self.anchors().into_iter().find(|anchor| anchor.get_attribute(&self.anchor_name).as_ref() == Some(&hash));
        if let Some(anchor) = anchor.filter(|_| !hash.is_empty()) {
            self.go_to(&anchor);
        }
    }
}
