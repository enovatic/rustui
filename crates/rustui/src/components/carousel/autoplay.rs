//! Défilement automatique. D'après Embla Carousel Autoplay (MIT).

use super::api::{CarouselApi, CarouselEvent, CarouselListener};
use super::options::CarouselBreakpoint;
use super::plugin::CarouselPlugin;
use crate::overlay::dom::{Listener, Timer, listen};
use leptos::prelude::*;
use leptos::web_sys::{Event, EventTarget, HtmlElement};
use send_wrapper::SendWrapper;
use std::sync::Arc;

/// Temps passé sur chaque position d'arrêt, en millisecondes.
#[derive(Clone)]
pub enum CarouselDelay {
    Every(f64),
    /// Un temps par position. À créer avec [`CarouselDelay::each`].
    Each(Arc<dyn Fn(CarouselApi) -> Vec<f64> + Send + Sync>),
}

impl CarouselDelay {
    /// `delays` rend un temps par élément de [`CarouselApi::scroll_snap_list`].
    pub fn each(delays: impl Fn(CarouselApi) -> Vec<f64> + Send + Sync + 'static) -> Self {
        Self::Each(Arc::new(delays))
    }
}

impl From<f64> for CarouselDelay {
    fn from(delay: f64) -> Self {
        Self::Every(delay)
    }
}

/// Réglages de [`CarouselAutoplay`].
#[derive(Clone)]
pub struct CarouselAutoplayOptions {
    pub active: bool,
    pub delay: CarouselDelay,
    /// Change de diapositive sans animation.
    pub jump: bool,
    /// Faux : attend [`CarouselAutoplay::play`].
    pub play_on_init: bool,
    /// S'arrête quand une diapositive reçoit le focus au clavier.
    pub stop_on_focus_in: bool,
    /// S'arrête pour de bon après un geste. Faux : reprend ensuite.
    pub stop_on_interaction: bool,
    pub stop_on_mouse_enter: bool,
    pub stop_on_last_snap: bool,
    /// Élément dont le survol compte, trouvé à partir de la zone visible. Sans lui, la zone elle-même.
    pub root_node: Option<fn(&HtmlElement) -> Option<HtmlElement>>,
    pub breakpoints: Vec<CarouselBreakpoint<CarouselAutoplayOptions>>,
}

impl Default for CarouselAutoplayOptions {
    fn default() -> Self {
        Self {
            active: true,
            delay: CarouselDelay::Every(4000.0),
            jump: false,
            play_on_init: true,
            stop_on_focus_in: true,
            stop_on_interaction: true,
            stop_on_mouse_enter: false,
            stop_on_last_snap: false,
            root_node: None,
            breakpoints: Vec::new(),
        }
    }
}

/// Fait défiler un carrousel tout seul. La valeur se copie : garder la sienne permet de lancer et d'arrêter.
///
/// ```
/// # use leptos::prelude::*;
/// # use rustui::*;
/// # fn demo() -> impl IntoView {
/// let autoplay = CarouselAutoplay::new(CarouselAutoplayOptions { delay: 2000.0.into(), ..Default::default() });
/// view! {
///     <Carousel plugins=autoplay>
///         <CarouselContent>
///             <CarouselItem>"Un"</CarouselItem>
///             <CarouselItem>"Deux"</CarouselItem>
///         </CarouselContent>
///     </Carousel>
///     <button on:click=move |_| autoplay.stop()>"Arrêter"</button>
/// }
/// # }
/// ```
#[derive(Clone, Copy)]
pub struct CarouselAutoplay {
    state: StoredValue<State>,
    playing: RwSignal<bool>,
    timer: Timer,
}

struct State {
    given: CarouselAutoplayOptions,
    api: Option<CarouselApi>,
    delays: Vec<f64>,
    started_at: Option<f64>,
    jump: bool,
    stops_at_end: bool,
    hovered: bool,
    /// Reprendre quand l'onglet redevient visible.
    resumes: bool,
    subscribed: Vec<CarouselListener>,
    listeners: SendWrapper<Vec<Listener>>,
}

impl Default for CarouselAutoplay {
    fn default() -> Self {
        Self::new(CarouselAutoplayOptions::default())
    }
}

impl CarouselAutoplay {
    pub fn new(options: CarouselAutoplayOptions) -> Self {
        Self {
            state: StoredValue::new(State {
                given: options,
                api: None,
                delays: Vec::new(),
                started_at: None,
                jump: false,
                stops_at_end: false,
                hovered: false,
                resumes: false,
                subscribed: Vec::new(),
                listeners: SendWrapper::new(Vec::new()),
            }),
            playing: RwSignal::new(false),
            timer: Timer::new(),
        }
    }

    /// Lance le défilement, ou repart pour un délai entier.
    pub fn play(self) {
        let Some(api) = self.api() else { return };
        if document().hidden() {
            self.state.try_update_value(|state| state.resumes = true);
            return;
        }
        if !self.is_on() {
            api.emit(CarouselEvent::AutoplayPlay);
        }
        self.timer.start(self.delay().unwrap_or(0.0), move || self.next());
        self.state.try_update_value(|state| state.started_at = Some(js_sys::Date::now()));
        api.emit(CarouselEvent::AutoplayTimerSet);
        self.playing.try_set(true);
    }

    /// Comme [`CarouselAutoplay::play`], en choisissant si les changements se font sans animation.
    pub fn play_with(self, jump: bool) {
        self.state.try_update_value(|state| state.jump = jump);
        self.play();
    }

    pub fn stop(self) {
        if self.is_on() {
            self.halt();
        }
    }

    /// Repart pour un délai entier, si le défilement est lancé.
    pub fn reset(self) {
        if self.is_on() {
            self.play();
        }
    }

