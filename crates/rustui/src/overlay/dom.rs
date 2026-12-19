//! Outils du DOM communs aux surfaces flottantes : écouteurs, minuteries, focus, éléments atteints par Tab.

use leptos::leptos_dom::helpers::{AnimationFrameRequestHandle, TimeoutHandle, queue_microtask};
use leptos::prelude::*;
use leptos::wasm_bindgen::convert::FromWasmAbi;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{self, CssStyleDeclaration, Element, Event, EventTarget, FocusOptions, HtmlElement, Node};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::time::Duration;

pub(crate) const FOCUS_GUARD: &str = "data-base-ui-focus-guard";

// ------------------------------------------------------------------ références

/// Élément suivi par le système réactif : les effets qui le lisent sont relancés à son montage et à son retrait.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Slot(RwSignal<Option<SendWrapper<HtmlElement>>>);

impl Slot {
    pub fn new() -> Self {
        Self(RwSignal::new(None))
    }

    pub fn get(self) -> Option<HtmlElement> {
        self.0.try_get().flatten().map(|el| (*el).clone())
    }

    pub fn peek(self) -> Option<HtmlElement> {
        self.0.try_get_untracked().flatten().map(|el| (*el).clone())
    }

    pub fn set(self, el: Option<HtmlElement>) {
        self.0.try_set(el.map(SendWrapper::new));
    }

    /// Attribut à poser sur l'élément à suivre, dans la portée réactive qui le construit.
    pub fn capture(self) -> leptos::attr::any_attribute::AnyAttribute {
        use leptos::attr::any_attribute::IntoAnyAttribute;
        fn store(el: Element, (slot, own): (Slot, Slot)) {
            let el: Option<HtmlElement> = el.dyn_into().ok();
            own.set(el.clone());
            slot.set(el);
        }
        let own = Slot::new();
        on_cleanup(move || {
            // Un autre élément a pu prendre la place entre-temps.
            if self.peek() == own.peek() {
                self.set(None);
            }
        });
        leptos::tachys::html::directive::directive(store as fn(Element, (Slot, Slot)), (self, own)).into_any_attr()
    }

    pub fn holds(self, node: Option<&Node>) -> bool {
        contains(self.peek().as_ref(), node)
    }
}

// ------------------------------------------------------------------ écouteurs

/// Écouteur retiré quand il est abandonné. Il supporte de se déclencher lui-même, ce qui arrive en déplaçant le focus.
pub(crate) struct Listener {
    target: EventTarget,
    name: &'static str,
    capture: bool,
    callback: Closure<dyn Fn(JsValue)>,
}

impl Listener {
    pub fn is(&self, name: &str) -> bool {
        self.name == name
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let callback = self.callback.as_ref().unchecked_ref();
        let _ = self.target.remove_event_listener_with_callback_and_bool(self.name, callback, self.capture);
    }
}

pub(crate) fn listen<E: JsCast + FromWasmAbi + 'static>(
    target: &EventTarget,
    name: &'static str,
    capture: bool,
    handler: impl Fn(E) + 'static,
) -> Listener {
    let callback = Closure::<dyn Fn(JsValue)>::new(move |ev: JsValue| handler(ev.unchecked_into()));
    let _ = target.add_event_listener_with_callback_and_bool(name, callback.as_ref().unchecked_ref(), capture);
    Listener { target: target.clone(), name, capture, callback }
}

/// Écoute le doigt. Un écouteur passif ne peut pas bloquer le défilement, et ne le ralentit donc pas ;
/// l'autre le peut, et passe avant tous les écouteurs de la page.
pub(crate) fn listen_touch(
    target: &EventTarget,
    name: &'static str,
    passive: bool,
    handler: impl Fn(web_sys::TouchEvent) + 'static,
) -> Listener {
    listen_scroll(target, name, passive, handler)
}

/// Même écouteur que [`listen_touch`], pour les autres évènements qui font défiler.
pub(crate) fn listen_scroll<E: JsCast + 'static>(
    target: &EventTarget,
    name: &'static str,
    passive: bool,
    handler: impl Fn(E) + 'static,
) -> Listener {
    listen_with(target, name, passive, !passive, handler)
}

