//! Moteur de la liste de choix : valeur retenue, ouverture dès l'appui, pose sur le déclencheur.

use super::align::{Fit, Parts, max_scroll, scroll_of, snapped_scroll};
use super::dom::{
    Frame, NO_SCROLLBAR, Once, Timer, contains, current_of, focus, hold, html, is_virtual_click, listen, node_of, prop,
    set_scroll, set_style,
};
use super::list::{List, ListOptions, Typeahead, is_own};
use super::menu::is_near;
use super::parts::{
    Place, QuickToggle, as_button, as_surface, fixed, lock_behind, mark, modal_backdrop, positioner, truth,
};
use super::popup::{Change, Popup, Reason, portal_while};
use super::position::{Anchor, Options, Position};
use super::{Dismiss, Focus, Forwarded, Restore, Slot, dismiss, focus_scope};
use crate::As;
use crate::behavior::{Controlled, ElementSlot, auto_id, flag};
use crate::forward::forward_attrs;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, FocusEvent, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent};

const TYPING: f64 = 750.0;
/// Durée après l'ouverture pendant laquelle relâcher le bouton ne choisit rien.
const SETTLING: f64 = 400.0;
/// Rythme du défilement automatique sous les flèches.
const SCROLL_STEP: f64 = 40.0;

/// Ce que relâcher le bouton a le droit de choisir.
#[derive(Clone, Copy, Default)]
struct Release {
    settled: bool,
    dragged: bool,
    drag: f64,
}

#[derive(Clone, Copy)]
pub(crate) struct Select {
    pub popup: Popup,
    pub list: List,
    typeahead: Typeahead,
    toggle: QuickToggle,
    /// Valeurs choisies ; au plus une sans choix multiple.
    pub chosen: Controlled<Vec<String>>,
    pub multiple: bool,
    pub modal: bool,
    pub id: Signal<Option<String>>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub required: Signal<bool>,
    /// Valeur affichée dans le déclencheur.
    pub value: ElementSlot,
    scroller: Slot,
    /// Garde la liste dans le document, masquée, pour connaître ses éléments.
    pub kept: RwSignal<bool>,
    align_wanted: RwSignal<bool>,
    aligned: Memo<bool>,
    side: RwSignal<Option<&'static str>>,
    can_scroll_up: RwSignal<bool>,
    can_scroll_down: RwSignal<bool>,
    release: StoredValue<Release>,
}

pub(crate) struct SelectOptions {
    pub state: Controlled<bool>,
    pub chosen: Controlled<Vec<String>>,
    pub multiple: bool,
    pub modal: bool,
    pub id: MaybeProp<String>,
    pub disabled: Signal<bool>,
    pub read_only: Signal<bool>,
    pub required: Signal<bool>,
}

impl Select {
    pub fn new(options: SelectOptions) -> Self {
        let SelectOptions { state, chosen, multiple, modal, id, disabled, read_only, required } = options;
        let popup = Popup::new(state);
        let selected = RwSignal::new(None);
        let list = List::new(
            popup,
            ListOptions { selected: selected.into(), looping: false, keep_on_close: true, ..ListOptions::default() },
        );
        let labels = move |()| {
            let text = |el: HtmlElement| Some(el.first_element_child()?.text_content().unwrap_or_default());
            list.items.elements().into_iter().map(|el| text(el).unwrap_or_default()).collect::<Vec<_>>()
        };
        let on_match = move |i: usize| {
            if popup.is_open() {
                list.go(Some(i));
            } else if let Some((value, _)) = untrack(|| list.items.entries()).into_iter().nth(i) {
                chosen.set(single(value));
            }
        };
        let align_wanted = RwSignal::new(true);
        let aligned = Memo::new(move |_| popup.mounted.get() && align_wanted.get() && !popup.touch.get());
        let select = Self {
            popup,
            list,
            typeahead: Typeahead::with(list, TYPING, Callback::new(labels), Callback::new(on_match)),
            toggle: QuickToggle::new(popup),
            chosen,
            multiple,
            modal,
            id: auto_id(id),
            disabled,
            read_only,
            required,
            value: ElementSlot::new(),
            scroller: Slot::new(),
            kept: RwSignal::new(false),
            align_wanted,
            aligned,
            side: RwSignal::new(None),
            can_scroll_up: RwSignal::new(false),
            can_scroll_down: RwSignal::new(false),
            release: StoredValue::new(Release::default()),
        };
        dismiss(popup, Dismiss::default());
        lock_behind(popup, Signal::derive(move || modal || aligned.get()));
        select.follow_values(selected);
        select.follow_state();
        select
    }

