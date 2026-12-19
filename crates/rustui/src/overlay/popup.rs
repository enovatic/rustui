//! État d'une surface flottante, sa place dans l'arbre des surfaces, son portail et ses sentinelles de focus.

use super::dom::{
    Frame, Slot, body, disable_focus_inside, enable_focus_inside, from_outside, hold, listen, neighbour, set_style,
};
use super::lock::ScrollLock;
use super::position::{Position, Side};
use crate::behavior::{Controlled, Phase, VISUALLY_HIDDEN, after_animations_of, auto_id, flag};
use leptos::attr::Attribute;
use leptos::attr::any_attribute::AnyAttribute;
use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue, closure::Closure};
use leptos::web_sys::{Event, FocusEvent, HtmlElement, MouseEvent, Node};
use std::sync::atomic::{AtomicU32, Ordering};

/// Cause d'une ouverture ou d'une fermeture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    Press,
    Hover,
    Focus,
    Outside,
    Escape,
    Close,
    Item,
    FocusOut,
    Navigation,
    Sibling,
    Swipe,
    Cancel,
    Other,
}

/// Changement demandé, avec ce qu'il faut savoir de l'évènement d'origine.
#[derive(Clone, Debug)]
pub(crate) struct Change {
    pub reason: Reason,
    /// Type de l'évènement du navigateur (`click`, `mousemove`…).
    pub event: String,
    /// Clic produit par une touche.
    pub keyboard_click: bool,
    /// Vient d'une action réelle et non d'un appel de code.
    pub trusted: bool,
    /// Vient d'un doigt.
    pub touch: bool,
    /// Annule une ouverture en attente, sans rien changer à l'état.
    pub pending_only: bool,
}

impl Change {
    pub fn new(reason: Reason) -> Self {
        Self { reason, event: String::new(), keyboard_click: false, trusted: false, touch: false, pending_only: false }
    }

    pub fn from(reason: Reason, ev: &Event) -> Self {
        let detail = super::dom::prop(ev, "detail").as_f64().unwrap_or(0.0);
        Self {
            reason,
            event: ev.type_(),
            keyboard_click: detail == 0.0,
            trusted: ev.is_trusted(),
            touch: super::dom::prop(ev, "pointerType").as_string().as_deref() == Some("touch"),
            pending_only: false,
        }
    }
}

type Hook = (u32, Callback<(bool, Change)>);
type Gate = Callback<(bool, Change), bool>;

#[derive(Clone, Copy)]
pub(crate) struct Popup {
    pub id: u32,
    pub parent: Option<u32>,
    pub state: Controlled<bool>,
    pub open: Signal<bool>,
    pub mounted: RwSignal<bool>,
    pub phase: RwSignal<Option<Phase>>,
    pub trigger: Slot,
    /// Élément placé par rapport à l'ancre ; la surface elle-même pour une fenêtre.
    pub floating: Slot,
    /// Élément qui reçoit le focus.
    pub surface: Slot,
    pub portal: Slot,
    pub surface_id: Signal<Option<String>>,
    pub reason: RwSignal<Option<Reason>>,
    /// Type de l'évènement qui a ouvert la surface.
    pub opened_by: StoredValue<String>,
    pub instant: RwSignal<Option<&'static str>>,
    /// Ouverte avec le doigt.
    pub touch: RwSignal<bool>,
    pub title_id: RwSignal<Option<String>>,
    pub description_id: RwSignal<Option<String>>,
    /// Surface qui n'en est pas une, comme une liste posée dans la page : Échap et les appuis au dehors la
    /// traversent et ferment son parent.
    pub escape_bubbles: StoredValue<bool>,
    pub escape: RwSignal<bool>,
    /// Compte parmi les surfaces ouvertes depuis son parent. Une infobulle n'en fait pas partie.
    pub linked: bool,
    /// Ouverte depuis une surface de la même famille.
    pub nested: bool,
    /// Côté de l'écran où la surface est rendue.
    pub side: StoredValue<Side>,
    pub guards: Guards,
    /// Peut refuser un changement demandé.
    pub gate: StoredValue<Option<Gate>>,
    hooks: StoredValue<Vec<Hook>>,
}

