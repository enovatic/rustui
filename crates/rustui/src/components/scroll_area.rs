//! Zone défilante aux barres dessinées par la page : d'après `scroll-area.tsx` (MIT, shadcn) et Base UI (MIT).

use super::misc::Orientation;
use crate::behavior::{animations_of, auto_id, flag};
use crate::cn;
use crate::overlay::dom::{
    NO_SCROLLBAR, Slot, Timer, add_rule, contains, css, hold, is_webkit, listen_scroll, microtask, node_of, num,
    observe_size, px, style_of,
};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, HtmlElement, KeyboardEvent, PointerEvent, WheelEvent};

/// Durée pendant laquelle une barre reste visible après le dernier mouvement, en millisecondes.
const REST: f64 = 500.0;
const MIN_THUMB: f64 = 16.0;

/// Sans héritage, ces mesures ne font pas recalculer le style de tout le contenu à chaque défilement.
const MEASURES: &str = "@property --scroll-area-overflow-x-start{syntax:\"<length>\";inherits:false;initial-value:0px}\
@property --scroll-area-overflow-x-end{syntax:\"<length>\";inherits:false;initial-value:0px}\
@property --scroll-area-overflow-y-start{syntax:\"<length>\";inherits:false;initial-value:0px}\
@property --scroll-area-overflow-y-end{syntax:\"<length>\";inherits:false;initial-value:0px}";

#[derive(Clone, Copy, Default, PartialEq)]
struct Size {
    width: f64,
    height: f64,
}

/// Contenu caché de chaque côté de la partie visible.
#[derive(Clone, Copy, Default, PartialEq)]
struct Edges {
    x_start: bool,
    x_end: bool,
    y_start: bool,
    y_end: bool,
}

/// Une barre et son curseur.
#[derive(Clone, Copy)]
struct Bar {
    track: Slot,
    thumb: Slot,
    overflows: RwSignal<bool>,
    scrolling: RwSignal<bool>,
    rest: Timer,
    /// Décalage du curseur, une fois la barre mesurée.
    offset: RwSignal<Option<f64>>,
}

impl Bar {
    fn new() -> Self {
        Self {
            track: Slot::new(),
            thumb: Slot::new(),
            overflows: RwSignal::new(false),
            scrolling: RwSignal::new(false),
            rest: Timer::new(),
            offset: RwSignal::new(None),
        }
    }

    fn scrolled(self) {
        self.scrolling.set(true);
        self.rest.start(REST, move || {
            self.scrolling.try_set(false);
        });
    }
}

#[derive(Clone, Copy, Default)]
struct Drag {
    active: bool,
    vertical: bool,
    from: (f64, f64),
    scroll: (f64, f64),
}

#[derive(Clone, Copy)]
pub(crate) struct Area {
    id: Signal<Option<String>>,
    pub viewport: Slot,
    corner: Slot,
    x: Bar,
    y: Bar,
    hovering: RwSignal<bool>,
    measured: RwSignal<bool>,
    corner_size: RwSignal<Size>,
    thumb_size: RwSignal<Size>,
    edges: RwSignal<Edges>,
    drag: StoredValue<Drag>,
    position: StoredValue<(f64, f64)>,
    /// Dimensions relevées à la dernière mesure.
    last: StoredValue<Option<[i32; 4]>>,
    /// Barres et coin présents à la dernière mesure.
    parts: StoredValue<Option<[bool; 5]>>,
}

fn set<T: Clone + PartialEq + Send + Sync + 'static>(signal: RwSignal<T>, value: T) {
    if signal.try_get_untracked().is_some_and(|current| current != value) {
        signal.set(value);
    }
}

/// Marges ou espacements d'un élément, de part et d'autre d'un axe.
fn around(el: Option<&HtmlElement>, kind: &str, vertical: bool) -> f64 {
    let Some(style) = el.map(|el| style_of(el)) else { return 0.0 };
    let side = |name: &str| px(&css(&style, &format!("{kind}-{name}")));
    if vertical {
        side("block-start") + side("block-end")
    } else if kind == "margin" {
        // Safari se trompe sur la marge de fin en écriture de droite à gauche.
        side("inline-start") * 2.0
    } else {
        side("inline-start") + side("inline-end")
    }
}