    fn follow_values(self, selected: RwSignal<Option<usize>>) {
        let initial = self.chosen.get_untracked();
        Effect::new(move |count: Option<usize>| {
            let entries = self.list.items.entries();
            let chosen = self.chosen.get();
            let open = self.popup.open.get();
            if chosen != initial && !self.kept.get_untracked() {
                self.kept.set(true);
            }
            let changed = count != Some(entries.len());
            if !open || changed {
                let rank = self.rank_among(&entries);
                if selected.get_untracked() != rank {
                    selected.set(rank);
                }
            }
            // Une valeur dont l'élément vient d'être retiré de la liste n'est plus valable.
            if changed && count.is_some_and(|count| count > 0) && !entries.is_empty() {
                let known = |value: &String| entries.iter().any(|(other, _)| other == value);
                if !chosen.iter().all(known) {
                    let left = match self.multiple {
                        true => chosen.into_iter().filter(known).collect(),
                        false => initial.iter().filter(|value| known(value)).cloned().collect(),
                    };
                    self.chosen.set(left);
                }
            }
            entries.len()
        });
    }

    /// Rang de l'élément choisi en dernier.
    fn rank_among(self, entries: &[(String, HtmlElement)]) -> Option<usize> {
        let chosen = self.chosen.get_untracked();
        if self.multiple && chosen.is_empty() {
            return None;
        }
        let last = chosen.last().map_or("", String::as_str);
        entries.iter().position(|(value, _)| value == last)
    }

    fn follow_state(self) {
        let popup = self.popup;
        let settling = Timer::new();
        Effect::new(move |_| {
            settling.clear();
            if popup.open.get() {
                settling.start(SETTLING, move || {
                    self.release.update_value(|release| (release.settled, release.dragged) = (true, true));
                });
            } else {
                self.release.set_value(Release::default());
            }
        });
        Effect::new(move |_| {
            if !popup.mounted.get() {
                self.list.active.set(None);
                self.can_scroll_up.set(false);
                self.can_scroll_down.set(false);
            }
        });
    }

    fn enabled(self) -> bool {
        !self.disabled.get_untracked() && !self.read_only.get_untracked()
    }

    fn is_chosen(self, value: &str) -> bool {
        self.chosen.with_chosen(|chosen| {
            if self.multiple {
                chosen.iter().any(|other| other == value)
            } else {
                chosen.first().map_or("", String::as_str) == value
            }
        })
    }

    /// Affiche ou masque les flèches de défilement selon ce qui dépasse.
    fn update_arrows(self) {
        let Some(scroller) = self.scroller.peek().or_else(|| self.popup.surface.peek()) else { return };
        let limit = max_scroll(&scroller);
        let at = snapped_scroll(scroll_of(&scroller), limit);
        for (signal, on) in [(self.can_scroll_up, at > 0.0), (self.can_scroll_down, at < limit)] {
            if signal.get_untracked() != on {
                signal.set(on);
            }
        }
    }

