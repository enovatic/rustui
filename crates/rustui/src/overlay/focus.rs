//! Circulation du focus : entrée dans la surface, boucle de Tab, sortie, retour au déclencheur.

use super::dom::{
    FOCUS_GUARD, Frame, Slot, Timer, active_element, body, cleanup, contains, enqueue_focus, focus, focusable,
    from_outside, hold, is_tabbable, is_visible, listen, microtask, neighbour, node_of, query_all, tabbable, target_of,
};
use super::lock::MarkedOutside;
use super::popup::{Change, Popup, Reason, focus_guard, give_focus};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, HtmlElement, KeyboardEvent, Node, PointerEvent};
use send_wrapper::SendWrapper;
use std::cell::RefCell;

/// Que faire quand l'élément qui avait le focus disparaît de la surface.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Restore {
    No,
    Nearest,
    Surface,
}

#[derive(Clone, Copy)]
pub(crate) struct Focus {
    pub modal: Signal<bool>,
    /// Le focus reste dans le champ qui a ouvert la surface : rien n'y entre, et le quitter ferme la surface.
    pub field: Signal<bool>,
    pub disabled: Signal<bool>,
    pub initial: bool,
    /// Élément qui reçoit le focus, à la place du premier accessible.
    pub target: Option<Slot>,
    /// Choisit, à l'ouverture, l'élément de la surface qui reçoit le focus.
    pub pick: Option<Callback<HtmlElement, Option<HtmlElement>>>,
    /// Ce choix vaut aussi au doigt, où le focus va sinon à la surface entière.
    pub pick_on_touch: bool,
    /// Élément qui reçoit le focus à la fermeture, à la place du déclencheur.
    pub to: Option<Callback<(), Option<HtmlElement>>>,
    pub back: Signal<bool>,
    pub close_on_focus_out: bool,
    pub restore: Restore,
    /// Cibles des sentinelles quand la surface suit son déclencheur dans l'ordre de Tab.
    pub previous: Option<Slot>,
    pub next: Option<Slot>,
}

impl Default for Focus {
    fn default() -> Self {
        Self {
            modal: Signal::stored(true),
            field: Signal::stored(false),
            disabled: Signal::stored(false),
            initial: true,
            target: None,
            pick: None,
            pick_on_touch: false,
            to: None,
            back: Signal::stored(true),
            close_on_focus_out: true,
            restore: Restore::No,
            previous: None,
            next: None,
        }
    }
}

/// Partie de la surface qui gère le clavier, par exemple la liste d'un choix sans champ de recherche.
fn focusable_part(surface: &HtmlElement) -> Option<HtmlElement> {
    const MARK: &str = "data-base-ui-focusable";
    if surface.has_attribute(MARK) {
        return None;
    }
    surface.query_selector(&format!("[{MARK}]")).ok().flatten()?.dyn_into().ok()
}

thread_local!(static VISITED: RefCell<Vec<HtmlElement>> = const { RefCell::new(Vec::new()) });

fn remember(el: Option<HtmlElement>) {
    const LIMIT: usize = 20;
    VISITED.with(|visited| {
        let mut visited = visited.borrow_mut();
        visited.retain(|el| el.is_connected());
        if let Some(el) = el.filter(|el| el.tag_name() != "BODY") {
            visited.push(el);
            let extra = visited.len().saturating_sub(LIMIT);
            visited.drain(..extra);
        }
    });
}

fn last_visited() -> Option<HtmlElement> {
    VISITED.with(|visited| {
        visited.borrow_mut().retain(|el| el.is_connected());
        visited.borrow().last().cloned()
    })
}

fn first_tabbable(el: HtmlElement) -> HtmlElement {
    if is_tabbable(&el) { el } else { tabbable(&el).into_iter().next().unwrap_or(el) }
}

/// Une fenêtre sans rien à atteindre par Tab devient elle-même un arrêt de tabulation.
fn adjust_tab_index(surface: &HtmlElement) {
    if surface.has_attribute("tabindex") && !surface.has_attribute("data-tabindex") {
        return;
    }
    if !surface.get_attribute("role").is_some_and(|role| role.contains("dialog")) {
        return;
    }
    let reachable = focusable(surface)
        .into_iter()
        .any(|el| is_tabbable(&el) || el.get_attribute("data-tabindex").is_some_and(|v| !v.starts_with('-')));
    let current = surface.get_attribute("tabindex");
    if !reachable {
        if current.as_deref() != Some("0") {
            let _ = surface.set_attribute("tabindex", "0");
        }
    } else if current.as_deref() != Some("-1") {
        let _ = surface.set_attribute("tabindex", "-1");
        let _ = surface.set_attribute("data-tabindex", "-1");
    }
}

