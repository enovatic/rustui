//! Parts de camembert, barres radiales et radar, d'après Recharts (MIT).

use super::bar::row_paint;
use super::curve::{Trace, active_dot, dots, trace};
use super::layout::{BarSpec, ChartSize, Drawn, ItemKind, PieSpec, Sector, Spot};
use super::motion::{Frame, Timing, animate};
use super::paint::{ChartPaint, ChartPart};
use super::path::{Point, SectorShape, polar, polygon, sign};
use super::surface::{Chart, Series, group, layer, next_id};
use super::value::{ChartRow, interpolate, js};
use leptos::prelude::*;
use leptos::svg;
use std::sync::{Arc, Mutex};

type Sectors = Vec<Sector>;

fn sectors_of(chart: Chart, id: usize, corner: f64) -> Signal<Option<Sectors>> {
    let drawn = chart.drawn(id);
    Signal::derive(move || match drawn.get()? {
        Drawn::Sectors(mut sectors) => {
            for sector in &mut sectors {
                sector.shape.corner_radius = corner;
                if let Some(track) = &mut sector.track {
                    track.corner_radius = corner;
                }
            }
            Some(sectors)
        }
        _ => None,
    })
}

/// Parts d'une image de l'animation : elles s'ouvrent l'une après l'autre, sans se recouvrir.
fn open(Frame { from, to, t }: &Frame<Sectors>) -> Sectors {
    let mut angle = to.first().map_or(0.0, |first| first.shape.start_angle);
    let each = |(i, sector): (usize, &Sector)| {
        let wide = |shape: &SectorShape| shape.end_angle - shape.start_angle;
        let old = from.as_ref().and_then(|from| from.get(i)).map_or(0.0, |old| wide(&old.shape));
        let start = angle + if i > 0 { sector.padding } else { 0.0 };
        angle = start + interpolate(old, wide(&sector.shape), *t);
        Sector { shape: SectorShape { start_angle: start, end_angle: angle, ..sector.shape }, ..sector.clone() }
    };
    to.iter().enumerate().map(each).collect()
}

/// Barres radiales d'une image : chacune tourne depuis son origine, ou depuis son dernier angle.
fn turn(Frame { from, to, t }: &Frame<Sectors>) -> Sectors {
    if *t >= 1.0 {
        return to.clone();
    }
    let each = |(i, sector): (usize, &Sector)| {
        let mut sector = sector.clone();
        let shape = &mut sector.shape;
        match from.as_ref().and_then(|from| from.get(i)) {
            Some(old) => {
                shape.start_angle = interpolate(old.shape.start_angle, shape.start_angle, *t);
                shape.end_angle = interpolate(old.shape.end_angle, shape.end_angle, *t);
            }
            None => shape.end_angle = interpolate(shape.start_angle, shape.end_angle, *t),
        }
        sector
    };
    to.iter().enumerate().map(each).collect()
}

fn draw_sector(shape: &SectorShape, class: &'static str, paint: ChartPaint) -> Option<AnyView> {
    let d = shape.path()?;
    let paint = paint.attr("cx", shape.cx).attr("cy", shape.cy).attr("class", class);
    Some(svg::path().add_any_attr(paint.attr("d", d)).into_any())
}

