//! Défilement d'une conversation : suivi du dernier message, ancrage des échanges, historique ajouté au-dessus.

use crate::overlay::Slot;
use crate::overlay::dom::{Frame, Timer, px, set_scroll};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, IntersectionObserver, ScrollBehavior, ScrollToOptions};
use send_wrapper::SendWrapper;
use std::collections::{HashMap, HashSet};

/// Écart en dessous duquel deux positions sont la même.
const CLOSE: f64 = 0.5;
/// Durée pendant laquelle un défilement lancé par le composant est signalé, en millisecondes.
const AUTOSCROLL_MS: f64 = 180.0;

/// Où s'ouvre la conversation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageScrollPosition {
    Start,
    #[default]
    End,
    /// Sur le dernier message marqué `scroll_anchor`, ou à la fin si la suite tient à l'écran.
    LastAnchor,
}

/// Où placer le message visé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageScrollAlign {
    #[default]
    Start,
    Center,
    End,
    /// Sans bouger si le message est déjà visible.
    Nearest,
}

/// Réglages d'un défilement vers un message.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MessageScrollOptions {
    pub align: MessageScrollAlign,
    /// Défilement animé.
    pub smooth: bool,
    /// Marge autour du message ; celle de [`MessageScrollerProvider`](super::MessageScrollerProvider) sinon.
    pub margin: Option<f64>,
}

impl MessageScrollOptions {
    pub fn smooth() -> Self {
        Self { smooth: true, ..Self::default() }
    }

    pub fn align(mut self, align: MessageScrollAlign) -> Self {
        self.align = align;
        self
    }

    pub fn margin(mut self, margin: f64) -> Self {
        self.margin = Some(margin);
        self
    }
}

/// Reste-t-il du contenu hors de vue ?
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MessageScrollable {
    pub start: bool,
    pub end: bool,
}

/// Messages à l'écran.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageVisibility {
    /// Dernier message marqué `scroll_anchor` atteint par le lecteur.
    pub current_anchor: Option<String>,
    pub visible: Vec<String>,
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Colle à la fin.
    Following,
    /// Garde un message en haut de l'écran.
    Anchored,
    /// Va vers un message demandé.
    Jumping,
    #[default]
    Free,
}

/// Élément tenu par le moteur.
#[derive(Clone)]
struct Row(SendWrapper<HtmlElement>);

impl PartialEq for Row {
    fn eq(&self, other: &Self) -> bool {
        *self.0 == *other.0
    }
}

impl Row {
    fn new(el: HtmlElement) -> Self {
        Self(SendWrapper::new(el))
    }

    fn top(&self) -> f64 {
        self.0.get_bounding_client_rect().top()
    }

    fn bottom(&self) -> f64 {
        self.0.get_bounding_client_rect().bottom()
    }

    fn id(&self) -> Option<String> {
        self.0.get_attribute("data-message-id").filter(|id| !id.is_empty())
    }

    fn is_anchor(&self) -> bool {
        self.0.get_attribute("data-scroll-anchor").as_deref() == Some("true")
    }
}

struct Memory {
    mode: Mode,
    autoscrolling: bool,
    /// La position d'ouverture a été prise.
    placed: bool,
    preserve: bool,
    first: Option<Row>,
    count: usize,
    last_top: f64,
    /// Message gardé en haut de l'écran.
    anchor: Option<Row>,
    /// Message visible et sa place, pour ne pas bouger quand l'historique s'allonge.
    kept: Option<(Row, f64)>,
    /// Des messages viennent d'arriver au-dessus : celui qui est retenu ne change pas tant que la page n'est pas posée.
    holding: bool,
    messages: HashMap<String, Row>,
    /// Message demandé avant son arrivée.
    awaited: Option<(String, MessageScrollOptions)>,
    handled: Vec<Row>,
    gap: f64,
    spacer_height: f64,
    visible: HashSet<String>,
    watchers: usize,
    observer: Option<SendWrapper<Watch>>,
}