/// Entoure la surface de ses sentinelles et gère le focus tant qu'elle est présente.
pub(crate) fn focus_scope(popup: Popup, options: Focus, surface: AnyView) -> AnyView {
    let Focus { modal, field, disabled, back, close_on_focus_out, previous, next, initial, target, pick, .. } = options;
    let Focus { pick_on_touch, to, .. } = options;
    // Un motif de changement ne doit pas passer pour une fermeture : seul le résultat compte.
    let disabled: Signal<bool> = Memo::new(move |_| disabled.get()).into();
    let options = Focus { disabled, ..options };
    let guards = popup.guards;
    let no_return = StoredValue::new(false);
    let pointer_down = StoredValue::new(false);
    let outside_press = StoredValue::new(false);
    let last_inside: StoredValue<Option<SendWrapper<HtmlElement>>> = StoredValue::new(None);

    Effect::new(move |_| {
        guards.outer.set(!disabled.get() && !modal.get());
        guards.close_on_focus_out.set(close_on_focus_out);
    });
    on_cleanup(move || {
        guards.outer.try_set(false);
    });

    // Tab ne sort pas d'une surface modale vide.
    Effect::new(move |_| {
        if disabled.get() || !modal.get() || field.get() {
            return;
        }
        hold(listen::<KeyboardEvent>(&document(), "keydown", false, move |ev| {
            let Some(surface) = popup.surface.peek() else { return };
            let within = contains(Some(&surface), active_element().as_deref().map(AsRef::as_ref));
            if ev.key() == "Tab" && within && tabbable(&surface).is_empty() {
                ev.prevent_default();
                ev.stop_propagation();
            }
        }));
    });

    let release = Timer::new();
    Effect::new(move |_| {
        if disabled.get() || !popup.open.get() {
            return;
        }
        for name in ["pointerup", "pointercancel"] {
            hold(listen::<PointerEvent>(&document(), name, true, move |_| outside_press.set_value(false)));
        }
        hold(listen::<PointerEvent>(&document(), "pointerdown", true, move |ev| {
            let node = node_of(ev.target());
            let node = node.as_ref();
            let beside = previous.into_iter().chain(next).any(|slot| slot.holds(node));
            let inside = popup.floating.holds(node) || popup.trigger.holds(node) || popup.portal.holds(node) || beside;
            outside_press.set_value(!inside);
            let trigger = target_of(&ev).and_then(|t| t.closest("[data-base-ui-click-trigger]").ok().flatten());
            if trigger.is_some() {
                pointer_down.set_value(true);
            }
        }));
    });

    follow_focus_out(popup, options, no_return, (pointer_down, outside_press), last_inside, release);

    // Contenu extérieur neutralisé.
    Effect::new(move |_| {
        if disabled.get() || !popup.open.get() {
            return;
        }
        let Some(floating) = popup.floating.get() else { return };
        // Les sentinelles extérieures apparaissent après la surface et doivent rester accessibles.
        let outside = [guards.before_outside.get(), guards.after_outside.get()];
        let nested: Vec<Element> = popup
            .portal
            .get()
            .map(|portal| query_all(&portal, "[data-base-ui-portal]"))
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect();
        let mut keep: Vec<Element> = vec![floating.into()];
        keep.extend(nested);
        hold(MarkedOutside::marked(&keep));
        if modal.get() {
            let others = [
                guards.before_inside.get(),
                guards.after_inside.get(),
                previous.and_then(Slot::get),
                next.and_then(Slot::get),
                popup.trigger.get().filter(|_| field.get()),
            ];
            keep.extend(outside.into_iter().chain(others).flatten().map(Element::from));
            hold(MarkedOutside::hidden(&keep));
        }
    });

    // Entrée du focus.
    Effect::new(move |_| {
        let open = popup.open.get();
        let Some(surface) = popup.surface.get().filter(|_| open && !disabled.get()) else { return };
        let before = active_element();
        microtask(move || {
            if !initial || field.get_untracked() || contains(Some(&surface), before.as_deref().map(AsRef::as_ref)) {
                return;
            }
            let first = if popup.touch.get_untracked() && !pick_on_touch {
                None
            } else {
                target
                    .and_then(Slot::peek)
                    .or_else(|| pick.and_then(|pick| pick.run(surface.clone())))
                    .or_else(|| tabbable(&surface).into_iter().next())
                    .or_else(|| focusable_part(&surface))
            };
            let target = first.unwrap_or_else(|| surface.clone());
            let had_focus = contains(Some(&surface), active_element().as_deref().map(AsRef::as_ref));
            let (wanted, whole) = (target.clone(), target == surface);
            enqueue_focus(Some(target), whole, move || {
                let active = active_element();
                let moved =
                    active.as_ref() != Some(&wanted) && contains(Some(&surface), active.as_deref().map(AsRef::as_ref));
                had_focus || !moved
            });
        });
    });

    return_focus(popup, disabled, back, to, no_return);

    Effect::new(move |_| {
        if let Some(surface) = popup.surface.get().filter(|_| !disabled.get()) {
            adjust_tab_index(&surface);
        }
    });

    let before = move |ev: FocusEvent| {
        if modal.get_untracked() {
            let last = popup.surface.peek().and_then(|s| tabbable(&s).pop());
            enqueue_focus(last, false, || true);
        } else if let Some(portal) = popup.portal.peek() {
            no_return.set_value(false);
            if from_outside(ev.related_target(), Some(&portal)) {
                give_focus(neighbour(1).or_else(|| popup.trigger.peek()));
            } else {
                // Un voisin désigné mais absent (bouton de fermeture d'une liste non modale) laisse la main au portail.
                give_focus(previous.and_then(Slot::peek).or_else(|| guards.before_outside.peek()));
            }
        }
    };
    let after = move |ev: FocusEvent| {
        if modal.get_untracked() {
            let first = popup.surface.peek().and_then(|s| tabbable(&s).into_iter().next());
            enqueue_focus(first, false, || true);
        } else if let Some(portal) = popup.portal.peek() {
            if close_on_focus_out {
                no_return.set_value(true);
            }
            if from_outside(ev.related_target(), Some(&portal)) {
                give_focus(neighbour(-1).or_else(|| popup.trigger.peek()));
            } else {
                give_focus(next.and_then(Slot::peek).or_else(|| guards.after_outside.peek()));
            }
        }
    };
    let guard = move |slot: Slot, on_focus: StoredValue<Box<dyn Fn(FocusEvent) + Send + Sync>>| {
        move || {
            (!disabled.get() && !field.get())
                .then(|| focus_guard(Some("inside"), slot, move |ev| on_focus.with_value(|f| f(ev))))
        }
    };
    let before: StoredValue<Box<dyn Fn(FocusEvent) + Send + Sync>> = StoredValue::new(Box::new(before));
    let after: StoredValue<Box<dyn Fn(FocusEvent) + Send + Sync>> = StoredValue::new(Box::new(after));
    view! {
        {guard(guards.before_inside, before)}
        {surface}
        {guard(guards.after_inside, after)}
    }
    .into_any()
}

