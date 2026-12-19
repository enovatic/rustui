//! Moteur commun aux menus déroulants, contextuels et barres de menus.

use super::dom::{Frame, Once, Timer, css, current_of, focus, hold, is_mac, listen, node_of, px};
use super::hover::{Hover, HoverOptions, after, hover, open_on_focus};
use super::list::{List, ListOptions, Typeahead, is_own};
use super::parts::{
    Place, as_button, as_surface, as_trigger, fixed, guarded_trigger, is_off, is_touch, lock_behind, mark,
    modal_backdrop, positioner, truth,
};
use super::popup::{Change, Popup, Reason, portal};
use super::position::{Anchor, Options, Position, Rect};
use super::{Dismiss, Focus, Forwarded, Restore, Slot, dismiss, focus_scope};
use crate::As;
use crate::behavior::{Axis, Controlled, ElementSlot, Member, Roving, auto_id, is_disabled};
use crate::forward::forward_attrs;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, FocusEvent, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent, TouchEvent};
use std::cell::RefCell;

/// Attente avant d'ouvrir un menu au survol.
pub(crate) const HOVER_DELAY: f64 = 100.0;
/// Durée pendant laquelle un clic confirme une ouverture au survol au lieu de refermer.
const PATIENT_CLICK: f64 = 500.0;
const LONG_PRESS: f64 = 500.0;
const TYPING: f64 = 500.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Root,
    Sub,
    Context,
    Bar,
}

/// Barre qui réunit plusieurs menus.
#[derive(Clone, Copy)]
pub(crate) struct Bar {
    pub id: Signal<Option<String>>,
    pub element: Slot,
    pub has_open: RwSignal<bool>,
    pub modal: bool,
    pub disabled: Signal<bool>,
    pub roving: Roving,
    mouse_up: StoredValue<bool>,
}

impl Bar {
    pub fn new(modal: bool, disabled: Signal<bool>) -> Self {
        Self {
            id: auto_id(MaybeProp::default()),
            element: Slot::new(),
            has_open: RwSignal::new(false),
            modal,
            disabled,
            roving: Roving::new(false, true),
            mouse_up: StoredValue::new(false),
        }
    }
}

/// Endroit du clic droit qui a ouvert un menu contextuel.
#[derive(Clone, Copy)]
struct Point {
    area: RwSignal<Rect>,
    /// Le relâchement au même endroit que l'appui ne choisit rien.
    start: StoredValue<Option<(f64, f64)>>,
    backdrop: Slot,
}

/// Menu qui contient le déclencheur d'un sous-menu.
#[derive(Clone, Copy)]
struct Above(Menu);

#[derive(Clone, Copy)]
pub(crate) struct Menu {
    pub popup: Popup,
    kind: Kind,
    /// Menu parent d'un sous-menu.
    above: Option<u32>,
    list: List,
    typeahead: Typeahead,
    /// Le menu peut encore s'ouvrir et se fermer au survol.
    hover_on: RwSignal<bool>,
    /// Le pointeur a bougé dans le menu : ses sous-menus s'ouvrent dès l'entrée.
    allow_enter: RwSignal<bool>,
    /// Relâcher le bouton sur un élément le choisit. Partagé par tous les sous-menus.
    mouse_up: StoredValue<bool>,
    owner: Signal<Option<String>>,
    bar: Option<Bar>,
    point: Option<Point>,
    modal: Signal<bool>,
    disabled: Signal<bool>,
    /// Le clic en cours vient d'une touche.
    keyed: StoredValue<bool>,
}

thread_local!(static MENUS: RefCell<Vec<Menu>> = const { RefCell::new(Vec::new()) });

impl Menu {
    /// Menu ouvert par un bouton, ou menu d'une barre s'il est placé dans une.
    pub fn root(state: Controlled<bool>, modal: bool, disabled: Signal<bool>) -> Self {
        let bar = use_context::<Bar>();
        let kind = if bar.is_some() { Kind::Bar } else { Kind::Root };
        Self::new(kind, Popup::new(state), None, bar, modal, disabled)
    }

