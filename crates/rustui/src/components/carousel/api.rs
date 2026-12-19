//! Commande et évènements du carrousel.

use super::engine::Engine;
use super::measure::Axis;
use super::options::{CarouselBreakpoint, CarouselOptions};
use super::plugin::CarouselPlugin;
use crate::overlay::dom::{Listener, listen, query_all};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, HtmlElement};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarouselEvent {
    /// Le carrousel est prêt.
    Init,
    /// Les mesures ont été refaites.
    ReInit,
    Destroy,
    /// Une autre position d'arrêt est choisie. Le défilement commence à peine.
    Select,
    /// À chaque image du défilement.
    Scroll,
    /// Le défilement est fini.
    Settle,
    Resize,
    SlidesInView,
    SlidesChanged,
    SlideFocusStart,
    SlideFocus,
    PointerDown,
    PointerUp,
    AutoplayPlay,
    AutoplayStop,
    /// Le défilement automatique vient de changer de diapositive.
    AutoplaySelect,
    AutoplayTimerSet,
    AutoplayTimerStopped,
}

type Handler = Arc<dyn Fn(CarouselApi) + Send + Sync>;

struct Subscriber {
    id: u32,
    event: CarouselEvent,
    handler: Handler,
}

/// Un carrousel affiché.
struct Live {
    root: HtmlElement,
    vertical: Cell<bool>,
    options: RefCell<CarouselOptions>,
    plugins: Vec<Arc<dyn CarouselPlugin>>,
    running: RefCell<Vec<Arc<dyn CarouselPlugin>>>,
    engine: RefCell<Rc<Engine>>,
    media: RefCell<Vec<Listener>>,
}

/// Lit et commande un carrousel.
///
/// Dans un [`Carousel`](super::Carousel), [`use_carousel`](super::use_carousel) la donne. Pour y accéder d'ailleurs,
/// créer `let api = CarouselApi::new();` puis passer `<Carousel api=api>`. Tant que le carrousel n'est pas affiché, il
/// se lit comme vide et les actions ne font rien. Les lectures sont réactives.
#[derive(Clone, Copy)]
pub struct CarouselApi {
    live: StoredValue<Option<SendWrapper<Rc<Live>>>>,
    subscribers: StoredValue<(u32, Vec<Subscriber>)>,
    /// Changent de valeur quand ce qu'ils couvrent doit être relu.
    measured: RwSignal<u32>,
    selected: RwSignal<u32>,
    scrolled: RwSignal<u32>,
    viewed: RwSignal<u32>,
}

impl Default for CarouselApi {
    fn default() -> Self {
        Self::new()
    }
}

/// Réaction posée par [`CarouselApi::on`].
#[derive(Clone, Copy)]
pub struct CarouselListener {
    api: CarouselApi,
    id: u32,
}

impl CarouselListener {
    pub fn remove(self) {
        self.api.subscribers.try_update_value(|(_, list)| list.retain(|subscriber| subscriber.id != self.id));
    }
}

impl CarouselApi {
    pub fn new() -> Self {
        Self {
            live: StoredValue::new(None),
            subscribers: StoredValue::new((0, Vec::new())),
            measured: RwSignal::new(0),
            selected: RwSignal::new(0),
            scrolled: RwSignal::new(0),
            viewed: RwSignal::new(0),
        }
    }

    // -------------------------------------------------------------- mise en place

    pub(super) fn attach(
        self,
        root: HtmlElement,
        options: CarouselOptions,
        vertical: bool,
        plugins: Vec<Arc<dyn CarouselPlugin>>,
    ) {
        let engine = self.build(&root, &options, vertical);
        let live = Live {
            root,
            vertical: Cell::new(vertical),
            options: RefCell::new(options),
            plugins,
            running: RefCell::default(),
            engine: RefCell::new(engine),
            media: RefCell::default(),
        };
        self.live.try_set_value(Some(SendWrapper::new(Rc::new(live))));
        self.activate();
        self.refresh();
        set_timeout(move || self.emit(CarouselEvent::Init), Duration::ZERO);
    }

    pub(super) fn detach(self) {
        if let Some(live) = self.live() {
            Self::deactivate(self, &live);
            self.emit(CarouselEvent::Destroy);
            self.live.try_set_value(None);
            self.refresh();
        }
    }