struct Watch {
    observer: IntersectionObserver,
    #[allow(dead_code)]
    changed: leptos::wasm_bindgen::prelude::Closure<dyn Fn(js_sys::Array)>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Réglages donnés par l'appelant.
#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub follow: Signal<bool>,
    pub position: Signal<MessageScrollPosition>,
    pub threshold: Signal<f64>,
    pub peek: Signal<f64>,
    pub margin: Signal<f64>,
}

#[derive(Clone, Copy)]
pub(super) struct Scroller {
    settings: Settings,
    memory: StoredValue<Memory>,
    pub root: Slot,
    pub viewport: Slot,
    pub content: Slot,
    pub spacer: Slot,
    /// La position d'ouverture n'est pas encore prise : la conversation reste cachée.
    pub pending: RwSignal<bool>,
    pub scrollable: RwSignal<MessageScrollable>,
    pub visibility: RwSignal<MessageVisibility>,
    edges_frame: Frame,
    visibility_frame: Frame,
    awaited_frame: Frame,
    holding_frame: Frame,
    autoscroll_timer: Timer,
}

impl Scroller {
    pub fn new(settings: Settings) -> Self {
        let follow = settings.follow.get_untracked();
        Self {
            settings,
            memory: StoredValue::new(Memory {
                mode: if follow { Mode::Following } else { Mode::Free },
                autoscrolling: false,
                placed: false,
                preserve: true,
                first: None,
                count: 0,
                last_top: 0.0,
                anchor: None,
                kept: None,
                holding: false,
                messages: HashMap::new(),
                awaited: None,
                handled: Vec::new(),
                gap: 0.0,
                spacer_height: 0.0,
                visible: HashSet::new(),
                watchers: 0,
                observer: None,
            }),
            root: Slot::new(),
            viewport: Slot::new(),
            content: Slot::new(),
            spacer: Slot::new(),
            pending: RwSignal::new(settings.position.get_untracked() != MessageScrollPosition::Start),
            scrollable: RwSignal::default(),
            visibility: RwSignal::default(),
            edges_frame: Frame::new(),
            visibility_frame: Frame::new(),
            awaited_frame: Frame::new(),
            holding_frame: Frame::new(),
            autoscroll_timer: Timer::new(),
        }
    }

    /// Valeur par défaut une fois la conversation retirée : un message peut partir après elle.
    fn read<T: Default>(self, read: impl FnOnce(&Memory) -> T) -> T {
        self.memory.try_with_value(read).unwrap_or_default()
    }

    fn write<T>(self, write: impl FnOnce(&mut Memory) -> T) -> Option<T> {
        self.memory.try_update_value(write)
    }

    fn follows(self) -> bool {
        self.settings.follow.try_get_untracked().unwrap_or_default()
    }

    fn rows(self) -> Vec<Row> {
        let Some(content) = self.content.peek() else { return Vec::new() };
        let (children, spacer) = (content.children(), self.spacer.peek());
        (0..children.length())
            .filter_map(|at| children.item(at)?.dyn_into::<HtmlElement>().ok())
            .filter(|el| spacer.as_ref() != Some(el))
            .map(Row::new)
            .collect()
    }

    // -------------------------------------------------------------- mesures

    fn padding(self) -> (f64, f64) {
        let Some(content) = self.content.peek() else { return (0.0, 0.0) };
        let style = crate::overlay::dom::style_of(&content);
        let read = |name: &str| px(&crate::overlay::dom::css(&style, name));
        (read("padding-block-start"), read("padding-block-end"))
    }

    /// Hauteur du contenu, sans l'espace ajouté en bas.
    fn content_height(self, viewport: &HtmlElement) -> f64 {
        let (start, end) = self.padding();
        let origin = viewport.get_bounding_client_rect().top() - scroll_top(viewport);
        self.rows().iter().fold(start + end, |height, row| height.max(row.bottom() - origin + end))
    }