/// Ferme une surface non modale quand le focus part ailleurs, et rattrape le focus perdu.
fn follow_focus_out(
    popup: Popup,
    options: Focus,
    no_return: StoredValue<bool>,
    (pointer_down, outside_press): (StoredValue<bool>, StoredValue<bool>),
    last_inside: StoredValue<Option<SendWrapper<HtmlElement>>>,
    release: Timer,
) {
    let Focus { modal, field, disabled, close_on_focus_out, restore, previous, next, .. } = options;
    if !close_on_focus_out {
        return;
    }
    let guards = popup.guards;
    let frame = Frame::new();
    let left = move |ev: FocusEvent| {
        let related = node_of(ev.related_target());
        let from_trigger = ev.current_target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) == popup.trigger.peek();
        let target = target_of(&ev);
        // Le focus qu'un programme retire de la surface ne la ferme pas, à la différence d'un appui à côté.
        let moved_by_code = !from_trigger && !outside_press.try_get_value().unwrap_or(false);
        microtask(move || {
            let node = related.as_ref();
            let known = [guards.before_inside, guards.after_inside, guards.before_outside, guards.after_outside];
            let is_guard = node.and_then(|n| n.dyn_ref::<Element>()).is_some_and(|el| {
                el.has_attribute(FOCUS_GUARD)
                    && known.into_iter().chain(previous).chain(next).filter_map(Slot::peek).any(|g| *g == *el)
            });
            let surrounds =
                |slot: Slot| slot.peek().is_some_and(|el| node.is_some_and(|node| node.contains(Some(&el))));
            let in_parents = || {
                popup.ancestors().iter().any(|p| {
                    [p.floating, p.surface, p.trigger]
                        .into_iter()
                        .filter_map(Slot::peek)
                        .any(|el| node == Some(el.as_ref()))
                })
            };
            let beside = previous.into_iter().chain(next).any(|slot| slot.holds(node));
            let familiar = popup.holds(node)
                || beside
                || surrounds(popup.floating)
                || popup.portal.holds(node)
                || is_guard
                || popup.descendants(true).iter().any(|p| p.holds(node) || p.portal.holds(node))
                || in_parents();
            let surface = popup.surface.peek();
            if from_trigger && let Some(surface) = &surface {
                adjust_tab_index(surface);
            }
            let lost = restore != Restore::No
                && !from_trigger
                && target.as_ref().is_some_and(|t| !is_visible(t))
                && active_element().is_none_or(|el| el == body());
            if lost && let Some(surface) = surface {
                let _ = surface.focus();
                if restore == Restore::Surface {
                    frame.request(move || give_focus(Some(surface)));
                    return;
                }
                let inside = tabbable(&surface);
                let before = last_inside.get_value().map(|el| (*el).clone()).filter(|el| inside.contains(el));
                give_focus(before.or_else(|| inside.last().cloned()).or(Some(surface)));
            }
            if moved_by_code {
                return;
            }
            let field = field.get_untracked();
            if (field || !modal.get_untracked())
                && node.is_some()
                && !familiar
                && !pointer_down.try_get_value().unwrap_or(false)
                && (field || node != last_visited().as_deref().map(AsRef::<Node>::as_ref))
            {
                no_return.set_value(true);
                popup.set(false, Change::from(Reason::FocusOut, &ev));
            }
        });
    };
    Effect::new(move |_| {
        if disabled.get() {
            return;
        }
        if let Some(trigger) = popup.trigger.get() {
            hold(listen::<FocusEvent>(&trigger, "focusout", false, left));
            hold(listen::<PointerEvent>(&trigger, "pointerdown", false, move |_| {
                pointer_down.set_value(true);
                release.start(0.0, move || {
                    pointer_down.try_set_value(false);
                });
            }));
        }
        if let Some(floating) = popup.floating.get() {
            hold(listen::<FocusEvent>(&floating, "focusout", false, left));
            hold(listen::<FocusEvent>(&floating, "focusin", false, move |ev| {
                let target = target_of(&ev).and_then(|t| t.dyn_into::<HtmlElement>().ok()).filter(is_tabbable);
                if let Some(target) = target {
                    last_inside.set_value(Some(SendWrapper::new(target)));
                }
            }));
        }
    });
}