    pub fn is_playing(self) -> bool {
        self.playing.try_get().unwrap_or(false)
    }

    /// Millisecondes avant le prochain changement, ou rien à l'arrêt. Cette lecture n'est pas réactive.
    pub fn time_until_next(self) -> Option<f64> {
        let started_at = self.with(|state| state.started_at)?;
        Some(self.delay()? - (js_sys::Date::now() - started_at))
    }

    fn with<T>(self, read: impl FnOnce(&State) -> Option<T>) -> Option<T> {
        self.state.try_with_value(read).flatten()
    }

    fn is_on(self) -> bool {
        self.playing.try_get_untracked().unwrap_or(false)
    }

    fn api(self) -> Option<CarouselApi> {
        self.with(|state| state.api)
    }

    fn delay(self) -> Option<f64> {
        let at = untrack(|| self.api().map(CarouselApi::selected_scroll_snap))?;
        self.with(|state| state.delays.get(at).copied())
    }

    fn halt(self) {
        let Some(api) = self.api() else { return };
        if self.is_on() {
            api.emit(CarouselEvent::AutoplayStop);
        }
        self.timer.clear();
        self.state.try_update_value(|state| state.started_at = None);
        api.emit(CarouselEvent::AutoplayTimerStopped);
        self.playing.try_set(false);
    }

    fn next(self) {
        let Some(api) = self.api() else { return };
        let Some((jump, stops_at_end)) = self.with(|state| Some((state.jump, state.stops_at_end))) else { return };
        let (more, at, count) =
            untrack(|| (api.can_scroll_next(), api.selected_scroll_snap(), api.scroll_snap_list().len()));
        let last = count.saturating_sub(1);
        let next = if more { (at + 1) % count.max(1) } else { last };
        match (more, jump) {
            (true, false) => api.scroll_next(),
            (true, true) => api.jump_next(),
            (false, false) => api.scroll_to(0),
            (false, true) => api.jump_to(0),
        }
        api.emit(CarouselEvent::AutoplaySelect);
        if stops_at_end && next == last { self.halt() } else { self.play() }
    }

    /// Réagit à un geste, sauf pendant un survol qui commande déjà le défilement.
    fn unless_hovered(self, act: fn(Self)) -> impl Fn(CarouselApi) + Send + Sync + 'static {
        move |_| {
            if !self.with(|state| Some(state.hovered)).unwrap_or(false) {
                act(self);
            }
        }
    }

    fn hover(self, over: bool) {
        self.state.try_update_value(|state| state.hovered = over);
        if over { self.halt() } else { self.play() }
    }

    fn visibility_changed(self) {
        if document().hidden() {
            let playing = self.is_on();
            self.state.try_update_value(|state| state.resumes = playing);
            self.halt();
        } else if self.with(|state| Some(state.resumes)).unwrap_or(false) {
            self.play();
        }
    }

    fn options(self) -> Option<CarouselAutoplayOptions> {
        self.with(|state| Some(CarouselBreakpoint::resolve(&state.given.breakpoints, &state.given)))
    }
}

impl CarouselPlugin for CarouselAutoplay {
    fn init(&self, api: CarouselApi) {
        let this = *self;
        let Some(options) = this.options() else { return };
        let (snaps, carousel, root, container) =
            untrack(|| (api.scroll_snap_list().len(), api.options(), api.root_node(), api.container_node()));
        let (Some(carousel), Some(root), Some(container)) = (carousel, root, container) else { return };
        if snaps <= 1 {
            return;
        }
        let delays = match &options.delay {
            CarouselDelay::Every(delay) => vec![*delay; snaps],
            CarouselDelay::Each(delays) => untrack(|| delays(api)),
        };
        let resumes = !options.stop_on_interaction;

        let mut subscribed = Vec::new();
        if !carousel.watch_drag.is_off() {
            subscribed.push(api.on(CarouselEvent::PointerDown, this.unless_hovered(Self::halt)));
            if resumes {
                subscribed.push(api.on(CarouselEvent::PointerUp, this.unless_hovered(Self::play)));
            }
        }
        if options.stop_on_focus_in {
            subscribed.push(api.on(CarouselEvent::SlideFocusStart, move |_| this.halt()));
        }

        let react = |target: &EventTarget, name, act: fn(Self)| listen(target, name, false, move |_: Event| act(this));
        let hovered = options.root_node.and_then(|find| find(&root)).unwrap_or(root);
        let mut listeners = vec![react(&document(), "visibilitychange", Self::visibility_changed)];
        if options.stop_on_mouse_enter {
            listeners.push(react(&hovered, "mouseenter", |this| this.hover(true)));
            if resumes {
                listeners.push(react(&hovered, "mouseleave", |this| this.hover(false)));
            }
        }
        if options.stop_on_focus_in && resumes {
            listeners.push(react(&container, "focusout", Self::play));
        }

        this.state.try_update_value(|state| {
            state.api = Some(api);
            state.delays = delays;
            state.jump = options.jump;
            state.stops_at_end = options.stop_on_last_snap;
            state.subscribed = subscribed;
            *state.listeners = listeners;
        });
        if options.play_on_init {
            this.play();
        }
    }

    fn destroy(&self, _: CarouselApi) {
        self.halt();
        let held = self.state.try_update_value(|state| {
            state.api = None;
            (std::mem::take(&mut state.subscribed), std::mem::take(&mut *state.listeners))
        });
        if let Some((subscribed, _)) = held {
            subscribed.into_iter().for_each(CarouselListener::remove);
        }
    }

    fn is_active(&self) -> bool {
        self.options().is_some_and(|options| options.active)
    }

    fn media_queries(&self) -> Vec<String> {
        self.with(|state| Some(state.given.breakpoints.iter().map(|b| b.query.clone()).collect())).unwrap_or_default()
    }
}