    /// Place d'un message dans le contenu.
    fn offset(self, row: &Row, viewport: &HtmlElement) -> f64 {
        row.top() - viewport.get_bounding_client_rect().top() + scroll_top(viewport)
    }

    fn destination(self, row: &Row, align: MessageScrollAlign, margin: f64, viewport: &HtmlElement) -> f64 {
        let height = row.0.get_bounding_client_rect().height();
        let (top, view) = (self.offset(row, viewport), f64::from(viewport.client_height()));
        let (start, end) = self.padding();
        match align {
            MessageScrollAlign::Start => top - start - margin,
            MessageScrollAlign::Center => top - start - ((view - start - end).max(0.0) - height) / 2.0 - margin,
            MessageScrollAlign::End => top - view + height + end + margin,
            MessageScrollAlign::Nearest => {
                let (bottom, from) = (top + height, scroll_top(viewport) + start);
                if top >= from && bottom <= scroll_top(viewport) + view - end {
                    scroll_top(viewport)
                } else if top < from {
                    top - start - margin
                } else {
                    bottom - view + end + margin
                }
            }
        }
    }

    // -------------------------------------------------------------- état

    /// Relève ce qui dépasse, et décide si la lecture suit toujours la fin.
    fn commit(self) {
        let measured = match (self.viewport.peek(), self.content.peek()) {
            (Some(viewport), Some(_)) => {
                let threshold = self.settings.threshold.get_untracked();
                let (top, height) = (scroll_top(&viewport), self.content_height(&viewport));
                let end = height - top - f64::from(viewport.client_height()) > threshold;
                MessageScrollable { start: top > threshold, end }
            }
            _ => MessageScrollable::default(),
        };
        let top = self.viewport.peek().map_or(0.0, |viewport| scroll_top(&viewport));
        let follows = self.follows();
        let Some((following, autoscrolling)) = self.write(|memory| {
            let went_up = top < memory.last_top - CLOSE;
            memory.last_top = top;
            if follows && !measured.end && !matches!(memory.mode, Mode::Jumping | Mode::Anchored) {
                memory.mode = Mode::Following;
            } else if memory.mode == Mode::Following && measured.end && went_up && !memory.autoscrolling {
                memory.mode = Mode::Free;
            }
            (memory.mode == Mode::Following, memory.autoscrolling)
        }) else {
            return;
        };
        let state = MessageScrollable { end: measured.end && !following, ..measured };
        self.mark(state, autoscrolling);
        if self.scrollable.get_untracked() != state {
            self.scrollable.set(state);
        }
    }

    /// Les styles lisent ces attributs dès l'image en cours : ils n'attendent pas la mise à jour de la vue.
    fn mark(self, state: MessageScrollable, autoscrolling: bool) {
        let sides = [(state.start, "start"), (state.end, "end")];
        let sides = sides.iter().filter(|(on, _)| *on).map(|(_, side)| *side).collect::<Vec<_>>().join(" ");
        for el in [self.root.peek(), self.viewport.peek()].into_iter().flatten() {
            let _ = if sides.is_empty() {
                el.remove_attribute("data-scrollable")
            } else {
                el.set_attribute("data-scrollable", &sides)
            };
            let _ = el.toggle_attribute_with_force("data-autoscrolling", autoscrolling);
        }
    }

    fn commit_soon(self) {
        if !self.edges_frame.is_pending() {
            self.edges_frame.request(move || self.commit());
        }
    }

    fn see_soon(self) {
        if self.read(|memory| memory.watchers) > 0 && !self.visibility_frame.is_pending() {
            self.visibility_frame.request(move || self.see());
        }
    }