pub(crate) fn listen_with<E: JsCast + 'static>(
    target: &EventTarget,
    name: &'static str,
    passive: bool,
    capture: bool,
    handler: impl Fn(E) + 'static,
) -> Listener {
    let callback = Closure::<dyn Fn(JsValue)>::new(move |ev: JsValue| handler(ev.unchecked_into()));
    let options = web_sys::AddEventListenerOptions::new();
    options.set_passive(passive);
    options.set_capture(capture);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        name,
        callback.as_ref().unchecked_ref(),
        &options,
    );
    Listener { target: target.clone(), name, capture, callback }
}

/// Réagit une seule fois, au stade de la cible, à l'évènement en cours de capture.
pub(crate) fn once_at_target<E: JsCast + FromWasmAbi + 'static>(ev: &Event, handler: impl FnOnce(E) + 'static) {
    let Some(target) = ev.target() else { return };
    let callback = Closure::once_into_js(move |ev: JsValue| handler(ev.unchecked_into()));
    let options = web_sys::AddEventListenerOptions::new();
    options.set_once(true);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        &ev.type_(),
        callback.unchecked_ref(),
        &options,
    );
}

/// Écouteur qui ne sert qu'une fois. En poser un autre remplace le précédent.
#[derive(Clone, Copy)]
pub(crate) struct Once(StoredValue<Option<SendWrapper<Listener>>>);

impl Once {
    pub fn new() -> Self {
        let once = Self(StoredValue::new(None));
        on_cleanup(move || once.clear());
        once
    }

    pub fn clear(self) {
        // Retiré au prochain tour : l'écouteur peut être celui qui s'exécute.
        if let Some(listener) = self.0.try_update_value(Option::take).flatten() {
            microtask(move || drop(listener));
        }
    }

    pub fn listen<E: JsCast + FromWasmAbi + 'static>(
        self,
        target: &EventTarget,
        name: &'static str,
        handler: impl Fn(E) + 'static,
    ) {
        self.clear();
        let listener = listen::<E>(target, name, false, move |ev| {
            self.clear();
            handler(ev);
        });
        self.0.set_value(Some(SendWrapper::new(listener)));
    }
}

/// Garde une valeur jusqu'au prochain nettoyage de la portée réactive courante.
pub(crate) fn hold<T: 'static>(value: T) {
    let value = SendWrapper::new(value);
    on_cleanup(move || drop(value));
}

/// Rappelle `changed` quand l'élément change de taille, jusqu'au prochain nettoyage de la portée courante.
pub(crate) fn observe_size(el: &HtmlElement, changed: impl Fn() + 'static) {
    let callback = Closure::<dyn FnMut()>::new(changed);
    let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) else { return };
    observer.observe(el);
    cleanup(move || {
        observer.disconnect();
        drop(callback);
    });
}

/// Exécute une action au prochain nettoyage de la portée réactive courante.
pub(crate) fn cleanup(action: impl FnOnce() + 'static) {
    let action = SendWrapper::new(action);
    on_cleanup(move || (action.take())());
}

// ------------------------------------------------------------------ minuteries

/// Minuterie relançable : `start` annule la précédente.
#[derive(Clone, Copy)]
pub(crate) struct Timer(StoredValue<Option<TimeoutHandle>>);

impl Timer {
    pub fn new() -> Self {
        let timer = Self(StoredValue::new(None));
        on_cleanup(move || timer.clear());
        timer
    }

    pub fn start(self, ms: f64, action: impl FnOnce() + 'static) {
        self.clear();
        let run = move || {
            self.0.try_set_value(None);
            action();
        };
        let handle = set_timeout_with_handle(run, Duration::from_millis(ms.max(0.0) as u64)).ok();
        self.0.try_set_value(handle);
    }

    pub fn clear(self) {
        if let Some(handle) = self.0.try_update_value(Option::take).flatten() {
            handle.clear();
        }
    }

