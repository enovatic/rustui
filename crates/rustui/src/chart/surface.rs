//! Surface d'un graphique : ce que ses séries et ses axes partagent, son dessin par couches et sa bulle active.

use super::layout::{
    AxisPlace, AxisSpec, ChartMargin, ChartSize, Drawn, ItemKind, ItemSpec, Layout, LegendRoom, Place, PolarSpec,
    Sector, Spec, Tick, TickInterval,
};
use super::paint::{ChartPaint, ChartPart};
use super::path::{Point, polar, sign};
use super::text::{Font, measure, turned_width};
use super::value::{ChartRow, ChartValue, js, js_round};
use crate::behavior::in_browser;
use leptos::attr::custom::custom_attribute;
use leptos::leptos_dom::helpers::{AnimationFrameRequestHandle, request_animation_frame_with_handle};
use leptos::prelude::*;
use leptos::svg;
use leptos::web_sys::{Element, HtmlElement, KeyboardEvent, MouseEvent, TouchEvent};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// Couches du dessin, de la plus basse à la plus haute.
pub(crate) mod layer {
    /// Infobulle et légende, hors du dessin.
    pub const PAGE: i32 = i32::MIN;
    pub const GRID: i32 = -100;
    pub const TRACK: i32 = -50;
    pub const AREA: i32 = 100;
    pub const CURSOR_BAND: i32 = 200;
    pub const BAR: i32 = 300;
    pub const LINE: i32 = 400;
    pub const AXIS: i32 = 500;
    pub const DOT: i32 = 600;
    pub const ACTIVE_BAR: i32 = 1000;
    pub const CURSOR_LINE: i32 = 1100;
    pub const ACTIVE_DOT: i32 = 1200;
    pub const LABEL: i32 = 2000;
}

const BELOW: [i32; 2] = [layer::GRID, layer::TRACK];
const ABOVE: [i32; 10] = [
    layer::AREA,
    layer::CURSOR_BAND,
    layer::BAR,
    layer::LINE,
    layer::AXIS,
    layer::DOT,
    layer::ACTIVE_BAR,
    layer::CURSOR_LINE,
    layer::ACTIVE_DOT,
    layer::LABEL,
];

static NEXT: AtomicUsize = AtomicUsize::new(1);

pub(crate) fn next_id() -> usize {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Area,
    Bar,
    Composed,
    Line,
    Pie,
    Radar,
    RadialBar,
}

/// Série posée dans un graphique.
#[derive(Clone)]
pub(crate) struct Series {
    pub id: usize,
    pub key: String,
    pub kind: Arc<dyn Fn() -> ItemKind + Send + Sync>,
    pub stack: Option<String>,
    pub connect: bool,
    pub hide: Signal<bool>,
    pub name: Option<String>,
    /// Couleur dans la légende et dans l'infobulle.
    pub color: Option<String>,
    pub in_legend: bool,
    pub in_tooltip: bool,
}

/// Façon d'écrire les graduations d'un axe. Le quadrillage en dépend aussi.
#[derive(Clone)]
pub(crate) struct AxisLook {
    pub interval: TickInterval,
    pub gap: f64,
    pub formatter: Option<Callback<ChartValue, String>>,
    pub unit: Option<String>,
    pub tick: ChartPart,
}

impl Default for AxisLook {
    fn default() -> Self {
        Self { interval: TickInterval::default(), gap: 5.0, formatter: None, unit: None, tick: true.into() }
    }
}

impl AxisLook {
    fn bare(&self, value: &ChartValue) -> String {
        self.formatter.map_or_else(|| value.to_string(), |formatter| formatter.run(value.clone()))
    }

    pub fn text(&self, value: &ChartValue) -> String {
        self.bare(value) + self.unit.as_deref().unwrap_or_default()
    }