    fn see(self) {
        let Some(viewport) = self.viewport.peek().filter(|_| self.read(|memory| memory.watchers) > 0) else { return };
        let line = viewport.get_bounding_client_rect().top()
            + self.settings.margin.get_untracked()
            + self.settings.peek.get_untracked();
        let mut state = MessageVisibility::default();
        for row in self.rows() {
            let Some(id) = row.id() else { continue };
            if self.read(|memory| memory.visible.contains(&id)) {
                state.visible.push(id.clone());
            }
            if row.is_anchor() && row.top() <= line + CLOSE {
                state.current_anchor = Some(id);
            }
        }
        if self.visibility.with_untracked(|before| *before != state) {
            self.visibility.set(state);
        }
    }

    // -------------------------------------------------------------- défilement

    fn autoscroll(self, on: bool) {
        self.autoscroll_timer.clear();
        if self.write(|memory| std::mem::replace(&mut memory.autoscrolling, on)) != Some(on) {
            self.commit();
        }
        if on {
            self.autoscroll_timer.start(AUTOSCROLL_MS, move || {
                self.write(|memory| memory.autoscrolling = false);
                self.commit();
            });
        }
    }

    /// Espace ajouté en bas pour qu'un court message puisse monter en haut de l'écran.
    fn pad(self, height: f64) {
        let Some(spacer) = self.spacer.peek() else { return };
        let height = height.ceil().max(0.0);
        let Some((before, gap)) =
            self.write(|memory| (std::mem::replace(&mut memory.spacer_height, height), memory.gap))
        else {
            return;
        };
        if before == height {
            return;
        }
        let style = crate::overlay::dom::set_style;
        spacer.set_hidden(height == 0.0);
        style(&spacer, "height", Some(&format!("{}px", crate::overlay::dom::num(height))));
        let pull = format!("{}px", crate::overlay::dom::num(-gap));
        style(&spacer, "margin-top", (height > 0.0).then_some(pull.as_str()));
    }

    fn scroll_to(self, top: f64, smooth: bool, autoscrolling: bool) {
        let Some(viewport) = self.viewport.peek() else { return };
        let top = top.max(0.0);
        if (scroll_top(&viewport) - top).abs() <= CLOSE {
            set_scroll(&viewport, top);
            self.commit();
            return;
        }
        if autoscrolling {
            self.autoscroll(true);
        }
        let options = ScrollToOptions::new();
        options.set_top(top);
        options.set_behavior(if smooth { ScrollBehavior::Smooth } else { ScrollBehavior::Auto });
        viewport.scroll_to_with_scroll_to_options(&options);
        self.commit_soon();
    }

    pub fn to_start(self, smooth: bool) -> bool {
        if self.viewport.peek().is_none() {
            return false;
        }
        self.pad(0.0);
        self.write(|memory| (memory.anchor, memory.mode) = (None, Mode::Free));
        self.scroll_to(0.0, smooth, false);
        self.see_soon();
        true
    }

    pub fn to_end(self, smooth: bool) -> bool {
        let Some(viewport) = self.viewport.peek() else { return false };
        self.pad(0.0);
        let mode = if self.follows() { Mode::Following } else { Mode::Free };
        self.write(|memory| (memory.anchor, memory.mode) = (None, mode));
        let end = f64::from(viewport.scroll_height() - viewport.client_height()).max(0.0);
        self.scroll_to(end, smooth, true);
        self.see_soon();
        true
    }

    /// Mène à un message. Avec `anchored`, il reste en haut et laisse voir la fin du précédent.
    fn to_row(self, row: &Row, options: MessageScrollOptions, anchored: bool) -> bool {
        let (Some(content), Some(viewport)) = (self.content.peek(), self.viewport.peek()) else { return false };
        if !content.contains(Some(&row.0)) {
            return false;
        }
        let peek = if anchored { self.settings.peek.get_untracked() } else { 0.0 };
        let margin = options.margin.unwrap_or_else(|| self.settings.margin.get_untracked()) + peek;
        let top = self.destination(row, options.align, margin, &viewport);
        self.pad(top + f64::from(viewport.client_height()) - self.content_height(&viewport));
        let place = row.top() - viewport.get_bounding_client_rect().top();
        self.write(|memory| {
            memory.kept = Some((row.clone(), place));
            memory.mode = if anchored { Mode::Anchored } else { Mode::Jumping };
            memory.anchor = anchored.then(|| row.clone());
        });
        self.scroll_to(top, options.smooth, false);
        self.see_soon();
        true
    }