    pub fn context(state: Controlled<bool>, modal: bool, disabled: Signal<bool>) -> Self {
        provide_context(Point {
            area: RwSignal::new(Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }),
            start: StoredValue::new(None),
            backdrop: Slot::new(),
        });
        Self::new(Kind::Context, Popup::new(state), None, None, modal, disabled)
    }

    pub fn sub(state: Controlled<bool>, disabled: Signal<bool>) -> Self {
        let above = expect_context::<Menu>();
        provide_context(Above(above));
        let popup = Popup::with_parent(state, Some(above.popup.id)).nested();
        Self::new(Kind::Sub, popup, Some(above), above.bar, false, disabled)
    }

    fn new(
        kind: Kind,
        popup: Popup,
        above: Option<Menu>,
        bar: Option<Bar>,
        modal: bool,
        disabled: Signal<bool>,
    ) -> Self {
        let options = ListOptions {
            nested: kind != Kind::Root,
            in_bar: kind == Kind::Bar,
            open_on_arrow: kind != Kind::Context,
            ..ListOptions::default()
        };
        let list = List::new(popup, options);
        let own_bar = bar.filter(|_| kind == Kind::Bar);
        let menu = Self {
            popup,
            kind,
            above: above.map(|menu| menu.popup.id),
            list,
            typeahead: Typeahead::new(list, TYPING),
            hover_on: RwSignal::new(true),
            allow_enter: RwSignal::new(false),
            mouse_up: match (above, own_bar) {
                (Some(above), _) => above.mouse_up,
                (_, Some(bar)) => bar.mouse_up,
                _ => StoredValue::new(kind == Kind::Context),
            },
            owner: match (above, own_bar) {
                (Some(above), _) => above.owner,
                (_, Some(bar)) => bar.id,
                _ => auto_id(MaybeProp::default()),
            },
            bar,
            point: use_context::<Point>(),
            modal: match (kind, own_bar) {
                (Kind::Sub, _) => Signal::stored(false),
                (_, Some(bar)) => Signal::stored(bar.modal),
                _ => Signal::derive(move || modal && popup.reason.get() != Some(Reason::Hover)),
            },
            disabled,
            keyed: StoredValue::new(false),
        };
        menu.filter_changes();
        menu.follow_state();
        menu.dismiss_outside();
        lock_behind(popup, menu.modal);
        Effect::new(move |joined: Option<()>| {
            if joined.is_none() {
                MENUS.with(|all| all.borrow_mut().push(menu));
            }
        });
        on_cleanup(move || {
            let _ = MENUS.try_with(|all| all.borrow_mut().retain(|m| m.popup.id != popup.id));
        });
        menu
    }

    fn filter_changes(self) {
        const AFTER_FOCUS: f64 = 300.0;
        let popup = self.popup;
        // Toucher un titre de la barre lui donne le focus, qui ouvre le menu : le clic qui suit ne le referme pas.
        let just_focused = Timer::new();
        popup.gate.set_value(Some(Callback::new(move |(open, change): (bool, Change)| {
            if popup.is_open() == open && popup.reason.get_untracked() == Some(change.reason) {
                return false;
            }
            if !open && change.event == "click" && change.touch && just_focused.is_started() {
                return false;
            }
            just_focused.clear();
            if open && change.reason == Reason::Focus {
                just_focused.start(AFTER_FOCUS, || {});
            }
            true
        })));
        popup.on_change(move |open, change| {
            use Reason::{Escape, Focus, FocusOut, Hover, Item, Navigation, Press, Sibling};
            if change.pending_only {
                return;
            }
            let grouped =
                self.kind == Kind::Bar && matches!(change.reason, Focus | FocusOut | Hover | Navigation | Sibling);
            let by_key = matches!(change.reason, Press | Item) && change.keyboard_click && change.trusted;
            popup.instant.set(match change.reason {
                _ if grouped => Some("group"),
                _ if by_key => Some("click"),
                Escape if !open => Some("dismiss"),
                _ => None,
            });
        });
    }

    fn follow_state(self) {
        let popup = self.popup;
        Effect::new(move |_| {
            if !popup.open.get() && !self.hover_on.get() {
                self.hover_on.set(true);
            }
        });
        Effect::new(move |_| {
            if !popup.mounted.get() {
                self.allow_enter.set(false);
            }
        });
    }

    fn dismiss_outside(self) {
        let popup = self.popup;
        if self.kind != Kind::Context {
            dismiss(popup, Dismiss::default());
            return;
        }
        // Après un appui long, le doigt encore posé ne referme pas le menu qu'il vient d'ouvrir.
        let settled = StoredValue::new(false);
        let wait = Timer::new();
        Effect::new(move |_| {
            wait.clear();
            settled.set_value(false);
            if popup.open.get() {
                wait.start(LONG_PRESS, move || settled.set_value(true));
            }
        });
        let accepts = move |_| popup.opened_by.get_value() == "contextmenu" || settled.get_value();
        dismiss(popup, Dismiss { accepts: Some(Callback::new(accepts)), ..Dismiss::default() });
    }

    // -------------------------------------------------------------- arbre

    fn others(self) -> Vec<Menu> {
        MENUS.with(|all| all.borrow().iter().filter(|m| m.popup.id != self.popup.id).copied().collect())
    }

    fn is_sibling(self, other: Menu) -> bool {
        match self.kind {
            Kind::Sub => other.above == self.above,
            Kind::Bar => other.kind == Kind::Bar && other.same_tree(self),
            _ => false,
        }
    }

    fn same_tree(self, other: Menu) -> bool {
        self.owner.get_untracked() == other.owner.get_untracked()
    }

    fn close(self, change: Change) {
        if self.popup.is_open() {
            self.popup.set(false, change);
        }
    }

    /// Ferme le menu et tous ceux qui lui sont liés.
    fn close_tree(self, change: &Change) {
        for menu in self.others().into_iter().filter(|m| m.same_tree(self)).chain([self]) {
            menu.close(change.clone());
        }
    }

    /// Prévient les menus voisins d'une ouverture ou d'une fermeture.
    fn announce(self, open: bool) {
        let reason = self.popup.reason.get_untracked().unwrap_or(Reason::Sibling);
        for other in self.others() {
            if open {
                if self.above == Some(other.popup.id) {
                    other.hover_on.set(false);
                }
                if self.is_sibling(other) {
                    other.close(Change::new(Reason::Sibling));
                }
            } else if other.above == Some(self.popup.id) {
                other.close(Change::new(reason));
            }
        }
        if let Some(bar) = self.bar.filter(|_| self.kind == Kind::Bar) {
            if open {
                bar.has_open.set(true);
            } else if !matches!(reason, Reason::Sibling | Reason::Navigation) {
                bar.has_open.set(false);
            }
        }
    }

    /// Survoler un élément ferme le sous-menu ouvert depuis un autre.
    fn item_hovered(self, el: &HtmlElement) {
        for sub in self.others().into_iter().filter(|m| m.above == Some(self.popup.id)) {
            if sub.popup.trigger.peek().as_ref() != Some(el) {
                sub.close(Change::new(Reason::Sibling));
            }
        }
    }

    /// Ce menu et ceux qui le contiennent.
    fn lineage(self) -> Vec<Menu> {
        let others = self.others();
        let mut found = vec![self];
        while let Some(above) = found.last().and_then(|m| m.above) {
            match others.iter().find(|m| m.popup.id == above) {
                Some(menu) => found.push(*menu),
                None => break,
            }
        }
        found
    }
}