    /// Place prise par une graduation le long de l'axe.
    pub fn size(&self, value: &ChartValue, across: bool, font: &Font) -> f64 {
        let [width, height] = measure(&self.bare(value), font);
        if !across {
            return height;
        }
        let unit = self.unit.as_deref().map_or(0.0, |unit| measure(unit, font)[0]);
        let angle = self.tick.paint().and_then(|paint| paint.number("angle")).unwrap_or_default();
        turned_width([width + unit, height], angle)
    }
}

/// Vue fournie par l'appelant : `shape=|bar: BarShape| view! { … }`.
pub struct ChartView<T: 'static>(Arc<dyn Fn(T) -> AnyView + Send + Sync>);

impl<T> Clone for ChartView<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> ChartView<T> {
    pub(crate) fn draw(&self, of: T) -> AnyView {
        (self.0)(of)
    }
}

impl<T, F, V> From<F> for ChartView<T>
where
    F: Fn(T) -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    fn from(view: F) -> Self {
        Self(Arc::new(move |of| view(of).into_any()))
    }
}

#[derive(Clone)]
struct Layered {
    id: usize,
    layer: i32,
    view: Arc<dyn Fn() -> AnyView + Send + Sync>,
}

/// Place de la bulle active, donnée par la souris ou par le clavier.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Active {
    pub on: bool,
    pub index: Option<usize>,
    pub at: Option<Point>,
    /// Rayon et angle, dans un graphique polaire.
    pub turn: Option<[f64; 2]>,
    /// Série survolée, quand la bulle suit ses éléments et non l'axe.
    pub item: Option<usize>,
}

/// Réglages d'un graphique, fixés à sa création.
#[derive(Clone)]
pub(crate) struct Setup {
    pub kind: Kind,
    pub layout: Layout,
    pub data: Signal<Vec<ChartRow>>,
    pub margin: ChartMargin,
    pub bar_gap: ChartSize,
    pub category_gap: ChartSize,
    pub bar_size: Option<ChartSize>,
    pub polar: PolarSpec,
    pub on_mouse_leave: Option<Callback<()>>,
}

impl Setup {
    pub fn new(kind: Kind, data: Signal<Vec<ChartRow>>) -> Self {
        Self {
            kind,
            layout: Layout::Horizontal,
            data,
            margin: ChartMargin::default(),
            bar_gap: ChartSize::Px(4.0),
            category_gap: ChartSize::Percent(10.0),
            bar_size: None,
            polar: PolarSpec {
                cx: ChartSize::Percent(50.0),
                cy: ChartSize::Percent(50.0),
                inner: ChartSize::Px(0.0),
                outer: ChartSize::Percent(80.0),
                start: 0.0,
                end: 360.0,
            },
            on_mouse_leave: None,
        }
    }
}

/// Taille du conteneur, donnée par `ChartContainer`.
#[derive(Clone, Copy)]
pub(crate) struct Frame(pub Signal<(f64, f64)>);

#[derive(Clone, Copy)]
pub(crate) struct Chart {
    pub kind: Kind,
    pub id: usize,
    pub series: RwSignal<Vec<Series>>,
    axes: RwSignal<[Option<AxisSpec>; 2]>,
    looks: RwSignal<[AxisLook; 2]>,
    layers: RwSignal<Vec<Layered>>,
    pub legend: RwSignal<Option<LegendRoom>>,
    pub spec: Memo<Spec>,
    pub place: Memo<Place>,
    pointer: RwSignal<Active>,
    keyboard: RwSignal<Active>,
    pub default_index: RwSignal<Option<usize>>,
    pub active: Memo<Option<Active>>,
}