    pub fn to_message(self, id: &str, options: MessageScrollOptions) -> bool {
        let Some(row) = self.read(|memory| memory.messages.get(id).cloned()) else {
            if self.read(|memory| memory.count) > 0 {
                return false;
            }
            self.write(|memory| memory.awaited = Some((id.to_string(), options)));
            self.place();
            return true;
        };
        self.place();
        let reached = self.to_row(&row, options, false);
        self.write(|memory| memory.awaited = (!reached).then(|| (id.to_string(), options)));
        true
    }

    /// Rejoint le message demandé avant son arrivée.
    fn to_awaited(self) -> bool {
        let found = self.read(|memory| {
            let (id, options) = memory.awaited.as_ref()?;
            Some((memory.messages.get(id)?.clone(), *options))
        });
        let Some((row, options)) = found else { return false };
        if !self.to_row(&row, options, false) {
            return false;
        }
        self.write(|memory| memory.awaited = None);
        self.place();
        true
    }

    /// La position d'ouverture n'est plus à prendre.
    fn place(self) {
        self.write(|memory| memory.placed = true);
        self.pending.try_set(false);
    }

    /// Prend la position d'ouverture, s'il y a des messages et que ce n'est pas fait.
    fn open(self) -> bool {
        if self.read(|memory| memory.placed || memory.count == 0) {
            return false;
        }
        let opened = match self.settings.position.try_get_untracked().unwrap_or_default() {
            MessageScrollPosition::Start => self.to_start(false),
            MessageScrollPosition::End => self.to_end(false),
            MessageScrollPosition::LastAnchor => {
                let last = self.rows().into_iter().rfind(Row::is_anchor);
                match last.zip(self.viewport.peek()) {
                    Some((row, viewport)) => {
                        let rest = self.content_height(&viewport) - self.offset(&row, &viewport);
                        if rest <= f64::from(viewport.client_height()) {
                            self.to_end(false)
                        } else {
                            self.to_row(&row, MessageScrollOptions::default(), true)
                        }
                    }
                    None => self.to_end(false),
                }
            }
        };
        if opened {
            self.place();
        }
        opened
    }

    // -------------------------------------------------------------- changements

    /// Premier passage, une fois l'arbre en place.
    pub fn start(self) {
        if !self.open() && self.read(|memory| memory.count) == 0 {
            self.pending.try_set(false);
        }
        self.settle();
    }

    /// L'appelant a changé la position d'ouverture : on rouvre la conversation.
    pub fn reopen(self) {
        self.write(|memory| memory.placed = false);
        self.open();
    }

    /// Rejoint la fin si la lecture la suit, sinon relève l'état.
    pub fn settle(self) {
        if self.follows() && self.read(|memory| memory.mode == Mode::Following && memory.count > 0) {
            self.to_end(false);
        } else {
            self.commit();
        }
    }

    /// Retient le message le plus haut à l'écran.
    fn keep(self) {
        if self.read(|memory| memory.holding) {
            return;
        }
        let kept = self.viewport.peek().and_then(|viewport| {
            let view = viewport.get_bounding_client_rect();
            let mut rows = self.rows().into_iter().filter(|row| row.id().is_some());
            let row = rows.find(|row| row.bottom() > view.top() && row.top() < view.bottom())?;
            let place = row.top() - view.top();
            Some((row, place))
        });
        self.write(|memory| memory.kept = kept);
    }

