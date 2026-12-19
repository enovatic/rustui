//! Mécanismes partagés par les composants interactifs. Ils reproduisent le comportement de Base UI.

use leptos::attr::any_attribute::{AnyAttribute, IntoAnyAttribute};
use leptos::leptos_dom::helpers::queue_microtask;
use leptos::prelude::*;
use leptos::tachys::html::directive::directive;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};
use send_wrapper::SendWrapper;
use std::sync::atomic::{AtomicU32, Ordering};

static NEXT: AtomicU32 = AtomicU32::new(1);

/// `Some("")` quand la condition est vraie : un attribut présent sans valeur, ou absent.
pub(crate) fn flag(on: bool) -> Option<&'static str> {
    on.then_some("")
}

/// Vrai dans la page, faux pendant le rendu côté serveur.
pub(crate) const fn in_browser() -> bool {
    cfg!(all(target_arch = "wasm32", not(feature = "ssr")))
}

/// Vrai quand la fenêtre fait moins de 768 pixels de large. Faux sur le serveur et au premier affichage.
pub fn use_is_mobile() -> Signal<bool> {
    let is_mobile = RwSignal::new(false);
    let measure = move || {
        let narrow = window().inner_width().ok().and_then(|width| width.as_f64()).is_some_and(|width| width < 768.0);
        if is_mobile.get_untracked() != narrow {
            is_mobile.set(narrow);
        }
    };
    Effect::new(move || {
        measure();
        let listener = window_event_listener(leptos::ev::resize, move |_| measure());
        on_cleanup(move || listener.remove());
    });
    is_mobile.into()
}

// ------------------------------------------------------------------ référence vers un élément

/// Élément du DOM associé à un composant. Vide côté serveur et avant le montage.
#[derive(Clone, Copy)]
pub(crate) struct ElementSlot(StoredValue<Option<SendWrapper<HtmlElement>>>);

impl ElementSlot {
    pub fn new() -> Self {
        Self(StoredValue::new(None))
    }

    pub fn get(self) -> Option<HtmlElement> {
        self.0.try_get_value().flatten().map(|el| (*el).clone())
    }

    pub fn set(self, el: HtmlElement) {
        self.0.set_value(Some(SendWrapper::new(el)));
    }

    pub fn input(self) -> Option<HtmlInputElement> {
        self.get()?.dyn_into().ok()
    }

    /// Attribut à poser sur l'élément à retenir.
    pub fn capture(self) -> AnyAttribute {
        fn store(el: Element, slot: ElementSlot) {
            slot.0.set_value(el.dyn_into::<HtmlElement>().ok().map(SendWrapper::new));
        }
        directive(store as fn(Element, ElementSlot), self).into_any_attr()
    }
}

// ------------------------------------------------------------------ valeurs contrôlées ou non

/// État piloté par une prop si elle est fournie, sinon par le composant lui-même.
pub(crate) struct Controlled<T: Send + Sync + 'static> {
    external: Signal<Option<T>>,
    internal: RwSignal<T>,
    on_change: Option<Callback<T>>,
}

impl<T: Send + Sync + 'static> Clone for Controlled<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Send + Sync + 'static> Copy for Controlled<T> {}