/// Le navigateur s'arrête parfois à un pixel du bord : il compte comme le bord.
fn snapped(value: f64, max: f64) -> f64 {
    const EDGE: f64 = 1.0;
    if max <= 0.0 {
        return 0.0;
    }
    let value = value.clamp(0.0, max);
    let left = max - value;
    match (value <= EDGE, left <= EDGE) {
        (true, true) if value > left => max,
        (true, _) => 0.0,
        (_, true) => max,
        _ => value,
    }
}

fn metrics(viewport: &HtmlElement) -> [i32; 4] {
    [viewport.client_height(), viewport.scroll_height(), viewport.client_width(), viewport.scroll_width()]
}

/// Course du curseur dans sa barre.
fn course(bar: Bar, vertical: bool) -> Option<f64> {
    let (track, thumb) = (bar.track.peek()?, bar.thumb.peek()?);
    let length = |el: &HtmlElement| f64::from(if vertical { el.offset_height() } else { el.offset_width() });
    let gaps = around(Some(&track), "padding", vertical) + around(Some(&thumb), "margin", vertical);
    Some(length(&track) - length(&thumb) - gaps)
}

impl Area {
    fn bar(self, vertical: bool) -> Bar {
        if vertical { self.y } else { self.x }
    }

    fn present(self) -> [bool; 5] {
        [self.x.track, self.x.thumb, self.y.track, self.y.thumb, self.corner].map(|part| part.peek().is_some())
    }

    /// Mesure, sauf si rien n'a changé depuis la dernière fois : le coin est déjà déduit des barres.
    fn remeasure(self) {
        let now = self.viewport.peek().map(|viewport| metrics(&viewport));
        if self.last.get_value() != now || self.parts.get_value() != Some(self.present()) {
            self.measure();
        }
    }