    /// Remet le message retenu à sa place, quand d'autres sont arrivés au-dessus.
    fn restore(self) {
        let kept = self.read(|memory| memory.kept.clone()).filter(|(row, _)| row.0.is_connected());
        let Some(((row, place), viewport)) = kept.zip(self.viewport.peek()) else { return };
        let now = || row.top() - viewport.get_bounding_client_rect().top();
        let moved = now() - place;
        if moved.abs() <= CLOSE {
            return;
        }
        set_scroll(&viewport, scroll_top(&viewport) + moved);
        self.write(|memory| memory.kept = Some((row.clone(), now())));
        self.commit_soon();
        self.see_soon();
    }

    /// Tient le message retenu le temps que les hauteurs se fixent. Leptos retire et replace les messages déjà là
    /// quand d'autres arrivent avant eux : le navigateur oublie leurs hauteurs et ne corrige plus le défilement.
    fn hold_place(self) {
        self.write(|memory| memory.holding = true);
        self.restore();
        self.holding_frame.request(move || {
            self.restore();
            self.holding_frame.request(move || {
                self.restore();
                self.write(|memory| memory.holding = false);
                self.keep();
            });
        });
    }

    /// Des messages sont arrivés, partis ou ont changé de place.
    pub fn content_changed(self) {
        let rows = self.rows();
        let Some((count, first)) = self.write(|memory| {
            let before = std::mem::replace(&mut memory.count, rows.len());
            (before, std::mem::replace(&mut memory.first, rows.first().cloned()))
        }) else {
            return;
        };
        self.accommodate(&rows, count, first);
        self.keep();
    }

    fn accommodate(self, rows: &[Row], count: usize, first: Option<Row>) {
        if self.to_awaited() {
            return;
        }
        let follows = self.follows();
        if count == 0 {
            if !(self.open() || !rows.is_empty() && follows && self.to_end(false)) {
                self.commit();
                self.see_soon();
            }
            return;
        }
        let prepended = first.and_then(|first| rows.iter().position(|row| *row == first)).is_some_and(|at| at > 0);
        if prepended && self.read(|memory| memory.preserve) {
            self.hold_place();
            return;
        }
        let following = follows && self.read(|memory| memory.mode == Mode::Following);
        let turn = if rows.len() > count {
            let mut anchors = rows[count..].iter().filter(|row| row.is_anchor());
            let turn = anchors.next().cloned();
            if following && anchors.next().is_some() {
                self.to_end(false);
                return;
            }
            turn
        } else if rows.len() == count {
            let is_new = |row: &&Row| row.is_anchor() && self.read(|memory| !memory.handled.contains(row));
            rows.iter().find(is_new).cloned()
        } else {
            None
        };
        if let Some(turn) = turn {
            self.to_row(&turn, MessageScrollOptions::default(), true);
            self.write(|memory| {
                memory.handled.retain(|row| row.0.is_connected());
                memory.handled.push(turn);
            });
        } else if following {
            self.to_end(false);
        } else {
            self.commit();
            self.see_soon();
        }
    }

    pub fn resized(self) {
        if self.read(|memory| memory.holding) {
            self.restore();
        }
        let (mode, spacer, anchor) = self.read(|memory| (memory.mode, memory.spacer_height, memory.anchor.clone()));
        if mode == Mode::Following && self.follows() {
            self.to_end(false);
            return;
        }
        let anchor = anchor.filter(|row| mode == Mode::Anchored && row.0.is_connected());
        if anchor.is_some_and(|row| self.to_row(&row, MessageScrollOptions::default(), true)) {
            // La réponse remplit l'écran : la lecture peut de nouveau suivre la fin.
            if self.follows() && spacer > 0.0 && self.read(|memory| memory.spacer_height) == 0.0 {
                self.to_end(false);
            }
            return;
        }
        self.commit_soon();
        self.see_soon();
    }

    pub fn scrolled(self) {
        if self.read(|memory| memory.holding) {
            self.restore();
        }
        self.commit();
        self.see_soon();
        self.keep();
    }

    /// Le lecteur prend la main.
    pub fn take_over(self) {
        self.write(|memory| {
            memory.holding = false;
            if memory.mode != Mode::Free {
                (memory.anchor, memory.mode) = (None, Mode::Free);
            }
        });
    }

