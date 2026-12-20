//! Notifications empilées : d'après `toast.tsx` (MIT, shadcn) et Toast de Base UI (MIT).
//!
//! [`ToastStack`] les affiche toutes faites. Les autres composants servent à composer sa propre pile.

use super::button::Button;
use super::generated::{ButtonSize, ButtonVariant};
use crate::behavior::{Phase, VISUALLY_HIDDEN, after_animations_of, auto_id, flag};
use crate::cn;
use crate::icons::{Icon, lucide};
use crate::overlay::SwipeDirection;
use crate::overlay::dom::{
    Listener, Slot, Timer, active_element, body, cleanup, contains, focus, hold, listen, listen_touch, microtask, num,
    observe_size, prop, set_style, target_of,
};
use crate::overlay::popup::{focus_guard, new_div};
use crate::overlay::swipe::Pose;
use crate::toast::{Reaction, ToastKind};
use leptos::context::Provider;
use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{self, Event, FocusEvent, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent, TouchEvent};
use send_wrapper::SendWrapper;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Distance en pixels à partir de laquelle un glissement ferme la notification.
const SWIPE: f64 = 40.0;
/// Recul en pixels après lequel un glissement est abandonné.
const CHANGE_OF_MIND: f64 = 10.0;

// ------------------------------------------------------------------ messages

/// Contenu d'une notification.
///
/// ```
/// # use rustui::{ToastKind, ToastMessage};
/// let saved = ToastMessage::new().title("Saved").description("All changes are stored.").kind(ToastKind::Success);
/// ```
#[derive(Clone, Default)]
pub struct ToastMessage {
    title: Option<String>,
    description: Option<String>,
    kind: Option<ToastKind>,
    timeout: Option<Duration>,
    is_urgent: Option<bool>,
    action: Option<(String, Reaction<MouseEvent>)>,
    on_close: Option<Reaction<()>>,
}

impl ToastMessage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(self, title: impl Into<String>) -> Self {
        Self { title: Some(title.into()), ..self }
    }

    pub fn description(self, description: impl Into<String>) -> Self {
        Self { description: Some(description.into()), ..self }
    }

    pub fn kind(self, kind: ToastKind) -> Self {
        Self { kind: Some(kind), ..self }
    }

    /// Temps d'affichage. Zéro garde la notification jusqu'à ce qu'on la ferme.
    pub fn timeout(self, timeout: Duration) -> Self {
        Self { timeout: Some(timeout), ..self }
    }

    /// Annonce le message sans attendre la fin de la lecture en cours.
    pub fn urgent(self) -> Self {
        Self { is_urgent: Some(true), ..self }
    }

    /// Bouton proposé dans la notification.
    pub fn action(self, label: impl Into<String>, on_click: impl Fn(MouseEvent) + Send + Sync + 'static) -> Self {
        Self { action: Some((label.into(), Reaction::new(on_click))), ..self }
    }

    pub fn on_close(self, on_close: impl Fn() + Send + Sync + 'static) -> Self {
        Self { on_close: Some(Reaction::new(move |()| on_close())), ..self }
    }

    /// Remplace ce que `other` précise.
    fn merge(&mut self, other: Self) {
        fn keep<T>(old: &mut Option<T>, new: Option<T>) {
            if new.is_some() {
                *old = new;
            }
        }
        keep(&mut self.title, other.title);
        keep(&mut self.description, other.description);
        keep(&mut self.kind, other.kind);
        keep(&mut self.timeout, other.timeout);
        keep(&mut self.is_urgent, other.is_urgent);
        keep(&mut self.action, other.action);
        keep(&mut self.on_close, other.on_close);
    }
}

/// Notification envoyée par un [`ToastManager`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ToastKey(u32);

#[derive(Clone)]
struct Item {
    key: ToastKey,
    message: ToastMessage,
    phase: Option<Phase>,
    /// En trop : elle attend, invisible, qu'une autre se ferme.
    limited: bool,
    height: f64,
    /// Posé par la notification affichée.
    element: Option<Slot>,
}

impl Item {
    fn is_ending(&self) -> bool {
        self.phase == Some(Phase::Ending)
    }

    fn lasts(&self, default: f64) -> Option<f64> {
        let timeout = self.message.timeout.map_or(default, |timeout| timeout.as_secs_f64() * 1000.0);
        (self.message.kind != Some(ToastKind::Loading) && timeout > 0.0).then_some(timeout)
    }
}

/// Place d'une notification dans la pile.
#[derive(Clone, Copy, PartialEq)]
struct Rank {
    /// Rang parmi toutes les notifications, puis parmi celles qui ne se ferment pas.
    index: i32,
    visible: i32,
    offset: f64,
}

struct Countdown {
    handle: Option<TimeoutHandle>,
    start: f64,
    delay: f64,
    remaining: f64,
}

impl Countdown {
    fn stop(&mut self) -> bool {
        self.handle.take().inspect(TimeoutHandle::clear).is_some()
    }
}

#[derive(Default)]
struct Clock {
    countdowns: HashMap<ToastKey, Countdown>,
    paused: bool,
}

/// Envoie, met à jour et ferme des notifications. À créer, puis à donner à un seul [`ToastStack`] ou [`ToastProvider`].
///
/// ```ignore
/// let toasts = ToastManager::new();
/// view! {
///     <Button on:click=move |_| { toasts.add(ToastMessage::new().title("Saved")); }>"Save"</Button>
///     <ToastStack manager=toasts />
/// }
/// ```
#[derive(Clone, Copy)]
pub struct ToastManager {
    items: RwSignal<Vec<Item>>,
    hovering: RwSignal<bool>,
    focused: RwSignal<bool>,
    window_focused: RwSignal<bool>,
    viewport: Slot,
    /// Élément qui avait le focus avant F6.
    before: Slot,
    clock: StoredValue<Clock>,
    /// Temps d'affichage par défaut, et nombre de notifications visibles.
    limits: StoredValue<(f64, usize)>,
}