impl<T: Clone + Send + Sync + 'static> Controlled<T> {
    pub fn new(
        external: impl Fn() -> Option<T> + Send + Sync + 'static,
        default: T,
        on_change: Option<Callback<T>>,
    ) -> Self {
        Self { external: Signal::derive(external), internal: RwSignal::new(default), on_change }
    }

    /// Comme `new`, mais l'état interne est un signal que le composant peut aussi remplacer sans prévenir l'appelant.
    pub fn driven(
        external: impl Fn() -> Option<T> + Send + Sync + 'static,
        internal: RwSignal<T>,
        on_change: Option<Callback<T>>,
    ) -> Self {
        Self { external: Signal::derive(external), internal, on_change }
    }

    /// État gardé dans un signal que l'appelant possède déjà.
    pub fn over(state: RwSignal<T>) -> Self {
        Self { external: Signal::stored(None), internal: state, on_change: None }
    }

    pub fn get(self) -> T {
        self.external.get().unwrap_or_else(|| self.internal.get())
    }

    pub fn get_untracked(self) -> T {
        self.external.get_untracked().unwrap_or_else(|| self.internal.get_untracked())
    }

    pub fn is_controlled(self) -> bool {
        self.external.get_untracked().is_some()
    }

    /// Prévient l'appelant ; l'état interne ne change que si la prop n'est pas fournie.
    pub fn set(self, value: T) {
        if !self.is_controlled() {
            self.internal.set(value.clone());
        }
        if let Some(on_change) = self.on_change {
            on_change.run(value);
        }
    }
}

impl Controlled<Option<String>> {
    /// Choix unique qui peut être vide au départ. L'appelant n'est prévenu que d'un vrai choix.
    pub fn optional(value: MaybeProp<String>, default: Option<String>, on_change: Option<Callback<String>>) -> Self {
        let on_change = on_change.map(|f| {
            Callback::new(move |chosen: Option<String>| {
                if let Some(chosen) = chosen {
                    f.run(chosen);
                }
            })
        });
        Self::new(move || value.get().map(Some), default, on_change)
    }
}

/// Liste de valeurs : accepte `"a"`, `["a", "b"]` ou un `Vec`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Values(pub Vec<String>);

impl From<&str> for Values {
    fn from(value: &str) -> Self {
        Self(vec![value.to_string()])
    }
}
impl<const N: usize> From<[&str; N]> for Values {
    fn from(values: [&str; N]) -> Self {
        Self(values.iter().map(ToString::to_string).collect())
    }
}
impl<S: Into<String>> From<Vec<S>> for Values {
    fn from(values: Vec<S>) -> Self {
        Self(values.into_iter().map(Into::into).collect())
    }
}

// ------------------------------------------------------------------ identifiants

/// Identifiant explicite, ou généré après le montage pour que le HTML du serveur reste stable.
pub(crate) fn auto_id(explicit: MaybeProp<String>) -> Signal<Option<String>> {
    let generated = RwSignal::new(None::<String>);
    Effect::new(move |_| generated.set(Some(format!("rustui-{}", NEXT.fetch_add(1, Ordering::Relaxed)))));
    Signal::derive(move || explicit.get().or_else(|| generated.get()))
}