    /// Choix posé par le navigateur, par sa valeur ou son texte.
    pub fn fill(self, typed: String) {
        self.kept.set(true);
        super::dom::microtask(move || {
            let same = |text: &str| text.to_lowercase() == typed.to_lowercase();
            let found = untrack(|| self.list.items.entries()).into_iter().map(|(value, _)| value).find(|v| same(v));
            if let Some(value) = found.filter(|_| self.enabled() && !self.multiple) {
                self.chosen.set(single(value));
            }
        });
    }
}

/// Choix unique ; une valeur vide équivaut à aucun choix.
pub(crate) fn single(value: String) -> Vec<String> {
    if value.is_empty() { Vec::new() } else { vec![value] }
}

impl Controlled<Vec<String>> {
    fn with_chosen<T>(self, read: impl FnOnce(&[String]) -> T) -> T {
        read(&self.get())
    }
}

// ------------------------------------------------------------------ déclencheur

pub(crate) fn trigger(
    select: Select,
    render: As,
    id: MaybeProp<String>,
    disabled: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    let Select { popup, list, typeahead, toggle, .. } = select;
    let disabled = Signal::derive(move || select.disabled.get() || disabled.get().unwrap_or(false));
    let enabled = move || select.enabled() && !disabled.get_untracked();
    let (keep, pressed, released) = (Timer::new(), Timer::new(), Once::new());
    Effect::new(move |_| {
        if !popup.open.get() {
            pressed.clear();
        }
    });
    // Relâcher ailleurs annule l'ouverture.
    let release = move |ev: MouseEvent| {
        let Some(trigger) = popup.trigger.peek() else { return };
        let target = node_of(ev.target());
        if !contains(Some(&trigger), target.as_ref())
            && !popup.floating.holds(target.as_ref())
            && !is_near(&trigger, &ev)
        {
            popup.set(false, Change::from(Reason::Cancel, &ev));
        }
    };
    let open = mark(move || popup.open.get());
    let placeholder = mark(move || select.chosen.with_chosen(<[String]>::is_empty));
    let when = |on: Signal<bool>| Signal::derive(move || on.get().then(|| "true".to_string()));
    let controls = move || popup.open.get().then(|| select.id.get()).flatten().map(|id| format!("{id}-list"));
    let side = move || select.side.get().filter(|_| popup.mounted.get()).map(str::to_string);
    let tabindex = move || Some(if disabled.get() { "-1" } else { "0" }.to_string());
    let render = as_button(render, disabled)
        .replace_attrs([
            ("id", Signal::derive(move || id.get().or_else(|| select.id.get()))),
            ("role", fixed("combobox")),
            ("tabindex", Signal::derive(tabindex)),
            ("aria-haspopup", fixed("listbox")),
            ("aria-expanded", truth(move || popup.open.get())),
            ("aria-controls", Signal::derive(controls)),
            ("aria-readonly", when(select.read_only)),
            ("aria-required", when(select.required)),
            ("data-readonly", mark(move || select.read_only.get())),
            ("data-placeholder", placeholder),
            ("data-popup-side", Signal::derive(side)),
            ("data-popup-open", open),
            ("data-pressed", open),
        ])
        .on(ev::pointerdown, move |ev: PointerEvent| {
            toggle.pointer.set_value(ev.pointer_type());
            list.trigger_pointer(&ev);
        })
        .on(ev::pointerenter, move |ev: PointerEvent| list.trigger_pointer(&ev))
        .on(ev::mousedown, move |ev: MouseEvent| {
            if !popup.is_open() {
                pressed.start(0.0, move || released.listen::<MouseEvent>(&document(), "mouseup", release));
            }
            list.trigger_click(&ev);
            if enabled() {
                toggle.down(&ev);
            }
        })
        .on(ev::click, move |ev: MouseEvent| {
            list.trigger_click(&ev);
            if enabled() {
                toggle.click(&ev);
            }
        })
        .on(ev::keydown, move |ev: KeyboardEvent| {
            toggle.pointer.set_value(String::new());
            if enabled() {
                list.trigger_key(&ev);
                if popup.is_open() || !select.multiple {
                    typeahead.key(&ev);
                }
            }
        })
        .on(ev::focus, move |ev: FocusEvent| {
            if popup.is_open() && select.aligned.get_untracked() {
                popup.set(false, Change::from(Reason::Other, &ev));
            }
            keep.start(0.0, move || select.kept.set(true));
            list.trigger_focus();
        })
        .with(popup.trigger.capture());
    let control = ElementSlot::new();
    let render = render.with(control.capture());
    forward_attrs(control, move |attrs| attrs.into_iter().fold(render, As::with).view(Some(children)))
}