impl Default for ToastManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastManager {
    pub fn new() -> Self {
        let manager = Self {
            items: RwSignal::new(Vec::new()),
            hovering: RwSignal::new(false),
            focused: RwSignal::new(false),
            window_focused: RwSignal::new(true),
            viewport: Slot::new(),
            before: Slot::new(),
            clock: StoredValue::new(Clock::default()),
            limits: StoredValue::new((5000.0, 3)),
        };
        on_cleanup(move || {
            manager.clock.try_update_value(|clock| {
                for countdown in clock.countdowns.values_mut() {
                    countdown.stop();
                }
            });
        });
        manager
    }

    /// Notifications présentes, la plus récente d'abord.
    pub fn keys(self) -> Vec<ToastKey> {
        self.items.with(|items| items.iter().map(|item| item.key).collect())
    }

    /// Type d'une notification.
    pub fn kind(self, key: ToastKey) -> Option<ToastKind> {
        self.read(key, |item| item.message.kind).flatten()
    }

    #[expect(clippy::should_implement_trait, reason = "nom de la méthode dans Base UI")]
    pub fn add(self, message: ToastMessage) -> ToastKey {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        let key = ToastKey(NEXT.fetch_add(1, Ordering::Relaxed));
        let (default, limit) = self.limits.get_value();
        let item = Item { key, message, phase: Some(Phase::Starting), limited: false, height: 0.0, element: None };
        let lasts = item.lasts(default);
        self.change(|items| {
            items.insert(0, item);
            let active = items.iter().filter(|item| !item.is_ending()).count();
            let mut excess = active.saturating_sub(limit);
            for item in items.iter_mut().rev() {
                item.limited = !item.is_ending() && excess > 0;
                if item.limited {
                    excess -= 1;
                }
            }
        });
        if let Some(delay) = lasts {
            self.count_down(key, delay);
        }
        key
    }

    /// Remplace ce que `message` précise et garde le reste. Préciser la durée relance le compte à rebours.
    pub fn update(self, key: ToastKey, message: ToastMessage) {
        let default = self.limits.get_value().0;
        let retimed = message.timeout.is_some();
        let read = |items: &mut Vec<Item>| {
            let item = items.iter_mut().find(|item| item.key == key && !item.is_ending())?;
            let was = item.lasts(default);
            item.message.merge(message);
            Some((was, item.lasts(default)))
        };
        let Some((was, now)) = self.items.try_update(read).flatten() else { return };
        let has = self.clock.with_value(|clock| clock.countdowns.contains_key(&key));
        match now {
            None => self.forget(key),
            Some(delay) if !has || was != now || retimed => {
                self.forget(key);
                self.count_down(key, delay);
            }
            Some(_) => {}
        }
    }

    pub fn close(self, key: ToastKey) {
        let Some(item) = untrack(|| self.read(key, Item::clone)) else { return };
        self.forget(key);
        let limit = self.limits.get_value().1;
        let alone = self.items.with_untracked(|items| items.len() == 1);
        self.change(|items| {
            let mut active = 0;
            for item in items {
                if item.key == key {
                    item.phase = Some(Phase::Ending);
                    item.height = 0.0;
                } else if !item.is_ending() {
                    item.limited = active >= limit;
                    active += 1;
                }
            }
        });
        if alone {
            self.hovering.set(false);
            self.focused.set(false);
        }
        if let Some(on_close) = item.message.on_close.filter(|_| item.phase != Some(Phase::Ending)) {
            on_close.run(());
        }
        self.move_focus_from(key);
    }

    /// Ferme toutes les notifications.
    pub fn close_all(self) {
        for key in untrack(|| self.keys()) {
            self.close(key);
        }
    }

    // -------------------------------------------------------------- état

    fn read<R>(self, key: ToastKey, read: impl FnOnce(&Item) -> R) -> Option<R> {
        self.items.with(|items| items.iter().find(|item| item.key == key).map(read))
    }

    fn change(self, change: impl FnOnce(&mut Vec<Item>)) {
        let empty = self.items.try_update(|items| {
            change(items);
            items.is_empty()
        });
        if empty == Some(true) {
            self.hovering.set(false);
            self.focused.set(false);
        }
    }

    fn change_one(self, key: ToastKey, change: impl FnOnce(&mut Item)) {
        self.change(|items| {
            if let Some(item) = items.iter_mut().find(|item| item.key == key) {
                change(item);
            }
        });
    }

    fn remove(self, key: ToastKey) {
        self.change(|items| items.retain(|item| item.key != key));
    }

    fn rank(self, key: ToastKey) -> Rank {
        let mut rank = Rank { index: -1, visible: 0, offset: 0.0 };
        self.items.with(|items| {
            for (index, item) in items.iter().enumerate() {
                if item.key == key {
                    let visible = if item.is_ending() { -1 } else { rank.visible };
                    return Rank { index: index as i32, visible, ..rank };
                }
                rank.offset += item.height;
                rank.visible += i32::from(!item.is_ending());
            }
            Rank { index: -1, visible: -1, offset: 0.0 }
        })
    }

    /// Pile étalée, parce qu'on la survole ou qu'on l'a rejointe au clavier.
    fn is_expanded(self) -> bool {
        self.hovering.get() || self.focused.get()
    }

    // -------------------------------------------------------------- comptes à rebours

    fn forget(self, key: ToastKey) {
        self.clock.update_value(|clock| {
            if let Some(mut countdown) = clock.countdowns.remove(&key) {
                countdown.stop();
            }
        });
    }