    fn live(self) -> Option<Rc<Live>> {
        self.live.try_with_value(|live| live.as_deref().cloned()).flatten()
    }

    fn engine(self) -> Option<Rc<Engine>> {
        Some(self.live()?.engine.borrow().clone())
    }

    fn build(self, root: &HtmlElement, options: &CarouselOptions, vertical: bool) -> Rc<Engine> {
        let html = |el: Element| el.dyn_into::<HtmlElement>().ok();
        let options = CarouselBreakpoint::resolve(&options.breakpoints, options);
        let chosen = options.container.as_ref().and_then(|selector| root.query_selector(selector).ok().flatten());
        let container = chosen.or_else(|| root.first_element_child()).and_then(html).unwrap_or_else(|| root.clone());
        let slides = match &options.slides {
            Some(selector) => query_all(&container, selector),
            None => {
                let children = container.children();
                (0..children.length()).filter_map(|i| children.item(i)).filter_map(html).collect()
            }
        };
        let axis = Axis::new(vertical, options.direction);
        Engine::new(self, options, axis, root.clone(), container, slides)
    }

    fn activate(self) {
        let Some(live) = self.live() else { return };
        let engine = live.engine.borrow().clone();
        let mut queries: Vec<String> = live.options.borrow().breakpoints.iter().map(|b| b.query.clone()).collect();
        queries.extend(live.plugins.iter().flat_map(|plugin| plugin.media_queries()));
        for media in queries.iter().filter_map(|query| window().match_media(query).ok().flatten()) {
            live.media.borrow_mut().push(listen(&media, "change", false, move |_: Event| self.re_init()));
        }
        if !engine.options.active {
            return;
        }
        engine.start();
        let running: Vec<_> = live.plugins.iter().filter(|plugin| plugin.is_active()).cloned().collect();
        live.running.replace(running.clone());
        running.iter().for_each(|plugin| plugin.init(self));
    }

    fn deactivate(self, live: &Live) {
        let engine = live.engine.borrow().clone();
        engine.destroy();
        live.running.take().iter().for_each(|plugin| plugin.destroy(self));
        live.media.take();
    }

    /// Refait les mesures, en gardant la position choisie. Les changements de taille et de diapositives le font déjà.
    pub fn re_init(self) {
        self.rebuild(None);
    }

    pub(super) fn rebuild(self, next: Option<(CarouselOptions, bool)>) {
        let Some(live) = self.live() else { return };
        let mut start = live.engine.borrow().index.get();
        self.deactivate(&live);
        if let Some((options, vertical)) = next {
            if options.start_index != 0 {
                start = options.start_index;
            }
            live.vertical.set(vertical);
            live.options.replace(options);
        }
        let options = CarouselOptions { start_index: start, ..live.options.borrow().clone() };
        live.engine.replace(self.build(&live.root, &options, live.vertical.get()));
        self.activate();
        self.emit(CarouselEvent::ReInit);
    }

    fn refresh(self) {
        [self.measured, self.selected, self.scrolled, self.viewed].into_iter().for_each(bump);
    }

    // -------------------------------------------------------------- évènements

    /// Appelle `handler` à chaque évènement de ce type, jusqu'à [`CarouselListener::remove`].
    pub fn on(self, event: CarouselEvent, handler: impl Fn(CarouselApi) + Send + Sync + 'static) -> CarouselListener {
        let id = self.subscribers.try_update_value(|(next, list)| {
            *next += 1;
            list.push(Subscriber { id: *next, event, handler: Arc::new(handler) });
            *next
        });
        CarouselListener { api: self, id: id.unwrap_or_default() }
    }

    /// Annonce un évènement, comme le ferait le carrousel.
    pub fn emit(self, event: CarouselEvent) {
        match event {
            CarouselEvent::ReInit => self.refresh(),
            CarouselEvent::Select => bump(self.selected),
            CarouselEvent::Scroll | CarouselEvent::Settle => bump(self.scrolled),
            CarouselEvent::SlidesInView => bump(self.viewed),
            _ => {}
        }
        let handlers: Vec<Handler> = self
            .subscribers
            .try_with_value(|(_, list)| {
                list.iter().filter(|subscriber| subscriber.event == event).map(|s| s.handler.clone()).collect()
            })
            .unwrap_or_default();
        handlers.iter().for_each(|handler| handler(self));
    }

