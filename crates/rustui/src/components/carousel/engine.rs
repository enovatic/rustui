//! Moteur du carrousel : il suit une cible avec inertie et déplace les diapositives.
//!
//! Tout l'état tient dans des `Cell` : un évènement peut rappeler le carrousel pendant que le moteur travaille.

use super::api::{CarouselApi, CarouselEvent};
use super::drag::Drag;
use super::measure::{Axis, Boxes, Layout, Limit, Rect, sign};
use super::options::CarouselOptions;
use crate::overlay::dom::{Listener, RoundUp, css, listen_with, num, px, set_style, style_of};
use leptos::prelude::{document, window};
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::web_sys::{
    Element, FocusEvent, HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    KeyboardEvent, MutationObserver, MutationObserverInit, MutationRecord, ResizeObserver, ResizeObserverEntry,
};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

pub(super) const BASE_FRICTION: f64 = 0.68;
/// L'animation avance par pas fixes, quelle que soit la fréquence de l'écran.
const TIME_STEP: f64 = 1000.0 / 60.0;

/// Mouvement d'une position vers sa cible.
#[derive(Default)]
struct Body {
    velocity: Cell<f64>,
    direction: Cell<f64>,
    duration: Cell<f64>,
    friction: Cell<f64>,
    raw: Cell<f64>,
    raw_before: Cell<f64>,
}

#[derive(Default)]
struct Clock {
    /// Image demandée au navigateur, ou 0 à l'arrêt.
    request: Cell<i32>,
    last: Cell<f64>,
    late: Cell<f64>,
    frame: OnceCell<Closure<dyn FnMut(f64)>>,
}

/// Déplacement d'un élément, écrit seulement quand il change.
struct Shift {
    el: HtmlElement,
    last: Cell<f64>,
}

impl Shift {
    fn new(el: HtmlElement) -> Self {
        Self { el, last: Cell::new(f64::NAN) }
    }

    fn to(&self, axis: Axis, n: f64) {
        let n = (axis.direction(n) * 100.0).round_ties_up() / 100.0;
        if n != self.last.replace(n) {
            let n = num(n);
            let shift = if axis.vertical {
                format!("translate3d(0px,{n}px,0px)")
            } else {
                format!("translate3d({n}px,0px,0px)")
            };
            set_style(&self.el, "transform", Some(&shift));
        }
    }

    fn clear(&self) {
        set_style(&self.el, "transform", None);
        if self.el.get_attribute("style").is_some_and(|style| style.is_empty()) {
            let _ = self.el.remove_attribute("style");
        }
    }
}

pub(super) struct Engine {
    pub api: CarouselApi,
    pub options: CarouselOptions,
    pub layout: Layout,
    pub root: HtmlElement,
    pub container: HtmlElement,
    pub slides: Vec<HtmlElement>,
    pub index: Cell<usize>,
    pub index_before: Cell<usize>,
    location: Cell<f64>,
    location_before: Cell<f64>,
    /// Position affichée, entre les deux précédentes.
    pub shown: Cell<f64>,
    pub target: Cell<f64>,
    body: Body,
    clock: Clock,
    shift: Shift,
    loop_shifts: Vec<Shift>,
    pub drag: Drag,
    pub in_view: RefCell<BTreeMap<usize, bool>>,
    last_tab: Cell<f64>,
    pub listeners: RefCell<Vec<Listener>>,
    observers: RefCell<Vec<Box<dyn FnOnce()>>>,
    destroyed: Cell<bool>,
}

fn rect_of(el: &HtmlElement) -> Rect {
    Rect {
        top: el.offset_top().into(),
        left: el.offset_left().into(),
        width: el.offset_width().into(),
        height: el.offset_height().into(),
    }
}

impl Engine {
    pub fn new(
        api: CarouselApi,
        options: CarouselOptions,
        axis: Axis,
        root: HtmlElement,
        container: HtmlElement,
        slides: Vec<HtmlElement>,
    ) -> Rc<Self> {
        let end_margin = slides.last().map(|last| px(&css(&style_of(last), &format!("margin-{}", axis.end_edge()))));
        let boxes = Boxes {
            container: rect_of(&container),
            slides: slides.iter().map(rect_of).collect(),
            end_margin: end_margin.unwrap_or_default(),
        };
        let layout = Layout::new(&options, axis, &boxes);
        let index = layout.wrap(options.start_index as isize);
        let start = layout.snaps.get(index).copied().unwrap_or(0.0);
        let body = Body::default();
        body.duration.set(options.duration);
        body.friction.set(BASE_FRICTION);
        body.raw.set(start);
        Rc::new(Self {
            api,
            shift: Shift::new(container.clone()),
            loop_shifts: layout.loop_points.iter().map(|point| Shift::new(slides[point.slide].clone())).collect(),
            options,
            layout,
            root,
            container,
            slides,
            index: Cell::new(index),
            index_before: Cell::new(index),
            location: Cell::new(start),
            location_before: Cell::new(start),
            shown: Cell::new(start),
            target: Cell::new(start),
            body,
            clock: Clock::default(),
            drag: Drag::default(),
            in_view: RefCell::default(),
            last_tab: Cell::new(0.0),
            listeners: RefCell::default(),
            observers: RefCell::default(),
            destroyed: Cell::new(false),
        })
    }