/// Sentinelles qui captent le focus autour de la surface et de son déclencheur.
#[derive(Clone, Copy)]
pub(crate) struct Guards {
    pub before_inside: Slot,
    pub after_inside: Slot,
    pub before_outside: Slot,
    pub after_outside: Slot,
    pub before_trigger: Slot,
    pub after_trigger: Slot,
    /// Le gestionnaire de focus de la surface est-il non modal et actif ?
    pub outer: RwSignal<bool>,
    pub close_on_focus_out: RwSignal<bool>,
}

impl Guards {
    fn new() -> Self {
        Self {
            before_inside: Slot::new(),
            after_inside: Slot::new(),
            before_outside: Slot::new(),
            after_outside: Slot::new(),
            before_trigger: Slot::new(),
            after_trigger: Slot::new(),
            outer: RwSignal::new(false),
            close_on_focus_out: RwSignal::new(true),
        }
    }
}

thread_local!(static TREE: std::cell::RefCell<Vec<Popup>> = const { std::cell::RefCell::new(Vec::new()) });
static NEXT: AtomicU32 = AtomicU32::new(1);

/// Portail le plus proche : les surfaces imbriquées s'y attachent.
#[derive(Clone, Copy)]
struct Within(Slot);

impl Popup {
    pub fn new(state: Controlled<bool>) -> Self {
        let parent = use_context::<Popup>().map(|p| p.id);
        Self::with_parent(state, parent)
    }