// ------------------------------------------------------------------ surface

#[derive(Clone)]
pub(crate) struct Views {
    /// Flèches placées avant et après la liste.
    pub up: ViewFn,
    pub down: ViewFn,
    pub children: ChildrenFn,
}

pub(crate) fn content(
    select: Select,
    class: Signal<String>,
    place: Place,
    align_item: Signal<bool>,
    views: Views,
) -> impl IntoView {
    let Select { popup, align_wanted, .. } = select;
    align_wanted.set(align_item.get_untracked());
    // Faute de place, la liste renonce à se poser sur le déclencheur jusqu'à sa prochaine ouverture.
    Effect::new(move |_| {
        let wanted = align_item.get();
        if !popup.mounted.get() && align_wanted.get_untracked() != wanted {
            align_wanted.set(wanted);
        }
    });
    let forwarded = Forwarded::new();
    forwarded.onto(popup.surface);
    let present = Memo::new(move |_| popup.mounted.get() || select.kept.get());
    forwarded.wrap(portal_while(popup, present.into(), None, move || {
        provide_context(select);
        let position = select.position(place);
        let surface = As::div()
            .slot("select-content")
            .class(class)
            .attrs([("role", fixed("presentation")), ("data-align-trigger", truth(move || align_item.get()))]);
        let surface = select.listen_to_surface(surface);
        let inner = select.list_view(views.clone());
        let surface = as_surface(popup, position, surface).view(Some(Box::new(move || inner)));
        let focus = Focus {
            modal: Signal::stored(false),
            disabled: Signal::derive(move || !popup.mounted.get()),
            restore: Restore::Nearest,
            ..Focus::default()
        };
        let surface = focus_scope(popup, focus, surface);
        let blocked = Signal::derive(move || popup.mounted.get() && select.modal);
        view! {
            {modal_backdrop(popup, position, blocked, Slot::new(), Some(popup.trigger))}
            {positioner(popup, position, "isolate z-50", surface)}
        }
        .into_any()
    }))
}

impl Select {
    fn position(self, place: Place) -> Position {
        let Self { popup, aligned, .. } = self;
        let anchor = move || {
            let trigger = popup.trigger.get().filter(|_| popup.mounted.get())?;
            // La mesure peut précéder la mise à jour de l'attribut, et un élément masqué n'a pas de taille.
            if let Some(el) = popup.floating.peek() {
                let _ = el.remove_attribute("hidden");
            }
            Some(Anchor::Element(trigger))
        };
        let position =
            Position::new(popup.floating, popup.side, anchor, move || Options { other_axis: false, ..place.options() });
        position.detach(popup.floating, aligned.into());
        Effect::new(move |_| self.side.set(Some(position.side.get().as_str())));
        self.settle_on_trigger(position);
        position
    }

