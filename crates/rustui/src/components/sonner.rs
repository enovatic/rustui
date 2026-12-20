//! Affichage des notifications : d'après `sonner.tsx` (MIT, shadcn) et sonner (MIT, Emil Kowalski).
//!
//! Les notifications s'envoient avec [`toast`](crate::toast).

use crate::icons::{Icon, lucide};
use crate::overlay::dom::{Slot, active_element, cleanup, css, focus, hold, html, listen, prop, style_of};
use crate::toast::{
    Message, Toast, ToastClasses, ToastIcon, ToastId, ToastKind, ToastPosition, subscribe, unsubscribe,
};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Element, Event, EventTarget, HtmlElement, KeyboardEvent, PointerEvent};
use send_wrapper::SendWrapper;
use std::time::Duration;

const LIFETIME: f64 = 4000.0;
/// Durée de l'animation de sortie.
const LEAVING: Duration = Duration::from_millis(200);
/// Distance en pixels à partir de laquelle un glissement ferme la notification.
const SWIPE: f64 = 45.0;

const CROSS: &str = r#"<line x1="18" y1="6" x2="6" y2="18"></line><line x1="6" y1="6" x2="18" y2="18"></line>"#;

/// Couleurs des notifications.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToasterTheme {
    Light,
    Dark,
    /// Suit le réglage de l'appareil.
    System,
    /// Suit la page : sombre quand sa racine porte la classe `dark`, comme tous les autres composants.
    #[default]
    Page,
}

/// Distance aux bords de l'écran. Un nombre compte des pixels, un texte est une longueur CSS.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToasterOffset {
    pub top: Option<String>,
    pub right: Option<String>,
    pub bottom: Option<String>,
    pub left: Option<String>,
}

impl From<&str> for ToasterOffset {
    fn from(all: &str) -> Self {
        let side = || Some(all.to_string());
        Self { top: side(), right: side(), bottom: side(), left: side() }
    }
}

impl From<f64> for ToasterOffset {
    fn from(pixels: f64) -> Self {
        format!("{pixels}px").as_str().into()
    }
}

impl ToasterOffset {
    fn css(&self, name: &str, default: &str) -> String {
        let sides = [("top", &self.top), ("right", &self.right), ("bottom", &self.bottom), ("left", &self.left)];
        let one =
            |(side, value): (&str, &Option<String>)| format!("{name}-{side}:{};", value.as_deref().unwrap_or(default));
        sides.into_iter().map(one).collect()
    }
}

#[derive(Clone, PartialEq)]
struct Entry {
    toast: Shown,
    /// Quelqu'un a demandé sa fermeture.
    leaving: bool,
}

/// Notification comparée par son envoi.
#[derive(Clone)]
struct Shown(Toast);

impl PartialEq for Shown {
    fn eq(&self, other: &Self) -> bool {
        self.0.revision == other.0.revision
    }
}

impl std::ops::Deref for Shown {
    type Target = Toast;

    fn deref(&self) -> &Toast {
        &self.0
    }
}

#[derive(Clone, PartialEq)]
struct Height {
    id: ToastId,
    height: f64,
    position: Option<ToastPosition>,
}

#[derive(Clone, Copy)]
struct Board {
    entries: RwSignal<Vec<Entry>>,
    heights: RwSignal<Vec<Height>>,
    expanded: RwSignal<bool>,
    interacting: RwSignal<bool>,
    hidden: RwSignal<bool>,
    options: StoredValue<Options>,
}

struct Options {
    visible: usize,
    gap: f64,
    always_expanded: bool,
    duration: Option<f64>,
    close_button: bool,
    close_label: String,
    rich_colors: Option<bool>,
    invert: Option<bool>,
    unstyled: bool,
    classes: ToastClasses,
    swipes: Option<Vec<&'static str>>,
}

fn classes(parts: &[&str]) -> String {
    let parts: Vec<&str> = parts.iter().copied().filter(|part| !part.is_empty()).collect();
    parts.join(" ")
}