/// Parts d'un [`PieChart`](super::PieChart).
///
/// Chaque ligne donne une part ; sa case `fill` en fixe la couleur.
#[component]
pub fn Pie(
    /// Une ligne par part.
    #[prop(into)]
    data: Signal<Vec<ChartRow>>,
    #[prop(into)] data_key: String,
    /// Clé des noms, pour la légende et l'infobulle.
    #[prop(into, default = "name".into())]
    name_key: String,
    #[prop(into, default = "50%".into())] cx: ChartSize,
    #[prop(into, default = "50%".into())] cy: ChartSize,
    /// Rayon du trou : un anneau dès qu'il n'est pas nul.
    #[prop(into, default = 0.into())]
    inner_radius: ChartSize,
    #[prop(into, default = "80%".into())] outer_radius: ChartSize,
    #[prop(into, default = 0.0)] start_angle: f64,
    #[prop(into, default = 360.0)] end_angle: f64,
    /// Écart entre les parts, en degrés.
    #[prop(into, optional)]
    padding_angle: f64,
    /// Ouverture minimale d'une part, en degrés.
    #[prop(into, optional)]
    min_angle: f64,
    #[prop(into, optional)] corner_radius: f64,
    /// Couleur des parts qui n'en ont pas.
    #[prop(into, default = "#808080".into())]
    fill: String,
    /// Couleur d'une part d'après sa ligne. Elle l'emporte sur la case `fill`.
    #[prop(into, optional)]
    cell_fill: Option<Callback<ChartRow, String>>,
    #[prop(into, default = "#fff".into())] stroke: String,
    #[prop(into, optional)] stroke_width: Option<f64>,
    /// Forme de la part survolée.
    #[prop(into, optional)]
    active_shape: Option<Callback<SectorShape, SectorShape>>,
    #[prop(into, optional)] hide: Signal<bool>,
    #[prop(default = true)] in_legend: bool,
    #[prop(default = true)] in_tooltip: bool,
    #[prop(default = true)] animated: bool,
    /// Autres attributs des parts.
    #[prop(optional)]
    paint: ChartPaint,
    /// Contenu posé avec les parts, par exemple un [`ChartLabel`](super::ChartLabel).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let chart = Chart::expect("Pie");
    let id = next_id();
    let color = fill.clone();
    let kind = move || {
        let mut rows = data.get();
        if let Some(cell_fill) = cell_fill {
            for row in &mut rows {
                *row = row.with("fill", cell_fill.run(row.clone()).into());
            }
        }
        ItemKind::Pie(PieSpec {
            name_key: name_key.clone(),
            data: rows,
            cx,
            cy,
            inner: inner_radius,
            outer: outer_radius,
            start: start_angle,
            end: end_angle,
            min_angle,
            padding: padding_angle,
            corner: corner_radius,
        })
    };
    chart.add_series(Series {
        id,
        key: data_key,
        kind: Arc::new(kind),
        stack: None,
        connect: false,
        hide,
        name: None,
        color: Some(color),
        in_legend,
        in_tooltip,
    });
    let paint = ChartPaint::new().fill(fill).stroke(stroke).maybe("stroke-width", stroke_width).merge(&paint);
    let target = sectors_of(chart, id, corner_radius);
    let frame = animate(target, Timing { on: animated, begin: 400.0, duration: 1500.0 }, open);
    let now = Memo::new(move |_| frame.with(|frame| frame.as_ref().map(open)).unwrap_or_default());
    let visible = Memo::new(move |_| now.with(|sectors| !sectors.is_empty()));
    let active = Memo::new(move |_| {
        let active = chart.active.get()?;
        active.index.filter(|_| active.item.is_none_or(|item| item == id))
    });
    let children = Arc::new(Mutex::new(children));
    chart.draw(layer::AREA, move || {
        let paint = paint.clone();
        let sectors = move || {
            let active = active.get();
            let sectors = now.get();
            let many = sectors.len() > 1;
            let each = sectors.into_iter().enumerate().map(|(i, sector)| {
                let Sector { shape, name, row, .. } = &sector;
                let on = active == Some(i);
                let shape = active_shape.filter(|_| on).map_or(*shape, |active| active.run(*shape));
                let own = ChartPaint::new().attr("name", name.to_string()).merge(&row_paint(row));
                let own = paint.clone().merge(&own).attr("tabindex", -1).attr("data-recharts-item-index", i as i32);
                let own = own.attr("data-recharts-item-id", format!("recharts-pie-{id}"));
                // Au tout début, une part encore fermée au départ n'est pas dessinée.
                let closed = many && sector.shape.start_angle == 0.0 && sector.shape.end_angle == 0.0;
                let path = draw_sector(&shape, "recharts-sector", own).filter(|_| !closed);
                let class = if on { "recharts-active-shape" } else { "recharts-shape" };
                let part = ChartPaint::new().attr("class", "recharts-layer recharts-pie-sector").attr("tabindex", -1);
                let enter = move |_| {
                    let at = target.with_untracked(|target| target.as_ref()?.get(i).map(Sector::middle));
                    if let Some(at) = at {
                        chart.enter_item(id, i, at);
                    }
                };
                svg::g()
                    .add_any_attr(part)
                    .child(group(class, path))
                    .on(leptos::ev::mouseenter, enter)
                    .on(leptos::ev::mouseleave, move |_| chart.leave())
            });
            each.collect_view()
        };
        let inside = children.lock().ok().and_then(|mut children| children.take()).map(|children| children());
        let whole = ChartPaint::new().attr("class", "recharts-layer recharts-pie").attr("tabindex", 0);
        let parts = move || visible.get().then(|| group("", sectors.clone()));
        svg::g().add_any_attr(whole).child((parts, inside)).into_any()
    });
}

/// Place du texte d'une barre radiale, écrit le long de son arc.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArcLabel {
    #[default]
    InsideStart,
    InsideEnd,
    End,
}