impl Chart {
    fn new(setup: Setup) -> Self {
        let Setup { kind, layout, data, margin, bar_gap, category_gap, bar_size, polar, .. } = setup;
        let size = use_context::<Frame>().map_or_else(|| Signal::stored((320.0, 200.0)), |Frame(size)| size);
        let series = RwSignal::new(Vec::<Series>::new());
        let axes = RwSignal::new([None, None]);
        let legend = RwSignal::new(None);
        let spec = Memo::new(move |_| {
            let items: Vec<ItemSpec> = series.with(|series| {
                series
                    .iter()
                    .map(|one| ItemSpec {
                        id: one.id,
                        kind: (one.kind)(),
                        key: one.key.clone(),
                        stack: one.stack.clone(),
                        hide: one.hide.get(),
                        connect: one.connect,
                    })
                    .collect()
            });
            let bars = items.iter().any(|item| matches!(item.kind, ItemKind::Bar(_)));
            let (width, height) = size.get();
            Spec {
                layout,
                points: matches!(kind, Kind::Area | Kind::Line) || (kind == Kind::Composed && !bars),
                width,
                height,
                margin,
                data: data.get(),
                axes: axes.get(),
                items,
                legend: legend.get(),
                bar_gap,
                category_gap,
                bar_size,
                polar,
            }
        });
        let place = Memo::new(move |_| spec.with(Spec::place));
        let pointer = RwSignal::new(Active::default());
        let keyboard = RwSignal::new(Active::default());
        let default_index = RwSignal::new(None);
        let active = Memo::new(move |_| {
            let mut active = match (pointer.get(), keyboard.get()) {
                (pointer, _) if pointer.on => pointer,
                (pointer, keyboard) if keyboard.on => Active { item: pointer.item, ..keyboard },
                (pointer, _) if pointer.index.is_none() && default_index.get().is_some() => {
                    Active { on: true, index: default_index.get(), ..Active::default() }
                }
                _ => return None,
            };
            let count = spec.with(|spec| spec.data.len());
            if count > 0 {
                active.index = active.index.map(|index| index.min(count - 1));
            }
            Some(active)
        });
        Self {
            kind,
            id: next_id(),
            series,
            axes,
            looks: RwSignal::new(Default::default()),
            layers: RwSignal::new(vec![]),
            legend,
            spec,
            place,
            pointer,
            keyboard,
            default_index,
            active,
        }
    }

    /// Graphique qui contient le composant.
    pub fn expect(component: &str) -> Self {
        use_context().unwrap_or_else(|| panic!("<{component}> se place dans un graphique, par exemple <BarChart>"))
    }

    pub fn is_item_based(self) -> bool {
        self.kind == Kind::Pie
    }

    pub fn is_polar(self) -> bool {
        matches!(self.kind, Kind::Pie | Kind::Radar | Kind::RadialBar)
    }

    /// Dessine `view` dans une couche, jusqu'à la disparition du composant.
    pub fn draw(self, layer: i32, view: impl Fn() -> AnyView + Send + Sync + 'static) {
        let id = next_id();
        self.layers.update(|layers| layers.push(Layered { id, layer, view: Arc::new(view) }));
        let layers = self.layers;
        on_cleanup(move || {
            layers.try_update(|layers| layers.retain(|one| one.id != id));
        });
    }

    pub fn add_series(self, one: Series) {
        let (id, series) = (one.id, self.series);
        series.update(|series| series.push(one));
        on_cleanup(move || {
            series.try_update(|series| series.retain(|one| one.id != id));
        });
    }

    pub fn set_axis(self, i: usize, axis: AxisSpec) {
        let axes = self.axes;
        axes.update(|axes| axes[i] = Some(axis));
        on_cleanup(move || {
            axes.try_update(|axes| axes[i] = None);
        });
    }

    pub fn set_look(self, i: usize, look: AxisLook) {
        let looks = self.looks;
        looks.update(|looks| looks[i] = look);
        on_cleanup(move || {
            looks.try_update(|looks| looks[i] = AxisLook::default());
        });
    }

    pub fn look(self, i: usize) -> AxisLook {
        self.looks.with(|looks| looks[i].clone())
    }

    pub fn is_horizontal(self) -> bool {
        self.spec.with_untracked(|spec| spec.layout == Layout::Horizontal)
    }

    /// Dessin calculé d'une série.
    pub fn drawn(self, id: usize) -> Memo<Option<Drawn>> {
        Memo::new(move |_| self.drawn_now(id))
    }