    pub fn start(self: &Rc<Self>) {
        self.shift.to(self.layout.axis, self.location.get());
        self.reset_clock_when_hidden();
        self.watch_view();
        self.watch_focus();
        self.watch_sizes();
        self.watch_slides();
        if self.layout.looped {
            self.place_loop();
        }
        if self.container.offset_parent().is_some() && !self.slides.is_empty() {
            Drag::start(self);
        }
    }

    pub fn destroy(&self) {
        self.destroyed.set(true);
        self.drag.stop();
        self.listeners.take();
        self.shift.clear();
        self.loop_shifts.iter().for_each(Shift::clear);
        let observers = self.observers.take();
        observers.into_iter().for_each(|disconnect| disconnect());
        self.pause();
    }

    fn listen<E: JsCast + 'static>(
        self: &Rc<Self>,
        target: &leptos::web_sys::EventTarget,
        name: &'static str,
        capture: bool,
        handler: impl Fn(&Rc<Self>, E) + 'static,
    ) {
        let listener = listen_with(target, name, true, capture, self.later(handler));
        self.listeners.borrow_mut().push(listener);
    }

    /// Réaction qui ne retient pas le moteur en vie.
    pub fn later<E>(self: &Rc<Self>, handler: impl Fn(&Rc<Self>, E) + 'static) -> impl Fn(E) + 'static {
        let engine = Rc::downgrade(self);
        move |event| {
            if let Some(engine) = engine.upgrade() {
                handler(&engine, event);
            }
        }
    }

    // -------------------------------------------------------------- mouvement

    pub fn distance_to_target(&self) -> f64 {
        (self.target.get() - self.location.get()).abs()
    }

    /// Arrête la cible là où se trouve le carrousel.
    pub fn hold(&self) {
        self.move_like(0.0, 0.0);
        self.target.set(self.location.get());
    }

    pub fn move_like(&self, duration: f64, friction: f64) {
        self.body.duration.set(duration);
        self.body.friction.set(friction);
    }

    pub fn scroll_to(self: &Rc<Self>, index: usize, jump: bool, direction: f64) {
        self.move_like(if jump { 0.0 } else { self.options.duration }, BASE_FRICTION);
        self.go_to(self.layout.wrap(index as isize), direction);
    }

    fn go_to(self: &Rc<Self>, index: usize, direction: f64) {
        self.travel(index, self.layout.by_index(self.target.get(), index, direction));
    }

    pub fn travel(self: &Rc<Self>, index: usize, distance: f64) {
        self.target.set(self.target.get() + distance);
        if distance != 0.0 {
            if self.body.duration.get() != 0.0 {
                self.animate();
            } else {
                self.update();
                self.render(1.0);
                self.update();
            }
        }
        if index != self.index.get() {
            self.index_before.set(self.index.replace(index));
            self.api.emit(CarouselEvent::Select);
        }
    }

    fn seek(&self) {
        let body = &self.body;
        let displacement = self.target.get() - self.location.get();
        let distance = if body.duration.get() == 0.0 {
            body.velocity.set(0.0);
            self.location_before.set(self.target.get());
            self.location.set(self.target.get());
            displacement
        } else {
            self.location_before.set(self.location.get());
            let velocity = (body.velocity.get() + displacement / body.duration.get()) * body.friction.get();
            body.velocity.set(velocity);
            body.raw.set(body.raw.get() + velocity);
            self.location.set(self.location.get() + velocity);
            body.raw.get() - body.raw_before.get()
        };
        body.direction.set(sign(distance));
        body.raw_before.set(body.raw.get());
    }

    fn beyond_bounds(&self) -> bool {
        self.layout.limit.reached_any(self.target.get()) && self.layout.limit.reached_any(self.shown.get())
    }

    /// Retient le carrousel tiré au-delà d'un bout, puis l'y ramène.
    fn pull_back(&self) {
        if !self.beyond_bounds() {
            return;
        }
        let Layout { limit, view, .. } = self.layout;
        let shown = self.shown.get();
        let edge = if limit.reached_min(shown) { limit.min } else { limit.max };
        let to_target = self.target.get() - shown;
        let friction = Limit::new(0.1, 0.99).constrain((edge - shown).abs() / (view * 0.5));
        self.target.set(self.target.get() - to_target * friction);
        if !self.drag.is_down() && to_target.abs() < view * 0.1 {
            self.target.set(limit.constrain(self.target.get()));
            self.move_like(25.0, BASE_FRICTION);
        }
    }

    fn update(&self) {
        if !self.layout.looped {
            self.pull_back();
        }
        self.seek();
    }

    fn render(&self, alpha: f64) {
        let looped = self.layout.looped;
        let reached = (self.target.get() - self.shown.get()).abs() < 0.001;
        let settled = reached && (looped || !self.beyond_bounds());
        let idle = settled && !self.drag.is_down();
        if idle {
            self.pause();
        }
        self.shown.set(self.location.get() * alpha + self.location_before.get() * (1.0 - alpha));
        if looped {
            self.turn();
            self.place_loop();
        }
        self.shift.to(self.layout.axis, self.shown.get());
        if idle {
            self.api.emit(CarouselEvent::Settle);
        }
        if !settled {
            self.api.emit(CarouselEvent::Scroll);
        }
    }

    /// Passe d'un tour à l'autre : les positions sautent d'une longueur entière, sans que rien ne bouge à l'écran.
    fn turn(&self) {
        const JOINT: f64 = 0.1;
        let direction = self.body.direction.get();
        let Limit { min, max } = self.layout.limit;
        let shown = self.shown.get();
        if (direction == 1.0 && shown > max + JOINT) || (direction == -1.0 && shown < min + JOINT) {
            let turn = -direction * self.layout.content;
            for place in [&self.location, &self.shown, &self.location_before, &self.target] {
                place.set(place.get() + turn);
            }
        }
    }

    fn place_loop(&self) {
        for (point, shift) in self.layout.loop_points.iter().zip(&self.loop_shifts) {
            shift.to(self.layout.axis, if self.shown.get() > point.at { point.before } else { point.after });
        }
    }

    // -------------------------------------------------------------- images

    pub fn animate(self: &Rc<Self>) {
        if self.clock.request.get() == 0 {
            self.request();
        }
    }

    fn request(self: &Rc<Self>) {
        let frame = self.clock.frame.get_or_init(|| {
            let tick = self.later(|engine: &Rc<Self>, now: f64| engine.tick(now));
            Closure::new(tick)
        });
        let request = window().request_animation_frame(frame.as_ref().unchecked_ref());
        self.clock.request.set(request.unwrap_or(0));
    }

    fn tick(self: &Rc<Self>, now: f64) {
        let Clock { request, last, late, .. } = &self.clock;
        let own = request.get();
        if own == 0 {
            return;
        }
        if last.get() == 0.0 {
            last.set(now);
            self.update();
            self.update();
        }
        late.set(late.get() + now - last.replace(now));
        while late.get() >= TIME_STEP {
            self.update();
            late.set(late.get() - TIME_STEP);
        }
        self.render(late.get() / TIME_STEP);
        // Un évènement a pu arrêter l'animation, ou l'arrêter puis la relancer.
        if request.get() == own {
            self.request();
        }
    }

    fn pause(&self) {
        let request = self.clock.request.replace(0);
        if request != 0 {
            let _ = window().cancel_animation_frame(request);
        }
        self.clock.last.set(0.0);
        self.clock.late.set(0.0);
    }

    fn reset_clock_when_hidden(self: &Rc<Self>) {
        self.listen(&document(), "visibilitychange", false, |engine, _: leptos::web_sys::Event| {
            if document().hidden() {
                engine.clock.last.set(0.0);
                engine.clock.late.set(0.0);
            }
        });
    }

    // -------------------------------------------------------------- observation de la page

    fn on_destroy(&self, disconnect: impl FnOnce() + 'static) {
        self.observers.borrow_mut().push(Box::new(disconnect));
    }

    fn place_of(&self, el: &Element) -> Option<usize> {
        self.slides.iter().position(|slide| **slide == *el)
    }

    fn watch_view(self: &Rc<Self>) {
        let seen = self.later(|engine: &Rc<Self>, entries: js_sys::Array| {
            if engine.destroyed.get() {
                return;
            }
            for entry in entries.iter().map(|entry| entry.unchecked_into::<IntersectionObserverEntry>()) {
                if let Some(slide) = engine.place_of(&entry.target()) {
                    engine.in_view.borrow_mut().insert(slide, entry.is_intersecting());
                }
            }
            engine.api.emit(CarouselEvent::SlidesInView);
        });
        let seen = Closure::<dyn Fn(js_sys::Array)>::new(seen);
        let options = IntersectionObserverInit::new();
        options.set_root(self.container.parent_element().as_ref());
        options.set_threshold(&self.options.in_view_threshold.into());
        let observer = IntersectionObserver::new_with_options(seen.as_ref().unchecked_ref(), &options);
        let Ok(observer) = observer else { return };
        self.slides.iter().for_each(|slide| observer.observe(slide));
        self.on_destroy(move || {
            observer.disconnect();
            drop(seen);
        });
    }

    fn watch_sizes(self: &Rc<Self>) {
        if self.options.watch_resize.is_off() {
            return;
        }
        let axis = self.layout.axis;
        let size = move |el: &HtmlElement| axis.size(rect_of(el));
        let before: Vec<f64> = self.slides.iter().chain([&self.container]).map(size).collect();
        let resized = self.later(move |engine: &Rc<Self>, entries: js_sys::Array| {
            if engine.destroyed.get() {
                return;
            }
            let entries: Vec<ResizeObserverEntry> = entries.iter().map(|entry| entry.unchecked_into()).collect();
            if !engine.options.watch_resize.allows(engine.api, &entries) || engine.destroyed.get() {
                return;
            }
            let changed = entries.iter().any(|entry| {
                let el = entry.target();
                let (el, at) = match engine.place_of(&el) {
                    _ if *engine.container == el => (&engine.container, engine.slides.len()),
                    Some(slide) => (&engine.slides[slide], slide),
                    None => return false,
                };
                (size(el) - before[at]).abs() >= 0.5
            });
            if changed {
                engine.api.re_init();
                engine.api.emit(CarouselEvent::Resize);
            }
        });
        let resized = Closure::<dyn Fn(js_sys::Array)>::new(resized);
        let Ok(observer) = ResizeObserver::new(resized.as_ref().unchecked_ref()) else { return };
        let engine = Rc::downgrade(self);
        let watching = observer.clone();
        leptos::prelude::request_animation_frame(move || {
            if let Some(engine) = engine.upgrade().filter(|engine| !engine.destroyed.get()) {
                watching.observe(&engine.container);
                engine.slides.iter().for_each(|slide| watching.observe(slide));
            }
        });
        self.on_destroy(move || {
            observer.disconnect();
            drop(resized);
        });
    }

    fn watch_slides(self: &Rc<Self>) {
        if self.options.watch_slides.is_off() {
            return;
        }
        let changed = self.later(|engine: &Rc<Self>, records: js_sys::Array| {
            if engine.destroyed.get() {
                return;
            }
            let records: Vec<MutationRecord> = records.iter().map(|record| record.unchecked_into()).collect();
            if engine.options.watch_slides.allows(engine.api, &records) && !engine.destroyed.get() {
                engine.api.re_init();
                engine.api.emit(CarouselEvent::SlidesChanged);
            }
        });
        let changed = Closure::<dyn Fn(js_sys::Array)>::new(changed);
        let Ok(observer) = MutationObserver::new(changed.as_ref().unchecked_ref()) else { return };
        let options = MutationObserverInit::new();
        options.set_child_list(true);
        let _ = observer.observe_with_options(&self.container, &options);
        self.on_destroy(move || {
            observer.disconnect();
            drop(changed);
        });
    }

    /// Le navigateur fait défiler la zone vers l'élément que Tab atteint : le carrousel le fait à sa place.
    fn watch_focus(self: &Rc<Self>) {
        if self.options.watch_focus.is_off() {
            return;
        }
        self.listen(&document(), "keydown", false, |engine, ev: KeyboardEvent| {
            if ev.code() == "Tab" {
                engine.last_tab.set(js_sys::Date::now());
            }
        });
        for (slide, el) in self.slides.iter().enumerate() {
            self.listen(el, "focus", true, move |engine, ev: FocusEvent| {
                let allowed = engine.options.watch_focus.allows(engine.api, &ev);
                if !allowed || js_sys::Date::now() - engine.last_tab.get() > 10.0 {
                    return;
                }
                engine.api.emit(CarouselEvent::SlideFocusStart);
                engine.root.set_scroll_left(0);
                if let Some(snap) = engine.layout.registry.iter().position(|group| group.contains(&slide)) {
                    engine.body.duration.set(0.0);
                    engine.go_to(snap, 0.0);
                    engine.api.emit(CarouselEvent::SlideFocus);
                }
            });
        }
    }
}
