//! Effets d'une surface ouverte sur le reste de la page : contenu neutralisé et défilement bloqué.

use super::dom::{body, css, html, is_webkit, listen, prop, px, style_of, supports};
use leptos::leptos_dom::helpers::set_timeout;
use leptos::prelude::*;
use leptos::web_sys::{self, Element, Event, HtmlElement};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

// ------------------------------------------------------------------ contenu extérieur

#[derive(Default)]
struct Outside {
    marks: u32,
    hides: u32,
    /// L'élément portait déjà `aria-hidden` avant notre passage.
    was_hidden: bool,
}

thread_local!(static OUTSIDE: RefCell<Vec<(Element, Outside)>> = const { RefCell::new(Vec::new()) });

fn with_outside<T>(el: &Element, action: impl FnOnce(&mut Outside) -> T) -> T {
    OUTSIDE.with(|all| {
        let mut all = all.borrow_mut();
        let at = all.iter().position(|(other, _)| other == el).unwrap_or_else(|| {
            all.push((el.clone(), Outside::default()));
            all.len() - 1
        });
        let result = action(&mut all[at].1);
        if all[at].1.marks == 0 && all[at].1.hides == 0 {
            all.swap_remove(at);
        }
        result
    })
}

/// Éléments du document qui ne contiennent aucun des éléments gardés et n'en font pas partie.
fn elements_outside(keep: &[Element]) -> Vec<Element> {
    fn walk(parent: &Element, keep: &[Element], found: &mut Vec<Element>) {
        if keep.contains(parent) {
            return;
        }
        let children = parent.children();
        for child in (0..children.length()).filter_map(|i| children.item(i)) {
            if child.tag_name().eq_ignore_ascii_case("script") {
                continue;
            }
            if keep.iter().any(|el| child.contains(Some(el))) {
                walk(&child, keep, found);
            } else {
                found.push(child);
            }
        }
    }
    let mut found = Vec::new();
    walk(&body(), keep, &mut found);
    found
}

/// Marque le contenu extérieur aux éléments donnés. L'état antérieur revient quand la valeur est abandonnée.
pub(crate) struct MarkedOutside {
    marked: Vec<Element>,
    hidden: Vec<Element>,
}

impl MarkedOutside {
    pub fn marked(keep: &[Element]) -> Self {
        let marked = elements_outside(keep);
        for el in &marked {
            with_outside(el, |state| {
                state.marks += 1;
                if state.marks == 1 {
                    let _ = el.set_attribute("data-base-ui-inert", "");
                }
            });
        }
        Self { marked, hidden: Vec::new() }
    }

    pub fn hidden(keep: &[Element]) -> Self {
        let mut keep = keep.to_vec();
        if let Ok(live) = body().query_selector_all("[aria-live]") {
            use leptos::wasm_bindgen::JsCast;
            keep.extend((0..live.length()).filter_map(|i| live.get(i)?.dyn_into::<Element>().ok()));
        }
        let hidden = elements_outside(&keep);
        for el in &hidden {
            let already = el.get_attribute("aria-hidden").is_some_and(|v| v != "false");
            with_outside(el, |state| {
                state.hides += 1;
                if state.hides == 1 {
                    state.was_hidden = already;
                }
            });
            if !already {
                let _ = el.set_attribute("aria-hidden", "true");
            }
        }
        Self { marked: Vec::new(), hidden }
    }
}

impl Drop for MarkedOutside {
    fn drop(&mut self) {
        for el in &self.marked {
            with_outside(el, |state| {
                state.marks = state.marks.saturating_sub(1);
                if state.marks == 0 {
                    let _ = el.remove_attribute("data-base-ui-inert");
                }
            });
        }
        for el in &self.hidden {
            with_outside(el, |state| {
                state.hides = state.hides.saturating_sub(1);
                if state.hides == 0 && !state.was_hidden {
                    let _ = el.remove_attribute("aria-hidden");
                }
            });
        }
    }
}

// ------------------------------------------------------------------ défilement

type Restore = Box<dyn FnOnce()>;

#[derive(Default)]
struct Locker {
    count: Cell<u32>,
    restore: RefCell<Option<Restore>>,
}

thread_local!(static LOCKER: Rc<Locker> = Rc::default());

/// Bloque le défilement de la page tant que la valeur existe.
pub(crate) struct ScrollLock(Rc<Locker>);

impl ScrollLock {
    pub fn acquire() -> Self {
        let locker = LOCKER.with(Rc::clone);
        locker.count.set(locker.count.get() + 1);
        if locker.count.get() == 1 && locker.restore.borrow().is_none() {
            let later = Rc::clone(&locker);
            set_timeout(
                move || {
                    if later.count.get() > 0 && later.restore.borrow().is_none() {
                        *later.restore.borrow_mut() = Some(lock_page());
                    }
                },
                Duration::ZERO,
            );
        }
        Self(locker)
    }
}

impl Drop for ScrollLock {
    fn drop(&mut self) {
        let locker = Rc::clone(&self.0);
        locker.count.set(locker.count.get().saturating_sub(1));
        if locker.count.get() == 0 && locker.restore.borrow().is_some() {
            set_timeout(
                move || {
                    if locker.count.get() == 0
                        && let Some(restore) = locker.restore.take()
                    {
                        restore();
                    }
                },
                Duration::ZERO,
            );
        }
    }
}