    /// Le même, lu dans un calcul qui suit déjà le graphique.
    pub fn drawn_now(self, id: usize) -> Option<Drawn> {
        self.place.with(|place| place.items.iter().find(|(one, _)| *one == id).and_then(|(_, drawn)| drawn.clone()))
    }

    /// Rang actif, pour les points et les barres qui se mettent en avant.
    pub fn active_index(self) -> Option<usize> {
        self.active.with(|active| active.as_ref().and_then(|active| active.index))
    }

    /// Graduations de l'axe que suit l'infobulle.
    fn stops(place: &Place, main: usize) -> &[Tick] {
        place.axes[main].as_ref().map_or(&[], |axis: &AxisPlace| &axis.ticks)
    }

    /// Parts de la série survolée, ou de la première.
    pub fn sectors(self, item: Option<usize>) -> Option<(usize, Vec<Sector>)> {
        self.place.with(|place| {
            place.items.iter().find_map(|(id, drawn)| match drawn {
                Some(Drawn::Sectors(sectors)) if item.is_none_or(|item| item == *id) => Some((*id, sectors.clone())),
                _ => None,
            })
        })
    }

    /// Valeur de l'axe sous la bulle.
    pub fn active_label(self) -> Option<ChartValue> {
        if self.is_item_based() {
            return None;
        }
        let index = self.active_index()?;
        let main = self.spec.with(Spec::main_axis);
        self.place.with(|place| Self::stops(place, main).get(index).map(|tick| tick.value.clone()))
    }

    /// Ligne de données sous la bulle : la première qui porte la valeur de l'axe.
    pub fn active_row(self) -> Option<ChartRow> {
        let index = self.active_index()?;
        let label = self.active_label();
        self.spec.with(|spec| {
            let key = spec.axes[spec.main_axis()].as_ref().and_then(|axis| axis.key.clone());
            match key.zip(label) {
                Some((key, label)) => spec.data.iter().find(|row| row.get(&key) == label).cloned(),
                None => spec.data.get(index).cloned(),
            }
        })
    }

    /// Point visé par la bulle active.
    pub fn active_point(self) -> Option<Point> {
        let active = self.active.get()?;
        active.at.or_else(|| self.resting_point(active.index?))
    }

    /// Point d'une bulle ouverte sans souris.
    fn resting_point(self, index: usize) -> Option<Point> {
        if self.is_item_based() {
            return self.sectors(None)?.1.get(index).map(Sector::middle);
        }
        let (layout, main, size) = self.spec.with(|spec| (spec.layout, spec.main_axis(), [spec.width, spec.height]));
        self.place.with(|place| {
            let at = Self::stops(place, main).get(index)?.at;
            Some(match layout {
                Layout::Horizontal => Point { x: at, y: (place.area.top + size[1]) / 2.0 },
                _ => Point { x: (place.area.left + size[0]) / 2.0, y: at },
            })
        })
    }

    /// Suit la souris sur l'élément `index` d'une série.
    pub fn enter_item(self, item: usize, index: usize, at: Point) {
        self.pointer.set(Active { on: true, index: Some(index), at: Some(at), turn: None, item: Some(item) });
    }

    pub fn leave(self) {
        if self.pointer.with_untracked(|pointer| pointer.on) {
            self.pointer.update(|pointer| pointer.on = false);
        }
    }