    // -------------------------------------------------------------- lecture

    fn read<T: Default>(self, changed: RwSignal<u32>, read: impl FnOnce(&Engine) -> T) -> T {
        changed.try_get();
        self.engine().map(|engine| read(&engine)).unwrap_or_default()
    }

    /// Rang de la position d'arrêt choisie.
    pub fn selected_scroll_snap(self) -> usize {
        self.read(self.selected, |engine| engine.index.get())
    }

    pub fn previous_scroll_snap(self) -> usize {
        self.read(self.selected, |engine| engine.index_before.get())
    }

    pub fn can_scroll_prev(self) -> bool {
        self.read(self.selected, |engine| step(engine, -1) != engine.index.get())
    }

    pub fn can_scroll_next(self) -> bool {
        self.read(self.selected, |engine| step(engine, 1) != engine.index.get())
    }

    /// Positions d'arrêt, de 0 au début à 1 à la fin. Il y en a moins que de diapositives si plusieurs vont ensemble.
    pub fn scroll_snap_list(self) -> Vec<f64> {
        self.read(self.measured, |engine| {
            engine.layout.snaps.iter().map(|snap| engine.layout.limit.progress(*snap)).collect()
        })
    }

    /// Diapositives que montre chaque position d'arrêt.
    pub fn slide_registry(self) -> Vec<Vec<usize>> {
        self.read(self.measured, |engine| engine.layout.registry.clone())
    }

    /// Avancement du défilement, de 0 à 1. Le dépasse quand on tire au-delà d'un bout.
    pub fn scroll_progress(self) -> f64 {
        self.read(self.scrolled, |engine| engine.layout.limit.progress(engine.shown.get()))
    }

    pub fn slides_in_view(self) -> Vec<usize> {
        self.seen(true)
    }

    pub fn slides_not_in_view(self) -> Vec<usize> {
        self.seen(false)
    }

    fn seen(self, wanted: bool) -> Vec<usize> {
        self.read(self.viewed, |engine| {
            engine.in_view.borrow().iter().filter(|(_, seen)| **seen == wanted).map(|(slide, _)| *slide).collect()
        })
    }

    /// Zone visible.
    pub fn root_node(self) -> Option<HtmlElement> {
        self.read(self.measured, |engine| Some(engine.root.clone()))
    }

    /// Élément qui se déplace et contient les diapositives.
    pub fn container_node(self) -> Option<HtmlElement> {
        self.read(self.measured, |engine| Some(engine.container.clone()))
    }

    pub fn slide_nodes(self) -> Vec<HtmlElement> {
        self.read(self.measured, |engine| engine.slides.clone())
    }

    /// Réglages en vigueur, requêtes média comprises.
    pub fn options(self) -> Option<CarouselOptions> {
        self.read(self.measured, |engine| Some(engine.options.clone()))
    }

    // -------------------------------------------------------------- actions

    fn go(self, jump: bool, direction: f64, to: impl FnOnce(&Engine) -> usize) {
        if let Some(engine) = self.engine().filter(|engine| engine.options.active) {
            engine.scroll_to(to(&engine), jump, direction);
        }
    }

    /// Défile jusqu'à une position d'arrêt.
    pub fn scroll_to(self, index: usize) {
        self.go(false, 0.0, |_| index);
    }

    pub fn scroll_prev(self) {
        self.go(false, 1.0, |engine| step(engine, -1));
    }

    pub fn scroll_next(self) {
        self.go(false, -1.0, |engine| step(engine, 1));
    }

    /// Comme [`CarouselApi::scroll_to`], sans animation.
    pub fn jump_to(self, index: usize) {
        self.go(true, 0.0, |_| index);
    }

    pub fn jump_prev(self) {
        self.go(true, 1.0, |engine| step(engine, -1));
    }

    pub fn jump_next(self) {
        self.go(true, -1.0, |engine| step(engine, 1));
    }
}

fn bump(signal: RwSignal<u32>) {
    signal.try_update(|n| *n = n.wrapping_add(1));
}

fn step(engine: &Engine, by: isize) -> usize {
    engine.layout.wrap(engine.index.get() as isize + by)
}
