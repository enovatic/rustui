//! Parcours d'une liste ouverte dans une surface : flèches, survol, frappe des premières lettres.

use super::dom::{
    Frame, Timer, active_element, cancel_focus, contains, current_of, enqueue_focus, focus, is_virtual_click,
    is_virtual_pointer, is_visible, microtask, node_of, target_of,
};
use super::popup::{Change, Popup, Reason};
use crate::behavior::Collection;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{
    Event, FocusEvent, HtmlElement, KeyboardEvent, PointerEvent, ScrollIntoViewOptions, ScrollLogicalPosition,
};

/// Arrête l'évènement et signale qu'il a été traité.
pub(crate) fn stop(ev: &Event) -> bool {
    ev.prevent_default();
    ev.stop_propagation();
    true
}

#[derive(Clone, Copy)]
pub(crate) struct ListOptions {
    /// Élément choisi, sur lequel la liste s'ouvre.
    pub selected: Signal<Option<usize>>,
    /// Après le dernier élément, revient au premier.
    pub looping: bool,
    /// Liste ouverte depuis une autre : les flèches latérales l'ouvrent et la ferment.
    pub nested: bool,
    /// La liste parente se parcourt de gauche à droite (barre de menus).
    pub in_bar: bool,
    pub open_on_arrow: bool,
    /// Le pointeur qui quitte un élément retire la surbrillance.
    pub reset_on_leave: bool,
    /// L'élément courant reste en surbrillance pendant l'animation de fermeture.
    pub keep_on_close: bool,
    /// Le focus reste dans un champ : l'élément courant n'est que mis en surbrillance.
    pub stays_in_field: bool,
    /// Passer le premier ou le dernier élément retire d'abord la surbrillance.
    pub escapes: bool,
    /// Début et Fin déplacent le curseur du champ et non la surbrillance.
    pub field_keys: Signal<bool>,
    /// La liste s'ouvre sans mettre d'élément en surbrillance.
    pub passive: Signal<bool>,
    /// Nombre d'éléments à parcourir, s'il est inférieur à celui des éléments affichés.
    pub limit: Option<Signal<usize>>,
}