    /// Place de la bulle pour un point du dessin.
    fn find(self, x: f64, y: f64) -> Option<Active> {
        let spec = self.spec.get_untracked();
        self.place.with_untracked(|place| {
            let main = spec.main_axis();
            let stops = Self::stops(place, main);
            let found = |index: usize, at: Point, turn: Option<[f64; 2]>| Active {
                on: true,
                index: Some(index),
                at: Some(at),
                turn,
                item: None,
            };
            if !spec.is_polar() {
                let area = &place.area;
                let inside =
                    x >= area.left && x <= area.left + area.width && y >= area.top && y <= area.top + area.height;
                let tick = nearest(stops, if main == 0 { x } else { y }).filter(|_| inside)?;
                let at = if main == 0 { Point { x: tick.at, y } } else { Point { x, y: tick.at } };
                return Some(found(tick.index, at, None));
            }
            let circle = &place.polar;
            let (radius, angle) = turn_at(x - circle.cx, y - circle.cy, [circle.start_angle, circle.end_angle])?;
            if radius < circle.inner_radius || radius > circle.outer_radius {
                return None;
            }
            let full = ((circle.end_angle - circle.start_angle).abs() - 360.0).abs() <= 1e-6;
            let tick = if main == 1 {
                nearest(stops, radius)
            } else if full && stops.len() > 1 {
                nearest_on_circle(stops, angle, circle.end_angle - circle.start_angle)
            } else {
                nearest(stops, angle)
            }?;
            let (radius, angle) = if main == 1 { (tick.at, angle) } else { (radius, tick.at) };
            Some(found(tick.index, polar(circle.cx, circle.cy, radius, angle), Some([radius, angle])))
        })
    }

    fn follow(self, x: f64, y: f64) {
        match self.find(x, y) {
            Some(active) => self.pointer.set(active),
            None => self.leave(),
        }
    }

    fn focus(self) {
        let (on, index) = self.keyboard.with_untracked(|keyboard| (keyboard.on, keyboard.index));
        if !on && index.is_none() {
            self.rest_on(0);
        }
    }

    fn rest_on(self, index: usize) {
        let at = untrack(|| self.resting_point(index));
        self.keyboard.set(Active { on: true, index: Some(index), at, turn: None, item: None });
    }

    fn blur(self) {
        // Absent quand le graphique quitte la page avec le focus.
        if self.keyboard.try_with_untracked(|keyboard| keyboard.on) == Some(true) {
            self.keyboard.update(|keyboard| keyboard.on = false);
        }
    }

    fn press(self, key: &str) {
        let keyboard = self.keyboard.get_untracked();
        let step = match key {
            "ArrowRight" => 1,
            "ArrowLeft" => -1,
            "Enter" => {
                if let Some(index) = keyboard.index {
                    self.rest_on(index);
                    self.keyboard.update(|now| now.on = !keyboard.on);
                }
                return;
            }
            _ => return,
        };
        let step = if self.spec.with_untracked(|spec| spec.goes_back()) { -step } else { step };
        let count = untrack(|| match self.is_item_based() {
            true => self.sectors(None).map_or(0, |(_, sectors)| sectors.len()),
            false => self.spec.with(|spec| spec.data.len()),
        });
        let next = match keyboard.index {
            Some(index) => index.checked_add_signed(step),
            None if step > 0 => Some(0),
            None => count.checked_sub(1),
        };
        if let Some(next) = next.filter(|next| *next < count) {
            self.rest_on(next);
        }
    }
}

/// Graduation la plus proche d'une position.
fn nearest(stops: &[Tick], at: f64) -> Option<&Tick> {
    let mut sorted: Vec<&Tick> = stops.iter().collect();
    sorted.sort_by(|a, b| a.at.total_cmp(&b.at));
    let next = sorted.windows(2).position(|pair| at <= (pair[0].at + pair[1].at) / 2.0);
    next.map(|i| sorted[i]).or(sorted.last().copied())
}