/// Donne un identifiant à l'élément après le montage, sauf si l'appelant en a posé un.
pub(crate) fn ensure_id(slot: ElementSlot) {
    Effect::new(move |_| {
        if let Some(el) = slot.get().filter(|el| el.id().is_empty()) {
            el.set_id(&format!("rustui-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
        }
    });
}

/// Relie un contrôle rendu en `<span>` au `<label>` natif de son champ masqué.
pub(crate) fn labelled_by(input: ElementSlot, input_id: MaybeProp<String>) -> RwSignal<Option<String>> {
    let label_id = RwSignal::new(None);
    Effect::new(move |_| {
        let source = input_id.get();
        let Some(input) = input.input() else { return };
        let wrapping = input.parent_element().filter(|p| p.tag_name() == "LABEL");
        let label = wrapping.or_else(|| input.labels()?.get(0)?.dyn_into().ok());
        label_id.set(label.map(|label| {
            if label.id().is_empty() {
                let base = source.unwrap_or_else(|| format!("rustui-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
                label.set_id(&format!("{base}-label"));
            }
            label.id()
        }));
    });
    label_id
}

// ------------------------------------------------------------------ collections ordonnées

struct Entry {
    id: u32,
    el: SendWrapper<HtmlElement>,
    value: String,
}

/// Éléments enfants d'un composant, dans l'ordre du document.
#[derive(Clone, Copy)]
pub(crate) struct Collection(RwSignal<Vec<Entry>>);

/// Place d'un élément dans une [`Collection`].
#[derive(Clone, Copy)]
pub(crate) struct Member {
    collection: Collection,
    id: u32,
}

impl Collection {
    pub fn new() -> Self {
        Self(RwSignal::new(Vec::new()))
    }

    /// Inscrit un élément après son montage, jusqu'à sa suppression.
    pub fn join(self, slot: ElementSlot, value: String) -> Member {
        const FOLLOWING: u16 = 4;
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        Effect::new(move |_| {
            let Some(el) = slot.get() else { return };
            let value = value.clone();
            self.0.update(|entries| {
                entries.retain(|e| e.id != id);
                let at = entries.partition_point(|e| e.el.compare_document_position(&el) & FOLLOWING != 0);
                entries.insert(at, Entry { id, el: SendWrapper::new(el), value });
            });
        });
        on_cleanup(move || {
            self.0.try_update(|entries| entries.retain(|e| e.id != id));
        });
        Member { collection: self, id }
    }

    pub fn elements(self) -> Vec<HtmlElement> {
        self.0.with_untracked(|entries| entries.iter().map(|e| (*e.el).clone()).collect())
    }

    /// L'appelant sera notifié des ajouts et retraits.
    pub fn track(self) {
        self.0.track();
    }

    /// Couples valeur et élément ; l'appelant est notifié des ajouts et retraits.
    pub fn entries(self) -> Vec<(String, HtmlElement)> {
        self.0.with(|entries| entries.iter().map(|e| (e.value.clone(), (*e.el).clone())).collect())
    }
}

impl Member {
    /// Rang de l'élément, absent avant le montage.
    pub fn index(self) -> Option<usize> {
        self.collection.0.with(|entries| entries.iter().position(|e| e.id == self.id))
    }
}

// ------------------------------------------------------------------ navigation au clavier

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    Horizontal,
    Vertical,
    Both,
}

/// Signale aux boutons qu'ils sont dans un groupe parcouru avec les flèches.
#[derive(Clone, Copy)]
pub(crate) struct InGroup;

/// Groupe dont un seul élément est atteint par Tab ; les flèches déplacent le focus à l'intérieur.
#[derive(Clone, Copy)]
pub(crate) struct Roving {
    pub items: Collection,
    pub highlighted: RwSignal<usize>,
    /// Les touches Début et Fin vont aux extrémités.
    home_end: bool,
    skip_disabled: bool,
    /// Passe d'une extrémité à l'autre.
    looping: bool,
}

pub(crate) fn is_disabled(el: &Element) -> bool {
    el.has_attribute("disabled") || el.get_attribute("aria-disabled").as_deref() == Some("true")
}

impl Roving {
    pub fn new(home_end: bool, skip_disabled: bool) -> Self {
        Self { items: Collection::new(), highlighted: RwSignal::new(0), home_end, skip_disabled, looping: true }
    }

    pub fn without_loop(self) -> Self {
        Self { looping: false, ..self }
    }

    /// À appeler une fois les enfants construits : place le point d'entrée sur l'élément actif.
    pub fn start_on_active(self) {
        Effect::new(move |_| {
            let elements = self.items.elements();
            if let Some(i) = elements.iter().position(|el| el.has_attribute("data-composite-item-active")) {
                self.highlighted.set(i);
            }
        });
    }

    pub fn tabindex(self, member: Member) -> &'static str {
        if member.index() == Some(self.highlighted.get()) { "0" } else { "-1" }
    }

    pub fn on_focus(self, member: Member) {
        if let Some(i) = untrack(move || member.index()) {
            self.highlighted.set(i);
        }
    }

    /// Vrai si le focus se déplace.
    pub fn keydown(self, ev: &KeyboardEvent, axis: Axis, allow_shift: bool) -> bool {
        let key = ev.key();
        let edge = self.home_end && matches!(key.as_str(), "Home" | "End");
        let (along, down) = (axis != Axis::Vertical, axis != Axis::Horizontal);
        let forward = (along && key == "ArrowRight") || (down && key == "ArrowDown");
        let backward = (along && key == "ArrowLeft") || (down && key == "ArrowUp");
        let modified = ev.ctrl_key() || ev.alt_key() || ev.meta_key() || (ev.shift_key() && !allow_shift);
        if !(edge || forward || backward) || modified || caret_moves(ev, axis) {
            return false;
        }
        let elements = self.items.elements();
        let usable = |i: &usize| !self.skip_disabled || !is_disabled(&elements[*i]);
        let Some(first) = (0..elements.len()).find(usable) else { return false };
        let last = (0..elements.len()).rfind(usable).unwrap_or(first);
        let current = self.highlighted.get_untracked();
        let next = match key.as_str() {
            "Home" => first,
            "End" => last,
            _ if forward && current >= last => {
                if self.looping {
                    first
                } else {
                    current
                }
            }
            _ if backward && current <= first => {
                if self.looping {
                    last
                } else {
                    current
                }
            }
            _ if forward => (current + 1..elements.len()).find(usable).unwrap_or(current),
            _ => (0..current).rfind(usable).unwrap_or(current),
        };
        if next == current {
            return false;
        }
        ev.prevent_default();
        self.highlighted.set(next);
        let target = elements[next].clone();
        queue_microtask(move || {
            let _ = target.focus();
        });
        true
    }
}

/// Dans un champ de saisie, les flèches déplacent d'abord le curseur ; elles ne changent d'élément qu'aux extrémités.
fn caret_moves(ev: &KeyboardEvent, axis: Axis) -> bool {
    let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()).filter(|el| !is_disabled(el)) else {
        return false;
    };
    if !matches!(target.tag_name().as_str(), "INPUT" | "TEXTAREA") {
        return false;
    }
    let number = |name: &str| js_sys::Reflect::get(&target, &name.into()).ok().and_then(|v| v.as_f64());
    let (start, end) = (number("selectionStart"), number("selectionEnd"));
    let Some(start) = start else { return target.tag_name() == "TEXTAREA" };
    let value = js_sys::Reflect::get(&target, &"value".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
    let (forward, backward) =
        if axis == Axis::Vertical { ("ArrowDown", "ArrowUp") } else { ("ArrowRight", "ArrowLeft") };
    ev.shift_key()
        || end != Some(start)
        || (ev.key() != backward && start < value.encode_utf16().count() as f64)
        || (ev.key() != forward && start > 0.0)
}

/// Espace active un bouton de groupe dès l'appui, sans second clic au relâchement.
pub(crate) fn space_clicks(ev: &KeyboardEvent) {
    if ev.key() == " " && ev.target() == ev.current_target() {
        ev.prevent_default();
        if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok())
            && !is_disabled(&el)
        {
            el.click();
        }
    }
}

/// Empêche le clic natif que le navigateur ajoute au relâchement d'Espace.
pub(crate) fn swallow_space(ev: &KeyboardEvent) {
    if ev.key() == " " && ev.target() == ev.current_target() {
        ev.prevent_default();
    }
}

// ------------------------------------------------------------------ apparition et disparition

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    Starting,
    Ending,
}