    pub fn with_parent(state: Controlled<bool>, parent: Option<u32>) -> Self {
        let open = Signal::derive(move || state.get());
        let popup = Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            parent,
            state,
            open,
            mounted: RwSignal::new(open.get_untracked()),
            phase: RwSignal::new(None),
            trigger: Slot::new(),
            floating: Slot::new(),
            surface: Slot::new(),
            portal: Slot::new(),
            surface_id: auto_id(MaybeProp::default()),
            reason: RwSignal::new(None),
            opened_by: StoredValue::new(String::new()),
            instant: RwSignal::new(None),
            touch: RwSignal::new(false),
            title_id: RwSignal::new(None),
            description_id: RwSignal::new(None),
            escape_bubbles: StoredValue::new(false),
            escape: RwSignal::new(true),
            linked: true,
            nested: false,
            side: StoredValue::new(Side::Bottom),
            guards: Guards::new(),
            gate: StoredValue::new(None),
            hooks: StoredValue::new(Vec::new()),
        };
        Effect::new(move |joined: Option<()>| {
            if joined.is_none() {
                TREE.with(|tree| tree.borrow_mut().push(popup));
            }
        });
        on_cleanup(move || {
            let _ = TREE.try_with(|tree| tree.borrow_mut().retain(|p| p.id != popup.id));
        });
        popup.follow_presence();
        popup
    }

    /// Garde la surface dans le document jusqu'à la fin de son animation de sortie.
    fn follow_presence(self) {
        let turn = StoredValue::new(0u32);
        let frame = Frame::new();
        Effect::new(move |before: Option<bool>| {
            let now = self.open.get();
            if before.unwrap_or(self.mounted.get_untracked()) == now {
                return now;
            }
            turn.update_value(|t| *t += 1);
            let this = turn.get_value();
            let current = move || turn.try_get_value() == Some(this);
            if now {
                if !self.mounted.get_untracked() {
                    self.phase.set(Some(Phase::Starting));
                    self.mounted.set(true);
                }
                frame.request(move || self.phase.set(None));
            } else {
                frame.cancel();
                self.phase.set(Some(Phase::Ending));
                after_animations_of(
                    move || self.surface.peek().or_else(|| self.floating.peek()),
                    move || {
                        if current() {
                            self.mounted.set(false);
                            self.phase.set(None);
                            self.touch.set(false);
                        }
                    },
                );
            }
            now
        });
    }

    pub fn nested(self) -> Self {
        Self { nested: true, ..self }
    }

    /// La même surface, pour un portail supplémentaire placé autour du sien.
    pub fn wrapping(self) -> Self {
        Self { portal: Slot::new(), guards: Guards::new(), ..self }
    }

    /// La même surface, vue d'un de ses déclencheurs : chacun retient comment il l'a ouverte.
    pub fn seen_from(self, trigger: Slot, state: Controlled<bool>) -> Self {
        Self {
            state,
            trigger,
            reason: RwSignal::new(None),
            opened_by: StoredValue::new(String::new()),
            gate: StoredValue::new(None),
            hooks: StoredValue::new(Vec::new()),
            ..self
        }
    }

    pub fn is_open(self) -> bool {
        self.state.get_untracked()
    }

    /// Demande un changement d'état. Les gestionnaires de focus et de survol sont prévenus avant l'appelant.
    pub fn set(self, open: bool, change: Change) {
        if self.gate.get_value().is_some_and(|gate| !gate.run((open, change.clone()))) {
            return;
        }
        let click_like = matches!(change.event.as_str(), "click" | "mousedown" | "keydown" | "keyup");
        if !open {
            self.opened_by.set_value(String::new());
        } else if !self.is_open() || click_like {
            self.opened_by.set_value(change.event.clone());
        }
        self.announce(open, &change);
        self.reason.set(Some(change.reason));
        self.state.set(open);
    }

    pub(crate) fn announce(self, open: bool, change: &Change) {
        for (_, hook) in self.hooks.get_value() {
            hook.run((open, change.clone()));
        }
    }

    /// Abandonne une ouverture en attente, au survol ou au focus.
    pub fn cancel_pending(self, ev: &Event) {
        self.opened_by.set_value(String::new());
        self.announce(false, &Change { pending_only: true, ..Change::from(Reason::Press, ev) });
    }

    pub fn close(self, reason: Reason) {
        self.set(false, Change::new(reason));
    }

    /// Appelle `hook` à chaque demande de changement, avant qu'il ait lieu, tant que le composant courant existe.
    pub fn on_change(self, hook: impl Fn(bool, Change) + Send + Sync + 'static) {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        self.hooks.update_value(|hooks| hooks.push((id, Callback::new(move |(open, change)| hook(open, change)))));
        on_cleanup(move || {
            self.hooks.try_update_value(|hooks| hooks.retain(|(other, _)| *other != id));
        });
    }

    // -------------------------------------------------------------- attributs

    pub fn is_starting(self) -> Option<&'static str> {
        flag(self.phase.get() == Some(Phase::Starting))
    }

    pub fn is_ending(self) -> Option<&'static str> {
        flag(self.phase.get() == Some(Phase::Ending))
    }

    /// Les transitions sont coupées sur la première image, où la surface prend sa position.
    pub fn still_while_starting(self, slot: Slot) {
        Effect::new(move |_| {
            let starting = self.phase.get() == Some(Phase::Starting);
            if let Some(el) = slot.get() {
                set_style(&el, "transition", starting.then_some("none"));
            }
        });
    }

    /// Identifiant de la surface tant qu'elle est ouverte, pour `aria-controls`.
    pub fn controls(self) -> Signal<Option<String>> {
        Signal::derive(move || if self.open.get() { self.surface_id.get() } else { None })
    }

    // -------------------------------------------------------------- arbre

    /// Surfaces ouvertes depuis celle-ci, directement ou non.
    pub fn descendants(self, only_open: bool) -> Vec<Popup> {
        let all = TREE.with(|tree| tree.borrow().clone());
        let mut found: Vec<Popup> = Vec::new();
        let mut pending = vec![self.id];
        while let Some(id) = pending.pop() {
            for child in all.iter().filter(|p| p.linked && p.parent == Some(id)) {
                if !only_open || child.is_open() {
                    found.push(*child);
                }
                pending.push(child.id);
            }
        }
        found
    }

    pub fn ancestors(self) -> Vec<Popup> {
        let all = TREE.with(|tree| tree.borrow().clone());
        let mut found = Vec::new();
        let mut parent = self.parent;
        while let Some(popup) = parent.and_then(|id| all.iter().find(|p| p.id == id)) {
            found.push(*popup);
            parent = popup.parent;
        }
        found
    }

    pub fn all() -> Vec<Popup> {
        TREE.with(|tree| tree.borrow().clone())
    }

    pub fn by_id(id: u32) -> Option<Popup> {
        TREE.with(|tree| tree.borrow().iter().find(|p| p.id == id).copied())
    }

    pub fn holds(self, node: Option<&Node>) -> bool {
        self.floating.holds(node) || self.trigger.holds(node)
    }

    /// Le nœud est-il dans la surface, son déclencheur, ou une surface ouverte depuis elle ?
    pub fn holds_in_tree(self, node: Option<&Node>) -> bool {
        self.holds(node) || self.descendants(false).iter().any(|p| p.portal.holds(node) || p.floating.holds(node))
    }

    pub fn has_open_child(self) -> bool {
        self.descendants(true).iter().any(|p| p.escape_bubbles.try_get_value() == Some(false))
    }

    /// Bloque le défilement de la page tant que la condition est vraie.
    pub fn lock_scroll(self, when: impl Fn() -> bool + Send + Sync + 'static) {
        let when = Memo::new(move |_| when());
        Effect::new(move |_| {
            if when.get() {
                hold(ScrollLock::acquire());
            }
        });
    }
}