    fn measure(self) {
        let Some(viewport) = self.viewport.peek() else { return };
        let sizes = metrics(&viewport);
        self.last.set_value(Some(sizes));
        self.parts.set_value(Some(self.present()));
        set(self.measured, true);
        let [client_height, scroll_height, client_width, scroll_width] = sizes;
        if scroll_height == 0 || scroll_width == 0 {
            return;
        }
        let (shown_y, shown_x) = (client_height < scroll_height, client_width < scroll_width);
        let range = |shown: bool, client: i32, scroll: i32, at: f64| {
            let max = f64::from(scroll - client).max(0.0);
            let start = if shown { snapped(at.clamp(0.0, max), max) } else { 0.0 };
            (start, if shown { max - start } else { 0.0 })
        };
        let (x_start, x_end) = range(shown_x, client_width, scroll_width, precise(&viewport, "scrollLeft"));
        let (y_start, y_end) = range(shown_y, client_height, scroll_height, precise(&viewport, "scrollTop"));

        let (track_x, track_y) = (self.x.track.peek(), self.y.track.peek());
        let corner = if shown_x && shown_y {
            Size {
                width: track_y.as_ref().map_or(0.0, |track| f64::from(track.offset_width())),
                height: track_x.as_ref().map_or(0.0, |track| f64::from(track.offset_height())),
            }
        } else {
            Size::default()
        };
        // Une fois le coin dimensionné, la mise en page en tient déjà compte.
        let sized = self.corner_size.get_untracked();
        let taken = Size {
            width: if sized.width == 0.0 { corner.width } else { 0.0 },
            height: if sized.height == 0.0 { corner.height } else { 0.0 },
        };
        let thumb = |vertical: bool| {
            let (bar, track, shown, client, scroll, taken) = if vertical {
                (self.y, &track_y, shown_y, client_height, scroll_height, taken.height)
            } else {
                (self.x, &track_x, shown_x, client_width, scroll_width, taken.width)
            };
            let gaps =
                around(track.as_ref(), "padding", vertical) + around(bar.thumb.peek().as_ref(), "margin", vertical);
            let ideal = if shown { f64::from(client) } else { 0.0 } - gaps;
            let length = track.as_ref().map(|el| if vertical { el.offset_height() } else { el.offset_width() });
            let most = length.map_or(ideal, |length| (f64::from(length) - taken).min(ideal));
            let size = (most * (f64::from(client) / f64::from(scroll))).max(MIN_THUMB);
            if let Some(length) = length.filter(|_| bar.thumb.peek().is_some()) {
                let course = f64::from(length) - size - gaps;
                let hidden = f64::from(scroll - client);
                let at = precise(&viewport, if vertical { "scrollTop" } else { "scrollLeft" });
                let part = if hidden == 0.0 { 0.0 } else { at / hidden };
                set(bar.offset, Some((part * course).max(0.0).min(course)));
            }
            size
        };
        let size = Size { width: thumb(false), height: thumb(true) };
        set(self.thumb_size, size);

        let style = HtmlElement::style(&viewport);
        for (name, value) in [("x-start", x_start), ("x-end", x_end), ("y-start", y_start), ("y-end", y_end)] {
            let _ = style.set_property(&format!("--scroll-area-overflow-{name}"), &format!("{}px", num(value)));
        }
        if self.corner.peek().is_some() {
            set(self.corner_size, corner);
            // Posé sans attendre le prochain rendu : une mesure faite entre les deux compterait mal le coin.
            if let Some(area) = viewport.parent_element().and_then(|area| area.dyn_into::<HtmlElement>().ok()) {
                let style = HtmlElement::style(&area);
                let _ = style.set_property("--scroll-area-corner-width", &format!("{}px", num(corner.width)));
                let _ = style.set_property("--scroll-area-corner-height", &format!("{}px", num(corner.height)));
            }
        }
        set(self.x.overflows, shown_x);
        set(self.y.overflows, shown_y);
        let edges = Edges { x_start: x_start > 0.0, x_end: x_end > 0.0, y_start: y_start > 0.0, y_end: y_end > 0.0 };
        set(self.edges, edges);
    }

    fn scrolled(self) {
        let Some(viewport) = self.viewport.peek() else { return };
        let now = (precise(&viewport, "scrollLeft"), precise(&viewport, "scrollTop"));
        let before = self.position.get_value();
        self.position.set_value(now);
        if now.1 != before.1 {
            self.y.scrolled();
        }
        if now.0 != before.0 {
            self.x.scrolled();
        }
    }

    fn grab(self, ev: &PointerEvent, vertical: bool) {
        if ev.button() != 0 {
            return;
        }
        let scroll = self
            .viewport
            .peek()
            .map_or((0.0, 0.0), |viewport| (precise(&viewport, "scrollLeft"), precise(&viewport, "scrollTop")));
        let from = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        self.drag.set_value(Drag { active: true, vertical, from, scroll });
        if let Some(thumb) = self.bar(vertical).thumb.peek() {
            let _ = thumb.set_pointer_capture(ev.pointer_id());
        }
    }

    fn pull(self, ev: &PointerEvent) {
        let drag = self.drag.get_value();
        let Some(viewport) = self.viewport.peek().filter(|_| drag.active) else { return };
        let bar = self.bar(drag.vertical);
        let Some(course) = course(bar, drag.vertical) else { return };
        let [client_height, scroll_height, client_width, scroll_width] = metrics(&viewport);
        if drag.vertical {
            let part = (f64::from(ev.client_y()) - drag.from.1) / course;
            scroll_to(&viewport, true, drag.scroll.1 + part * f64::from(scroll_height - client_height));
        } else {
            let part = (f64::from(ev.client_x()) - drag.from.0) / course;
            scroll_to(&viewport, false, drag.scroll.0 + part * f64::from(scroll_width - client_width));
        }
        ev.prevent_default();
        bar.scrolled();
    }