/// Graduation la plus proche d'un angle sur un cercle complet, où la dernière touche la première.
fn nearest_on_circle(stops: &[Tick], angle: f64, whole: f64) -> Option<&Tick> {
    let count = stops.len();
    (0..count).map(|i| (&stops[i], stops[(i + count - 1) % count].at, stops[(i + 1) % count].at)).find_map(
        |(tick, before, after)| {
            let cur = tick.at;
            let between = |a: f64, b: f64| [a.min(b), a.max(b)];
            let hit = if sign(cur - before) == sign(after - cur) {
                let [low, high] = between(before, after);
                angle > (low + cur) / 2.0 && angle <= (high + cur) / 2.0
            } else {
                let (near, far) = if sign(after - cur) == sign(whole) {
                    let turned = cur + whole;
                    (after, between(turned, (turned + before) / 2.0))
                } else {
                    let turned = after + whole;
                    (before, between(cur, (turned + cur) / 2.0))
                };
                let near = between(cur, (near + cur) / 2.0);
                (angle > near[0] && angle <= near[1]) || (angle >= far[0] && angle <= far[1])
            };
            hit.then_some(tick)
        },
    )
}

/// Rayon et angle d'un point autour du centre, ramenés dans l'arc.
fn turn_at(x: f64, y: f64, [start, end]: [f64; 2]) -> Option<(f64, f64)> {
    let radius = x.hypot(y);
    if radius == 0.0 {
        return None;
    }
    let mut angle = (x / radius).acos().to_degrees();
    if y > 0.0 {
        angle = 360.0 - angle;
    }
    let turns = (start / 360.0).floor().min((end / 360.0).floor()) * 360.0;
    let (low, high) = ((start - turns).min(end - turns), (start - turns).max(end - turns));
    while angle > high {
        angle -= 360.0;
    }
    while angle < low {
        angle += 360.0;
    }
    (angle <= high).then_some((radius, angle + turns))
}

/// Position d'un point de la page dans le dessin, même agrandi ou réduit par une transformation.
fn inside(wrapper: &HtmlElement, x: f64, y: f64) -> (f64, f64) {
    let rect = wrapper.get_bounding_client_rect();
    let scale = |shown: f64, real: i32| if real > 0 { shown / f64::from(real) } else { 1.0 };
    let (across, down) = (scale(rect.width(), wrapper.offset_width()), scale(rect.height(), wrapper.offset_height()));
    (js_round((x - rect.left()) / across), js_round((y - rect.top()) / down))
}

/// Prépare un graphique et le rend accessible à ses enfants.
pub(crate) fn surface(setup: Setup, children: Children) -> AnyView {
    let on_mouse_leave = setup.on_mouse_leave;
    let chart = Chart::new(setup);
    provide_context(chart);
    let mounted = RwSignal::new(false);
    // Le dessin n'existe que dans la page : il dépend de la taille du conteneur et de celle des textes.
    Effect::new(move || mounted.set(true));
    let children = Arc::new(Mutex::new(Some(children)));
    let size = move || chart.spec.with(|spec| (spec.width, spec.height));

    let wrapper = NodeRef::<leptos::html::Div>::new();
    let request = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let cancel = move || {
        if let Some(request) = request.try_update_value(Option::take).flatten() {
            request.cancel();
        }
    };
    if in_browser() {
        on_cleanup(cancel);
    }
    let follow = move |x: f64, y: f64| {
        if chart.is_item_based() {
            return;
        }
        let Some((x, y)) = wrapper.get_untracked().map(|wrapper| inside(&wrapper, x, y)) else { return };
        cancel();
        // Une mise à jour par image suffit, quel que soit le nombre de mouvements.
        request.set_value(request_animation_frame_with_handle(move || chart.follow(x, y)).ok());
    };
    let on_mouse = move |ev: MouseEvent| follow(ev.client_x().into(), ev.client_y().into());
    let on_touch = move |ev: TouchEvent| {
        let Some(touch) = ev.touches().item(0) else { return };
        let (x, y) = (f64::from(touch.client_x()), f64::from(touch.client_y()));
        follow(x, y);
        if chart.is_item_based() {
            touch_item(chart, x, y);
        }
    };
    view! {
        <div
            node_ref=wrapper
            class="recharts-wrapper"
            style=move || {
                let (width, height) = size();
                format!("position:relative;cursor:default;width:{}px;height:{}px", js(width), js(height))
            }
            {..custom_attribute("width", move || js(size().0))}
            {..custom_attribute("height", move || js(size().1))}
            on:mouseenter=on_mouse
            on:mousemove=on_mouse
            on:mouseleave=move |_| {
                cancel();
                chart.leave();
                if let Some(on_mouse_leave) = on_mouse_leave {
                    on_mouse_leave.run(());
                }
            }
            on:touchmove=on_touch
            on:focusin=move |_| chart.focus()
            on:focusout=move |_| chart.blur()
            on:keydown=move |ev: KeyboardEvent| chart.press(&ev.key())
        >
            {move || {
                let children = mounted.get().then(|| children.lock().ok()?.take())??;
                Some(drawing(chart, children))
            }}
        </div>
    }
    .into_any()
}