    fn arm(self, key: ToastKey, delay: f64) -> Option<TimeoutHandle> {
        let end = move || {
            self.clock.try_update_value(|clock| clock.countdowns.remove(&key));
            if !self.items.is_disposed() {
                self.close(key);
            }
        };
        set_timeout_with_handle(end, Duration::from_millis(delay as u64)).ok()
    }

    fn count_down(self, key: ToastKey, delay: f64) {
        let waits = untrack(|| self.is_expanded() || !self.window_focused.get());
        let handle = if waits { None } else { self.arm(key, delay) };
        let start = if waits { 0.0 } else { js_sys::Date::now() };
        self.clock.update_value(|clock| {
            clock.countdowns.insert(key, Countdown { handle, start, delay, remaining: delay });
        });
        if waits {
            self.pause();
        }
    }

    fn pause(self) {
        self.clock.update_value(|clock| {
            if std::mem::replace(&mut clock.paused, true) {
                return;
            }
            let now = js_sys::Date::now();
            for countdown in clock.countdowns.values_mut() {
                if countdown.stop() {
                    countdown.remaining = (countdown.delay - (now - countdown.start)).max(0.0);
                }
            }
        });
    }

    fn resume(self) {
        self.clock.update_value(|clock| {
            if !std::mem::replace(&mut clock.paused, false) {
                return;
            }
            for (key, countdown) in &mut clock.countdowns {
                countdown.stop();
                if countdown.remaining <= 0.0 {
                    countdown.remaining = countdown.delay;
                }
                countdown.handle = self.arm(*key, countdown.remaining);
                countdown.start = js_sys::Date::now();
            }
        });
    }

    // -------------------------------------------------------------- focus

    fn restore_focus(self) {
        if let Some(before) = self.before.peek() {
            focus(&before, true);
        }
    }

    /// La notification fermée avait le focus au clavier : il passe à la suivante, ou revient d'où il venait.
    fn move_focus_from(self, key: ToastKey) {
        let Some(active) = active_element() else { return };
        if !self.viewport.holds(Some(&active)) || !is_focus_visible(&active) {
            return;
        }
        let next = self.items.with_untracked(|items| {
            let at = items.iter().position(|item| item.key == key)?;
            let stays = |item: &&Item| !item.is_ending();
            let next = items[at + 1..].iter().find(stays).or_else(|| items[..at].iter().rev().find(stays));
            next.and_then(|item| item.element)
        });
        match next {
            Some(next) => {
                if let Some(next) = next.peek() {
                    focus(&next, false);
                }
            }
            None => self.restore_focus(),
        }
    }
}

fn is_focus_visible(el: &HtmlElement) -> bool {
    el.matches(":focus-visible").unwrap_or(false)
}

// ------------------------------------------------------------------ pile

/// Gestionnaire du [`ToastProvider`] qui entoure le composant courant.
///
/// # Panics
///
/// Hors d'un `ToastProvider`.
pub fn use_toast_manager() -> ToastManager {
    expect_context()
}

#[component]
pub fn ToastProvider(
    manager: ToastManager,
    /// Temps d'affichage par défaut.
    #[prop(default = Duration::from_secs(5))]
    timeout: Duration,
    /// Nombre de notifications visibles à la fois.
    #[prop(default = 3)]
    limit: usize,
    children: Children,
) -> impl IntoView {
    manager.limits.set_value((timeout.as_secs_f64() * 1000.0, limit));
    view! { <Provider value=manager>{children()}</Provider> }
}

/// Rend son contenu à la fin du document.
#[component]
pub fn ToastPortal(children: ChildrenFn) -> impl IntoView {
    let id = auto_id(MaybeProp::default());
    Effect::new(move |_| {
        let Some(id) = id.get() else { return };
        let node = new_div();
        node.set_id(&id);
        let _ = node.set_attribute("data-base-ui-portal", "");
        let _ = node.set_attribute("data-slot", "toast-portal");
        let _ = body().append_child(&node);
        let children = children.clone();
        let mounted = mount_to(node.clone(), move || untrack(|| children()));
        cleanup(move || {
            drop(mounted);
            node.remove();
        });
    });
}