    pub fn is_started(self) -> bool {
        self.0.try_with_value(Option::is_some).unwrap_or(false)
    }
}

/// Image d'animation relançable.
#[derive(Clone, Copy)]
pub(crate) struct Frame(StoredValue<Option<AnimationFrameRequestHandle>>);

impl Frame {
    pub fn new() -> Self {
        let frame = Self(StoredValue::new(None));
        on_cleanup(move || frame.cancel());
        frame
    }

    pub fn request(self, action: impl FnOnce() + 'static) {
        self.cancel();
        let run = move || {
            self.0.try_set_value(None);
            action();
        };
        self.0.try_set_value(request_animation_frame_with_handle(run).ok());
    }

    pub fn is_pending(self) -> bool {
        self.0.try_with_value(Option::is_some).unwrap_or(false)
    }

    pub fn cancel(self) {
        if let Some(handle) = self.0.try_update_value(Option::take).flatten() {
            handle.cancel();
        }
    }
}

// ------------------------------------------------------------------ interrogation du document

pub(crate) fn body() -> HtmlElement {
    document().body().expect("document sans <body>")
}

pub(crate) fn html() -> HtmlElement {
    document().document_element().expect("document vide").unchecked_into()
}

pub(crate) fn active_element() -> Option<HtmlElement> {
    document().active_element()?.dyn_into().ok()
}

pub(crate) fn target_of(ev: &Event) -> Option<Element> {
    ev.target()?.dyn_into().ok()
}

pub(crate) fn node_of(target: Option<EventTarget>) -> Option<Node> {
    target?.dyn_into().ok()
}

pub(crate) fn current_of(ev: &Event) -> Option<HtmlElement> {
    ev.current_target()?.dyn_into().ok()
}

pub(crate) fn contains<A: AsRef<Node>>(parent: Option<&A>, node: Option<&Node>) -> bool {
    parent.is_some_and(|parent| parent.as_ref().contains(node) && node.is_some())
}

pub(crate) fn style_of(el: &Element) -> CssStyleDeclaration {
    window().get_computed_style(el).ok().flatten().expect("styles calculés indisponibles")
}

pub(crate) fn css(style: &CssStyleDeclaration, property: &str) -> String {
    style.get_property_value(property).unwrap_or_default()
}

pub(crate) fn px(value: &str) -> f64 {
    let end = value.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(value.len());
    value[..end].parse().unwrap_or(0.0)
}

/// Nombre écrit comme le ferait JavaScript.
pub(crate) fn num(value: f64) -> String {
    if value == 0.0 { "0".to_string() } else { value.to_string() }
}

pub(crate) fn set_style(el: &HtmlElement, property: &str, value: Option<&str>) {
    let style = web_sys::HtmlElement::style(el);
    let _ = match value {
        Some(value) => style.set_property(property, value),
        None => style.remove_property(property).map(drop),
    };
}

/// Ajoute une règle à la page, une seule fois.
pub(crate) fn add_rule(id: &str, rule: &str) {
    let page = document();
    if page.get_element_by_id(id).is_some() {
        return;
    }
    if let (Some(head), Ok(style)) = (page.head(), page.create_element("style")) {
        style.set_id(id);
        style.set_text_content(Some(rule));
        let _ = head.append_child(&style);
    }
}

/// Classe qui masque la barre du navigateur, définie dans `styles/rustui.css`.
pub(crate) const NO_SCROLLBAR: &str = "base-ui-disable-scrollbar";

pub(crate) fn supports(property: &str, value: &str) -> bool {
    web_sys::css::supports_with_value(property, value).unwrap_or(false)
}

pub(crate) fn is_webkit() -> bool {
    thread_local!(static WEBKIT: Cell<Option<bool>> = const { Cell::new(None) });
    WEBKIT.with(|cell| {
        cell.get().unwrap_or_else(|| {
            let value = supports("-webkit-backdrop-filter", "none");
            cell.set(Some(value));
            value
        })
    })
}

pub(crate) fn is_mac() -> bool {
    window().navigator().platform().is_ok_and(|p| p.to_lowercase().starts_with("mac"))
}