impl Board {
    fn receive(self, message: &Message) {
        match message {
            Message::Dismiss(id) => {
                let id = id.clone();
                request_animation_frame(move || {
                    let mark = |entries: &mut Vec<Entry>| {
                        entries
                            .iter_mut()
                            .filter(|entry| entry.toast.id.as_ref() == Some(&id))
                            .for_each(|entry| entry.leaving = true);
                    };
                    self.entries.try_update(mark);
                });
            }
            Message::Show(toast) => {
                let toast = Shown((**toast).clone());
                set_timeout(
                    move || {
                        self.entries.try_update(|entries| {
                            match entries.iter_mut().find(|entry| entry.toast.id == toast.id) {
                                Some(entry) => entry.toast = toast,
                                None => entries.insert(0, Entry { toast, leaving: false }),
                            }
                        });
                    },
                    Duration::ZERO,
                );
            }
        }
    }

    fn remove(self, id: &ToastId) {
        let is_known = |entry: &Entry| entry.toast.id.as_ref() == Some(id);
        let was_leaving =
            self.entries.try_with_untracked(|entries| entries.iter().any(|entry| is_known(entry) && entry.leaving));
        if was_leaving == Some(false) {
            id.dismiss();
        }
        self.entries.try_update(|entries| entries.retain(|entry| !is_known(entry)));
    }

    /// Notifications d'une place, la plus récente d'abord. La place par défaut reçoit celles qui n'en précisent pas.
    fn at(self, place: ToastPosition, is_default: bool) -> Vec<ToastId> {
        let is_here = |toast: &Toast| toast.position == Some(place) || toast.position.is_none() && is_default;
        self.entries.with(|entries| {
            entries.iter().filter(|entry| is_here(&entry.toast)).filter_map(|entry| entry.toast.id.clone()).collect()
        })
    }
}

/// Vrai si la page affiche son texte de droite à gauche.
fn direction() -> String {
    let given = html().get_attribute("dir").filter(|dir| !dir.is_empty() && dir != "auto");
    given.unwrap_or_else(|| css(&style_of(&html()), "direction"))
}