/// Zone de l'écran où les notifications s'empilent. F6 y mène.
#[component]
pub fn ToastViewport(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let toasts = use_toast_manager();
    let slot = toasts.viewport;
    let any = Memo::new(move |_| toasts.items.with(|items| !items.is_empty()));
    let guarded = Memo::new(move |_| any.get() && toasts.before.get().is_some());
    let ending = Memo::new(move |_| toasts.items.with(|items| items.iter().any(Item::is_ending)));
    let touching = StoredValue::new(false);
    // La souris est sortie pendant une animation ou un geste : la pile se replie ensuite.
    let left = StoredValue::new(false);
    // Le focus vient d'une sentinelle : il ne fait que passer.
    let passing = StoredValue::new(false);

    let fold = move || {
        toasts.resume();
        toasts.hovering.set(false);
    };
    let fold_if_left = move || {
        let busy = !toasts.window_focused.get_untracked() || ending.get_untracked() || touching.get_value();
        if !busy && left.get_value() {
            fold();
            left.set_value(false);
        }
    };
    Effect::new(move |_| {
        ending.track();
        fold_if_left();
    });
    let back_in_window = Timer::new();
    Effect::new(move |_| {
        let Some(viewport) = slot.get().filter(|_| any.get()) else { return };
        let window = window();
        let is_window = |ev: &Event| ev.target().is_some_and(|target| target.is_instance_of::<web_sys::Window>());
        let place = viewport.clone();
        hold([
            listen(&window, "keydown", false, {
                let viewport = viewport.clone();
                move |ev: KeyboardEvent| {
                    let inside = target_of(&ev).is_some_and(|target| viewport.is_same_node(Some(&target)));
                    if ev.key() == "F6" && !inside {
                        ev.prevent_default();
                        toasts.before.set(active_element());
                        focus(&viewport, true);
                        toasts.pause();
                        toasts.focused.set(true);
                    }
                }
            }),
            listen(&window, "blur", true, move |ev: FocusEvent| {
                if is_window(&ev) {
                    toasts.window_focused.set(false);
                    toasts.pause();
                }
            }),
            listen(&window, "focus", true, move |ev: FocusEvent| {
                if ev.related_target().is_some() {
                    return;
                }
                let inside = target_of(&ev).is_some_and(|target| contains(Some(&viewport), Some(&target)));
                if !inside || !active_element().is_some_and(|active| is_focus_visible(&active)) {
                    toasts.resume();
                }
                // Après l'évènement `focus` de l'élément qui le reçoit.
                back_in_window.start(0.0, move || toasts.window_focused.set(true));
            }),
            listen(&document(), "pointerdown", true, move |ev: PointerEvent| {
                let inside = target_of(&ev).is_some_and(|target| contains(Some(&place), Some(&target)));
                if ev.pointer_type() == "touch" && !inside {
                    toasts.resume();
                    toasts.hovering.set(false);
                    toasts.focused.set(false);
                }
            }),
        ]);
    });
    let guard = move || {
        guarded.get().then(|| {
            focus_guard(None, Slot::new(), move |ev| {
                let Some(viewport) = slot.peek() else { return };
                passing.set_value(true);
                let from = ev.related_target().and_then(|from| from.dyn_into::<HtmlElement>().ok());
                if from.is_some_and(|from| from == viewport) {
                    let first = toasts.items.with_untracked(|items| items.first().and_then(|item| item.element));
                    if let Some(first) = first.and_then(Slot::peek) {
                        focus(&first, false);
                    }
                } else {
                    toasts.restore_focus();
                }
            })
        })
    };
    let enter = move |_| {
        toasts.pause();
        toasts.hovering.set(true);
        left.set_value(false);
    };
    let leave = move |_| {
        if ending.get_untracked() || touching.get_value() {
            left.set_value(true);
        } else {
            fold();
        }
    };
    let focused = move || {
        if passing.try_update_value(std::mem::take).unwrap_or(false) || toasts.focused.get_untracked() {
            return;
        }
        // Un clic ne garde pas la pile étalée.
        if active_element().is_some_and(|active| is_focus_visible(&active)) {
            toasts.focused.set(true);
            toasts.pause();
        }
    };
    let blurred = move |ev: FocusEvent| {
        let next = ev.related_target().and_then(|next| next.dyn_into::<web_sys::Node>().ok());
        // Absent quand la pile quitte la page avec le focus.
        if toasts.focused.try_get_untracked() == Some(true) && !slot.holds(next.as_ref()) {
            toasts.focused.set(false);
            toasts.resume();
        }
    };
    let keys = move |ev: KeyboardEvent| {
        let on_viewport =
            || slot.peek().zip(target_of(&ev)).is_some_and(|(slot, target)| slot.is_same_node(Some(&target)));
        if ev.key() == "Tab" && ev.shift_key() && on_viewport() {
            ev.prevent_default();
            toasts.restore_focus();
            toasts.resume();
        }
    };
    let release = move |ev: PointerEvent| {
        if ev.pointer_type() == "touch" {
            touching.set_value(false);
            fold_if_left();
        }
    };
    let front = move || {
        let height = toasts.items.with(|items| items.first().map_or(0.0, |item| item.height));
        (height > 0.0).then(|| format!("{}px", num(height)))
    };
    // Les messages urgents sont aussi annoncés à part, tant que la pile n'a pas le focus.
    let urgent = move || {
        let is_urgent = |item: &&Item| item.message.is_urgent == Some(true);
        let said = toasts.items.with(|items| {
            let texts = items.iter().filter(is_urgent).map(|item| {
                let ToastMessage { title, description, .. } = item.message.clone();
                view! {
                    <div role="alert" aria-atomic="true">
                        <div>{title}</div>
                        <div>{description}</div>
                    </div>
                }
            });
            texts.collect::<Vec<_>>()
        });
        (!said.is_empty() && !toasts.focused.get()).then(|| view! { <div style=VISUALLY_HIDDEN>{said}</div> })
    };
    view! {
        {guard}
        <div
            data-slot="toast-viewport"
            class=move || {
                cn!(
                    "pointer-events-none fixed inset-x-4 bottom-4 z-50 mx-auto w-auto max-w-sm outline-none sm:right-4 sm:left-auto sm:mx-0 sm:w-full",
                    class.get().unwrap_or_default()
                )
            }
            tabindex="-1"
            role="region"
            aria-live="polite"
            aria-atomic="false"
            aria-relevant="additions text"
            aria-label="Notifications"
            data-expanded=move || flag(toasts.is_expanded())
            style=("--toast-frontmost-height", front)
            on:mouseenter=enter
            on:mousemove=enter
            on:mouseleave=leave
            on:focusin=move |_| focused()
            on:focusout=blurred
            on:keydown=keys
            on:pointerup=release
            on:pointercancel=release
            on:click=move |_| focused()
            on:pointerdown=move |ev| touching.update_value(|touching| *touching |= ev.pointer_type() == "touch")
            {..slot.capture()}
        >
            {guard}
            {children()}
            {guard}
        </div>
        {urgent}
    }
}

// ------------------------------------------------------------------ une notification

type Point = (f64, f64);

#[derive(Clone, Copy, PartialEq)]
enum Axis {
    Across,
    Along,
}