/// Rend le focus au déclencheur quand la surface quitte le document.
fn return_focus(
    popup: Popup,
    disabled: Signal<bool>,
    back: Signal<bool>,
    to: Option<Callback<(), Option<HtmlElement>>>,
    no_return: StoredValue<bool>,
) {
    popup.on_change(move |open, change| {
        if !open && change.reason == Reason::Hover && change.event == "mouseleave" {
            no_return.try_set_value(true);
        }
        if change.reason == Reason::Outside {
            no_return.try_set_value(false);
        }
    });
    Effect::new(move |_| {
        if disabled.get() || popup.surface.get().is_none() {
            return;
        }
        remember(active_element());
        let floating = popup.floating.peek();
        cleanup(move || {
            let active = active_element();
            let node = active.as_deref().map(AsRef::<Node>::as_ref);
            let within =
                contains(floating.as_ref(), node) || popup.descendants(false).iter().any(|p| p.floating.holds(node));
            let chosen = to.and_then(|to| to.run(()));
            let is_chosen = chosen.is_some();
            let target = chosen.or_else(|| popup.trigger.peek().filter(|el| el.is_connected())).or_else(last_visited);
            let wanted = back.get_untracked() && !no_return.try_get_value().unwrap_or(false);
            no_return.try_set_value(false);
            microtask(move || {
                let Some(target) = target.filter(|_| wanted).map(first_tabbable) else { return };
                let elsewhere = active.as_ref().is_some_and(|el| *el != target && *el != body());
                // Une destination choisie par l'appelant l'emporte sur un focus parti ailleurs.
                if !elsewhere || within || is_chosen {
                    focus(&target, true);
                }
            });
        });
    });
}
