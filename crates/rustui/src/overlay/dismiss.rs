//! Fermeture par la touche Échap ou par un appui en dehors de la surface.

use super::dom::{Timer, contains, css, hold, listen, node_of, once_at_target, style_of, target_of};
use super::popup::{Change, Popup, Reason};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, HtmlElement, KeyboardEvent, MouseEvent, Node, PointerEvent, TouchEvent};
use std::cell::{Cell, RefCell};

/// Moment où un appui extérieur ferme la surface.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Press {
    /// Au clic complet, commencé et terminé dehors.
    Intentional,
    /// Dès l'appui.
    Sloppy,
}

#[derive(Clone, Copy)]
pub(crate) struct Dismiss {
    pub mouse: Press,
    pub touch: Press,
    /// Dernier mot sur un appui extérieur ; `false` le laisse sans effet.
    pub accepts: Option<Callback<Outside, bool>>,
    pub outside: bool,
}

/// Évènement transmis à un rappel réactif : les évènements du navigateur ne quittent jamais leur fil.
pub(crate) type Outside = send_wrapper::SendWrapper<Event>;

impl Default for Dismiss {
    fn default() -> Self {
        Self { mouse: Press::Sloppy, touch: Press::Sloppy, accepts: None, outside: true }
    }
}

#[derive(Default)]
struct Press0 {
    /// L'appui en cours a commencé dans la surface.
    inside: Cell<bool>,
    prevented: Cell<bool>,
    skip_click: Cell<bool>,
    pointer: RefCell<String>,
    touch: RefCell<Option<Touching>>,
}

#[derive(Clone, Copy)]
struct Touching {
    x: f64,
    y: f64,
    on_end: bool,
    on_mouse_down: bool,
}

pub(crate) fn dismiss(popup: Popup, options: Dismiss) {
    escape_key();
    if !options.outside {
        return;
    }
    let skip = Timer::new();
    let hold_touch = Timer::new();
    Effect::new(move |_| {
        if !popup.open.get() {
            return;
        }
        let press = std::rc::Rc::new(Press0::default());
        let mode = {
            let press = press.clone();
            move || if *press.pointer.borrow() == "touch" { options.touch } else { options.mouse }
        };
        let accepts =
            move |ev: &Event| options.accepts.is_none_or(|f| f.run(send_wrapper::SendWrapper::new(ev.clone())));

        let outside = {
            let (press, mode) = (press.clone(), mode.clone());
            std::rc::Rc::new(move |ev: &Event| {
                let click = ev.type_() == "click";
                let ignored = if mode() == Press::Intentional { !click } else { click };
                let node = node_of(ev.target());
                if ignored {
                    if !click && !popup.holds(node.as_ref()) {
                        skip.clear();
                        press.skip_click.set(false);
                    }
                    return;
                }
                if popup.holds_in_tree(node.as_ref()) || is_foreign(popup, ev) || is_scrollbar(ev) {
                    return;
                }
                if mode() == Press::Intentional && press.skip_click.replace(false) {
                    skip.clear();
                    return;
                }
                if !popup.is_open() || !accepts(ev) || popup.has_open_child() {
                    return;
                }
                popup.set(false, Change::from(Reason::Outside, ev));
            })
        };

        for name in ["click", "pointerdown", "mousedown"] {
            let (press, outside, mode) = (press.clone(), std::rc::Rc::clone(&outside), mode.clone());
            hold(listen::<Event>(&document(), name, true, move |ev| {
                hold_touch.clear();
                if name == "pointerdown" {
                    let kind = ev.dyn_ref::<PointerEvent>().map(PointerEvent::pointer_type);
                    *press.pointer.borrow_mut() = kind.unwrap_or_default();
                }
                let main = ev.dyn_ref::<MouseEvent>().is_some_and(|ev| ev.button() == 0);
                let within = target_of(&ev).is_some_and(|t| popup.floating.holds(Some(&t)));
                if name != "click" && main && within && !press.inside.replace(true) {
                    press.prevented.set(false);
                }
                if name == "mousedown" && press.touch.borrow().is_some_and(|t| !t.on_mouse_down) {
                    return;
                }
                let (press, outside, mode) = (press.clone(), std::rc::Rc::clone(&outside), mode.clone());
                once_at_target::<Event>(&ev, move |ev| {
                    if name == "pointerdown"
                        && (mode() != Press::Sloppy || *press.pointer.borrow() == "touch" || !popup.is_open())
                    {
                        if mode() == Press::Intentional {
                            outside(&ev);
                        }
                        return;
                    }
                    outside(&ev);
                });
            }));
        }
        // L'appui a-t-il été annulé par le contenu de la surface ?
        for name in ["pointerdown", "mousedown"] {
            let press = press.clone();
            hold(listen::<Event>(&document(), name, false, move |ev| {
                if ev.default_prevented() && press.inside.get() {
                    press.prevented.set(true);
                }
            }));
        }
        for name in ["pointerup", "pointercancel", "mouseup"] {
            let (press, mode) = (press.clone(), mode.clone());
            hold(listen::<Event>(&document(), name, true, move |ev| {
                if !press.inside.replace(false) {
                    return;
                }
                let prevented = press.prevented.replace(false);
                if mode() != Press::Intentional {
                    return;
                }
                let briefly = || {
                    press.skip_click.set(true);
                    let press = press.clone();
                    skip.start(0.0, move || press.skip_click.set(false));
                };
                if name == "pointercancel" {
                    if prevented {
                        briefly();
                    }
                    return;
                }
                if popup.holds_in_tree(node_of(ev.target()).as_ref()) {
                    return;
                }
                if prevented {
                    briefly();
                } else if accepts(&ev) {
                    skip.clear();
                    press.skip_click.set(true);
                }
            }));
        }
        follow_touch(popup, &press, &outside, options.touch, hold_touch);
    });
}