    pub fn preserve(self, on: bool) {
        self.write(|memory| memory.preserve = on);
    }

    /// Écart entre les messages, que l'espace du bas ne doit pas doubler.
    pub fn measure_gap(self) {
        let Some(content) = self.content.peek() else { return };
        let gap = px(&crate::overlay::dom::css(&crate::overlay::dom::style_of(&content), "row-gap"));
        self.write(|memory| memory.gap = if gap.is_finite() { gap } else { 0.0 });
    }

    // -------------------------------------------------------------- messages

    pub fn join(self, id: String, el: HtmlElement) {
        self.write(|memory| {
            if let Some(watch) = &memory.observer {
                watch.observer.observe(&el);
            }
            memory.messages.insert(id.clone(), Row::new(el));
        });
        self.see_soon();
        if self.read(|memory| memory.awaited.as_ref().is_some_and(|(awaited, _)| *awaited == id))
            && !self.awaited_frame.is_pending()
        {
            self.awaited_frame.request(move || {
                if self.to_awaited() {
                    self.keep();
                }
            });
        }
    }

    pub fn leave(self, id: &str, el: &HtmlElement) {
        let left = self.write(|memory| {
            let is_it = memory.messages.get(id).is_some_and(|row| *row.0 == *el);
            if is_it {
                memory.messages.remove(id);
                memory.visible.remove(id);
                if let Some(watch) = &memory.observer {
                    watch.observer.unobserve(el);
                }
            }
            is_it
        });
        if left == Some(true) {
            self.see_soon();
        }
    }

    /// Suit les messages à l'écran tant que quelqu'un les lit.
    pub fn watch(self) {
        let first = self.write(|memory| {
            memory.watchers += 1;
            memory.watchers == 1
        });
        let Some(viewport) = self.viewport.peek().filter(|_| first == Some(true)) else { return };
        let changed =
            leptos::wasm_bindgen::prelude::Closure::<dyn Fn(js_sys::Array)>::new(move |entries: js_sys::Array| {
                self.write(|memory| {
                    for entry in entries.iter() {
                        let entry: leptos::web_sys::IntersectionObserverEntry = entry.unchecked_into();
                        let Some(id) = Element::get_attribute(&entry.target(), "data-message-id") else { continue };
                        if entry.is_intersecting() {
                            memory.visible.insert(id);
                        } else {
                            memory.visible.remove(&id);
                        }
                    }
                });
                self.see_soon();
            });
        let options = leptos::web_sys::IntersectionObserverInit::new();
        options.set_root(Some(&viewport));
        let hidden = self.settings.margin.get_untracked() + self.settings.peek.get_untracked();
        options.set_root_margin(&format!("{}px 0px 0px 0px", crate::overlay::dom::num(-hidden)));
        let steps: js_sys::Array =
            [0.0, 0.01, 0.5, 1.0].into_iter().map(leptos::wasm_bindgen::JsValue::from_f64).collect();
        options.set_threshold(&steps);
        let Ok(observer) = IntersectionObserver::new_with_options(changed.as_ref().unchecked_ref(), &options) else {
            return;
        };
        self.write(|memory| {
            memory.messages.values().for_each(|row| observer.observe(&row.0));
            memory.observer = Some(SendWrapper::new(Watch { observer, changed }));
        });
        self.see_soon();
    }

    pub fn unwatch(self) {
        let watch = self.write(|memory| {
            memory.watchers = memory.watchers.saturating_sub(1);
            if memory.watchers > 0 {
                return None;
            }
            memory.visible.clear();
            memory.observer.take()
        });
        if watch.flatten().is_some() {
            self.visibility_frame.cancel();
            self.visibility.try_set(MessageVisibility::default());
        }
    }
}

fn scroll_top(el: &HtmlElement) -> f64 {
    crate::overlay::dom::scroll_of(el, "scrollTop")
}