// ------------------------------------------------------------------ portail

pub(crate) fn new_div() -> HtmlElement {
    document().create_element("div").expect("création d'un élément").unchecked_into()
}

/// Rend `content` à la fin du document tant que la surface est présente.
///
/// Rien n'est rendu côté serveur. Les sentinelles qui relient le portail à l'ordre de Tab restent à l'endroit de l'appel.
pub(crate) fn portal(
    popup: Popup,
    data_slot: Option<&'static str>,
    content: impl Fn() -> AnyView + Send + Sync + 'static,
) -> AnyView {
    portal_while(popup, popup.mounted.into(), data_slot, content)
}

/// Réaction d'un composant aux clics reçus par les surfaces ouvertes depuis son contenu : elles sont ailleurs dans le
/// document, leurs clics ne remontent donc pas jusqu'à lui.
#[derive(Clone, Copy)]
pub(crate) struct ClickOwner(pub Option<Callback<MouseEvent>>);

pub(crate) fn portal_while(
    popup: Popup,
    present: Signal<bool>,
    data_slot: Option<&'static str>,
    content: impl Fn() -> AnyView + Send + Sync + 'static,
) -> AnyView {
    let id = auto_id(MaybeProp::default());
    let within = use_context::<Within>();
    let owner = use_context::<ClickOwner>().and_then(|ClickOwner(react)| react);
    let content = std::sync::Arc::new(content);
    Effect::new(move |_| {
        if !present.get() {
            return;
        }
        let container = match within {
            Some(Within(slot)) => slot.get(),
            None => Some(body()),
        };
        let (Some(container), Some(id)) = (container, id.get()) else { return };
        let node = new_div();
        node.set_id(&id);
        let _ = node.set_attribute("data-base-ui-portal", "");
        if let Some(slot) = data_slot {
            let _ = node.set_attribute("data-slot", slot);
        }
        // Un portail qui n'en contient qu'un autre le reçoit avant les sentinelles de celui-ci.
        let before = if container.first_element_child().is_none() { container.first_child() } else { None };
        let _ = container.insert_before(&node, before.as_ref());
        popup.portal.set(Some(node.clone()));
        provide_context(Within(popup.portal));
        // Un portail imbriqué est dans celui-ci : ses clics y passent déjà.
        provide_context(ClickOwner(None));
        if let Some(react) = owner {
            // Un choix au clavier déclenche un clic fabriqué, que le menu traite seul.
            hold(listen(&node, "click", false, move |ev: MouseEvent| {
                if ev.is_trusted() {
                    react.run(ev);
                }
            }));
        }
        provide_context(popup);
        let content = std::sync::Arc::clone(&content);
        let mounted = mount_to(node.clone(), move || untrack(|| content()));
        super::dom::cleanup(move || {
            drop(mounted);
            popup.portal.set(None);
            node.remove();
        });
    });
    watch_tab_order(popup);
    outer_guards(popup, id)
}