type OnOutside = std::rc::Rc<dyn Fn(&Event)>;

/// Au doigt, un simple contact ferme au `mousedown` simulé ; un glissement ferme dès dix pixels.
fn follow_touch<F: Fn(&Event) + 'static>(
    popup: Popup,
    press: &std::rc::Rc<Press0>,
    outside: &std::rc::Rc<F>,
    mode: Press,
    hold_touch: Timer,
) {
    let outside: OnOutside = outside.clone();
    let active =
        move |ev: &Event| mode == Press::Sloppy && popup.is_open() && !popup.holds(node_of(ev.target()).as_ref());
    let first = |ev: &TouchEvent| ev.touches().get(0).map(|t| (f64::from(t.client_x()), f64::from(t.client_y())));
    {
        let press = press.clone();
        hold(listen::<TouchEvent>(&document(), "touchstart", true, move |ev| {
            *press.pointer.borrow_mut() = "touch".to_string();
            let press = press.clone();
            once_at_target::<TouchEvent>(&ev, move |ev| {
                let Some((x, y)) = first(&ev).filter(|_| active(&ev)) else { return };
                *press.touch.borrow_mut() = Some(Touching { x, y, on_end: false, on_mouse_down: true });
                let press = press.clone();
                hold_touch.start(1000.0, move || {
                    if let Some(touch) = press.touch.borrow_mut().as_mut() {
                        touch.on_end = false;
                        touch.on_mouse_down = false;
                    }
                });
            });
        }));
    }
    {
        let (press, outside) = (press.clone(), outside.clone());
        hold(listen::<TouchEvent>(&document(), "touchmove", true, move |ev| {
            let (press, outside) = (press.clone(), outside.clone());
            once_at_target::<TouchEvent>(&ev, move |ev| {
                let Some((x, y)) = first(&ev).filter(|_| active(&ev)) else { return };
                let Some(start) = *press.touch.borrow() else { return };
                let distance = (x - start.x).hypot(y - start.y);
                if distance > 5.0
                    && let Some(touch) = press.touch.borrow_mut().as_mut()
                {
                    touch.on_end = true;
                }
                if distance > 10.0 {
                    outside(&ev);
                    hold_touch.clear();
                    press.touch.borrow_mut().take();
                }
            });
        }));
    }
    let press = press.clone();
    hold(listen::<TouchEvent>(&document(), "touchend", true, move |ev| {
        let (press, outside) = (press.clone(), outside.clone());
        once_at_target::<TouchEvent>(&ev, move |ev| {
            let Some(touch) = *press.touch.borrow() else { return };
            if !active(&ev) {
                return;
            }
            if touch.on_end {
                outside(&ev);
            }
            hold_touch.clear();
            press.touch.borrow_mut().take();
        });
    }));
}