/// Reçoit les notifications. À poser une fois, près de la racine de l'application.
#[component]
pub fn Toaster(
    #[prop(into, optional)] position: Signal<ToastPosition>,
    #[prop(into, optional)] theme: Signal<ToasterTheme>,
    /// N'affiche que les notifications envoyées avec `.toaster(nom)`.
    #[prop(into, optional)]
    id: Option<String>,
    /// Nombre de notifications visibles à la fois.
    #[prop(default = 3)]
    visible_toasts: usize,
    /// Étale les notifications en permanence, au lieu de les empiler.
    #[prop(optional)]
    expand: bool,
    /// Espace en pixels entre deux notifications étalées.
    #[prop(default = 14.0)]
    gap: f64,
    #[prop(into, default = "24px".into())] offset: ToasterOffset,
    /// Distance aux bords sur un écran étroit.
    #[prop(into, default = "16px".into())]
    mobile_offset: ToasterOffset,
    /// Temps d'affichage par défaut.
    #[prop(into, optional)]
    duration: Option<Duration>,
    #[prop(optional)] close_button: bool,
    #[prop(optional)] rich_colors: Option<bool>,
    #[prop(optional)] invert: Option<bool>,
    #[prop(optional)] unstyled: bool,
    /// Touches qui mènent aux notifications, d'après `KeyboardEvent` : un code, ou `altKey`, `ctrlKey`…
    #[prop(default = vec!["altKey", "KeyT"])]
    hotkey: Vec<&'static str>,
    /// Côtés vers lesquels une notification se jette : ceux de sa place par défaut.
    #[prop(optional)]
    swipe_directions: Option<Vec<&'static str>>,
    #[prop(into, default = "Notifications".into())] label: String,
    #[prop(into, default = "Close toast".into())] close_label: String,
    /// Classes de chaque partie, pour toutes les notifications.
    #[prop(default = ToastClasses { toast: "cn-toast".into(), ..ToastClasses::default() })]
    classes: ToastClasses,
    #[prop(into, default = "toaster group".into())] class: String,
    /// Ajouté aux couleurs du thème.
    #[prop(into, optional)]
    style: String,
) -> impl IntoView {
    let options = Options {
        visible: visible_toasts,
        gap,
        always_expanded: expand,
        duration: duration.map(|duration| duration.as_secs_f64() * 1000.0),
        close_button,
        close_label,
        rich_colors,
        invert,
        unstyled,
        classes,
        swipes: swipe_directions,
    };
    let board = Board {
        entries: RwSignal::new(Vec::new()),
        heights: RwSignal::new(Vec::new()),
        expanded: RwSignal::new(false),
        interacting: RwSignal::new(false),
        hidden: RwSignal::new(false),
        options: StoredValue::new(options),
    };
    let list = Slot::new();
    let is_dark = RwSignal::new(false);
    Effect::new(move |_| {
        let id = id.clone();
        let key = subscribe(move |message| {
            if !matches!(message, Message::Show(toast) if toast.toaster != id) {
                board.receive(message);
            }
        });
        on_cleanup(move || unsubscribe(key));
        let check = move || board.hidden.set(prop(&document(), "hidden").is_truthy());
        check();
        hold(listen(&document(), "visibilitychange", false, move |_: Event| check()));
    });
    Effect::new(move |_| {
        let theme = theme.get();
        is_dark.set(theme == ToasterTheme::Dark);
        let query = window().match_media("(prefers-color-scheme: dark)").ok().flatten();
        if let Some(query) = query.filter(|_| theme == ToasterTheme::System) {
            is_dark.set(query.matches());
            let target: EventTarget = query.clone().into();
            hold(listen(&target, "change", false, move |_: Event| is_dark.set(query.matches())));
        }
    });
    Effect::new(move |_| {
        if theme.get() == ToasterTheme::Page {
            follow_page(is_dark);
        }
    });
    Effect::new(move |_| {
        if board.entries.with(|entries| entries.len() <= 1) {
            board.expanded.set(false);
        }
    });
    let keys = StoredValue::new(hotkey.clone());
    Effect::new(move |_| {
        hold(listen(&document(), "keydown", false, move |ev: KeyboardEvent| {
            let is_down = |key: &&str| prop(&ev, key).is_truthy() || ev.code() == *key;
            if keys.with_value(|keys| !keys.is_empty() && keys.iter().all(is_down)) {
                board.expanded.set(true);
                if let Some(list) = list.peek() {
                    focus(&list, false);
                }
            }
            if ev.code() == "Escape" && list.holds(active_element().as_deref().map(AsRef::as_ref)) {
                board.expanded.set(false);
            }
        }));
    });
    // Aucune place tant qu'il n'y a rien à montrer.
    let places = Memo::new(move |_| {
        board.entries.with(|entries| {
            let mut places = if entries.is_empty() { Vec::new() } else { vec![position.get()] };
            for place in entries.iter().filter_map(|entry| entry.toast.position) {
                if !places.contains(&place) {
                    places.push(place);
                }
            }
            places
        })
    });
    let shortcut = hotkey.join("+").replace("Key", "").replace("Digit", "");
    let offsets = offset.css("--offset", "24px") + &mobile_offset.css("--mobile-offset", "16px");
    let look = StoredValue::new((
        class,
        format!(
            "--width:356px;--gap:{gap}px;--normal-bg:var(--popover);--normal-text:var(--popover-foreground);--normal-border:var(--border);--border-radius:var(--radius);{offsets}{style}"
        ),
    ));
    let place_view = move |place: ToastPosition| {
        let (y, x) = place.sides();
        let back = StoredValue::new(None::<SendWrapper<HtmlElement>>);
        let inside = StoredValue::new(false);
        let restore = move || {
            inside.set_value(false);
            if let Some(before) = back.try_update_value(Option::take).flatten() {
                focus(&before, true);
            }
        };
        let is_locked = |target: Option<EventTarget>| {
            let target = target.and_then(|target| target.dyn_into::<Element>().ok());
            target.is_some_and(|target| target.get_attribute("data-dismissible").as_deref() == Some("false"))
        };
        let on_focus = move |ev: ev::FocusEvent| {
            if !is_locked(ev.target()) && !inside.get_value() {
                inside.set_value(true);
                let before = ev.related_target().and_then(|before| before.dyn_into().ok());
                back.set_value(before.map(SendWrapper::new));
            }
        };
        let on_blur = move |ev: ev::FocusEvent| {
            let own: HtmlElement = event_current_target(&ev);
            let next = ev.related_target().and_then(|next| next.dyn_into::<HtmlElement>().ok());
            // Le navigateur annonce aussi la perte du focus quand une notification fermée quitte la page.
            let is_leaving =
                || event_target::<Element>(&ev).closest("[data-removed=true]").is_ok_and(|toast| toast.is_some());
            if next.is_none() && is_leaving() {
                return;
            }
            if inside.try_get_value() == Some(true) && !next.is_some_and(|next| own.contains(Some(&next))) {
                restore();
            }
        };
        Effect::new(move |_| cleanup(restore));
        let front = move || board.heights.with(|heights| heights.first().map_or(0.0, |first| first.height));
        let (class, fixed) = look.get_value();
        let on_press = move |ev: PointerEvent| {
            if !is_locked(ev.target()) {
                board.interacting.set(true);
            }
        };
        let on_leave = move |_| {
            if !board.interacting.get_untracked() {
                board.expanded.set(false);
            }
        };
        view! {
            <ol
                dir=direction()
                tabindex="-1"
                class=class
                data-sonner-toaster="true"
                data-sonner-theme=move || if is_dark.get() { "dark" } else { "light" }
                data-y-position=y
                data-x-position=x
                style=move || format!("--front-toast-height:{}px;{fixed}", front())
                on:focusin=on_focus
                on:focusout=on_blur
                on:mouseenter=move |_| board.expanded.set(true)
                on:mousemove=move |_| board.expanded.set(true)
                on:mouseleave=on_leave
                on:dragend=move |_| board.expanded.set(false)
                on:pointerdown=on_press
                on:pointerup=move |_| board.interacting.set(false)
                {..list.capture()}
            >
                <For each=move || board.at(place, place == position.get()) key=ToastId::clone let:id>
                    <Notice board=board id=id place=place is_default=move || place == position.get() />
                </For>
            </ol>
        }
    };
    view! {
        <section
            aria-label=format!("{label} {shortcut}")
            tabindex="-1"
            aria-live="polite"
            aria-relevant="additions text"
            aria-atomic="false"
            data-react-aria-top-layer="true"
        >
            <For each=move || places.get() key=|place| *place children=place_view />
        </section>
    }
}