/// Barres d'un [`RadialBarChart`](super::RadialBarChart), une par ligne. La case `fill` colore la sienne.
#[component]
pub fn RadialBar(
    /// Clé des valeurs.
    #[prop(into)]
    data_key: String,
    #[prop(into, optional)] name: Option<String>,
    #[prop(into, optional)] fill: Option<String>,
    #[prop(into, optional)] corner_radius: f64,
    /// Piste complète derrière chaque barre.
    #[prop(into, default = false.into())]
    background: ChartPart,
    /// Valeur écrite sur chaque barre.
    #[prop(into, default = false.into())]
    label: ChartPart,
    #[prop(optional)] label_position: ArcLabel,
    #[prop(into, optional)] stack_id: Option<String>,
    #[prop(into, optional)] bar_size: Option<ChartSize>,
    #[prop(into, optional)] max_bar_size: Option<f64>,
    #[prop(into, optional)] min_point_size: f64,
    #[prop(into, optional)] hide: Signal<bool>,
    #[prop(default = true)] in_legend: bool,
    #[prop(default = true)] in_tooltip: bool,
    #[prop(default = true)] animated: bool,
    /// Autres attributs des barres.
    #[prop(optional)]
    paint: ChartPaint,
) -> impl IntoView {
    let chart = Chart::expect("RadialBar");
    let id = next_id();
    let bar = BarSpec { size: bar_size, max_size: max_bar_size, min_point: min_point_size, custom: false };
    chart.add_series(Series {
        id,
        key: data_key,
        kind: Arc::new(move || ItemKind::Radial(bar.clone())),
        stack: stack_id,
        connect: false,
        hide,
        name,
        color: fill.clone(),
        in_legend,
        in_tooltip,
    });
    let paint = ChartPaint::new().maybe("fill", fill).merge(&paint);
    let target = sectors_of(chart, id, corner_radius);
    let frame = animate(target, Timing { on: animated, begin: 0.0, duration: 1500.0 }, turn);
    let now = Memo::new(move |_| frame.with(|frame| frame.as_ref().map(turn)).unwrap_or_default());
    let visible = Memo::new(move |_| target.with(Option::is_some));

    let has_track = background.paint().is_some();
    if let Some(track) = background.paint().cloned() {
        chart.draw(layer::TRACK, move || {
            let track = track.clone();
            let tracks = move || {
                let tracks = target.get().unwrap_or_default().into_iter().filter_map(|sector| {
                    let paint = row_paint(&sector.row).fill("#eee").merge(&track);
                    let class = "recharts-sector recharts-radial-bar-background-sector";
                    Some(group("recharts-shape", draw_sector(&sector.track?, class, paint)?))
                });
                tracks.collect_view()
            };
            tracks.into_any()
        });
    }
    chart.draw(layer::BAR, move || {
        let paint = paint.clone();
        let bars = move || {
            let bars = now.get().into_iter().filter_map(|sector| {
                let paint = paint.clone().merge(&row_paint(&sector.row));
                let class = "recharts-sector recharts-radial-bar-sector";
                Some(group("recharts-shape", draw_sector(&sector.shape, class, paint)?))
            });
            bars.collect_view()
        };
        let parts = move || {
            let track = has_track.then(|| group("recharts-radial-bar-background", ()));
            (track, group("recharts-radial-bar-sectors", bars.clone()))
        };
        (move || visible.get().then(|| group("recharts-area", parts()))).into_any()
    });

    let Some(label) = label.paint().cloned() else { return };
    let still = Memo::new(move |_| frame.with(|frame| frame.as_ref().is_some_and(|frame| frame.t >= 1.0)));
    chart.draw(layer::LABEL, move || {
        let label = label.clone();
        let texts = move || {
            let texts = target.get().unwrap_or_default().into_iter().map(|sector| {
                let name = format!("recharts-radial-line-{}", next_id());
                let own = label
                    .clone()
                    .attr("dominant-baseline", "central")
                    .attr("class", "recharts-radial-bar-label")
                    .attr("angle", 0)
                    .attr("offset", 5);
                let path = svg::path().attr("id", name.clone()).attr("d", arc(&sector.shape, label_position));
                let text = svg::textPath().attr("href", format!("#{name}")).child(sector.value.to_string());
                svg::text().add_any_attr(own).child((svg::defs().child(path), text))
            });
            texts.collect_view()
        };
        (move || still.get().then(|| group("recharts-label-list", texts.clone()))).into_any()
    });
}