/// Part d'un camembert sous le doigt.
fn touch_item(chart: Chart, x: f64, y: f64) {
    let under = document().element_from_point(x as f32, y as f32);
    let index = |el: Element| el.get_attribute("data-recharts-item-index")?.parse::<usize>().ok();
    let Some(index) = under.and_then(index) else { return };
    let Some((item, sectors)) = untrack(|| chart.sectors(None)) else { return };
    if let Some(sector) = sectors.get(index) {
        chart.enter_item(item, index, sector.middle());
    }
}

fn drawing(chart: Chart, children: Children) -> AnyView {
    // Les enfants s'inscrivent dans le graphique en se créant : ils passent donc avant ses couches.
    let children = children();
    let width = move || chart.spec.with(|spec| js(spec.width));
    let height = move || chart.spec.with(|spec| js(spec.height));
    let PolarSpec { cx, cy, .. } = untrack(|| chart.spec.with(|spec| spec.polar));
    let center = |size: ChartSize| chart.is_polar().then(|| written(size));
    let clip = move || {
        let area = chart.place.with(|place| place.area);
        let paint = ChartPaint::new().attr("x", area.left).attr("y", area.top);
        svg::rect().add_any_attr(paint.attr("height", area.height).attr("width", area.width))
    };
    let clip = svg::defs().child(svg::clipPath().attr("id", format!("recharts{}-clip", chart.id)).child(clip));
    let drawing = svg::svg()
        .attr("cx", center(cx))
        .attr("cy", center(cy))
        .attr("role", "application")
        .attr("tabindex", "0")
        .attr("class", "recharts-surface")
        .attr("width", width)
        .attr("height", height)
        .attr("viewBox", move || format!("0 0 {} {}", width(), height()))
        .attr("style", "width:100%;height:100%;display:block")
        .child((
            svg::title(),
            svg::desc(),
            BELOW.map(|n| stratum(chart, n)).collect_view(),
            clip,
            children,
            ABOVE.map(|n| stratum(chart, n)).collect_view(),
        ));
    (stack(chart, layer::PAGE), drawing).into_any()
}

fn written(size: ChartSize) -> String {
    match size {
        ChartSize::Px(n) => js(n),
        ChartSize::Percent(n) => format!("{}%", js(n)),
    }
}

fn stratum(chart: Chart, n: i32) -> AnyView {
    let paint = ChartPaint::new().attr("tabindex", -1).attr("class", format!("recharts-zIndex-layer_{n}"));
    svg::g().add_any_attr(paint).child(stack(chart, n)).into_any()
}

fn stack(chart: Chart, n: i32) -> AnyView {
    let each = move || chart.layers.with(|all| all.iter().filter(|one| one.layer == n).cloned().collect::<Vec<_>>());
    view! { <For each key=|one| one.id children=|one| (one.view)() /> }.into_any()
}

/// Groupe `<g class="recharts-layer …">`, l'unité de structure de Recharts.
pub(crate) fn group(class: &'static str, children: impl IntoView + 'static) -> AnyView {
    let class = if class.is_empty() { "recharts-layer".to_string() } else { format!("recharts-layer {class}") };
    svg::g().attr("class", class).child(children.into_any()).into_any()
}