    fn release(self, ev: &PointerEvent) {
        self.drag.update_value(|drag| drag.active = false);
        if let Some(thumb) = self.bar(self.drag.get_value().vertical).thumb.peek() {
            let _ = thumb.release_pointer_capture(ev.pointer_id());
        }
    }

    /// Un clic dans la barre amène le curseur sous le pointeur.
    fn jump(self, ev: &PointerEvent, vertical: bool) {
        let bar = self.bar(vertical);
        let target = node_of(ev.target());
        if ev.button() != 0 || contains(bar.thumb.peek().as_ref(), target.as_ref()) {
            return;
        }
        let Some(viewport) = self.viewport.peek() else { return };
        if let (Some(track), Some(thumb), Some(course)) = (bar.track.peek(), bar.thumb.peek(), course(bar, vertical)) {
            let bounds = track.get_bounding_client_rect();
            let gap = around(Some(&thumb), "margin", vertical) / 2.0 - around(Some(&track), "padding", vertical);
            let [client_height, scroll_height, client_width, scroll_width] = metrics(&viewport);
            let (at, own, hidden) = if vertical {
                (f64::from(ev.client_y()) - bounds.top(), thumb.offset_height(), scroll_height - client_height)
            } else {
                (f64::from(ev.client_x()) - bounds.left(), thumb.offset_width(), scroll_width - client_width)
            };
            scroll_to(&viewport, vertical, (at - f64::from(own) / 2.0 + gap) / course * f64::from(hidden));
        }
        self.grab(ev, vertical);
    }

    /// Molette sur la barre elle-même, que le navigateur ne relie pas au contenu.
    fn wheel(self, ev: &WheelEvent, vertical: bool) {
        let Some(viewport) = self.viewport.peek().filter(|_| !ev.ctrl_key()) else { return };
        ev.prevent_default();
        let [client_height, scroll_height, client_width, scroll_width] = metrics(&viewport);
        let (delta, max, at) = if vertical {
            (ev.delta_y(), scroll_height - client_height, precise(&viewport, "scrollTop"))
        } else {
            (ev.delta_x(), scroll_width - client_width, precise(&viewport, "scrollLeft"))
        };
        let max = f64::from(max);
        if at <= 0.0 && delta < 0.0 || at >= max && delta > 0.0 {
            return;
        }
        scroll_to(&viewport, vertical, (at + delta).max(0.0).min(max));
    }

    fn visible(self, vertical: bool) -> Signal<bool> {
        self.bar(vertical).overflows.into()
    }
}

/// Position de défilement, décimales comprises.
fn precise(el: &HtmlElement, name: &str) -> f64 {
    js_sys::Reflect::get(el, &name.into()).ok().and_then(|value| value.as_f64()).unwrap_or(0.0)
}

fn scroll_to(el: &HtmlElement, vertical: bool, to: f64) {
    let name = if vertical { "scrollTop" } else { "scrollLeft" };
    let _ = js_sys::Reflect::set(el, &name.into(), &to.into());
}

/// Apparence d'une zone défilante.
pub(crate) struct Skin {
    pub slot: &'static str,
    pub class: Signal<String>,
    pub viewport_class: String,
    /// Enveloppe le contenu dans un élément qui prend sa largeur.
    pub wraps_content: bool,
    /// Réserve un coin entre les deux barres.
    pub corner: bool,
    /// Marque la zone quand son contenu dépasse en hauteur, pour une barre dessinée à part.
    pub overflows: Option<Signal<bool>>,
}

/// Zone défilante. Ajouter `<ScrollBar orientation=Orientation::Horizontal />` dans son contenu pour défiler aussi en largeur.
#[component]
pub fn ScrollArea(#[prop(into, optional)] class: MaybeProp<String>, children: Children) -> impl IntoView {
    let skin = Skin {
        slot: "scroll-area",
        class: Signal::derive(move || cn!("cn-scroll-area relative", class.get().unwrap_or_default())),
        viewport_class: "cn-scroll-area-viewport size-full rounded-[inherit] transition-[color,box-shadow] outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1".to_string(),
        wraps_content: false,
        corner: true,
        overflows: None,
    };
    scroll_area(skin, children, |_| view! { <ScrollBar /> }.into_any())
}