/// Retire le contenu du portail de l'ordre de Tab quand le focus en sort, et l'y remet quand il revient.
fn watch_tab_order(popup: Popup) {
    let disabled = StoredValue::new(false);
    Effect::new(move |_| {
        let (Some(node), true) = (popup.portal.get(), popup.guards.outer.get()) else { return };
        for name in ["focusin", "focusout"] {
            let portal = node.clone();
            hold(listen::<FocusEvent>(&node, name, true, move |ev| {
                if ev.related_target().is_none() || !from_outside(ev.related_target(), Some(&portal)) {
                    return;
                }
                if name == "focusin" {
                    if disabled.get_value() {
                        enable_focus_inside(&portal);
                        disabled.set_value(false);
                    }
                } else {
                    disable_focus_inside(&portal);
                    disabled.set_value(true);
                }
            }));
        }
    });
    Effect::new(move |_| {
        if !popup.open.get()
            && let Some(node) = popup.portal.get()
        {
            enable_focus_inside(&node);
            disabled.set_value(false);
        }
    });
}

fn outer_guards(popup: Popup, id: Signal<Option<String>>) -> AnyView {
    let guards = popup.guards;
    let shown = Memo::new(move |_| guards.outer.get() && popup.open.get() && popup.portal.get().is_some());
    let before = move |ev: FocusEvent| {
        let portal = popup.portal.peek();
        if from_outside(ev.related_target(), portal.as_ref()) {
            give_focus(guards.before_inside.peek());
        } else {
            give_focus(neighbour(-1).or_else(|| popup.trigger.peek()));
        }
    };
    let after = move |ev: FocusEvent| {
        let portal = popup.portal.peek();
        if from_outside(ev.related_target(), portal.as_ref()) {
            give_focus(guards.after_inside.peek());
        } else {
            give_focus(neighbour(1).or_else(|| popup.trigger.peek()));
            if guards.close_on_focus_out.get_untracked() {
                popup.set(false, Change::from(Reason::FocusOut, &ev));
            }
        }
    };
    (move || {
        shown.get().then(|| {
            view! {
                {focus_guard(Some("outside"), guards.before_outside, before)}
                <span aria-owns=id.get_untracked() style="clip-path:inset(50%);position:fixed;top:0;left:0"></span>
                {focus_guard(Some("outside"), guards.after_outside, after)}
            }
        })
    })
    .into_any()
}

/// Le focus arrive-t-il d'ailleurs que de la surface ?
pub(crate) fn from_surface_outside(popup: Popup, ev: &FocusEvent) -> bool {
    let floating = popup.floating.peek();
    floating.is_some() && from_outside(ev.related_target(), floating.as_ref())
}

pub(crate) fn give_focus(el: Option<HtmlElement>) {
    if let Some(el) = el {
        let _ = el.focus();
    }
}