/// iPhone et iPad, que le second se présente ou non comme un Mac.
pub(crate) fn is_ios() -> bool {
    let navigator = window().navigator();
    navigator.platform().is_ok_and(|platform| platform.starts_with("iP"))
        || is_mac() && navigator.max_touch_points() > 1
}

pub(crate) fn rounded_for_screen(value: f64) -> f64 {
    let dpr = screen_ratio();
    (value * dpr).round_ties_up() / dpr
}

pub(crate) fn screen_ratio() -> f64 {
    let dpr = window().device_pixel_ratio();
    if dpr > 0.0 { dpr } else { 1.0 }
}

/// Arrondi de JavaScript : les demis montent toujours.
pub(crate) trait RoundUp {
    fn round_ties_up(self) -> f64;
}
impl RoundUp for f64 {
    fn round_ties_up(self) -> f64 {
        (self + 0.5).floor()
    }
}

pub(crate) const TYPEABLE: &str = "input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";

pub(crate) fn is_typeable(el: &Element) -> bool {
    el.matches(TYPEABLE).unwrap_or(false)
}

/// Clic simulé par un lecteur d'écran ou par une touche.
pub(crate) fn is_virtual_click(ev: &Event) -> bool {
    let kind = prop(ev, "pointerType").as_string();
    if kind.as_deref() == Some("") && ev.is_trusted() {
        return true;
    }
    let detail = prop(ev, "detail").as_f64().unwrap_or(0.0);
    detail == 0.0 && kind.unwrap_or_default().is_empty()
}

/// Pointeur simulé par un lecteur d'écran.
pub(crate) fn is_virtual_pointer(ev: &web_sys::PointerEvent) -> bool {
    let android = window().navigator().user_agent().is_ok_and(|agent| agent.contains("Android"));
    let size = (f64::from(ev.width()), f64::from(ev.height()));
    let silent = ev.pressure() == 0.0 && ev.detail() == 0;
    (!android && size == (0.0, 0.0))
        || (android && size == (1.0, 1.0) && silent && ev.pointer_type() == "mouse")
        || (size.0 < 1.0 && size.1 < 1.0 && silent && ev.pointer_type() == "touch")
}

pub(crate) fn prop(of: &JsValue, name: &str) -> JsValue {
    js_sys::Reflect::get(of, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

/// Défilement vertical, sans arrondi à l'entier.
pub(crate) fn set_scroll(el: &Element, top: f64) {
    let _ = js_sys::Reflect::set(el, &"scrollTop".into(), &top.into());
}

pub(crate) fn is_visible(el: &Element) -> bool {
    if !el.is_connected() {
        return false;
    }
    let style = style_of(el);
    if matches!(css(&style, "visibility").as_str(), "hidden" | "collapse") {
        return false;
    }
    match prop(el, "checkVisibility").dyn_into::<js_sys::Function>() {
        Ok(check) => check.call0(el).is_ok_and(|v| v.is_truthy()),
        Err(_) => !matches!(css(&style, "display").as_str(), "none" | "contents"),
    }
}

// ------------------------------------------------------------------ focus

pub(crate) fn focus(el: &HtmlElement, prevent_scroll: bool) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(prevent_scroll);
    let _ = el.focus_with_options(&options);
}

/// Position d'un défilement, au pixel près ou mieux : `scrollTop` ou `scrollLeft`.
pub(crate) fn scroll_of(el: &HtmlElement, side: &str) -> f64 {
    js_sys::Reflect::get(el, &side.into()).ok().and_then(|at| at.as_f64()).unwrap_or_default()
}

/// Donne le focus en imposant l'affichage ou non de son contour. Les navigateurs qui ignorent l'option décident seuls.
/// À appeler avant de déplacer des éléments : celui qui a le focus le perd en quittant sa place, et le retrouve ensuite.
pub(crate) fn keep_focus() {
    if !cfg!(target_arch = "wasm32") {
        return;
    }
    let Some(focused) = active_element().filter(|el| *el != body()) else { return };
    microtask(move || {
        if focused.is_connected() && active_element().is_none_or(|el| el == body()) {
            focus(&focused, true);
        }
    });
}

pub(crate) fn focus_visibly(el: &HtmlElement, visible: bool) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = js_sys::Reflect::set(&options, &"focusVisible".into(), &visible.into());
    let _ = el.focus_with_options(&options);
}