fn event_current_target(ev: &Event) -> HtmlElement {
    ev.current_target().expect("évènement sans cible").unchecked_into()
}

fn icon_of(kind: ToastKind) -> AnyView {
    match kind {
        ToastKind::Success => view! { <Icon icon=lucide::CIRCLE_CHECK_ICON class="size-4" /> }.into_any(),
        ToastKind::Info => view! { <Icon icon=lucide::INFO_ICON class="size-4" /> }.into_any(),
        ToastKind::Warning => view! { <Icon icon=lucide::TRIANGLE_ALERT_ICON class="size-4" /> }.into_any(),
        ToastKind::Error => view! { <Icon icon=lucide::OCTAGON_XICON class="size-4" /> }.into_any(),
        ToastKind::Loading => view! { <Icon icon=lucide::LOADER2_ICON class="size-4 animate-spin" /> }.into_any(),
    }
}

/// Geste en cours sur une notification.
#[derive(Clone, Copy, Default)]
struct Swipe {
    pressed_at: f64,
    from: Option<(f64, f64)>,
    is_across: Option<bool>,
}

#[component]
fn Notice(
    board: Board,
    id: ToastId,
    place: ToastPosition,
    is_default: impl Fn() -> bool + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let own = StoredValue::new(id);
    let entry = Memo::new(move |before: Option<&Option<Entry>>| {
        let found = board.entries.with(|entries| {
            own.with_value(|id| entries.iter().find(|entry| entry.toast.id.as_ref() == Some(id)).cloned())
        });
        // Retirée de la liste, elle garde son apparence le temps de quitter la page.
        found.or_else(|| before.cloned().flatten())
    });
    let toast = move || entry.get().map(|entry| entry.toast.0).unwrap_or_default();
    let peek = move || entry.get_untracked().map(|entry| entry.toast.0).unwrap_or_default();
    let options = board.options;
    let slot = Slot::new();
    let mounted = RwSignal::new(false);
    let removed = RwSignal::new(false);
    let swiping = RwSignal::new(false);
    let swiped = RwSignal::new(false);
    let swiped_out = RwSignal::new(None::<&'static str>);
    let frozen = RwSignal::new(0.0);
    let height = RwSignal::new(0.0);
    let amount = RwSignal::new(None::<(f64, f64)>);
    let swipe = StoredValue::new(Swipe::default());

    let siblings = Memo::new(move |_| {
        let place_of = |entry: &Entry| entry.toast.position;
        let mine = toast().position;
        let count = board.entries.with(|entries| entries.iter().filter(|entry| place_of(entry) == mine).count());
        let index = board.at(place, is_default()).iter().position(|id| own.with_value(|own| own == id));
        (index.unwrap_or(0), count)
    });
    let index = move || siblings.get().0;
    let offset = Memo::new(move |_| {
        let mine = toast().position;
        board.heights.with(|heights| {
            let mut above = 0.0;
            for (rank, other) in heights.iter().filter(|other| other.position == mine).enumerate() {
                if own.with_value(|own| *own == other.id) {
                    return rank as f64 * options.with_value(|options| options.gap) + above;
                }
                above += other.height;
            }
            // Pas encore mesurée.
            -options.with_value(|options| options.gap)
        })
    });
    let measured = move |next: f64| {
        height.set(next);
        let position = peek().position;
        own.with_value(|own| {
            board.heights.update(|heights| match heights.iter_mut().find(|other| other.id == *own) {
                Some(other) => other.height = next,
                None => heights.insert(0, Height { id: own.clone(), height: next, position }),
            });
        });
    };
    let forget = move || {
        own.with_value(|own| board.heights.try_update(|heights| heights.retain(|other| other.id != *own)));
    };
    let leave = move || {
        removed.set(true);
        frozen.set(offset.get_untracked());
        forget();
        let id = own.get_value();
        set_timeout(move || board.remove(&id), LEAVING);
    };
    let dismissed = move || {
        if let Some(on_dismiss) = peek().on_dismiss {
            on_dismiss.run(own.get_value());
        }
    };

    Effect::new(move |_| {
        if let Some(el) = slot.get() {
            // Mesurer avant de changer l'état donne à l'animation d'entrée son point de départ.
            measured(el.get_bounding_client_rect().height());
            mounted.set(true);
            cleanup(forget);
        }
    });
    Effect::new(move |_| {
        entry.track();
        let Some(el) = slot.peek().filter(|_| mounted.get() && !removed.get_untracked()) else { return };
        let style = leptos::web_sys::HtmlElement::style(&el);
        let before = style.get_property_value("height").unwrap_or_default();
        let _ = style.set_property("height", "auto");
        let natural = el.get_bounding_client_rect().height();
        let _ = style.set_property("height", &before);
        measured(natural);
    });

    let lifetime = Memo::new(move |_| {
        toast().duration.or_else(|| options.with_value(|options| options.duration)).unwrap_or(LIFETIME)
    });
    // Temps restant, et instants du dernier départ et de la dernière pause.
    let clock = StoredValue::new((0.0, 0.0, 0.0));
    Effect::new(move |before: Option<f64>| {
        let lifetime = lifetime.get();
        if before != Some(lifetime) {
            clock.update_value(|clock| clock.0 = lifetime);
        }
        let current = toast();
        let is_paused = board.expanded.get() | board.interacting.get() | board.hidden.get();
        if current.kind == Some(ToastKind::Loading) || current.duration == Some(f64::INFINITY) {
            return lifetime;
        }
        let now = js_sys::Date::now();
        let (left, started, paused) = clock.get_value();
        if is_paused {
            let left = if paused < started { left - (now - started) } else { left };
            clock.set_value((left, started, now));
        } else if left.is_finite() {
            clock.set_value((left, now, paused));
            let end = move || {
                if let Some(on_auto_close) = peek().on_auto_close {
                    on_auto_close.run(own.get_value());
                }
                leave();
            };
            if let Ok(timer) = set_timeout_with_handle(end, Duration::from_millis(left.max(0.0) as u64)) {
                on_cleanup(move || timer.clear());
            }
        }
        lifetime
    });
    let leaving = Memo::new(move |_| entry.with(|entry| entry.as_ref().is_some_and(|entry| entry.leaving)));
    Effect::new(move |_| {
        if leaving.get() {
            leave();
            dismissed();
        }
    });

    let is_loading = move || toast().kind == Some(ToastKind::Loading);
    let can_dismiss = move || peek().dismissible != Some(false);
    let directions = move || {
        let (y, x) = place.sides();
        options.with_value(|options| options.swipes.clone()).unwrap_or_else(|| vec![y, x])
    };
    let on_press = move |ev: PointerEvent| {
        if ev.button() == 2 || peek().kind == Some(ToastKind::Loading) || !can_dismiss() {
            return;
        }
        frozen.set(offset.get_untracked());
        let Some(target) = ev.target().and_then(|target| target.dyn_into::<Element>().ok()) else { return };
        let _ = target.set_pointer_capture(ev.pointer_id());
        swipe.update_value(|swipe| swipe.pressed_at = js_sys::Date::now());
        if target.tag_name() != "BUTTON" {
            swiping.set(true);
            swipe.update_value(|swipe| swipe.from = Some((ev.client_x().into(), ev.client_y().into())));
        }
    };
    let on_release = move |_: PointerEvent| {
        if swiped_out.get_untracked().is_some() || !can_dismiss() {
            return;
        }
        let Swipe { pressed_at, is_across, .. } = swipe.get_value();
        let (x, y) = amount.get_untracked().unwrap_or_default();
        let (distance, toward) = if is_across == Some(true) {
            (x, if x > 0.0 { "right" } else { "left" })
        } else {
            (y, if y > 0.0 { "bottom" } else { "top" })
        };
        let speed = distance.abs() / (js_sys::Date::now() - pressed_at);
        swipe.update_value(|swipe| swipe.from = None);
        if directions().contains(&toward) && (distance.abs() >= SWIPE || speed > 0.11) {
            dismissed();
            swiped_out.set(Some(match toward {
                "bottom" => "down",
                "top" => "up",
                side => side,
            }));
            leave();
            return;
        }
        amount.set(Some((0.0, 0.0)));
        swiped.set(false);
        swiping.set(false);
        swipe.update_value(|swipe| swipe.is_across = None);
    };
    let on_move = move |ev: PointerEvent| {
        let Swipe { from: Some((x, y)), is_across, .. } = swipe.get_value() else { return };
        let is_selecting =
            window().get_selection().ok().flatten().is_some_and(|text| !String::from(text.to_string()).is_empty());
        if !can_dismiss() || is_selecting {
            return;
        }
        let (dx, dy) = (f64::from(ev.client_x()) - x, f64::from(ev.client_y()) - y);
        if is_across.is_none() && (dx.abs() > 1.0 || dy.abs() > 1.0) {
            swipe.update_value(|swipe| swipe.is_across = Some(dx.abs() > dy.abs()));
        }
        let directions = directions();
        // Vers un côté interdit, la notification résiste au lieu de suivre.
        let pulled = |delta: f64, before: &str, after: &str| {
            let (before, after) = (directions.contains(&before), directions.contains(&after));
            if !before && !after {
                return 0.0;
            }
            if before && delta < 0.0 || after && delta > 0.0 {
                return delta;
            }
            let damped = delta / (1.5 + delta.abs() / 20.0);
            if damped.abs() < delta.abs() { damped } else { delta }
        };
        let next = match is_across {
            Some(true) => (pulled(dx, "left", "right"), 0.0),
            Some(false) => (0.0, pulled(dy, "top", "bottom")),
            None => (0.0, 0.0),
        };
        if next != (0.0, 0.0) {
            swiped.set(true);
        }
        amount.set(Some(next));
    };
    let on_drag_end = move |_| {
        swiping.set(false);
        swipe.update_value(|swipe| (swipe.from, swipe.is_across) = (None, None));
    };

    let style = move || {
        let (index, count) = siblings.get();
        let offset = if removed.get() { frozen.get() } else { offset.get() };
        let natural = if options.with_value(|options| options.always_expanded) {
            "auto".to_string()
        } else {
            format!("{}px", height.get())
        };
        let swipe =
            amount.get().map(|(x, y)| format!("--swipe-amount-x:{x}px;--swipe-amount-y:{y}px;")).unwrap_or_default();
        format!(
            "--index:{index};--toasts-before:{index};--z-index:{};--offset:{offset}px;--initial-height:{natural};{swipe}{}",
            count - index.min(count),
            toast().style.unwrap_or_default()
        )
    };
    /// Classes d'une partie : celles du `Toaster`, puis celles de la notification.
    fn part(options: StoredValue<Options>, toast: &Toast, of: fn(&ToastClasses) -> &str) -> String {
        options.with_value(|options| classes(&[of(&options.classes), toast.classes.as_ref().map_or("", of)]))
    }
    let class = move || {
        let toast = toast();
        let typed = options.with_value(|options| options.classes.of(toast.kind).to_string());
        let own_typed = toast.classes.as_ref().map_or("", |classes| classes.of(toast.kind));
        let shared = part(options, &toast, |classes| &classes.toast);
        classes(&[toast.class.as_deref().unwrap_or_default(), &shared, &typed, own_typed])
    };
    let shown = move |on: bool| if on { "true" } else { "false" };
    let is_expanded =
        move || board.expanded.get() || options.with_value(|options| options.always_expanded) && mounted.get();
    let is_styled = move || {
        toast().custom.is_none() && toast().unstyled != Some(true) && !options.with_value(|options| options.unstyled)
    };
    let flag = move |of: fn(&Toast) -> Option<bool>, default: fn(&Options) -> Option<bool>| {
        of(&toast()).or_else(|| options.with_value(default)).map(shown)
    };

    let close = Memo::new(move |_| {
        let toast = toast();
        let wanted = toast.close_button.unwrap_or_else(|| options.with_value(|options| options.close_button));
        let is_shown = wanted && toast.custom.is_none() && toast.kind != Some(ToastKind::Loading);
        is_shown.then(|| part(options, &toast, |classes| &classes.close_button))
    });
    let close_view = move || {
        let class = close.get()?;
        let on_click = move |_| {
            if can_dismiss() {
                leave();
                dismissed();
            }
        };
        Some(view! {
            <button
                aria-label=options.with_value(|options| options.close_label.clone())
                data-disabled=move || shown(is_loading())
                data-close-button="true"
                on:click=on_click
                class=class
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    width="12"
                    height="12"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.5"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                    inner_html=CROSS
                ></svg>
            </button>
        })
    };
    let icon = Memo::new(move |_| {
        let toast = toast();
        let is_shown =
            (toast.kind.is_some() || toast.icon.is_some() || toast.is_promise) && toast.icon != Some(ToastIcon::Hidden);
        let drawing = toast.icon.clone().and_then(|icon| match icon {
            ToastIcon::Drawn(drawing) => Some(drawing),
            ToastIcon::Hidden => None,
        });
        let (class, loader) =
            (part(options, &toast, |classes| &classes.icon), part(options, &toast, |classes| &classes.loader));
        is_shown.then_some((toast.kind, drawing, toast.is_promise, class, loader))
    });
    let icon_view = move || {
        let (kind, drawing, is_promise, class, loader) = icon.get()?;
        let is_loading = kind == Some(ToastKind::Loading);
        let own = drawing.map(|drawing| drawing.draw(()));
        let wheel = (is_loading && own.is_none() || is_promise && !is_loading).then(|| {
            view! {
                <div class=classes(&[&loader, "sonner-loader"]) data-visible=shown(is_loading)>
                    {icon_of(ToastKind::Loading)}
                </div>
            }
        });
        let mark = own.or_else(|| kind.filter(|_| !is_loading).map(icon_of));
        Some(view! {
            <div data-icon="" class=class>
                {wheel}
                {mark}
            </div>
        })
    };
    let title = Memo::new(move |_| {
        let toast = toast();
        (toast.custom, toast.title)
    });
    let title_view = move || match title.get() {
        (Some(custom), _) => Some(custom.draw(own.get_value())),
        (None, title) => title.map(|title| title.view()),
    };
    let description = Memo::new(move |_| {
        let toast = toast();
        let class = part(options, &toast, |classes| &classes.description);
        toast.description.map(|description| (description, class))
    });
    let description_view = move || {
        let (description, class) = description.get()?;
        Some(view! {
            <div data-description="" class=class>
                {description.view()}
            </div>
        })
    };
    let label = move |of: fn(&Toast) -> Option<&crate::toast::Press>, class: fn(&ToastClasses) -> &str| {
        Memo::new(move |_| {
            let toast = toast();
            of(&toast).map(|press| (press.label.clone(), part(options, &toast, class)))
        })
    };
    let cancel = label(|toast| toast.cancel.as_ref(), |classes| &classes.cancel_button);
    let action = label(|toast| toast.action.as_ref(), |classes| &classes.action_button);
    let on_cancel = move |ev: ev::MouseEvent| {
        if can_dismiss() {
            if let Some(cancel) = peek().cancel {
                cancel.on_click.run(ev);
            }
            leave();
        }
    };
    let on_action = move |ev: ev::MouseEvent| {
        if let Some(action) = peek().action {
            action.on_click.run(ev.clone());
        }
        if !ev.default_prevented() {
            leave();
        }
    };
    let (y, x) = place.sides();
    view! {
        <li
            tabindex="0"
            class=class
            data-rich-colors=move || flag(|toast| toast.rich_colors, |options| options.rich_colors)
            data-styled=move || shown(is_styled())
            data-mounted=move || shown(mounted.get())
            data-promise=move || shown(toast().is_promise)
            data-swiped=move || shown(swiped.get())
            data-removed=move || shown(removed.get())
            data-visible=move || shown(index() < options.with_value(|options| options.visible))
            data-y-position=y
            data-x-position=x
            data-index=move || index().to_string()
            data-front=move || shown(index() == 0)
            data-swiping=move || shown(swiping.get())
            data-dismissible=move || shown(toast().dismissible != Some(false))
            data-type=move || toast().kind.map(ToastKind::as_str)
            data-invert=move || flag(|toast| toast.invert, |options| options.invert)
            data-swipe-out=move || shown(swiped_out.get().is_some())
            data-swipe-direction=move || swiped_out.get()
            data-expanded=move || shown(is_expanded())
            on:dragend=on_drag_end
            on:pointerdown=on_press
            on:pointerup=on_release
            on:pointermove=on_move
            style=style
            data-sonner-toast=""
            {..slot.capture()}
        >
            {close_view}
            {icon_view}
            <div data-content="" class=move || part(options, &toast(), |classes| &classes.content)>
                <div data-title="" class=move || part(options, &toast(), |classes| &classes.title)>
                    {title_view}
                </div>
                {description_view}
            </div>
            {move || {
                let (label, class) = cancel.get()?;
                Some(view! {
                    <button data-button="true" data-cancel="true" on:click=on_cancel class=class>
                        {label}
                    </button>
                })
            }}
            {move || {
                let (label, class) = action.get()?;
                Some(view! {
                    <button data-button="true" data-action="true" on:click=on_action class=class>
                        {label}
                    </button>
                })
            }}
        </li>
    }
}

/// Le thème de la page peut changer pendant que des notifications sont affichées.
fn follow_page(is_dark: RwSignal<bool>) {
    let Some(root) = document().document_element() else { return };
    let check = {
        let root = root.clone();
        move || is_dark.set(root.class_list().contains("dark"))
    };
    check();
    let changed = Closure::<dyn FnMut()>::new(check);
    let Ok(observer) = web_sys::MutationObserver::new(changed.as_ref().unchecked_ref()) else { return };
    let options = web_sys::MutationObserverInit::new();
    options.set_attributes(true);
    options.set_attribute_filter(&[JsValue::from_str("class")].into_iter().collect::<js_sys::Array>());
    let _ = observer.observe_with_options(&root, &options);
    cleanup(move || {
        observer.disconnect();
        drop(changed);
    });
}