impl Default for ListOptions {
    fn default() -> Self {
        Self {
            selected: Signal::stored(None),
            looping: true,
            nested: false,
            in_bar: false,
            open_on_arrow: true,
            reset_on_leave: true,
            keep_on_close: false,
            stays_in_field: false,
            escapes: false,
            field_keys: Signal::stored(false),
            passive: Signal::stored(false),
            limit: None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct List {
    popup: Popup,
    options: ListOptions,
    pub items: Collection,
    /// Seule une fenêtre des éléments est rendue : chacun porte son rang dans `data-index`.
    pub windowed: RwSignal<bool>,
    /// Rang de l'élément en surbrillance.
    pub active: RwSignal<Option<usize>>,
    /// Rang courant, en avance sur `active` pendant le traitement d'un évènement.
    at: StoredValue<Option<usize>>,
    /// Touche qui a ouvert la liste.
    key: StoredValue<Option<String>>,
    /// Surbrillance d'un élément dès l'ouverture : toujours, jamais, ou seulement après une touche.
    assisted: StoredValue<Option<bool>>,
    by_pointer: StoredValue<bool>,
    /// Déplace le focus sans attendre la prochaine image.
    at_once: StoredValue<bool>,
    scroll: StoredValue<bool>,
    frame: Frame,
}

impl List {
    pub fn new(popup: Popup, options: ListOptions) -> Self {
        let list = Self {
            popup,
            options,
            items: Collection::new(),
            windowed: RwSignal::new(false),
            active: RwSignal::new(None),
            at: StoredValue::new(None),
            key: StoredValue::new(None),
            assisted: StoredValue::new(None),
            by_pointer: StoredValue::new(true),
            at_once: StoredValue::new(false),
            scroll: StoredValue::new(false),
            frame: Frame::new(),
        };
        list.follow_selection();
        list.follow_opening();
        Effect::new(move |_| {
            if !popup.open.get() {
                list.key.set_value(None);
                list.assisted.set_value(None);
            }
        });
        list
    }

    pub fn is_open(self) -> bool {
        self.popup.is_open()
    }

    pub fn elements(self) -> Vec<HtmlElement> {
        let mut elements = self.items.elements();
        if let Some(limit) = self.options.limit {
            elements.truncate(limit.get_untracked());
        }
        elements
    }

    fn len(self) -> usize {
        match self.options.limit.filter(|_| self.windowed.get_untracked()) {
            Some(limit) => limit.get_untracked(),
            None => self.elements().len(),
        }
    }

    /// Élément d'un rang, s'il est rendu.
    pub fn element_at(self, at: usize) -> Option<HtmlElement> {
        if self.windowed.get_untracked() {
            let wanted = at.to_string();
            return self
                .items
                .elements()
                .into_iter()
                .find(|el| el.get_attribute("data-index").as_ref() == Some(&wanted));
        }
        self.elements().into_iter().nth(at)
    }

    /// Publie le rang courant.
    fn publish(self) {
        let at = self.at.get_value();
        let kept = self.options.keep_on_close && !self.is_open() && (at.is_none() || self.options.stays_in_field);
        if self.active.get_untracked() != at && !kept {
            self.active.set(at);
        }
    }

    pub fn go(self, to: Option<usize>) {
        self.at.set_value(to);
        self.publish();
    }

    fn follow_selection(self) {
        let was_shown = StoredValue::new(false);
        Effect::new(move |_| {
            let shown = self.popup.floating.get().is_some();
            let selected = self.options.selected.get();
            if self.popup.open.get() && shown {
                self.at.set_value(selected);
                if selected.is_some() && !self.options.passive.get_untracked() {
                    self.scroll.set_value(true);
                    self.publish();
                }
            } else if was_shown.get_value() {
                self.go(None);
            }
            was_shown.set_value(shown);
        });
    }

    fn follow_opening(self) {
        let (was_shown, was_open) = (StoredValue::new(false), StoredValue::new(false));
        let waiting = Frame::new();
        let shown_active = StoredValue::new(None::<usize>);
        Effect::new(move |_| {
            let open = self.popup.open.get();
            let shown = self.popup.floating.get().is_some();
            let active = self.active.get();
            if self.options.stays_in_field {
                self.items.track();
            }
            let fresh = !(was_open.get_value() && was_shown.get_value());
            let remained = was_shown.get_value();
            was_shown.set_value(shown);
            was_open.set_value(open);
            if !open {
                self.at_once.set_value(false);
                return;
            }
            if !shown {
                // Une liste posée dans la page n'a pas de surface, mais suit quand même le clavier.
                if active.is_some() && !self.by_pointer.get_value() {
                    self.focus_current();
                }
                return;
            }
            // Une liste fenêtrée renouvelle ses éléments en défilant : la ligne active n'est pas à ramener.
            let again = self.windowed.get_untracked() && remained && shown_active.get_value() == active;
            shown_active.set_value(active);
            if let Some(active) = active {
                if active < self.len() && !again {
                    self.at.set_value(Some(active));
                    self.focus_current();
                    self.scroll.set_value(false);
                }
                return;
            }
            self.at_once.set_value(false);
            if self.options.selected.get_untracked().is_some() {
                return;
            }
            if remained {
                self.at.set_value(None);
            }
            if fresh
                && !self.options.passive.get_untracked()
                && self.assisted.get_value().unwrap_or_else(|| self.key.with_value(Option::is_some))
            {
                self.start_when_filled(waiting, 0);
            }
        });
    }

    /// Les éléments s'inscrivent juste après l'apparition de la surface.
    fn start_when_filled(self, frame: Frame, tries: u32) {
        let count = self.len();
        if count == 0 {
            match tries {
                0 => microtask(move || self.start_when_filled(frame, 1)),
                1 => frame.request(move || self.start_when_filled(frame, 2)),
                _ => {}
            }
            return;
        }
        let backwards = self.key.with_value(|key| key.as_deref() == Some("ArrowUp")) && !self.options.nested;
        self.key.set_value(None);
        self.go(Some(if backwards { count - 1 } else { 0 }));
    }

    fn focus_current(self) {
        let current = move || self.at.get_value().and_then(|i| self.element_at(i));
        let Some(el) = current() else {
            // Une liste fenêtrée rend la ligne après avoir défilé jusqu'à elle.
            if self.windowed.get_untracked() {
                self.frame.request(move || {
                    if let Some(el) = current() {
                        let options = ScrollIntoViewOptions::new();
                        options.set_block(ScrollLogicalPosition::Nearest);
                        options.set_inline(ScrollLogicalPosition::Nearest);
                        el.scroll_into_view_with_scroll_into_view_options(&options);
                    }
                });
            }
            return;
        };
        let (at_once, scroll) = (self.at_once.get_value(), self.scroll.get_value());
        if self.options.stays_in_field {
            // Rien à déplacer.
        } else if at_once {
            cancel_focus();
            focus(&el, true);
        } else {
            enqueue_focus(Some(el), true, || true);
        }
        let reveal = move || {
            if let Some(el) = current().filter(|_| scroll || !self.by_pointer.get_value()) {
                let options = ScrollIntoViewOptions::new();
                options.set_block(ScrollLogicalPosition::Nearest);
                options.set_inline(ScrollLogicalPosition::Nearest);
                el.scroll_into_view_with_scroll_into_view_options(&options);
            }
        };
        if at_once { reveal() } else { self.frame.request(reveal) }
    }

    fn rank(self, el: &HtmlElement) -> Option<usize> {
        if self.windowed.get_untracked() {
            return el.get_attribute("data-index").and_then(|at| at.parse().ok());
        }
        self.elements().iter().position(|other| other == el)
    }

    fn aim(self, el: &HtmlElement) {
        if !self.is_open() {
            return;
        }
        let rank = self.rank(el);
        if rank.is_some() && (self.at.get_value() != rank || self.active.get_untracked() != rank) {
            self.go(rank);
        }
    }

    // -------------------------------------------------------------- éléments

    pub fn item_focus(self, el: &HtmlElement) {
        self.at_once.set_value(true);
        self.aim(el);
    }

    pub fn item_move(self, el: &HtmlElement) {
        self.at_once.set_value(true);
        self.scroll.set_value(false);
        self.aim(el);
    }

    pub fn item_leave(self, ev: &PointerEvent) {
        if !self.is_open() || !self.by_pointer.get_value() || ev.pointer_type() == "touch" {
            return;
        }
        self.at_once.set_value(true);
        let to = ev.related_target().and_then(|t| t.dyn_into::<HtmlElement>().ok());
        if to.is_some_and(|el| self.rank(&el).is_some()) || !self.options.reset_on_leave {
            return;
        }
        // Une liste qui ne prend jamais le focus n'annule pas celui qu'une autre surface attend.
        if !self.options.stays_in_field {
            cancel_focus();
        }
        self.go(None);
        if !self.options.stays_in_field
            && let Some(surface) = self.popup.surface.peek()
            && contains(Some(&surface), active_element().as_deref().map(AsRef::as_ref))
        {
            focus(&surface, true);
        }
    }

    // -------------------------------------------------------------- surface

    pub fn surface_pointer_move(self) {
        self.by_pointer.set_value(true);
    }

    /// Traite une touche tapée dans la surface ; `true` si l'évènement a été arrêté.
    pub fn surface_key(self, ev: &KeyboardEvent) -> bool {
        if ev.key() == "Tab" && ev.shift_key() && self.is_open() {
            let surface = self.popup.surface.peek();
            if !contains(surface.as_ref(), node_of(ev.target()).as_ref()) {
                return false;
            }
            stop(ev);
            self.popup.set(false, Change::from(Reason::FocusOut, ev));
            if let Some(trigger) = self.popup.trigger.peek() {
                let _ = trigger.focus();
            }
            return true;
        }
        self.key_down(ev)
    }

    pub fn key_down(self, ev: &KeyboardEvent) -> bool {
        self.by_pointer.set_value(false);
        self.at_once.set_value(true);
        let current = current_of(ev);
        if ev.which() == 229 || (!self.is_open() && current == self.popup.surface.peek()) {
            return false;
        }
        let key = ev.key();
        if self.options.nested && key == "ArrowLeft" {
            let stopped = !self.options.in_bar && stop(ev);
            self.popup.set(false, Change::from(Reason::Navigation, ev));
            if let Some(trigger) = self.popup.trigger.peek() {
                let _ = trigger.focus();
            }
            return stopped;
        }
        if self.options.field_keys.get_untracked() && matches!(key.as_str(), "Home" | "End") {
            return false;
        }
        let Some(last) = self.len().checked_sub(1) else {
            return matches!(key.as_str(), "Home" | "End" | "ArrowUp" | "ArrowDown") && stop(ev);
        };
        match key.as_str() {
            "Home" => self.go(Some(0)),
            "End" => self.go(Some(last)),
            "ArrowDown" | "ArrowUp" => {
                let down = key == "ArrowDown";
                let at = self.at.get_value();
                let on_surface =
                    self.is_open() && !self.options.stays_in_field && current.is_some() && active_element() == current;
                let edge = if down { at.is_some_and(|at| at >= last) } else { at.is_none_or(|at| at == 0) };
                let next = if on_surface {
                    if down { 0 } else { last }
                } else if edge && self.options.escapes && at.is_some() {
                    self.go(None);
                    return stop(ev);
                } else if edge {
                    if self.options.looping {
                        self.at_once.set_value(false);
                    }
                    if self.options.looping == down { 0 } else { last }
                } else if down {
                    at.map_or(0, |at| at + 1)
                } else {
                    at.map_or(last, |at| at - 1)
                };
                self.go(Some(next));
            }
            _ => return false,
        }
        stop(ev)
    }

    // -------------------------------------------------------------- déclencheur

    /// Traite une touche tapée sur le déclencheur ; `true` si l'évènement a été arrêté.
    pub fn trigger_key(self, ev: &KeyboardEvent) -> bool {
        let (open, key) = (self.is_open(), ev.key());
        self.by_pointer.set_value(false);
        if self.options.stays_in_field && open {
            return self.key_down(ev);
        }
        if !open && !self.options.open_on_arrow && key.starts_with("Arrow") {
            return false;
        }
        let vertical = matches!(key.as_str(), "ArrowUp" | "ArrowDown");
        let ListOptions { nested, in_bar, .. } = self.options;
        // Dans une barre, le menu s'ouvre vers le bas ; depuis un menu, sur le côté.
        let enters = key == if in_bar { "ArrowDown" } else { "ArrowRight" };
        if (if nested { enters } else { vertical }) || key == "Enter" || key.trim().is_empty() {
            let along_parent = if in_bar { matches!(key.as_str(), "ArrowLeft" | "ArrowRight") } else { vertical };
            self.key.set_value((!nested || !along_parent).then(|| key.clone()));
        }
        let open_now = || self.popup.set(true, Change::from(Reason::Navigation, ev));
        if nested {
            if enters {
                stop(ev);
                if open { self.go((self.len() > 0).then_some(0)) } else { open_now() }
            }
            return enters;
        }
        if !vertical {
            return false;
        }
        if let Some(selected) = self.options.selected.get_untracked() {
            self.at.set_value(Some(selected));
        }
        stop(ev);
        if !open && self.options.open_on_arrow {
            open_now();
        } else {
            self.key_down(ev);
        }
        true
    }

    pub fn trigger_focus(self) {
        if self.is_open() {
            self.go(None);
        }
    }

    pub fn trigger_pointer(self, ev: &PointerEvent) {
        self.assisted.set_value(is_virtual_pointer(ev).then_some(true));
    }

    pub fn trigger_click(self, ev: &Event) {
        if is_virtual_click(ev) {
            self.assisted.set_value(Some(!self.options.stays_in_field));
        }
    }

    /// La liste s'ouvrira avec un élément en surbrillance.
    pub fn assist(self) {
        self.assisted.set_value(Some(true));
    }

    /// Met un élément en surbrillance, que la liste soit ouverte ou non.
    pub fn highlight(self, el: &HtmlElement) {
        self.active.set(self.rank(el));
    }
}

// ------------------------------------------------------------------ frappe des premières lettres

#[derive(Clone, Copy)]
pub(crate) struct Typeahead {
    list: List,
    /// Passe les éléments masqués.
    only_visible: bool,
    /// Textes de la liste, dans l'ordre.
    labels: Callback<(), Vec<String>>,
    on_match: Callback<usize>,
    typed: StoredValue<String>,
    /// Rang d'où repart la recherche, -1 avant le premier. Absent quand rien n'a encore été trouvé.
    before: StoredValue<Option<isize>>,
    matched: StoredValue<Option<isize>>,
    reset: Timer,
    delay: f64,
    /// Une recherche est en cours : Espace en fait partie au lieu d'activer l'élément.
    pub typing: StoredValue<bool>,
}

impl Typeahead {
    /// Recherche parmi les éléments de la liste ouverte.
    pub fn new(list: List, delay: f64) -> Self {
        let labels =
            move |()| list.items.elements().iter().map(|el| el.text_content().unwrap_or_default()).collect::<Vec<_>>();
        let on_match = move |i| {
            if list.is_open() {
                list.go(Some(i));
            }
        };
        Self { only_visible: true, ..Self::with(list, delay, Callback::new(labels), Callback::new(on_match)) }
    }

    pub fn with(list: List, delay: f64, labels: Callback<(), Vec<String>>, on_match: Callback<usize>) -> Self {
        let this = Self {
            list,
            only_visible: false,
            labels,
            on_match,
            typed: StoredValue::new(String::new()),
            before: StoredValue::new(None),
            matched: StoredValue::new(None),
            reset: Timer::new(),
            delay,
            typing: StoredValue::new(false),
        };
        Effect::new(move |_| {
            let selected = list.options.selected.get_untracked();
            if !list.popup.open.get() && selected.is_some() {
                return;
            }
            this.reset.clear();
            this.matched.set_value(None);
            this.typed.set_value(String::new());
        });
        Effect::new(move |_| {
            let start = list.options.selected.get().or(list.active.get());
            if list.popup.open.get() && this.typed.with_value(String::is_empty) {
                this.before.set_value(Some(start.map_or(-1, |i| i as isize)));
            }
        });
        this
    }

    fn find(self, labels: &[String], text: &str, start: usize) -> Option<usize> {
        let wanted = text.to_lowercase();
        let elements = self.list.items.elements();
        let count = labels.len();
        let shown = |i: usize| !self.only_visible || elements.get(i).is_none_or(|el| is_visible(el));
        (0..count)
            .map(|offset| (start + offset) % count)
            .find(|&i| labels[i].to_lowercase().starts_with(&wanted) && shown(i))
    }

    /// `true` si l'évènement a été arrêté.
    pub fn key(self, ev: &KeyboardEvent) -> bool {
        let key = ev.key();
        let labels = self.labels.run(());
        let typed = self.typed.get_value();
        let mut stopped = false;
        if !typed.is_empty() && key == " " {
            stopped = stop(ev);
            self.typing.set_value(true);
        }
        if !typed.is_empty() && !typed.starts_with(' ') && key != " " && self.find(&labels, &typed, 0).is_none() {
            self.typing.set_value(false);
        }
        if key.chars().count() != 1 || ev.ctrl_key() || ev.meta_key() || ev.alt_key() {
            return stopped;
        }
        if self.list.is_open() && key != " " {
            stopped = stop(ev);
            self.typing.set_value(true);
        }
        let fresh = typed.is_empty();
        if fresh {
            let start = self.list.options.selected.get_untracked().or(self.list.active.get_untracked());
            self.before.set_value(Some(start.map_or(-1, |i| i as isize)));
        }
        // Répéter la même lettre passe au mot suivant, sauf si un mot commence par deux lettres identiques.
        let no_double = labels.iter().all(|text| {
            let mut letters = text.chars().flat_map(char::to_lowercase);
            let (first, second) = (letters.next(), letters.next());
            first.is_none() || first != second
        });
        let mut text = typed.clone();
        if no_double && typed == key {
            text.clear();
            self.before.set_value(self.matched.get_value());
        }
        text.push_str(&key);
        self.typed.set_value(text.clone());
        self.reset.start(self.delay, move || {
            self.typed.set_value(String::new());
            self.before.set_value(self.matched.get_value());
            self.typing.set_value(false);
        });
        let from = self.before.get_value().unwrap_or(0) + 1;
        if let Some(i) = self.find(&labels, &text, from.unsigned_abs()) {
            self.on_match.run(i);
            self.matched.set_value(Some(i as isize));
        } else if key != " " {
            self.typed.set_value(String::new());
            self.typing.set_value(false);
        }
        stopped
    }

    pub fn blur(self, ev: &FocusEvent) {
        if self.list.popup.holds(node_of(ev.related_target()).as_ref()) {
            return;
        }
        self.reset.clear();
        self.typed.set_value(String::new());
        // Absent quand la liste quitte la page avec le focus.
        if let Some(matched) = self.matched.try_get_value() {
            self.before.set_value(matched);
        }
        self.typing.set_value(false);
    }
}

/// L'évènement vise-t-il l'élément sur lequel il est écouté, et non un de ses enfants ?
pub(crate) fn is_own(ev: &Event) -> bool {
    current_of(ev).is_some_and(|el| target_of(ev).is_some_and(|target| *el == target))
}