/// Glissement en cours. `Default` est l'état de repos.
#[derive(Clone, Copy, Default)]
struct Swipe {
    pointer: Option<i32>,
    start: Point,
    baseline: Point,
    moved: bool,
    intended: Option<SwipeDirection>,
    furthest: f64,
    cancelled: bool,
    axis: Option<Axis>,
}

/// Ce que le glissement change à l'écran.
#[derive(Clone, Copy, Default, PartialEq)]
struct Drag {
    active: bool,
    dismissed: bool,
    direction: Option<SwipeDirection>,
    pose: Pose,
    offset: Point,
}

#[derive(Clone, Copy)]
struct Notice {
    key: ToastKey,
    toasts: ToastManager,
    message: Memo<ToastMessage>,
    rank: Memo<Rank>,
    slot: Slot,
    title_id: RwSignal<Option<String>>,
    description_id: RwSignal<Option<String>>,
}

// Deux messages ne se comparent pas : chaque mise à jour en est une nouvelle.
impl PartialEq for ToastMessage {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

impl Notice {
    fn kind(self) -> Option<&'static str> {
        self.message.with(|message| message.kind.map(ToastKind::as_str))
    }

    /// Hauteur naturelle, sans celle que la pile impose. Le premier calcul termine aussi l'état de départ.
    fn measure(self) {
        let Some(el) = self.slot.peek() else { return };
        let style = el.style();
        let imposed = style.get_property_value("height").unwrap_or_default();
        set_style(&el, "height", Some("auto"));
        let height = f64::from(el.offset_height());
        set_style(&el, "height", Some(&imposed).filter(|height| !height.is_empty()).map(String::as_str));
        let current = self.toasts.items.with_untracked(|items| {
            let item = items.iter().find(|item| item.key == self.key)?;
            Some((item.height, item.phase))
        });
        let Some((before, phase)) = current.filter(|(_, phase)| *phase != Some(Phase::Ending)) else { return };
        if before != height || phase.is_some() {
            self.toasts.change_one(self.key, |item| {
                item.height = height;
                item.phase = None;
            });
        }
    }
}

/// Une notification de la pile. Elle se jette vers le bas ou vers la droite, et se ferme avec Échap.
#[component]
pub fn ToastRoot(
    toast: ToastKey,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Côtés vers lesquels elle se jette.
    #[prop(default = vec![SwipeDirection::Down, SwipeDirection::Right])]
    swipe_direction: Vec<SwipeDirection>,
    children: Children,
) -> impl IntoView {
    const CLASSES: [&str; 12] = [
        "cn-toast group/toast pointer-events-auto absolute right-0 bottom-0 z-[calc(1000-var(--toast-index))] w-full origin-bottom border bg-popover text-popover-foreground shadow-lg will-change-transform outline-none select-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50",
        "[--gap:0.75rem] [--height:var(--toast-frontmost-height,var(--toast-height))] [--offset-y:calc(var(--toast-offset-y)*-1+calc(var(--toast-index)*var(--gap)*-1)+var(--toast-swipe-movement-y))] [--peek:0.75rem] [--scale:calc(max(0,1-(var(--toast-index)*0.1)))] [--shrink:calc(1-var(--scale))]",
        "h-(--height) [transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)-(var(--toast-index)*var(--peek))-(var(--shrink)*var(--height))))_scale(var(--scale))] [transition:transform_500ms_cubic-bezier(0.22,1,0.36,1),opacity_500ms,height_150ms]",
        "after:absolute after:top-full after:left-0 after:h-[calc(var(--gap)+1px)] after:w-full after:content-['']",
        "data-expanded:h-(--toast-height) data-expanded:[transform:translateX(var(--toast-swipe-movement-x))_translateY(var(--offset-y))]",
        "data-limited:opacity-0 data-starting-style:[transform:translateY(150%)]",
        "[&[data-ending-style]:not([data-limited]):not([data-swipe-direction])]:[transform:translateY(150%)]",
        "data-ending-style:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))]",
        "data-ending-style:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))] data-ending-style:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))]",
        "data-ending-style:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))]",
        "data-expanded:data-ending-style:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))] data-expanded:data-ending-style:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))]",
        "data-expanded:data-ending-style:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))] data-expanded:data-ending-style:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))]",
    ];
    let toasts = use_toast_manager();
    // Une notification retirée garde ses dernières données jusqu'à sa disparition.
    let last = untrack(|| toasts.read(toast, Item::clone)).expect("notification absente du gestionnaire");
    let item = Memo::new_with_compare(
        move |before: Option<&Item>| {
            toasts.read(toast, Item::clone).or_else(|| before.cloned()).unwrap_or_else(|| last.clone())
        },
        |_, _| true,
    );
    let slot = Slot::new();
    toasts.items.update_untracked(|items| {
        if let Some(item) = items.iter_mut().find(|item| item.key == toast) {
            item.element = Some(slot);
        }
    });
    let notice = Notice {
        key: toast,
        toasts,
        message: Memo::new(move |_| item.with(|item| item.message.clone())),
        rank: Memo::new(move |before: Option<&Rank>| {
            let rank = toasts.rank(toast);
            if rank.index < 0 { before.copied().unwrap_or(rank) } else { rank }
        }),
        slot,
        title_id: RwSignal::new(None),
        description_id: RwSignal::new(None),
    };
    provide_context(notice);
    let phase = Memo::new(move |_| item.with(|item| item.phase));
    let limited = Memo::new(move |_| item.with(|item| item.limited));
    let height = Memo::new(move |_| item.with(|item| item.height));
    let expanded = Memo::new(move |_| toasts.is_expanded());
    Effect::new(move |_| {
        if phase.get() == Some(Phase::Ending) {
            after_animations_of(
                move || slot.peek(),
                move || {
                    if phase.try_get_untracked() == Some(Some(Phase::Ending)) {
                        toasts.remove(toast);
                    }
                },
            );
        }
    });

    let sides = StoredValue::new(swipe_direction);
    let drag = RwSignal::new(Drag::default());
    let swiping = Swiping { notice, sides, drag, swipe: StoredValue::default(), page: StoredValue::new(None) };
    Effect::new(move |_| {
        let Some(el) = slot.get().filter(|_| sides.with_value(|sides| !sides.is_empty())) else { return };
        // Sans quoi le doigt ferait défiler la page.
        hold(listen_touch(&el, "touchmove", false, |ev: TouchEvent| ev.prevent_default()));
    });
    let style = move || {
        let (drag, rank) = (drag.get(), notice.rank.get());
        let (x, y) = (drag.offset.0 - drag.pose.x, drag.offset.1 - drag.pose.y);
        let mut style = String::new();
        if drag.active {
            let Drag { offset, pose, .. } = drag;
            style.push_str(&format!(
                "transition:none;transform:translateX({}px) translateY({}px) scale({});",
                num(offset.0),
                num(offset.1),
                num(pose.scale)
            ));
        }
        let index = if phase.get() == Some(Phase::Ending) { rank.index } else { rank.visible };
        style.push_str(&format!(
            "--toast-swipe-movement-x:{}px;--toast-swipe-movement-y:{}px;--toast-index:{index};--toast-offset-y:{}px",
            num(x),
            num(y),
            num(rank.offset)
        ));
        if height.get() > 0.0 {
            style.push_str(&format!(";--toast-height:{}px", num(height.get())));
        }
        style
    };
    let urgent = move || notice.message.with(|message| message.is_urgent == Some(true));
    let keys = move |ev: KeyboardEvent| {
        if ev.key() == "Escape" && slot.holds(active_element().as_deref().map(AsRef::as_ref)) {
            toasts.close(toast);
        }
    };
    view! {
        <div
            data-slot="toast"
            class=move || cn!(CLASSES.join(" "), class.get().unwrap_or_default())
            role=move || if urgent() { "alertdialog" } else { "dialog" }
            tabindex="0"
            aria-modal="false"
            aria-labelledby=move || notice.title_id.get()
            aria-describedby=move || notice.description_id.get()
            aria-hidden=move || (urgent() && !toasts.focused.get()).then_some("true")
            inert=move || limited.get()
            data-starting-style=move || flag(phase.get() == Some(Phase::Starting))
            data-ending-style=move || flag(phase.get() == Some(Phase::Ending))
            data-expanded=move || flag(expanded.get())
            data-limited=move || flag(limited.get())
            data-type=move || notice.kind()
            data-swiping=move || flag(drag.get().active)
            data-swipe-direction=move || drag.get().direction.map(SwipeDirection::as_str)
            style=style
            on:keydown=keys
            on:pointerdown=move |ev| swiping.start(&ev)
            on:pointermove=move |ev| swiping.follow(&ev)
            on:pointerup=move |ev| swiping.end(&ev)
            on:pointercancel=move |ev| swiping.end(&ev)
            {..slot.capture()}
        >
            {children()}
        </div>
    }
}