pub(crate) fn scroll_area(
    skin: Skin,
    children: Children,
    bars: impl FnOnce(Area) -> AnyView + Send + 'static,
) -> impl IntoView {
    let id = auto_id(MaybeProp::default());
    let area = Area {
        id,
        viewport: Slot::new(),
        corner: Slot::new(),
        x: Bar::new(),
        y: Bar::new(),
        hovering: RwSignal::new(false),
        measured: RwSignal::new(false),
        corner_size: RwSignal::new(Size::default()),
        thumb_size: RwSignal::new(Size::default()),
        edges: RwSignal::new(Edges::default()),
        drag: StoredValue::new(Drag::default()),
        position: StoredValue::new((0.0, 0.0)),
        last: StoredValue::new(None),
        parts: StoredValue::new(None),
    };
    // Un défilement lancé par le programme ne fait pas apparaître les barres.
    let by_program = StoredValue::new(true);
    let rest = Timer::new();
    Effect::new(move |_| {
        let Some(viewport) = area.viewport.get() else { return };
        if !is_webkit() {
            add_rule("rustui-scroll-area", MEASURES);
        }
        if viewport.matches(":hover").unwrap_or(false) {
            area.hovering.set(true);
        }
        let first = StoredValue::new(true);
        let el = viewport.clone();
        observe_size(&viewport, move || {
            let known = first.try_update_value(std::mem::take) == Some(true)
                && area.last.try_get_value().flatten() == Some(metrics(&el));
            if !known {
                area.measure();
            }
        });
        let touched = move || by_program.set_value(false);
        hold(listen_scroll::<WheelEvent>(&viewport, "wheel", true, move |_| touched()));
        hold(listen_scroll::<Event>(&viewport, "touchmove", true, move |_| touched()));
        hold(listen_scroll::<PointerEvent>(&viewport, "pointermove", true, move |_| touched()));
        hold(listen_scroll::<PointerEvent>(&viewport, "pointerenter", true, move |_| touched()));
        hold(listen_scroll::<KeyboardEvent>(&viewport, "keydown", true, move |_| touched()));
        // Une animation du contenu peut fausser la première mesure.
        let settled = Timer::new();
        settled.start(0.0, move || {
            let animations = animations_of(&viewport, true);
            if animations.is_empty() {
                return;
            }
            spawn_local(async move {
                for animation in animations {
                    if let Ok(finished) = js_sys::Reflect::get(&animation, &"finished".into())
                        && let Ok(promise) = finished.dyn_into::<js_sys::Promise>()
                    {
                        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                    }
                }
                area.measure();
            });
        });
    });
    Effect::new(move |_| {
        for bar in [area.x, area.y] {
            bar.overflows.track();
            bar.track.get();
            bar.thumb.get();
        }
        area.corner.get();
        if area.viewport.get().is_some() {
            microtask(move || area.remeasure());
        }
    });
    // Une fenêtre qui s'ouvre choisit son premier élément avant que la zone ne devienne accessible au clavier :
    // le focus va au premier bouton, pas au texte qui défile.
    let reachable = RwSignal::new(false);
    let delay = Timer::new();
    Effect::new(move |_| {
        let scrolls = area.x.overflows.get() || area.y.overflows.get();
        delay.start(0.0, move || {
            reachable.try_set(scrolls);
        });
    });
    let cornered = move || skin.corner && area.x.overflows.get() && area.y.overflows.get();
    let entered = move |ev: PointerEvent| {
        if ev.pointer_type() != "touch" {
            set(area.hovering, true);
        }
    };
    let corner_size = move || {
        let Size { width, height } = area.corner_size.get();
        format!(
            "position:relative;--scroll-area-corner-height:{}px;--scroll-area-corner-width:{}px",
            num(height),
            num(width)
        )
    };
    // Construit sous le contexte de la zone : une barre peut faire partie du contenu.
    let content_view = move || {
        if skin.wraps_content { content(area, Some("scroll-area-content"), None, children) } else { children() }
    };
    let overflows = move || skin.overflows.and_then(|on| on.get().then_some("true"));
    view! {
        <div
            role="presentation"
            data-slot=skin.slot
            data-overflow-vertical=overflows
            class=move || skin.class.get()
            style=corner_size
            on:pointerenter=entered
            on:pointermove=entered
            on:pointerleave=move |_| set(area.hovering, false)
            {..state_attributes(area, Signal::derive(move || area.x.scrolling.get() || area.y.scrolling.get()))}
        >
            <Provider value=area>
                <div
                    role="presentation"
                    data-id=move || area.id.get().map(|id| format!("{id}-viewport"))
                    data-slot="scroll-area-viewport"
                    tabindex=move || if reachable.get() { "0" } else { "-1" }
                    class=format!("{NO_SCROLLBAR} {}", skin.viewport_class)
                    style="overflow:scroll"
                    on:scroll=move |_| {
                        area.measure();
                        if !by_program.get_value() {
                            area.scrolled();
                        }
                        rest.start(100.0, move || {
                            by_program.try_set_value(true);
                        });
                    }
                    {..state_attributes(area, Signal::derive(move || area.x.scrolling.get() || area.y.scrolling.get()))}
                    {..area.viewport.capture()}
                >
                    {content_view()}
                </div>
                {bars(area)}
                {move || {
                    cornered()
                        .then(|| {
                            let size = move || {
                                let Size { width, height } = area.corner_size.get();
                                format!(
                                    "position:absolute;bottom:0;inset-inline-end:0;width:{}px;height:{}px",
                                    num(width),
                                    num(height),
                                )
                            };
                            view! { <div style=move || { size() } {..area.corner.capture()} /> }
                        })
                }}
            </Provider>
        </div>
    }
}