    fn settle_on_trigger(self, position: Position) {
        let Self { popup, aligned, scroller, list, .. } = self;
        let fit = Fit::new();
        let arrows = Frame::new();
        // Les éléments s'inscrivent après l'apparition de la liste ; une liste vide ne les attend qu'une image.
        let (filled, waited) = (Memo::new(move |_| !list.items.entries().is_empty()), RwSignal::new(false));
        let wait = Frame::new();
        Effect::new(move |_| {
            waited.set(false);
            if popup.open.get() {
                wait.request(move || waited.set(true));
            }
        });
        Effect::new(move |_| {
            if let Some(surface) = popup.surface.get() {
                set_style(&surface, "height", aligned.get().then_some("100%"));
            }
        });
        Effect::new(move |_| {
            let (open, on) = (popup.open.get(), aligned.get());
            if let Some(positioner) = popup.floating.get().filter(|_| !open && !on) {
                fit.clear(&positioner);
            }
        });
        Effect::new(move |_| {
            let (open, on, placed) = (popup.open.get(), aligned.get(), position.placed.get());
            let parts = (popup.trigger.get(), popup.floating.get(), popup.surface.get(), scroller.get());
            let (Some(trigger), Some(positioner), Some(surface), Some(scroller)) = parts else { return };
            let ready = filled.get() || waited.get();
            if !open || (on && !(placed && ready)) {
                return;
            }
            if !on {
                fit.skip(&surface);
                arrows.request(move || self.update_arrows());
                return;
            }
            let entries = untrack(|| list.items.entries());
            let rank = self.rank_among(&entries);
            let parts = Parts {
                trigger,
                value: self.value.get(),
                text: self.reference_text(rank),
                positioner,
                surface,
                list: scroller,
            };
            if !fit.place(&parts) {
                self.align_wanted.set(false);
                return;
            }
            self.update_arrows();
            if rank.is_none() && list.active.get_untracked().is_none() && !entries.is_empty() {
                list.active.set(Some(0));
            }
        });
        Effect::new(move |_| {
            if let Some(scroller) = scroller.get() {
                hold(listen::<Event>(&scroller.clone(), "scroll", false, move |_| {
                    let (Some(positioner), Some(surface)) = (popup.floating.peek(), popup.surface.peek()) else {
                        return;
                    };
                    if fit.is_placed() {
                        fit.scrolled(&positioner, &surface, &scroller, aligned.get_untracked());
                        self.update_arrows();
                    }
                }));
            }
        });
        Effect::new(move |_| {
            if aligned.get() && popup.open.get() {
                hold(listen::<Event>(&window(), "resize", false, move |ev| {
                    popup.set(false, Change::from(Reason::Other, &ev));
                }));
            }
        });
    }

    /// Texte à superposer à la valeur affichée : celui de l'élément choisi, ou du premier sans choix.
    fn reference_text(self, rank: Option<usize>) -> Option<HtmlElement> {
        let empty = self.chosen.get_untracked().is_empty();
        let rank = rank.or(empty.then_some(0))?;
        self.list.items.elements().get(rank)?.first_element_child()?.dyn_into().ok()
    }

    fn listen_to_surface(self, surface: As) -> As {
        let Self { list, typeahead, .. } = self;
        surface
            .on(ev::keydown, move |ev: KeyboardEvent| {
                list.surface_key(&ev);
                typeahead.key(&ev);
            })
            .on(ev::pointermove, move |_: PointerEvent| list.surface_pointer_move())
            .on(ev::focusout, move |ev: FocusEvent| typeahead.blur(&ev))
    }

    fn list_view(self, views: Views) -> AnyView {
        let Self { aligned, popup, .. } = self;
        let style =
            move || aligned.get().then_some("position:relative;max-height:100%;overflow-x:hidden;overflow-y:auto");
        view! {
            {views.up.run()}
            <div
                {..self.scroller.capture()}
                id=move || self.id.get().map(|id| format!("{id}-list"))
                role="listbox"
                aria-multiselectable=self.multiple.then_some("true")
                class=move || (!popup.touch.get()).then_some(NO_SCROLLBAR)
                style=style
            >
                {(views.children)()}
            </div>
            {views.down.run()}
        }
        .into_any()
    }
}

// ------------------------------------------------------------------ éléments

