//! Glisser à la souris et au doigt.

use super::api::CarouselEvent;
use super::engine::{BASE_FRICTION, Engine};
use super::measure::{Limit, excess, sign};
use crate::overlay::dom::{Listener, listen_with, target_of};
use leptos::prelude::document;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, EventTarget, MouseEvent, TouchEvent};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Au-delà de cette durée, en millisecondes, un mouvement ne compte plus dans l'élan.
const LOG_INTERVAL: f64 = 170.0;

/// Point d'un geste, dans le sens du défilement.
#[derive(Clone, Copy)]
struct Sample {
    at: f64,
    time: f64,
}

#[derive(Default)]
pub(super) struct Drag {
    moving: Cell<bool>,
    down: Cell<bool>,
    mouse: Cell<bool>,
    /// Vrai une fois que le geste au doigt appartient au carrousel, et non au défilement de la page.
    captured: Cell<bool>,
    prevents_click: Cell<bool>,
    /// Départ du geste : dans le sens du défilement, puis en travers.
    origin: Cell<(f64, f64)>,
    first: Cell<Option<Sample>>,
    last: Cell<Option<Sample>>,
    listeners: RefCell<Vec<Listener>>,
}

impl Drag {
    pub fn is_down(&self) -> bool {
        self.down.get()
    }

    pub fn stop(&self) {
        self.listeners.take();
    }

    pub fn start(engine: &Rc<Engine>) {
        if engine.options.watch_drag.is_off() {
            return;
        }
        fn pressed(engine: &Rc<Engine>, ev: Event) {
            if engine.options.watch_drag.allows(engine.api, &ev) {
                press(engine, &ev);
            }
        }
        let root: &EventTarget = &engine.root;
        let on = |name, passive, capture, handler: fn(&Rc<Engine>, Event)| {
            let listener = listen_with(root, name, passive, capture, engine.later(handler));
            engine.listeners.borrow_mut().push(listener);
        };
        on("dragstart", false, false, |_, ev| ev.prevent_default());
        // Sans ces deux écouteurs, Safari ne laisse pas un geste commencé devenir un glisser.
        on("touchmove", false, false, |_, _| {});
        on("touchend", true, false, |_, _| {});
        on("touchstart", true, false, pressed);
        on("mousedown", true, false, pressed);
        on("touchcancel", true, false, |engine, ev| release(engine, &ev));
        on("contextmenu", true, false, |engine, ev| release(engine, &ev));
        on("click", false, true, |engine, ev| {
            if engine.drag.prevents_click.replace(false) {
                ev.stop_propagation();
                ev.prevent_default();
            }
        });
    }
}

/// Position du pointeur : dans le sens du défilement, puis en travers.
fn point(engine: &Engine, ev: &Event) -> Option<(f64, f64)> {
    let (x, y) = match ev.dyn_ref::<MouseEvent>() {
        Some(ev) => (f64::from(ev.client_x()), f64::from(ev.client_y())),
        None => {
            let touch = ev.dyn_ref::<TouchEvent>()?.touches().item(0)?;
            (f64::from(touch.client_x()), f64::from(touch.client_y()))
        }
    };
    Some(if engine.layout.axis.vertical { (y, x) } else { (x, y) })
}

fn press(engine: &Rc<Engine>, ev: &Event) {
    let drag = &engine.drag;
    let mouse = ev.dyn_ref::<MouseEvent>();
    drag.mouse.set(mouse.is_some());
    let stops = engine.options.drag_free && mouse.is_some_and(|ev| ev.buttons() == 0) && drag.moving.get();
    drag.prevents_click.set(stops);
    drag.moving.set(engine.distance_to_target() >= 2.0);
    if mouse.is_some_and(|ev| ev.button() != 0) {
        return;
    }
    if target_of(ev).is_some_and(|el| matches!(el.node_name().as_str(), "INPUT" | "SELECT" | "TEXTAREA")) {
        return;
    }
    let Some(origin) = point(engine, ev) else { return };
    drag.down.set(true);
    let sample = Some(Sample { at: origin.0, time: ev.time_stamp() });
    drag.first.set(sample);
    drag.last.set(sample);
    engine.hold();
    let target: EventTarget = if drag.mouse.get() { document().into() } else { engine.root.clone().into() };
    let on = |name, passive, handler: fn(&Rc<Engine>, &Event)| {
        let handler = engine.later(move |engine, ev: Event| handler(engine, &ev));
        drag.listeners.borrow_mut().push(listen_with(&target, name, passive, false, handler));
    };
    on("touchmove", false, drag_to);
    on("touchend", true, release);
    on("mousemove", false, drag_to);
    on("mouseup", true, release);
    drag.origin.set(origin);
    engine.api.emit(CarouselEvent::PointerDown);
}