// ------------------------------------------------------------------ déclencheur

#[derive(Clone, Copy)]
pub(crate) struct TriggerOptions {
    pub disabled: Signal<bool>,
    pub open_on_hover: bool,
    pub delay: f64,
    pub close_delay: f64,
}

/// Bouton qui ouvre un menu déroulant ou un menu d'une barre.
pub(crate) fn trigger(menu: Menu, render: As, options: TriggerOptions, children: Option<Children>) -> impl IntoView {
    let Menu { popup, list, .. } = menu;
    let bar = menu.bar.filter(|_| menu.kind == Kind::Bar);
    let disabled = Signal::derive(move || {
        options.disabled.get() || menu.disabled.get() || bar.is_some_and(|bar| bar.disabled.get())
    });
    open_by_hover(menu, disabled, options);
    let press = Press::new(menu, bar.is_some());
    let control = ElementSlot::new();
    let member = bar.map(|bar| bar.roving.items.join(control, String::new()));
    let render = match bar.zip(member) {
        Some((bar, member)) => in_bar(bar, member, disabled, render),
        None => render,
    };
    let open = mark(move || popup.open.get());
    let render = as_trigger(popup, as_button(render, disabled), "menu")
        .attrs([("data-pressed", open)])
        .on(ev::pointerdown, move |ev: PointerEvent| {
            press.pointer.set_value(ev.pointer_type());
            list.trigger_pointer(&ev);
        })
        .on(ev::pointerenter, move |ev: PointerEvent| list.trigger_pointer(&ev))
        .on(ev::mousedown, move |ev: MouseEvent| {
            if !is_off(&ev) {
                press.down(&ev);
            }
        })
        .on(ev::click, move |ev: MouseEvent| {
            if !is_off(&ev) {
                press.click(&ev);
            }
        })
        .on(ev::keydown, move |ev: KeyboardEvent| {
            press.pointer.set_value(String::new());
            list.trigger_key(&ev);
            menu.typeahead.key(&ev);
        })
        .on(ev::focus, move |_: FocusEvent| list.trigger_focus())
        .on(ev::mousemove, move |_: MouseEvent| menu.allow_enter.set(true))
        .with(control.capture());
    forward_attrs(control, move |attrs| {
        let trigger = attrs.into_iter().fold(render, As::with).view(children);
        if bar.is_some() { trigger } else { guarded_trigger(popup, popup.open, trigger) }
    })
}