/// Garde un élément dans le DOM jusqu'à la fin de son animation de sortie.
#[derive(Clone, Copy)]
pub(crate) struct Presence {
    pub mounted: RwSignal<bool>,
    pub phase: RwSignal<Option<Phase>>,
}

impl Presence {
    pub fn new(open: Signal<bool>, slot: ElementSlot) -> Self {
        let presence = Self { mounted: RwSignal::new(open.get_untracked()), phase: RwSignal::new(None) };
        let turn = StoredValue::new(0u32);
        Effect::new(move |before: Option<bool>| {
            let now = open.get();
            if before.unwrap_or(presence.mounted.get_untracked()) == now {
                return now;
            }
            turn.update_value(|t| *t += 1);
            let this = turn.get_value();
            let current = move || turn.try_get_value() == Some(this);
            if now {
                if !presence.mounted.get_untracked() {
                    presence.phase.set(Some(Phase::Starting));
                    presence.mounted.set(true);
                }
                request_animation_frame(move || {
                    if current() {
                        presence.phase.set(None);
                    }
                });
            } else {
                presence.phase.set(Some(Phase::Ending));
                after_animations(slot, move || {
                    if current() {
                        presence.mounted.set(false);
                        presence.phase.set(None);
                    }
                });
            }
            now
        });
        presence
    }