/// Élément ajouté à la page après l'ouverture, par exemple par une extension : il n'est pas marqué comme extérieur.
fn is_foreign(popup: Popup, ev: &Event) -> bool {
    let Some(target) = target_of(ev) else { return false };
    if matches!(target.tag_name().as_str(), "HTML" | "BODY") {
        return false;
    }
    if popup.floating.peek().is_some_and(|floating| target.contains(Some(&floating))) {
        return false;
    }
    let mut top = target;
    while let Some(parent) = top.parent_element().filter(|p| !matches!(p.tag_name().as_str(), "HTML" | "BODY")) {
        top = parent;
    }
    let Ok(markers) = document().query_selector_all("[data-base-ui-inert]") else { return false };
    let touches = |marker: Node| contains(Some(&top), Some(&marker));
    markers.length() > 0 && !(0..markers.length()).filter_map(|i| markers.get(i)).any(touches)
}

/// Appui sur une barre de défilement plutôt que sur le contenu.
fn is_scrollbar(ev: &Event) -> bool {
    let (Some(target), Some(mouse)) =
        (target_of(ev).and_then(|t| t.dyn_into::<HtmlElement>().ok()), ev.dyn_ref::<MouseEvent>())
    else {
        return false;
    };
    let style = style_of(&target);
    let page = matches!(target.tag_name().as_str(), "HTML" | "BODY");
    let scrolls = |axis: &str| page || matches!(css(&style, axis).as_str(), "auto" | "scroll");
    let (width, height) = (target.client_width(), target.client_height());
    let vertical = scrolls("overflow-y") && height > 0 && target.scroll_height() > height;
    let horizontal = scrolls("overflow-x") && width > 0 && target.scroll_width() > width;
    let on_vertical = if css(&style, "direction") == "rtl" {
        mouse.offset_x() <= target.offset_width() - width
    } else {
        mouse.offset_x() > width
    };
    (vertical && on_vertical) || (horizontal && mouse.offset_y() > height)
}

// ------------------------------------------------------------------ Échap

thread_local!(static ESCAPE: Cell<bool> = const { Cell::new(false) });

/// Surface concernée par une touche : la première rencontrée en remontant depuis l'élément qui a le focus.
/// Au bord d'un portail, la remontée reprend au déclencheur.
fn closest(popups: &[Popup], from: Option<Element>) -> Option<Popup> {
    let everything = Popup::all();
    let mut current = from;
    while let Some(el) = current {
        let is = |slot: super::dom::Slot| slot.peek().is_some_and(|other| *other == el);
        if let Some(found) = popups.iter().find(|p| is(p.surface) || is(p.trigger)) {
            return Some(*found);
        }
        current = match everything.iter().find(|p| is(p.portal)) {
            Some(popup) => popup.trigger.peek().and_then(|t| t.parent_element()),
            None => el.parent_element(),
        };
    }
    None
}

/// Un seul écouteur pour toute la page : Échap ferme les surfaces qui n'en ont pas d'autre ouverte au-dessus d'elles.
fn escape_key() {
    Effect::new(move |_| {
        if ESCAPE.replace(true) {
            return;
        }
        let listener = listen::<KeyboardEvent>(&document(), "keydown", false, |ev| {
            if ev.key() != "Escape" || ev.is_composing() {
                return;
            }
            let ready = |popup: &Popup| popup.is_open() && popup.escape.get_untracked() && !popup.has_open_child();
            let all: Vec<Popup> = Popup::all().into_iter().filter(ready).collect();
            let closing = closest(&all, target_of(&ev)).map_or(all, |popup| vec![popup]);
            for popup in &closing {
                popup.set(false, Change::from(Reason::Escape, &ev));
            }
            if !closing.is_empty() {
                ev.prevent_default();
            }
        });
        // L'écouteur vit aussi longtemps que la page.
        std::mem::forget(listener);
    });
}