/// Sentinelle invisible qui renvoie le focus ailleurs dès qu'elle le reçoit.
pub(crate) fn focus_guard(kind: Option<&'static str>, slot: Slot, on_focus: impl Fn(FocusEvent) + 'static) -> AnyView {
    /// Sans rien d'autre à atteindre dans la page, les sentinelles se renverraient le focus sans fin.
    const MAX_HOPS: u32 = 10;
    thread_local!(static HOPS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
    let on_focus = send_wrapper::SendWrapper::new(std::rc::Rc::new(on_focus));
    Effect::new(move |_| {
        let Some(el) = slot.get() else { return };
        let on_focus = std::rc::Rc::clone(&on_focus);
        // `focusin` laisse d'abord le conteneur remettre son contenu dans l'ordre de Tab.
        hold(listen::<FocusEvent>(&el, "focusin", false, move |ev| {
            let hops = HOPS.get();
            if hops < MAX_HOPS {
                HOPS.set(hops + 1);
                on_focus(ev);
                HOPS.set(hops);
            }
        }));
    });
    view! {
        <span
            {..slot.capture()}
            tabindex="0"
            aria-hidden="true"
            data-base-ui-focus-guard=""
            data-type=kind
            style=VISUALLY_HIDDEN
        ></span>
    }
    .into_any()
}

// ------------------------------------------------------------------ attributs reçus par une surface

/// Attributs et écouteurs passés au composant d'une surface (`attr:…`, `on:…`). La surface n'existe pas encore quand Leptos les pose :
/// ils attendent sur un élément détaché, puis sont reportés à chaque ouverture.
#[derive(Clone, Copy)]
pub(crate) struct Forwarded {
    slot: crate::behavior::ElementSlot,
    /// Écouteurs demandés : nom, fonction et options, tels que passés à `addEventListener`.
    listeners: StoredValue<Vec<js_sys::Array>, LocalStorage>,
}

impl Forwarded {
    pub fn new() -> Self {
        let slot = crate::behavior::ElementSlot::new();
        let listeners = StoredValue::new_local(Vec::new());
        if crate::behavior::in_browser() {
            let stand_in = new_div();
            remember_listeners(&stand_in, listeners);
            slot.set(stand_in);
        }
        Self { slot, listeners }
    }

    pub fn onto(self, surface: Slot) {
        Effect::new(move |_| {
            let (Some(from), Some(to)) = (self.slot.get(), surface.get()) else { return };
            let attributes = from.attributes();
            for attribute in (0..attributes.length()).filter_map(|i| attributes.item(i)) {
                let _ = to.set_attribute(&attribute.name(), &attribute.value());
            }
            let Ok(add) = js_sys::Reflect::get(&to, &"addEventListener".into()) else { return };
            let add: js_sys::Function = add.unchecked_into();
            for listener in self.listeners.get_value() {
                let _ = js_sys::Reflect::apply(&add, &to, &listener);
            }
        });
    }

    /// Vue du composant, qui reçoit les attributs à la place de la surface.
    pub fn wrap(self, view: AnyView) -> impl IntoView {
        crate::forward::forward_attrs(self.slot, move |attrs: Vec<AnyAttribute>| {
            if let Some(stand_in) = self.slot.get() {
                hold(attrs.into_iter().map(|attr| Attribute::build(attr, &stand_in)).collect::<Vec<_>>());
            }
            view
        })
    }
}

/// `stand_in` n'est jamais dans la page : ses écouteurs sont retenus pour être posés sur chaque surface qui s'ouvre.
fn remember_listeners(stand_in: &HtmlElement, listeners: StoredValue<Vec<js_sys::Array>, LocalStorage>) {
    let add = Closure::<dyn Fn(JsValue, JsValue, JsValue)>::new(move |name, handler, options| {
        listeners.try_update_value(|all| all.push(js_sys::Array::of3(&name, &handler, &options)));
    });
    let _ = js_sys::Reflect::set(stand_in, &"addEventListener".into(), &add.into_js_value());
}

// ------------------------------------------------------------------ arrière-plan neutre

/// Plan invisible qui intercepte les clics destinés à la page. `hole` laisse passer ceux visant le déclencheur.
pub(crate) fn inner_backdrop(popup: Popup, slot: Slot, hole: Option<(Slot, Position)>) -> AnyView {
    Effect::new(move |_| {
        let Some(el) = slot.get() else { return };
        let hole = hole.and_then(|(hole, position)| {
            position.track_moves();
            hole.peek()
        });
        let clip = hole.map(|hole| {
            let rect = hole.get_bounding_client_rect();
            let (l, t, r, b) = (rect.left(), rect.top(), rect.right(), rect.bottom());
            format!(
                "polygon(0% 0%,100% 0%,100% 100%,0% 100%,0% 0%,{l}px {t}px,{l}px {b}px,{r}px {b}px,{r}px {t}px,{l}px {t}px)"
            )
        });
        set_style(&el, "clip-path", clip.as_deref());
    });
    view! {
        <div
            role="presentation"
            data-base-ui-inert=""
            inert=move || !popup.open.get()
            style="position:fixed;inset:0;user-select:none;-webkit-user-select:none"
            {..slot.capture()}
        ></div>
    }
    .into_any()
}