#[derive(Clone, Copy)]
struct Swiping {
    notice: Notice,
    sides: StoredValue<Vec<SwipeDirection>>,
    drag: RwSignal<Drag>,
    swipe: StoredValue<Swipe>,
    page: StoredValue<Option<SendWrapper<[Listener; 2]>>>,
}

fn at(ev: &PointerEvent) -> Point {
    (f64::from(ev.client_x()), f64::from(ev.client_y()))
}

impl Swiping {
    fn goes(self, side: SwipeDirection) -> bool {
        self.sides.with_value(|sides| sides.contains(&side))
    }

    fn start(self, ev: &PointerEvent) {
        const OWN: &str = "button,a,input,textarea,[role=\"button\"],[data-base-ui-swipe-ignore],[data-swipe-ignore]";
        if ev.button() != 0 || self.sides.with_value(Vec::is_empty) {
            return;
        }
        let toasts = self.notice.toasts;
        if ev.pointer_type() == "touch" {
            toasts.pause();
        }
        if target_of(ev).is_some_and(|target| target.closest(OWN).is_ok_and(|own| own.is_some())) {
            return;
        }
        let Some(el) = self.notice.slot.peek() else { return };
        let pointer = ev.pointer_id();
        self.swipe.set_value(Swipe { pointer: Some(pointer), start: at(ev), baseline: at(ev), ..Swipe::default() });
        let pose = Pose::of(&el);
        self.drag.update(|drag| *drag = Drag { active: true, pose, offset: (pose.x, pose.y), ..*drag });
        toasts.hovering.set(true);
        let page = document();
        let ends = ["pointerup", "pointercancel"];
        let ends = ends.map(|name| listen(&page, name, false, move |ev: PointerEvent| self.end(&ev)));
        self.page.set_value(Some(SendWrapper::new(ends)));
        let _ = el.set_pointer_capture(pointer);
    }