fn open_by_hover(menu: Menu, disabled: Signal<bool>, options: TriggerOptions) {
    let popup = menu.popup;
    if let Some(bar) = menu.bar.filter(|_| menu.kind == Kind::Bar) {
        let ready = Signal::derive(move || bar.has_open.get() && !disabled.get());
        hover(
            popup,
            HoverOptions {
                enabled: Signal::derive(move || ready.get() && !popup.mounted.get()),
                surface: Signal::stored(false),
                ..HoverOptions::default()
            },
        );
        open_on_focus(popup, ready, 0.0, None);
        return;
    }
    hover(
        popup,
        HoverOptions {
            enabled: Signal::derive(move || options.open_on_hover && !disabled.get()),
            rest: after(options.delay),
            close: after(options.close_delay),
            leave: after(options.close_delay),
            block: true,
            surface: menu.hover_on.into(),
            ..HoverOptions::default()
        },
    );
}

/// Titre d'une barre : un seul est atteint par Tab, les flèches passent de l'un à l'autre.
fn in_bar(bar: Bar, member: Member, disabled: Signal<bool>, render: As) -> As {
    render
        .attrs([
            ("role", fixed("menuitem")),
            ("aria-disabled", truth(move || disabled.get())),
            ("tabindex", Signal::derive(move || Some(bar.roving.tabindex(member).to_string()))),
        ])
        .on(ev::focus, move |_: FocusEvent| bar.roving.on_focus(member))
        .on(ev::mousemove, move |ev: MouseEvent| {
            let current = untrack(move || member.index()) == Some(bar.roving.highlighted.get_untracked());
            if let Some(el) = current_of(&ev).filter(|el| bar.has_open.get_untracked() && !current && !is_disabled(el))
            {
                let _ = el.focus();
            }
        })
}

/// Appui sur un déclencheur : le menu s'ouvre dès l'appui et peut se parcourir bouton enfoncé.
#[derive(Clone, Copy)]
struct Press {
    menu: Menu,
    in_bar: bool,
    pointer: StoredValue<String>,
    stick: StoredValue<bool>,
    ignore_click: StoredValue<bool>,
    clicked: Once,
    released: Once,
    hold: Timer,
    frame: Frame,
}

impl Press {
    fn new(menu: Menu, in_bar: bool) -> Self {
        let press = Self {
            menu,
            in_bar,
            pointer: StoredValue::new(String::new()),
            stick: StoredValue::new(false),
            ignore_click: StoredValue::new(false),
            clicked: Once::new(),
            released: Once::new(),
            hold: Timer::new(),
            frame: Frame::new(),
        };
        let popup = menu.popup;
        let patience = Timer::new();
        Effect::new(move |_| {
            let open = popup.open.get();
            let by_hover = popup.reason.get_untracked() == Some(Reason::Hover);
            patience.clear();
            press.stick.set_value(open && by_hover && !in_bar);
            if open && by_hover {
                patience.start(PATIENT_CLICK, move || press.stick.set_value(false));
                press.released.listen::<MouseEvent>(&document(), "mouseup", move |ev| press.release(&ev));
            } else if !open && !in_bar {
                menu.mouse_up.set_value(false);
            }
        });
        press
    }

    /// État demandé par un appui ou un clic.
    fn next(self) -> bool {
        let opened_by = self.menu.popup.opened_by.get_value();
        let clicked = matches!(opened_by.as_str(), "click" | "mousedown");
        !self.menu.popup.is_open() || (self.stick.get_value() && !clicked)
    }

    fn down(self, ev: &MouseEvent) {
        const HOLD: f64 = 200.0;
        let Self { menu, in_bar, .. } = self;
        let open = menu.popup.is_open();
        if !open {
            if in_bar {
                self.ignore_click.set_value(true);
                self.clicked.listen::<Event>(&document(), "click", move |_| self.ignore_click.set_value(false));
            }
            self.hold.start(HOLD, move || menu.mouse_up.set_value(true));
            self.released.listen::<MouseEvent>(&document(), "mouseup", move |ev| self.release(&ev));
        }
        menu.list.trigger_click(ev);
        if ev.button() == 0 && !(in_bar && open) {
            let (next, change) = (self.next(), Change::from(Reason::Press, ev));
            self.frame.request(move || menu.popup.set(next, change));
        }
    }