fn drag_to(engine: &Rc<Engine>, ev: &Event) {
    let drag = &engine.drag;
    let touch = ev.dyn_ref::<TouchEvent>();
    if touch.is_some_and(|ev| ev.touches().length() >= 2) {
        return release(engine, ev);
    }
    let (Some((along, across)), Some(last)) = (point(engine, ev), drag.last.get()) else { return };
    let (from_along, from_across) = drag.origin.get();
    let moved = (along - from_along).abs();
    if !drag.captured.get() && !drag.mouse.get() {
        if !ev.cancelable() {
            return release(engine, ev);
        }
        drag.captured.set(moved > (across - from_across).abs());
        if !drag.captured.get() {
            return release(engine, ev);
        }
    }
    let sample = Sample { at: along, time: ev.time_stamp() };
    if drag.first.get().is_some_and(|first| sample.time - first.time > LOG_INTERVAL) {
        drag.first.set(Some(sample));
    }
    drag.last.set(Some(sample));
    if moved > engine.options.drag_threshold {
        drag.prevents_click.set(true);
    }
    engine.move_like(0.75, 0.3);
    engine.animate();
    engine.target.set(engine.target.get() + engine.layout.axis.direction(along - last.at));
    ev.prevent_default();
}

/// Élan du pointeur quand il se lève, en pixels par milliseconde. Nul si le geste était lent ou déjà arrêté.
fn flick(drag: &Drag, time: f64) -> f64 {
    let (Some(first), Some(last)) = (drag.first.get(), drag.last.get()) else { return 0.0 };
    let elapsed = time - first.time;
    if elapsed == 0.0 || time - last.time > LOG_INTERVAL {
        return 0.0;
    }
    let force = (last.at - first.at) / elapsed;
    if force.abs() > 0.1 { force } else { 0.0 }
}

fn release(engine: &Rc<Engine>, ev: &Event) {
    let (drag, options, layout) = (&engine.drag, &engine.options, &engine.layout);
    let from = engine.target.get();
    let strays = layout.by_distance(from, 0.0, false).0 != engine.index.get();
    let boost = match (options.drag_free, drag.mouse.get()) {
        (true, true) => 500.0,
        (true, false) => 600.0,
        (false, true) => 300.0,
        (false, false) => 400.0,
    };
    let raw = flick(drag, ev.time_stamp()) * boost;
    let wanted = layout.axis.direction(raw);

    let nearest = layout.by_distance(from, wanted, !options.drag_free).1;
    let changes_slide_from = Limit::new(50.0, 225.0).constrain(layout.view * 0.2);
    let force = if options.drag_free || wanted.abs() < changes_slide_from {
        nearest
    } else if options.skip_snaps && strays {
        nearest * 0.5
    } else {
        let next = layout.wrap(engine.index.get() as isize - sign(wanted) as isize);
        layout.by_index(from, next, 0.0)
    };

    let excess = excess(raw, force);
    let speed = if options.drag_free { 43.0 } else { 25.0 } - 10.0 * excess;
    drag.captured.set(false);
    drag.down.set(false);
    drag.stop();
    engine.move_like(speed, BASE_FRICTION + excess / 50.0);
    let (index, distance) = layout.by_distance(from, force, !options.drag_free);
    engine.travel(index, distance);
    drag.mouse.set(false);
    engine.api.emit(CarouselEvent::PointerUp);
}