thread_local!(static QUEUED_FOCUS: RefCell<Option<AnimationFrameRequestHandle>> = const { RefCell::new(None) });

/// Donne le focus à la prochaine image. Une nouvelle demande remplace la précédente.
pub(crate) fn enqueue_focus(el: Option<HtmlElement>, prevent_scroll: bool, wanted: impl FnOnce() -> bool + 'static) {
    cancel_focus();
    let run = move || {
        QUEUED_FOCUS.with(|queued| queued.borrow_mut().take());
        if let Some(el) = el.filter(|_| wanted()) {
            focus(&el, prevent_scroll);
        }
    };
    let handle = request_animation_frame_with_handle(run).ok();
    QUEUED_FOCUS.with(|queued| *queued.borrow_mut() = handle);
}

pub(crate) fn cancel_focus() {
    if let Some(handle) = QUEUED_FOCUS.with(|queued| queued.borrow_mut().take()) {
        handle.cancel();
    }
}

pub(crate) fn microtask(action: impl FnOnce() + 'static) {
    queue_microtask(action);
}

const CANDIDATES: &str = "a[href],button,input,select,textarea,summary,details,iframe,object,embed,[tabindex],[contenteditable]:not([contenteditable=\"false\"]),audio[controls],video[controls]";

pub(crate) fn query_all(root: &Element, selector: &str) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(selector) else { return Vec::new() };
    (0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).collect()
}

fn summary_of(details: &Element) -> Option<Element> {
    let children = details.children();
    (0..children.length()).filter_map(|i| children.item(i)).find(|child| child.tag_name() == "SUMMARY")
}

fn is_candidate(el: &HtmlElement) -> bool {
    if !el.matches(CANDIDATES).unwrap_or(false) {
        return false;
    }
    match el.tag_name().as_str() {
        "SUMMARY" => el
            .parent_element()
            .filter(|p| p.tag_name() == "DETAILS")
            .and_then(|p| summary_of(&p))
            .is_some_and(|s| s == **el),
        "DETAILS" => summary_of(el).is_none(),
        "INPUT" => prop(el, "type").as_string().as_deref() != Some("hidden"),
        _ => true,
    }
}

pub(crate) fn is_focusable(el: &HtmlElement) -> bool {
    if !is_candidate(el) || !el.is_connected() || el.matches(":disabled").unwrap_or(false) {
        return false;
    }
    let mut current: Option<Element> = Some((**el).clone());
    while let Some(node) = current {
        let is_ancestor = node != **el;
        if node.has_attribute("inert") || node.has_attribute("hidden") {
            return false;
        }
        if is_ancestor && node.tag_name() == "DETAILS" && !node.has_attribute("open") {
            let within = summary_of(&node).is_some_and(|s| s.contains(Some(el)));
            if !within {
                return false;
            }
        }
        let shown = if is_ancestor { css(&style_of(&node), "display") != "none" } else { is_visible(&node) };
        if !shown {
            return false;
        }
        current = node.parent_element();
    }
    true
}

fn tab_index(el: &HtmlElement) -> i32 {
    let index = el.tab_index();
    if index < 0 && (matches!(el.tag_name().as_str(), "DETAILS" | "AUDIO" | "VIDEO") || el.is_content_editable()) {
        return 0;
    }
    index
}

pub(crate) fn is_tabbable(el: &HtmlElement) -> bool {
    is_focusable(el) && tab_index(el) >= 0
}

pub(crate) fn focusable(root: &Element) -> Vec<HtmlElement> {
    query_all(root, CANDIDATES).into_iter().filter(is_focusable).collect()
}