fn lock_page() -> Restore {
    let root = html();
    if matches!(css(&style_of(&root), "overflow-y").as_str(), "hidden" | "clip") {
        return Box::new(|| {});
    }
    let inset = window().inner_width().ok().and_then(|w| w.as_f64()).unwrap_or(0.0) > f64::from(root.client_width());
    if !inset {
        return lock_styles(&[(scroll_container(), &[("overflow-y", "hidden"), ("overflow-x", "hidden")])]);
    }
    lock_with_scrollbars()
}

fn is_overflow(el: &Element) -> bool {
    super::position::is_overflow_element(el)
}

fn scroll_container() -> HtmlElement {
    let root = html();
    if is_overflow(&root) { root } else { body() }
}

/// Pose des styles en ligne et rend l'action qui remet les précédents.
fn lock_styles(changes: &[(HtmlElement, &[(&str, &str)])]) -> Restore {
    let mut before = Vec::new();
    for (el, styles) in changes {
        let inline = web_sys::HtmlElement::style(el);
        for (name, value) in *styles {
            before.push((el.clone(), name.to_string(), css(&inline, name)));
            let _ = inline.set_property(name, value);
        }
    }
    Box::new(move || {
        for (el, name, value) in before.into_iter().rev() {
            let inline = web_sys::HtmlElement::style(&el);
            let _ = if value.is_empty() {
                inline.remove_property(&name).map(drop)
            } else {
                inline.set_property(&name, &value)
            };
        }
    })
}

fn keeps_gutter() -> bool {
    if !supports("scrollbar-gutter", "stable") {
        return false;
    }
    let (root, container) = (html(), scroll_container());
    let restore =
        lock_styles(&[(root, &[("scrollbar-gutter", "stable")]), (container.clone(), &[("overflow-y", "scroll")])]);
    let before = container.offset_width();
    let _ = web_sys::HtmlElement::style(&container).set_property("overflow-y", "hidden");
    let after = container.offset_width();
    restore();
    before == after
}

/// Cas des barres de défilement qui occupent de la place : elle reste réservée pour que la page ne bouge pas.
fn lock_with_scrollbars() -> Restore {
    let zoom = prop(&prop(&window(), "visualViewport"), "scale").as_f64().unwrap_or(1.0);
    if is_webkit() && zoom != 1.0 {
        return Box::new(|| {});
    }
    let current: Rc<RefCell<Option<Restore>>> = Rc::new(RefCell::new(Some(apply_inset_lock())));
    let shared = Rc::clone(&current);
    let resize = listen::<Event>(&window(), "resize", false, move |_| {
        if let Some(restore) = shared.borrow_mut().take() {
            restore();
        }
        let shared = Rc::clone(&shared);
        request_animation_frame(move || {
            // Une seule remise en place par image, et aucune après la fin du blocage.
            if Rc::strong_count(&shared) > 1 && shared.borrow().is_none() {
                *shared.borrow_mut() = Some(apply_inset_lock());
            }
        });
    });
    Box::new(move || {
        drop(resize);
        if let Some(restore) = current.borrow_mut().take() {
            restore();
        }
    })
}

fn apply_inset_lock() -> Restore {
    let (root, page) = (html(), body());
    let (root_style, page_style) = (style_of(&root), style_of(&page));
    let gutter =
        if css(&root_style, "scrollbar-gutter").contains("both-edges") { "stable both-edges" } else { "stable" };
    if keeps_gutter() {
        return lock_styles(&[
            (root, &[("scrollbar-gutter", gutter)]),
            (scroll_container(), &[("overflow-y", "hidden"), ("overflow-x", "hidden")]),
        ]);
    }
    let (top, left) = (root.scroll_top(), root.scroll_left());
    let constant = |axis: &str| css(&root_style, axis) == "scroll" || css(&page_style, axis) == "scroll";
    let y = if root.scroll_height() > root.client_height() || constant("overflow-y") { "scroll" } else { "hidden" };
    let x = if root.scroll_width() > root.client_width() || constant("overflow-x") { "scroll" } else { "hidden" };
    let inner = |v: Result<leptos::wasm_bindgen::JsValue, _>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let bar_width = (inner(window().inner_width()) - f64::from(page.client_width())).max(0.0);
    let bar_height = (inner(window().inner_height()) - f64::from(page.client_height())).max(0.0);
    let margin = |a: &str, b: &str| px(&css(&page_style, a)) + px(&css(&page_style, b));
    let size = |unit: &str, reduced: f64| {
        if reduced == 0.0 { format!("100{unit}") } else { format!("calc(100{unit} - {reduced}px)") }
    };
    let height = size("dvh", margin("margin-top", "margin-bottom") + bar_height);
    let width = size("vw", margin("margin-left", "margin-right") + bar_width);
    let restore = lock_styles(&[
        (
            root.clone(),
            &[("scrollbar-gutter", gutter), ("overflow-y", y), ("overflow-x", x), ("scroll-behavior", "unset")],
        ),
        (
            page.clone(),
            &[
                ("position", "relative"),
                ("height", &height),
                ("width", &width),
                ("box-sizing", "border-box"),
                ("overflow-y", "hidden"),
                ("overflow-x", "hidden"),
                ("scroll-behavior", "unset"),
            ],
        ),
    ]);
    page.set_scroll_top(top);
    page.set_scroll_left(left);
    let _ = root.set_attribute("data-base-ui-scroll-locked", "");
    Box::new(move || {
        restore();
        root.set_scroll_top(top);
        root.set_scroll_left(left);
        let _ = root.remove_attribute("data-base-ui-scroll-locked");
    })
}