    fn click(self, ev: &MouseEvent) {
        let popup = self.menu.popup;
        let open = popup.is_open();
        self.menu.list.trigger_click(ev);
        if !open {
            popup.touch.set(is_touch(ev));
        }
        if self.ignore_click.replace_value(false) {
            return;
        }
        // L'appui a déjà agi.
        if !(self.in_bar && open) && !self.pointer.replace_value(String::new()).is_empty() {
            return;
        }
        popup.set(self.next(), Change::from(Reason::Press, ev));
    }

    /// Relâcher hors du menu après l'avoir ouvert d'un appui maintenu le referme.
    fn release(self, ev: &MouseEvent) {
        let Menu { popup, owner, mouse_up, .. } = self.menu;
        self.hold.clear();
        mouse_up.set_value(false);
        let Some(trigger) = popup.trigger.peek() else { return };
        let target = node_of(ev.target());
        if popup.holds(target.as_ref()) || owner_of(target.as_ref()) == owner.get_untracked() {
            return;
        }
        if !is_near(&trigger, ev) {
            self.menu.close_tree(&Change::from(Reason::Cancel, ev));
        }
    }
}

trait Replace<T> {
    fn replace_value(self, value: T) -> T;
}

impl<T: Send + Sync + 'static> Replace<T> for StoredValue<T> {
    fn replace_value(self, value: T) -> T {
        self.try_update_value(|old| std::mem::replace(old, value)).expect("valeur du composant en cours")
    }
}

fn owner_of(node: Option<&leptos::web_sys::Node>) -> Option<String> {
    let node = node?;
    let el = node.dyn_ref::<Element>().cloned().or_else(|| node.parent_element())?;
    el.closest("[data-rootownerid]").ok().flatten()?.get_attribute("data-rootownerid")
}

/// Le pointeur est-il sur le déclencheur, zone étendue par ses pseudo-éléments comprise ?
pub(crate) fn is_near(trigger: &HtmlElement, ev: &MouseEvent) -> bool {
    const MARGIN: f64 = 2.0;
    let rect = trigger.get_bounding_client_rect();
    let (mut width, mut height) = (rect.width(), rect.height());
    let styles: Vec<_> = ["::before", "::after"]
        .iter()
        .filter_map(|pseudo| window().get_computed_style_with_pseudo_elt(trigger, pseudo).ok().flatten())
        .collect();
    if styles.iter().any(|style| css(style, "content") != "none") {
        for style in &styles {
            width = width.max(px(&css(style, "width")));
            height = height.max(px(&css(style, "height")));
        }
    }
    let (dx, dy) = ((width - rect.width()) / 2.0 + MARGIN, (height - rect.height()) / 2.0 + MARGIN);
    let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
    x >= rect.left() - dx && x <= rect.right() + dx && y >= rect.top() - dy && y <= rect.bottom() + dy
}

// ------------------------------------------------------------------ menu contextuel