pub(crate) struct Item {
    pub render: As,
    pub chosen: Signal<bool>,
    pub slot: ElementSlot,
}

impl Item {
    pub fn view(self, children: Children) -> impl IntoView {
        let Self { render, slot, .. } = self;
        forward_attrs(slot, move |attrs| attrs.into_iter().fold(render, As::with).view(Some(children)))
    }
}

pub(crate) fn item(select: Select, render: As, value: String, disabled: Signal<bool>) -> Item {
    let Select { popup, list, typeahead, release, .. } = select;
    let slot = ElementSlot::new();
    let member = list.items.join(slot, value.clone());
    let highlighted = Memo::new(move |_| {
        let active = list.active.get();
        active.is_some() && member.index() == active
    });
    let value = StoredValue::new(value);
    let chosen = Memo::new(move |_| value.with_value(|value| select.is_chosen(value)));
    let pointer = StoredValue::new("mouse".to_string());
    // Un clic de souris ne compte que s'il a commencé sur l'élément.
    let pressed = StoredValue::new(false);
    let commit = move |ev: &Event| {
        let value = value.get_value();
        if select.multiple {
            let mut all = select.chosen.get_untracked();
            match all.iter().position(|other| *other == value) {
                Some(at) => drop(all.remove(at)),
                None => all.push(value),
            }
            select.chosen.set(all);
        } else {
            select.chosen.set(single(value));
            popup.set(false, Change::from(Reason::Item, ev));
        }
    };
    let rest = move || release.update_value(|release| release.drag = 0.0);
    let tabindex = move || Some(if highlighted.get() && popup.open.get() { "0" } else { "-1" }.to_string());
    let render = render
        .attrs([
            ("role", fixed("option")),
            ("aria-selected", truth(move || chosen.get())),
            ("tabindex", Signal::derive(tabindex)),
            ("data-highlighted", mark(move || highlighted.get())),
            ("data-selected", mark(move || chosen.get())),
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
                list.item_move(&el);
            }
        })
        .on(ev::pointerleave, move |ev: PointerEvent| list.item_leave(&ev))
        .on(ev::pointerenter, move |ev: PointerEvent| pointer.set_value(ev.pointer_type()))
        .on(ev::pointerdown, move |ev: PointerEvent| {
            if disabled.get_untracked() {
                ev.prevent_default();
                return;
            }
            pointer.set_value(ev.pointer_type());
            pressed.set_value(true);
            rest();
        })
        .on(ev::pointermove, move |ev: PointerEvent| {
            const DRAG: f64 = 8.0;
            if ev.pointer_type() == "mouse" && ev.buttons() == 1 {
                release.update_value(|release| {
                    release.drag += f64::from(ev.movement_y());
                    release.dragged |= release.drag.abs() >= DRAG;
                });
            }
        })
        .on(ev::mouseup, move |ev: MouseEvent| {
            rest();
            let allowed = release.with_value(|r| if chosen.get_untracked() { r.settled } else { r.dragged });
            let touch = pointer.with_value(|kind| kind == "touch");
            if disabled.get_untracked() || touch || pressed.get_value() || !allowed {
                return;
            }
            if let Some(el) = current_of(&ev) {
                pressed.set_value(true);
                el.click();
                pressed.set_value(false);
            }
        })
        .on(ev::keydown, move |ev: KeyboardEvent| {
            if disabled.get_untracked() {
                return;
            }
            list.active.set(untrack(|| member.index()));
            let (space, typing) = (ev.key() == " ", typeahead.typing.get_value());
            if space && typing {
                ev.prevent_default();
            }
            if !is_own(&ev) || !(space || ev.key() == "Enter") || (space && ev.default_prevented()) {
                return;
            }
            ev.prevent_default();
            commit(&ev);
        })
        .on(ev::click, move |ev: MouseEvent| {
            if disabled.get_untracked() {
                ev.prevent_default();
                return;
            }
            let by_mouse = pointer.with_value(|kind| kind != "touch");
            let explicit =
                is_virtual_click(&ev) && (!prop(&ev, "pointerType").is_undefined() || highlighted.get_untracked());
            let started_here = pressed.try_update_value(std::mem::take).unwrap_or(false);
            if !by_mouse || explicit || started_here {
                commit(&ev);
            }
            if let Some(el) = current_of(&ev) {
                focus(&el, true);
            }
        })
        .with(slot.capture());
    Item { render, chosen: chosen.into(), slot }
}