/// Arc sur lequel s'écrit la valeur d'une barre radiale.
fn arc(shape: &SectorShape, position: ArcLabel) -> String {
    let radius = (shape.inner_radius + shape.outer_radius) / 2.0;
    let delta = shape.end_angle - shape.start_angle;
    let way = if delta >= 0.0 { 1.0 } else { -1.0 };
    let (angle, clockwise) = match position {
        ArcLabel::InsideStart => (shape.start_angle + way * 5.0, false),
        ArcLabel::InsideEnd => (shape.end_angle - way * 5.0, true),
        ArcLabel::End => (shape.end_angle + way * 5.0, false),
    };
    let onward = if sign(delta) <= 0.0 { clockwise } else { !clockwise };
    let start = polar(shape.cx, shape.cy, radius, angle);
    let end = polar(shape.cx, shape.cy, radius, angle + if onward { 359.0 } else { -359.0 });
    let (r, sweep) = (js(radius), u8::from(!onward));
    format!("M{},{}\n    A{r},{r},0,1,{sweep},\n    {},{}", js(start.x), js(start.y), js(end.x), js(end.y))
}

/// Série d'un [`RadarChart`](super::RadarChart).
#[component]
pub fn Radar(
    /// Clé des valeurs. Elle nomme aussi la série.
    #[prop(into)]
    data_key: String,
    #[prop(into, optional)] name: Option<String>,
    #[prop(into, optional)] fill: Option<String>,
    #[prop(into, optional)] fill_opacity: Option<f64>,
    #[prop(into, optional)] stroke: Option<String>,
    #[prop(into, optional)] stroke_width: Option<f64>,
    #[prop(into, default = false.into())] dot: ChartPart,
    /// Point de la valeur survolée.
    #[prop(into, default = true.into())]
    active_dot: ChartPart,
    #[prop(into, optional)] hide: Signal<bool>,
    #[prop(default = true)] in_legend: bool,
    #[prop(default = true)] in_tooltip: bool,
    #[prop(default = true)] animated: bool,
    /// Autres attributs du polygone.
    #[prop(optional)]
    paint: ChartPaint,
) -> impl IntoView {
    let chart = Chart::expect("Radar");
    let id = next_id();
    let color = stroke.clone().filter(|stroke| stroke != "none").or_else(|| fill.clone());
    chart.add_series(Series {
        id,
        key: data_key,
        kind: Arc::new(|| ItemKind::Radar),
        stack: None,
        connect: false,
        hide,
        name: name.clone(),
        color: color.clone(),
        in_legend,
        in_tooltip,
    });
    let paint = ChartPaint::new()
        .maybe("fill", fill)
        .maybe("fill-opacity", fill_opacity)
        .maybe("stroke", stroke)
        .maybe("stroke-width", stroke_width)
        .maybe("name", name)
        .merge(&paint);
    let target = trace(chart.drawn(id));
    let frame = animate(target, Timing { on: animated, begin: 0.0, duration: 1500.0 }, spread);
    let now = Memo::new(move |_| frame.with(|frame| frame.as_ref().map(spread)).unwrap_or_default());
    let visible = Memo::new(move |_| frame.with(Option::is_some));
    let shape_paint = paint.clone();
    chart.draw(layer::AREA, move || {
        let paint = shape_paint.clone();
        let shape = move || {
            let points: Vec<Point> = now.with(|trace| trace.spots.iter().filter_map(|spot| spot.at).collect());
            let paint = paint.clone().attr("id", format!("recharts-radar-{id}")).attr("class", "recharts-polygon");
            svg::path().add_any_attr(paint.attr("d", polygon(&points)))
        };
        let whole = move || group("recharts-radar", group("recharts-radar-polygon", shape.clone()));
        (move || visible.get().then(&whole)).into_any()
    });
    dots(chart, now, dot, move || paint.clone(), ["recharts-radar-dots", "recharts-radar-dot"]);
    self::active_dot(chart, target, active_dot, color.unwrap_or_else(|| "none".into()));
}

/// Points d'une image du radar : ils s'écartent du centre, ou de leur dernière place.
fn spread(Frame { from, to, t }: &Frame<Trace>) -> Trace {
    if *t >= 1.0 {
        return to.clone();
    }
    let ratio = from.as_ref().map_or(1.0, |from| from.spots.len() as f64 / to.spots.len() as f64);
    let each = |(i, spot): (usize, &Spot)| {
        let old = from.as_ref().and_then(|from| from.spots.get((i as f64 * ratio).floor() as usize)?.at);
        let old = old.unwrap_or(spot.base);
        let at = spot.at.map(|at| Point { x: interpolate(old.x, at.x, *t), y: interpolate(old.y, at.y, *t) });
        Spot { at, ..spot.clone() }
    };
    Trace { spots: to.spots.iter().enumerate().map(each).collect(), bases: false }
}