/// Zone dont le clic droit, ou l'appui long au doigt, ouvre le menu sous le pointeur.
pub(crate) fn context_area(menu: Menu, render: As) -> As {
    const DRIFT: f64 = 10.0;
    let Menu { popup, disabled, mouse_up, .. } = menu;
    let point = expect_context::<Point>();
    let area = Slot::new();
    let (released, long_press, settle) = (Once::new(), Timer::new(), Timer::new());
    let may_release = StoredValue::new(false);
    let touched = StoredValue::new(None::<(f64, f64)>);

    let open_at = move |(x, y): (f64, f64), size: f64, ev: &Event| {
        point.start.set_value(Some((x, y)));
        point.area.set(Rect { x, y, width: size, height: size });
        may_release.set_value(false);
        popup.set(true, Change::from(Reason::Press, ev));
        settle.start(LONG_PRESS, move || may_release.set_value(true));
    };
    Effect::new(move |_| {
        hold(listen::<MouseEvent>(&document(), "contextmenu", false, move |ev| {
            let target = node_of(ev.target());
            if !disabled.get_untracked() && (area.holds(target.as_ref()) || point.backdrop.holds(target.as_ref())) {
                ev.prevent_default();
            }
        }));
    });
    let finger = |ev: &TouchEvent| {
        let touch = ev.touches().item(0).filter(|_| ev.touches().length() == 1)?;
        Some((f64::from(touch.client_x()), f64::from(touch.client_y())))
    };
    let lift = move |_: TouchEvent| {
        long_press.clear();
        touched.set_value(None);
    };
    let open = mark(move || popup.open.get());
    render
        .attrs([("style", fixed("-webkit-touch-callout:none")), ("data-popup-open", open), ("data-pressed", open)])
        .on(ev::contextmenu, move |ev: MouseEvent| {
            if disabled.get_untracked() {
                return;
            }
            mouse_up.set_value(true);
            ev.prevent_default();
            ev.stop_propagation();
            open_at((f64::from(ev.client_x()), f64::from(ev.client_y())), 0.0, &ev);
            released.listen::<MouseEvent>(&document(), "mouseup", move |ev| {
                mouse_up.set_value(false);
                if !may_release.replace_value(false) {
                    return;
                }
                settle.clear();
                let target = node_of(ev.target());
                let inside = popup.floating.holds(target.as_ref());
                if !inside && owner_of(target.as_ref()) != menu.owner.get_untracked() {
                    popup.set(false, Change::from(Reason::Cancel, &ev));
                }
            });
        })
        .on(ev::touchstart, move |ev: TouchEvent| {
            if disabled.get_untracked() {
                return;
            }
            mouse_up.set_value(false);
            if let Some(at) = finger(&ev) {
                ev.stop_propagation();
                touched.set_value(Some(at));
                long_press.start(LONG_PRESS, move || {
                    if let Some(at) = touched.get_value() {
                        open_at(at, 10.0, &ev);
                    }
                });
            }
        })
        .on(ev::touchmove, move |ev: TouchEvent| {
            if let (Some((x, y)), Some((from_x, from_y))) = (finger(&ev), touched.get_value())
                && ((x - from_x).abs() > DRIFT || (y - from_y).abs() > DRIFT)
            {
                long_press.clear();
            }
        })
        .on(ev::touchend, lift)
        .on(ev::touchcancel, lift)
        .with(area.capture())
}

// ------------------------------------------------------------------ surface

/// Surface du menu, rendue à la fin du document près de son déclencheur.
pub(crate) fn content(
    menu: Menu,
    slot: &'static str,
    class: Signal<String>,
    place: Place,
    children: Option<ChildrenFn>,
) -> impl IntoView {
    content_to(menu, slot, class, place, None, children)
}

/// Comme [`content`], avec l'élément qui prend le focus à la fermeture.
pub(crate) fn content_to(
    menu: Menu,
    slot: &'static str,
    class: Signal<String>,
    place: Place,
    final_focus: Option<Callback<(), Option<HtmlElement>>>,
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let popup = menu.popup;
    let forwarded = Forwarded::new();
    forwarded.onto(popup.surface);
    forwarded.wrap(portal(popup, None, move || {
        provide_context(menu);
        Effect::new(move |before: Option<bool>| {
            let open = popup.open.get();
            // Une demande sans effet, comme fermer deux fois, n'est pas annoncée.
            if before != Some(open) {
                untrack(|| menu.announce(open));
            }
            open
        });
        let position =
            Position::new(popup.floating, popup.side, move || menu.anchor(), move || menu.place(place.options()));
        let labelled_by = move || popup.trigger.get().map(|el| el.id()).filter(|id| !id.is_empty());
        let surface = As::div().slot(slot).class(class).attrs([
            ("id", popup.surface_id),
            ("role", fixed("menu")),
            ("aria-labelledby", Signal::derive(labelled_by)),
            ("aria-orientation", fixed("vertical")),
            ("data-rootownerid", menu.owner),
        ]);
        let surface = listen_to_surface(menu, surface);
        let children = children.clone().map(|c| -> Children { Box::new(move || c()) });
        let surface = as_surface(popup, position, surface).view(children);
        let focus = Focus {
            modal: Signal::stored(menu.kind == Kind::Context),
            disabled: Signal::derive(move || !popup.mounted.get()),
            initial: menu.kind != Kind::Sub,
            to: final_focus,
            restore: Restore::Nearest,
            previous: (menu.kind != Kind::Context).then_some(popup.trigger),
            next: (menu.kind == Kind::Root).then_some(popup.guards.after_trigger),
            ..Focus::default()
        };
        let surface = focus_scope(popup, focus, surface);
        view! {
            {menu.backdrop(position)}
            {positioner(popup, position, "isolate z-50 outline-none", surface)}
        }
        .into_any()
    }))
}

impl Menu {
    fn anchor(self) -> Option<Anchor> {
        match self.point {
            Some(point) if self.kind == Kind::Context => Some(Anchor::Area(point.area.get())),
            _ => self.popup.trigger.get().map(Anchor::Element),
        }
    }