// ------------------------------------------------------------------ flèches de défilement

/// Flèche affichée quand la liste dépasse de ce côté ; la survoler fait défiler.
pub(crate) fn scroll_arrow(
    select: Select,
    up: bool,
    slot: &'static str,
    class: Signal<String>,
    icon: impl Fn() -> AnyView + Send + Sync + 'static,
) -> impl IntoView {
    let able = if up { select.can_scroll_up } else { select.can_scroll_down };
    let shown = Memo::new(move |_| able.get() && !select.popup.touch.get());
    let side = move || if select.aligned.get() { Some("none") } else { select.side.get() };
    let (timer, element) = (Timer::new(), ElementSlot::new());
    let on_move = move |ev: MouseEvent| {
        if (ev.movement_x() == 0 && ev.movement_y() == 0) || timer.is_started() {
            return;
        }
        select.list.go(None);
        timer.start(SCROLL_STEP, move || select.scroll_towards(up, timer, element));
    };
    move || {
        shown.get().then(|| {
            view! {
                <div
                    {..element.capture()}
                    aria-hidden="true"
                    data-direction=if up { "up" } else { "down" }
                    data-visible=flag(true)
                    data-side=side
                    data-slot=slot
                    class=move || class.get()
                    style="position:absolute"
                    on:mousemove=on_move
                    on:mouseleave=move |_| timer.clear()
                >
                    {icon()}
                </div>
            }
        })
    }
}

impl Select {
    fn scroll_towards(self, up: bool, timer: Timer, arrow: ElementSlot) {
        const EDGE: f64 = 1.0;
        let Some(scroller) = self.scroller.peek() else { return };
        self.list.active.set(None);
        self.update_arrows();
        let limit = max_scroll(&scroller);
        let at = snapped_scroll(scroll_of(&scroller), limit);
        if at != scroll_of(&scroller) {
            set_scroll(&scroller, at);
        }
        if at == if up { 0.0 } else { limit } {
            timer.clear();
            return;
        }
        let height = f64::from(arrow.get().map_or(0, |el| el.offset_height()));
        let view = f64::from(scroller.client_height());
        let spans: Vec<(f64, f64)> = self
            .list
            .items
            .elements()
            .iter()
            .map(|el| (f64::from(el.offset_top()), f64::from(el.offset_top() + el.offset_height())))
            .collect();
        let target = if up {
            let first = spans.iter().position(|(top, _)| *top >= at + height - EDGE).unwrap_or(0);
            first.checked_sub(1).map_or(0.0, |i| snapped_scroll(spans[i].0 - height, limit))
        } else {
            let hidden = spans.iter().position(|(_, bottom)| *bottom > at + view - height + EDGE);
            let next = hidden.map(|i| i.max(1));
            next.and_then(|i| spans.get(i)).map_or(limit, |(_, bottom)| snapped_scroll(bottom - view + height, limit))
        };
        if !spans.is_empty() {
            set_scroll(&scroller, target);
        }
        timer.start(SCROLL_STEP, move || self.scroll_towards(up, timer, arrow));
    }
}

/// Rend le focus au déclencheur, par exemple depuis le champ masqué du formulaire.
pub(crate) fn focus_trigger(select: Select) {
    if let Some(trigger) = select.popup.trigger.peek().filter(|el| html().contains(Some(el))) {
        focus(&trigger, false);
    }
}