/// Enveloppe du contenu : les barres se remesurent quand sa taille change.
fn content(area: Area, slot: Option<&'static str>, class: Option<&'static str>, children: Children) -> AnyView {
    let content = Slot::new();
    Effect::new(move |_| {
        if let Some(content) = content.get() {
            observe_size(&content, move || area.remeasure());
        }
    });
    view! {
        <div
            role="presentation"
            data-slot=slot
            class=class
            style="min-width:fit-content"
            {..state_attributes(area, Signal::derive(move || area.x.scrolling.get() || area.y.scrolling.get()))}
            {..content.capture()}
        >
            {children()}
        </div>
    }
    .into_any()
}

/// Contenu de taille variable, à placer directement dans un `ScrollArea`.
pub(crate) fn scroll_content(class: Option<&'static str>, children: Children) -> AnyView {
    content(expect_context::<Area>(), None, class, children)
}

/// Attributs communs à la zone, à sa partie visible et à ses barres.
fn state_attributes(area: Area, scrolling: Signal<bool>) -> Vec<leptos::attr::any_attribute::AnyAttribute> {
    use leptos::attr::any_attribute::IntoAnyAttribute;
    use leptos::attr::custom::custom_attribute;
    let mark = |name: &'static str, on: Signal<bool>| custom_attribute(name, move || flag(on.get())).into_any_attr();
    let edge = |of: fn(Edges) -> bool| Signal::derive(move || of(area.edges.get()));
    vec![
        mark("data-scrolling", scrolling),
        mark("data-has-overflow-x", area.visible(false)),
        mark("data-has-overflow-y", area.visible(true)),
        mark("data-overflow-x-start", edge(|edges| edges.x_start)),
        mark("data-overflow-x-end", edge(|edges| edges.x_end)),
        mark("data-overflow-y-start", edge(|edges| edges.y_start)),
        mark("data-overflow-y-end", edge(|edges| edges.y_end)),
    ]
}