/// Éléments atteints par la touche Tab, dans l'ordre du document.
pub(crate) fn tabbable(root: &Element) -> Vec<HtmlElement> {
    let all = focusable(root);
    let radio = |el: &HtmlElement| {
        el.dyn_ref::<web_sys::HtmlInputElement>().filter(|i| i.type_() == "radio" && !i.name().is_empty()).cloned()
    };
    let radios: Vec<_> = all.iter().filter_map(radio).collect();
    all.iter()
        .filter(|el| tab_index(el) >= 0)
        .filter(|el| {
            let Some(own) = radio(el) else { return true };
            let mut group = radios.iter().filter(|r| r.name() == own.name() && r.form() == own.form());
            let entry = group.clone().find(|r| r.checked()).or_else(|| group.next());
            entry == Some(&own)
        })
        .cloned()
        .collect()
}

/// Élément suivant (`1`) ou précédent (`-1`) dans l'ordre de Tab, depuis le focus actuel.
pub(crate) fn neighbour(direction: isize) -> Option<HtmlElement> {
    let list = tabbable(&body());
    let active = active_element();
    let at = list.iter().position(|el| Some(el) == active.as_ref());
    let next = match at {
        Some(at) => at.checked_add_signed(direction)?,
        None if direction > 0 => 0,
        None => list.len().checked_sub(1)?,
    };
    list.get(next).cloned()
}

/// Élément suivant ou précédent dans l'ordre de Tab, depuis un élément donné, en bouclant et sans voir `gone`.
pub(crate) fn neighbour_of(el: Option<&HtmlElement>, direction: isize, gone: &[HtmlElement]) -> Option<HtmlElement> {
    let mut list = tabbable(&body());
    list.retain(|el| !gone.contains(el));
    let at = list.iter().position(|other| Some(other) == el)?;
    list.get((at + list.len()).checked_add_signed(direction)? % list.len()).cloned()
}

/// Le focus vient-il de l'extérieur du conteneur ?
pub(crate) fn from_outside(related: Option<EventTarget>, container: Option<&HtmlElement>) -> bool {
    let related = node_of(related);
    related.is_none() || !contains(container, related.as_ref())
}

/// Sort les éléments du conteneur de l'ordre de Tab, en retenant leur position.
pub(crate) fn disable_focus_inside(container: &Element) {
    for el in tabbable(container) {
        let _ = el.set_attribute("data-tabindex", &el.get_attribute("tabindex").unwrap_or_default());
        let _ = el.set_attribute("tabindex", "-1");
    }
}

pub(crate) fn enable_focus_inside(container: &Element) {
    for el in query_all(container, "[data-tabindex]") {
        let before = el.get_attribute("data-tabindex").filter(|v| !v.is_empty());
        let _ = el.remove_attribute("data-tabindex");
        let _ = match before {
            Some(before) => el.set_attribute("tabindex", &before),
            None => el.remove_attribute("tabindex"),
        };
    }
}

/// Fait annoncer par les lecteurs d'écran un texte déjà présent à l'apparition d'une zone d'état.
pub(crate) fn announce(zone: crate::behavior::ElementSlot) {
    /// Caractère invisible, sans largeur : il suffit à signaler un changement de texte.
    const MARK: &str = "\u{2060}";
    const NOTICED_AFTER: f64 = 200.0;
    fn last_text(node: &Node) -> Option<Node> {
        let children = node.child_nodes();
        let inner = (0..children.length()).rev().filter_map(|i| children.item(i)).find_map(|child| last_text(&child));
        inner.or_else(|| (node.node_type() == Node::TEXT_NODE && !node.node_value()?.is_empty()).then(|| node.clone()))
    }
    let timer = Timer::new();
    Effect::new(move |_| {
        let Some(text) = zone.get().and_then(|el| last_text(&el)) else { return };
        let original = text.node_value().unwrap_or_default();
        let marked = format!("{original}{MARK}");
        text.set_node_value(Some(&marked));
        timer.start(NOTICED_AFTER, move || {
            if text.node_value().as_ref() == Some(&marked) {
                text.set_node_value(Some(&original));
            }
        });
    });
}