    fn follow(self, ev: &PointerEvent) {
        let mut swipe = self.swipe.get_value();
        if swipe.pointer != Some(ev.pointer_id()) {
            return;
        }
        ev.prevent_default();
        let here = at(ev);
        let first = !swipe.moved;
        if first {
            // Sur iOS, le premier mouvement arrive longtemps après l'appui.
            swipe.start = here;
            swipe.moved = true;
        }
        let moved = |name: &str| prop(ev, name).as_f64().unwrap_or(0.0);
        let turned = |moved: f64, here: f64, base: f64| moved < 0.0 && here > base || moved > 0.0 && here < base;
        if turned(moved("movementY"), here.1, swipe.baseline.1) {
            swipe.baseline.1 = here.1;
        }
        if turned(moved("movementX"), here.0, swipe.baseline.0) {
            swipe.baseline.0 = here.0;
        }
        let delta = (here.0 - swipe.start.0, here.1 - swipe.start.1);
        let back = (here.0 - swipe.baseline.0, here.1 - swipe.baseline.1);
        let across = self.goes(SwipeDirection::Left) || self.goes(SwipeDirection::Right);
        let along = self.goes(SwipeDirection::Up) || self.goes(SwipeDirection::Down);
        // L'axe choisi ne compte qu'au mouvement suivant.
        let axis = swipe.axis;
        if axis.is_none() && across && along && delta.0.hypot(delta.1) >= 1.0 {
            swipe.axis = Some(if delta.0.abs() > delta.1.abs() { Axis::Across } else { Axis::Along });
        }
        let mut direction = None;
        if let Some(intended) = swipe.intended {
            let distance = intended.along(back);
            let both_ways = self.goes(SwipeDirection::Left) && self.goes(SwipeDirection::Right)
                || self.goes(SwipeDirection::Up) && self.goes(SwipeDirection::Down);
            if distance > SWIPE {
                swipe.cancelled = false;
                direction = Some(intended);
            } else if !both_ways && swipe.furthest - distance >= CHANGE_OF_MIND {
                swipe.cancelled = true;
            }
        } else {
            let sideways = || if delta.0 > 0.0 { SwipeDirection::Right } else { SwipeDirection::Left };
            let upright = || if delta.1 > 0.0 { SwipeDirection::Down } else { SwipeDirection::Up };
            let candidate = match axis {
                Some(Axis::Along) => (delta.1 != 0.0).then(upright),
                Some(Axis::Across) => (delta.0 != 0.0).then(sideways),
                None if delta.0.abs() >= delta.1.abs() => Some(sideways()),
                None => Some(upright()),
            };
            if let Some(candidate) = candidate.filter(|side| self.goes(*side)) {
                swipe.intended = Some(candidate);
                swipe.furthest = candidate.along(delta);
                direction = Some(candidate);
            }
        }
        // Un côté interdit résiste.
        let damped = |delta: f64, back: SwipeDirection, forth: SwipeDirection| {
            let held = delta > 0.0 && !self.goes(forth) || delta < 0.0 && !self.goes(back);
            if held { delta.signum() * delta.abs().sqrt() } else { delta }
        };
        self.drag.update(|drag| {
            drag.offset = (drag.pose.x, drag.pose.y);
            if across && axis != Some(Axis::Along) {
                drag.offset.0 += damped(delta.0, SwipeDirection::Left, SwipeDirection::Right);
            }
            if along && axis != Some(Axis::Across) {
                drag.offset.1 += damped(delta.1, SwipeDirection::Up, SwipeDirection::Down);
            }
            drag.direction = direction.or(drag.direction);
        });
        self.swipe.set_value(swipe);
    }

    fn end(self, ev: &PointerEvent) {
        let swipe = self.swipe.get_value();
        if swipe.pointer != Some(ev.pointer_id()) {
            return;
        }
        self.swipe.set_value(Swipe::default());
        if let Some(page) = self.page.try_update_value(Option::take).flatten() {
            microtask(move || drop(page));
        }
        let drag = self.drag.get_untracked();
        let delta = (drag.offset.0 - drag.pose.x, drag.offset.1 - drag.pose.y);
        let abandoned = ev.type_() == "pointercancel" || swipe.cancelled;
        let thrown = self.sides.with_value(|sides| sides.iter().copied().find(|side| side.along(delta) > SWIPE));
        match thrown.filter(|_| !abandoned) {
            Some(direction) => {
                self.drag.set(Drag { active: false, dismissed: true, direction: Some(direction), ..drag });
                self.notice.toasts.close(self.notice.key);
            }
            None => self.drag.set(Drag { active: false, direction: None, offset: (drag.pose.x, drag.pose.y), ..drag }),
        }
    }
}

#[component]
pub fn ToastContent(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let notice = expect_context::<Notice>();
    let slot = Slot::new();
    Effect::new(move |_| {
        let Some(el) = slot.get() else { return };
        notice.measure();
        observe_size(&el, move || notice.measure());
        let callback = Closure::<dyn FnMut()>::new(move || notice.measure());
        let Ok(observer) = web_sys::MutationObserver::new(callback.as_ref().unchecked_ref()) else { return };
        let options = web_sys::MutationObserverInit::new();
        options.set_child_list(true);
        options.set_subtree(true);
        options.set_character_data(true);
        let _ = observer.observe_with_options(&el, &options);
        cleanup(move || {
            observer.disconnect();
            drop(callback);
        });
    });
    let class = move || {
        cn!(
            "flex h-full items-center gap-3 overflow-hidden p-4 transition-opacity duration-250 ease-[cubic-bezier(0.22,1,0.36,1)] data-behind:opacity-0 data-expanded:opacity-100",
            class.get().unwrap_or_default()
        )
    };
    view! {
        <div
            data-slot="toast-content"
            class=class
            data-expanded=move || flag(notice.toasts.is_expanded())
            data-behind=move || flag(notice.rank.get().visible > 0)
            {..slot.capture()}
        >
            {children()}
        </div>
    }
}

/// Identifiant annoncé par la notification tant que le texte est présent.
fn announced(shown: Memo<bool>, target: RwSignal<Option<String>>) -> Signal<Option<String>> {
    let id = auto_id(MaybeProp::default());
    Effect::new(move |_| target.set(id.get().filter(|_| shown.get())));
    on_cleanup(move || {
        target.try_set(None);
    });
    id
}