    fn place(self, options: Options) -> Options {
        let at_pointer = self.kind == Kind::Context;
        Options {
            fixed: self.point.is_some(),
            other_axis: self.kind == Kind::Sub,
            shift_both: at_pointer,
            arrow_padding: if at_pointer { 0.0 } else { options.arrow_padding },
            ..options
        }
    }

    fn backdrop(self, position: Position) -> Option<AnyView> {
        let (slot, hole) = match (self.kind, self.bar, self.point) {
            (Kind::Sub, ..) => return None,
            (Kind::Bar, Some(bar), _) => (Slot::new(), Some(bar.element)),
            (Kind::Context, _, Some(point)) => (point.backdrop, None),
            _ => (Slot::new(), Some(self.popup.trigger)),
        };
        Some(modal_backdrop(self.popup, position, self.modal, slot, hole))
    }
}

fn listen_to_surface(menu: Menu, surface: As) -> As {
    let Menu { list, typeahead, .. } = menu;
    surface
        .on(ev::keydown, move |ev: KeyboardEvent| {
            let stopped = list.surface_key(&ev) | typeahead.key(&ev);
            if let Some(bar) = menu.bar.filter(|_| !stopped) {
                bar.roving.keydown(&ev, Axis::Horizontal, false);
            }
        })
        .on(ev::pointermove, move |_: PointerEvent| list.surface_pointer_move())
        .on(ev::mousemove, move |_: MouseEvent| {
            for menu in menu.lineage() {
                menu.allow_enter.set(true);
                if menu.kind == Kind::Sub {
                    menu.hover_on.set(false);
                }
            }
        })
        .on(ev::click, move |_: MouseEvent| {
            if !menu.keyed.get_value() {
                for menu in menu.lineage() {
                    menu.hover_on.set(false);
                }
            }
        })
        .on(ev::focusout, move |ev: FocusEvent| typeahead.blur(&ev))
}

// ------------------------------------------------------------------ éléments

/// Élément d'un menu, avec son état de surbrillance.
pub(crate) struct Item {
    pub render: As,
    pub highlighted: Signal<bool>,
    pub slot: ElementSlot,
}

impl Item {
    pub fn view(self, children: Option<Children>) -> impl IntoView {
        let Self { render, slot, .. } = self;
        forward_attrs(slot, move |attrs| attrs.into_iter().fold(render, As::with).view(children))
    }
}

/// Comportement commun aux éléments. `activate` reçoit le choix, à la souris ou au clavier.
pub(crate) fn item(
    menu: Menu,
    render: As,
    role: &'static str,
    disabled: Signal<bool>,
    close: bool,
    regular: bool,
    activate: impl Fn(&Change) + 'static,
) -> Item {
    let Menu { list, keyed, .. } = menu;
    let slot = ElementSlot::new();
    let member = list.items.join(slot, String::new());
    let highlighted = Memo::new(move |_| {
        let active = list.active.get();
        active.is_some() && member.index() == active
    });
    let is_link = render.is_link();
    let render = render
        .attrs([
            ("id", auto_id(MaybeProp::default())),
            ("role", fixed(role)),
            ("tabindex", Signal::derive(move || Some(if highlighted.get() { "0" } else { "-1" }.to_string()))),
            ("data-highlighted", mark(move || highlighted.get())),
            ("data-disabled", mark(move || disabled.get())),
            ("aria-disabled", Signal::derive(move || disabled.get().then(|| "true".to_string()))),
        ])
        .on(ev::focusin, move |ev: FocusEvent| {
            if let Some(el) = current_of(&ev) {
                list.item_focus(&el);
            }
        })
        .on(ev::mousemove, move |ev: MouseEvent| {
            if let Some(el) = current_of(&ev) {
                menu.item_hovered(&el);
                list.item_move(&el);
            }
        })
        .on(ev::pointerleave, move |ev: PointerEvent| list.item_leave(&ev))
        .on(ev::pointerdown, move |ev: PointerEvent| {
            if disabled.get_untracked() {
                ev.prevent_default();
            }
        })
        .on(ev::mouseup, move |ev: MouseEvent| {
            if menu.accepts_release(&ev)
                && regular
                && let Some(el) = current_of(&ev)
            {
                el.click();
            }
        })
        .on(ev::keydown, move |ev: KeyboardEvent| {
            let space = ev.key() == " ";
            if space && menu.typeahead.typing.get_value() {
                ev.prevent_default();
            }
            let (pressed, off) = (is_own(&ev) && !is_link, disabled.get_untracked());
            if off || !pressed || !(space || ev.key() == "Enter") || (space && ev.default_prevented()) {
                return;
            }
            ev.prevent_default();
            if let Some(el) = current_of(&ev) {
                keyed.set_value(true);
                el.click();
                keyed.set_value(false);
            }
        })
        .on(ev::click, move |ev: MouseEvent| {
            if disabled.get_untracked() {
                ev.prevent_default();
                return;
            }
            let mut change = Change::from(Reason::Item, &ev);
            if keyed.get_value() {
                change = Change { event: "keydown".to_string(), keyboard_click: true, trusted: true, ..change };
            }
            activate(&change);
            if let Some(el) = current_of(&ev) {
                focus(&el, true);
            }
            if close {
                menu.close_tree(&change);
            }
        })
        .with(slot.capture());
    Item { render, highlighted: highlighted.into(), slot }
}