/// Barre de défilement. `ScrollArea` contient déjà la barre verticale.
#[component]
pub fn ScrollBar(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = Orientation::Vertical)] orientation: Orientation,
) -> impl IntoView {
    let skin = BarSkin {
        slot: "scroll-area-scrollbar",
        class: Signal::derive(move || {
            cn!(
                "cn-scroll-area-scrollbar flex touch-none p-px transition-colors select-none",
                class.get().unwrap_or_default()
            )
        }),
        thumb_slot: "scroll-area-thumb",
        thumb_class: "cn-scroll-area-thumb relative flex-1 bg-border",
        margins: Signal::stored((0.0, 0.0)),
    };
    scroll_bar(expect_context::<Area>(), orientation, skin)
}

/// Apparence d'une barre de défilement.
#[derive(Clone, Copy)]
pub(crate) struct BarSkin {
    pub slot: &'static str,
    pub class: Signal<String>,
    pub thumb_slot: &'static str,
    pub thumb_class: &'static str,
    /// Retrait au début et à la fin de la barre, en pixels.
    pub margins: Signal<(f64, f64)>,
}

pub(crate) fn scroll_bar(area: Area, orientation: Orientation, skin: BarSkin) -> impl IntoView {
    let vertical = orientation == Orientation::Vertical;
    let bar = area.bar(vertical);
    Effect::new(move |_| {
        if let Some(track) = bar.track.get() {
            hold(listen_scroll::<WheelEvent>(&track, "wheel", false, move |ev| area.wheel(&ev, vertical)));
        }
    });
    let place = move || {
        let hidden = if area.measured.get() { "" } else { "visibility:hidden;" };
        let Size { width, height } = area.thumb_size.get();
        let own = if vertical {
            format!(
                "top:0;bottom:var(--scroll-area-corner-height);inset-inline-end:0;--scroll-area-thumb-height:{}px",
                num(height)
            )
        } else {
            format!(
                "inset-inline-start:0;inset-inline-end:var(--scroll-area-corner-width);bottom:0;--scroll-area-thumb-width:{}px",
                num(width)
            )
        };
        let mut style =
            format!("position:absolute;touch-action:none;-webkit-user-select:none;user-select:none;{hidden}{own}");
        let (start, end) = skin.margins.get();
        for (name, margin) in [("start", start), ("end", end)] {
            if margin > 0.0 {
                style.push_str(&format!(";margin-inline-{name}:{}px", num(margin)));
            }
        }
        style
    };
    let thumb = move || {
        let hidden = if area.measured.get() { "" } else { "visibility:hidden;" };
        let size =
            if vertical { "height:var(--scroll-area-thumb-height)" } else { "width:var(--scroll-area-thumb-width)" };
        let moved = bar.offset.get().map(num).map_or_else(String::new, |at| {
            if vertical {
                format!(";transform:translate3d(0,{at}px,0)")
            } else {
                format!(";transform:translate3d({at}px,0,0)")
            }
        });
        format!("{hidden}{size}{moved}")
    };
    move || {
        bar.overflows.get().then(|| {
            view! {
                <div
                    data-id=move || area.id.get().map(|id| format!("{id}-scrollbar"))
                    data-slot=skin.slot
                    data-orientation=orientation.as_str()
                    data-hovering=move || flag(area.hovering.get())
                    class=move || skin.class.get()
                    style=place
                    on:pointerdown=move |ev| area.jump(&ev, vertical)
                    on:pointerup=move |ev| area.release(&ev)
                    {..state_attributes(area, bar.scrolling.into())}
                    {..bar.track.capture()}
                >
                    <div
                        data-slot=skin.thumb_slot
                        data-orientation=orientation.as_str()
                        class=skin.thumb_class
                        style=thumb
                        on:pointerdown=move |ev| area.grab(&ev, vertical)
                        on:pointermove=move |ev| area.pull(&ev)
                        on:pointerup=move |ev| {
                            set(bar.scrolling, false);
                            area.release(&ev);
                        }
                        {..bar.thumb.capture()}
                    />
                </div>
            }
        })
    }
}