    pub fn starting(self) -> Option<&'static str> {
        flag(self.phase.get() == Some(Phase::Starting))
    }

    pub fn ending(self) -> Option<&'static str> {
        flag(self.phase.get() == Some(Phase::Ending))
    }
}

/// Exécute `done` quand les animations et transitions en cours sur l'élément sont terminées.
pub(crate) fn after_animations(slot: ElementSlot, done: impl FnOnce() + 'static) {
    after_animations_of(move || slot.get(), done);
}

pub(crate) fn after_animations_of(el: impl Fn() -> Option<HtmlElement> + 'static, done: impl FnOnce() + 'static) {
    request_animation_frame(move || {
        spawn_local(async move {
            if let Some(el) = el() {
                for animation in running_animations(&el) {
                    if let Ok(finished) = js_sys::Reflect::get(&animation, &"finished".into())
                        && let Ok(promise) = finished.dyn_into::<js_sys::Promise>()
                    {
                        // Une animation interrompue compte comme terminée.
                        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                    }
                }
            }
            done();
        });
    });
}

/// Comme [`after_animations_of`], mais une animation interrompue ne compte pas : on attend celle qui la remplace.
pub(crate) fn after_animations_settle(
    el: HtmlElement,
    alive: impl Fn() -> bool + 'static,
    done: impl FnOnce() + 'static,
) {
    request_animation_frame(move || {
        spawn_local(async move {
            let text = |of: &JsValue, name: &str| js_sys::Reflect::get(of, &name.into()).unwrap_or(JsValue::UNDEFINED);
            loop {
                let finished: js_sys::Array = running_animations(&el).iter().map(|a| text(a, "finished")).collect();
                let completed = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::all(&finished)).await.is_ok();
                if !alive() {
                    return;
                }
                if completed {
                    done();
                    return;
                }
                let moving = |a: &JsValue| {
                    text(a, "pending").is_truthy() || text(a, "playState").as_string().as_deref() != Some("finished")
                };
                if !running_animations(&el).iter().any(moving) {
                    return;
                }
            }
        });
    });
}

fn running_animations(el: &HtmlElement) -> Vec<JsValue> {
    animations_of(el, false)
}

/// Animations en cours sur l'élément et, si `subtree`, sur son contenu.
pub(crate) fn animations_of(el: &HtmlElement, subtree: bool) -> Vec<JsValue> {
    let Ok(method) = js_sys::Reflect::get(el, &"getAnimations".into()) else { return Vec::new() };
    let Ok(method) = method.dyn_into::<js_sys::Function>() else { return Vec::new() };
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"subtree".into(), &subtree.into());
    method.call1(el, &options).map(|list| js_sys::Array::from(&list).to_vec()).unwrap_or_default()
}

/// Panneau repliable : présence, plus hauteur et largeur exposées au CSS pendant l'animation.
#[derive(Clone, Copy)]
pub(crate) struct Panel {
    pub presence: Presence,
    size: RwSignal<Option<(i32, i32)>>,
    /// Un panneau ouvert dès le départ ne joue pas son animation d'ouverture.
    still: RwSignal<bool>,
    open: Signal<bool>,
}