impl Menu {
    /// Relâcher le bouton ici choisit-il l'élément ?
    fn accepts_release(self, ev: &MouseEvent) -> bool {
        let right = ev.button() == 2;
        if let Some(point) = self.point {
            let start = point.start.replace_value(None);
            let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
            let still = start.is_some_and(|(sx, sy)| (x - sx).abs() <= 1.0 && (y - sy).abs() <= 1.0);
            if still || (right && !is_mac()) {
                return false;
            }
        }
        self.mouse_up.get_value() && (self.point.is_none() || right)
    }
}

/// Élément qui ouvre un sous-menu, au survol, au clavier ou au doigt.
pub(crate) fn sub_trigger(render: As, disabled: Signal<bool>) -> Item {
    let menu = expect_context::<Menu>();
    let Above(above) = expect_context::<Above>();
    let Menu { popup, list, .. } = menu;
    let disabled = Signal::derive(move || disabled.get() || menu.disabled.get());
    let pointer = StoredValue::new(String::new());
    let frame = Frame::new();
    let open_for = move |change: Change| popup.set(true, Change { reason: Reason::Press, ..change });

    let eager = move || above.allow_enter.get_untracked();
    let _: Hover = hover(
        popup,
        HoverOptions {
            enabled: Signal::derive(move || menu.hover_on.get() && !disabled.get()),
            rest: after(HOVER_DELAY),
            open: Callback::new(move |()| if eager() { HOVER_DELAY } else { 0.0 }),
            block: true,
            first_move: true,
            surface: menu.hover_on.into(),
            ..HoverOptions::default()
        },
    );
    let item = item(above, render, "menuitem", disabled, false, false, move |change| {
        if pointer.replace_value(String::new()).is_empty() {
            list.assist();
            open_for(change.clone());
        }
    });
    let Item { render, highlighted, slot } = item;
    let reachable = Signal::derive(move || Some(if popup.open.get() || highlighted.get() { "0" } else { "-1" }.into()));
    let render = render
        .replace_attrs([
            ("tabindex", reachable),
            ("aria-haspopup", fixed("menu")),
            ("aria-expanded", truth(move || popup.open.get())),
            ("aria-controls", popup.controls()),
            ("data-popup-open", mark(move || popup.open.get())),
        ])
        .on(ev::pointerdown, move |ev: PointerEvent| {
            pointer.set_value(ev.pointer_type());
            list.trigger_pointer(&ev);
        })
        .on(ev::pointerenter, move |ev: PointerEvent| list.trigger_pointer(&ev))
        .on(ev::mousedown, move |ev: MouseEvent| {
            list.trigger_click(&ev);
            let by_mouse = matches!(pointer.get_value().as_str(), "mouse" | "pen");
            if ev.button() == 0 && !by_mouse && !is_off(&ev) {
                let change = Change::from(Reason::Press, &ev);
                frame.request(move || open_for(change));
            }
        })
        .on(ev::mouseenter, move |ev: MouseEvent| {
            if let Some(el) = current_of(&ev) {
                above.list.highlight(&el);
            }
        })
        .on(ev::mousemove, move |_: MouseEvent| menu.allow_enter.set(true))
        .on(ev::keydown, move |ev: KeyboardEvent| {
            pointer.set_value(String::new());
            if !(ev.key() == " " && is_own(&ev)) {
                list.trigger_key(&ev);
                menu.typeahead.key(&ev);
            }
        })
        .on(ev::focus, move |_: FocusEvent| list.trigger_focus())
        .on(ev::focusout, move |_: FocusEvent| {
            // Le navigateur retire aussi le focus d'un élément qu'on vient de supprimer.
            if highlighted.try_get_untracked() == Some(true) {
                above.list.active.set(None);
            }
        })
        .with(popup.trigger.capture());
    Item { render, highlighted, slot }
}