/// Titre de la notification : celui du message, si rien d'autre n'est donné. Absent si le message n'en a pas.
#[component]
pub fn ToastTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] children: Option<ViewFn>,
) -> impl IntoView {
    let notice = expect_context::<Notice>();
    let given = children.is_some();
    let text = Memo::new(move |_| notice.message.with(|message| message.title.clone()).filter(|text| !text.is_empty()));
    let shown = Memo::new(move |_| given || text.with(Option::is_some));
    let id = announced(shown, notice.title_id);
    move || {
        let children = children.clone();
        shown.get().then(move || {
            view! {
                <h2
                    data-slot="toast-title"
                    class=move || cn!("text-sm font-medium", class.get().unwrap_or_default())
                    data-type=move || notice.kind()
                    id=move || id.get()
                >
                    {match children {
                        Some(children) => children.run(),
                        None => (move || text.get()).into_any(),
                    }}
                </h2>
            }
        })
    }
}

/// Texte de la notification : celui du message, si rien d'autre n'est donné. Absent si le message n'en a pas.
#[component]
pub fn ToastDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] children: Option<ViewFn>,
) -> impl IntoView {
    let notice = expect_context::<Notice>();
    let given = children.is_some();
    let text =
        Memo::new(move |_| notice.message.with(|message| message.description.clone()).filter(|text| !text.is_empty()));
    let shown = Memo::new(move |_| given || text.with(Option::is_some));
    let id = announced(shown, notice.description_id);
    move || {
        let children = children.clone();
        shown.get().then(move || {
            view! {
                <p
                    data-slot="toast-description"
                    class=move || cn!("text-sm text-muted-foreground", class.get().unwrap_or_default())
                    data-type=move || notice.kind()
                    id=move || id.get()
                >
                    {match children {
                        Some(children) => children.run(),
                        None => (move || text.get()).into_any(),
                    }}
                </p>
            }
        })
    }
}

/// Bouton du message. Absent si le message n'en propose pas.
#[component]
pub fn ToastAction(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let notice = expect_context::<Notice>();
    let shown = Memo::new(move |_| notice.message.with(|message| message.action.is_some()));
    let label = move || notice.message.with(|message| message.action.as_ref().map(|(label, _)| label.clone()));
    let press = move |ev| {
        let action = notice.message.with_untracked(|message| message.action.clone());
        if let Some((_, on_click)) = action {
            on_click.run(ev);
        }
    };
    let class = Signal::derive(move || cn!("shrink-0", class.get().unwrap_or_default()));
    move || {
        shown.get().then(|| {
            view! {
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    data_slot="toast-action"
                    class=class
                    attr:data-type=move || notice.kind()
                    on:click=press
                >
                    {label}
                </Button>
            }
        })
    }
}

#[component]
pub fn ToastClose(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let notice = expect_context::<Notice>();
    let focused = RwSignal::new(false);
    let hidden = move || if notice.toasts.is_expanded() || focused.get() { "false" } else { "true" };
    let class = Signal::derive(move || {
        cn!(
            "relative shrink-0 text-muted-foreground after:absolute after:-inset-2 after:content-[''] hover:text-foreground",
            class.get().unwrap_or_default()
        )
    });
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            data_slot="toast-close"
            class=class
            attr:aria-label="Close toast"
            attr:aria-hidden=hidden
            attr:data-type=move || notice.kind()
            on:click=move |_| notice.toasts.close(notice.key)
            on:focus=move |_| focused.set(true)
            on:blur=move |_| focused.set(false)
        >
            {match children {
                Some(children) => children(),
                None => view! { <Icon icon=lucide::XICON /> }.into_any(),
            }}
        </Button>
    }
}

/// Icône du type de la notification. Absente si le message n'en a pas.
#[component]
pub fn ToastTypeIcon(#[prop(into)] kind: Signal<Option<ToastKind>>) -> impl IntoView {
    let icon = |kind| match kind {
        ToastKind::Success => view! { <Icon icon=lucide::CIRCLE_CHECK_ICON /> }.into_any(),
        ToastKind::Info => view! { <Icon icon=lucide::INFO_ICON /> }.into_any(),
        ToastKind::Warning => view! { <Icon icon=lucide::TRIANGLE_ALERT_ICON /> }.into_any(),
        ToastKind::Error => view! { <Icon icon=lucide::OCTAGON_XICON class="text-destructive" /> }.into_any(),
        ToastKind::Loading => view! { <Icon icon=lucide::LOADER2_ICON class="animate-spin" /> }.into_any(),
    };
    move || {
        kind.get().map(|kind| {
            view! {
                <span
                    data-slot="toast-icon"
                    class="shrink-0 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4"
                >
                    {icon(kind)}
                </span>
            }
        })
    }
}

/// Pile de notifications en bas à droite de l'écran.
#[component]
pub fn ToastStack(
    manager: ToastManager,
    /// Temps d'affichage par défaut.
    #[prop(default = Duration::from_secs(5))]
    timeout: Duration,
    /// Nombre de notifications visibles à la fois.
    #[prop(default = 3)]
    limit: usize,
) -> impl IntoView {
    let one = move |key: ToastKey| {
        view! {
            <ToastRoot toast=key>
                <ToastContent>
                    <ToastTypeIcon kind=Signal::derive(move || manager.kind(key)) />
                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                        <ToastTitle />
                        <ToastDescription />
                    </div>
                    <ToastAction />
                    <ToastClose />
                </ToastContent>
            </ToastRoot>
        }
    };
    view! {
        <ToastProvider manager=manager timeout=timeout limit=limit>
            <ToastPortal>
                <ToastViewport>
                    <For each=move || manager.keys() key=|key| *key children=one />
                </ToastViewport>
            </ToastPortal>
        </ToastProvider>
    }
}