impl Panel {
    pub fn new(open: Signal<bool>, slot: ElementSlot) -> Self {
        let initially = open.get_untracked();
        let presence = Presence { mounted: RwSignal::new(initially), phase: RwSignal::new(None) };
        let panel = Self { presence, size: RwSignal::new(None), still: RwSignal::new(initially), open };
        let turn = StoredValue::new(0u32);
        let measure = move || {
            let Some(el) = slot.get() else { return false };
            let (height, width) = (el.scroll_height(), el.scroll_width());
            panel.size.set(Some((height, width)));
            height > 0 || width > 0
        };
        Effect::new(move |before: Option<bool>| {
            let now = open.get();
            if before.unwrap_or(initially) == now {
                return now;
            }
            turn.update_value(|t| *t += 1);
            let this = turn.get_value();
            let current = move || turn.try_get_value() == Some(this);
            if now {
                presence.phase.set(Some(Phase::Starting));
                presence.mounted.set(true);
                request_animation_frame(move || {
                    if !current() {
                        return;
                    }
                    measure();
                    presence.phase.set(None);
                    after_animations(slot, move || {
                        if current() {
                            panel.size.set(None);
                        }
                    });
                });
            } else {
                if slot.get().is_some_and(|el| is_animated(&el, "animationDuration")) {
                    panel.still.set(false);
                }
                if !measure() {
                    presence.mounted.set(false);
                    return now;
                }
                request_animation_frame(move || {
                    if !current() {
                        return;
                    }
                    presence.phase.set(Some(Phase::Ending));
                    after_animations(slot, move || {
                        if current() {
                            presence.mounted.set(false);
                            presence.phase.set(None);
                            panel.size.set(None);
                        }
                    });
                });
            }
            now
        });
        panel
    }

    pub fn style(self, name: &str) -> String {
        let px = |v: Option<i32>| v.map_or_else(|| "auto".to_string(), |v| format!("{v}px"));
        let size = self.size.get();
        let still = if self.open.get() && self.still.get() { ";animation-name:none" } else { "" };
        format!("--{name}-panel-height:{};--{name}-panel-width:{}{still}", px(size.map(|s| s.0)), px(size.map(|s| s.1)))
    }
}

fn is_animated(el: &HtmlElement, property: &str) -> bool {
    let Ok(Some(style)) = window().get_computed_style(el) else { return false };
    let value = js_sys::Reflect::get(&style, &property.into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
    value.split(',').any(|part| part.trim().trim_end_matches('s').parse::<f64>().is_ok_and(|d| d > 0.0))
}

// ------------------------------------------------------------------ champs masqués

/// Style d'un élément présent pour les formulaires et les lecteurs d'écran, mais invisible.
pub(crate) const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:fixed;top:0;left:0";
/// Variante pour un champ nommé, qui doit suivre le défilement afin que ses erreurs natives s'affichent au bon endroit.
pub(crate) const VISUALLY_HIDDEN_INPUT: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:absolute";

/// Reporte sur le champ masqué un clic reçu par le contrôle visible.
pub(crate) fn press(input: ElementSlot, modifiers: (bool, bool, bool, bool)) {
    let Some(input) = input.get() else { return };
    let init = web_sys::PointerEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    init.set_shift_key(modifiers.0);
    init.set_ctrl_key(modifiers.1);
    init.set_alt_key(modifiers.2);
    init.set_meta_key(modifiers.3);
    if let Ok(event) = web_sys::PointerEvent::new_with_event_init_dict("click", &init) {
        let _ = input.dispatch_event(&event);
    }
}

/// Entrée valide le formulaire, comme dans un champ natif, en passant par son bouton d'envoi.
pub(crate) fn submit_form(input: ElementSlot) {
    const SUBMIT: &str = "button:not([type]):not([disabled]),button[type=submit]:not([disabled]),input[type=submit]:not([disabled]),input[type=image]:not([disabled])";
    let form = input.input().and_then(|input| input.form());
    if let Some(button) = form.and_then(|f| f.query_selector(SUBMIT).ok().flatten())
        && let Ok(button) = button.dyn_into::<HtmlElement>()
    {
        button.click();
    }
}
