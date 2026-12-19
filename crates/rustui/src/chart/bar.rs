//! Barres, d'après Recharts (MIT).

use super::layout::{BarShape, BarSpec, ChartSize, Drawn, ItemKind};
use super::motion::{Frame, Timing, animate};
use super::paint::{ChartPaint, ChartPart};
use super::path::{BarRadius, rectangle};
use super::surface::{Chart, ChartView, Series, group, layer, next_id};
use super::value::{ChartRow, interpolate, round4};
use leptos::prelude::*;
use leptos::svg;
use std::sync::Arc;

type Shapes = Vec<BarShape>;

/// Série de barres d'un [`BarChart`](super::BarChart) ou d'un [`ComposedChart`](super::ComposedChart).
#[component]
pub fn Bar(
    /// Clé des valeurs. Elle nomme aussi la série.
    #[prop(into)]
    data_key: String,
    #[prop(into, optional)] name: Option<String>,
    #[prop(into, optional)] fill: Option<String>,
    #[prop(into, optional)] stroke: Option<String>,
    #[prop(into, optional)] stroke_width: Option<f64>,
    /// Rayon des coins : un pour tous, ou `[4, 4, 0, 0]` depuis le coin haut gauche.
    #[prop(into, optional)]
    radius: BarRadius,
    /// Les séries de même nom s'empilent.
    #[prop(into, optional)]
    stack_id: Option<String>,
    #[prop(into, optional)] bar_size: Option<ChartSize>,
    #[prop(into, optional)] max_bar_size: Option<f64>,
    /// Longueur minimale d'une barre, pour que les petites valeurs restent visibles.
    #[prop(into, optional)]
    min_point_size: f64,
    /// Piste derrière chaque barre.
    #[prop(into, default = false.into())]
    background: ChartPart,
    /// Dessin d'une barre, à la place du rectangle.
    #[prop(into, optional)]
    shape: Option<ChartView<BarShape>>,
    #[prop(into, optional)] hide: Signal<bool>,
    #[prop(default = true)] in_legend: bool,
    #[prop(default = true)] in_tooltip: bool,
    #[prop(default = true)] animated: bool,
    /// Autres attributs des rectangles.
    #[prop(optional)]
    paint: ChartPaint,
) -> impl IntoView {
    let chart = Chart::expect("Bar");
    let id = next_id();
    let bar = BarSpec { size: bar_size, max_size: max_bar_size, min_point: min_point_size, custom: shape.is_some() };
    chart.add_series(Series {
        id,
        key: data_key,
        kind: Arc::new(move || ItemKind::Bar(bar.clone())),
        stack: stack_id,
        connect: false,
        hide,
        name: name.clone(),
        color: fill.clone(),
        in_legend,
        in_tooltip,
    });
    let paint = ChartPaint::new()
        .maybe("fill", fill)
        .maybe("stroke", stroke)
        .maybe("stroke-width", stroke_width)
        .maybe("name", name)
        .merge(&paint);
    let color = paint.get("fill").unwrap_or_default().to_string();

    let drawn = chart.drawn(id);
    let target = Signal::derive(move || match drawn.get()? {
        Drawn::Bars(mut bars) => {
            for bar in &mut bars {
                bar.fill = bar.row.text("fill").unwrap_or_else(|| color.clone());
            }
            Some(bars)
        }
        _ => None,
    });
    let horizontal = chart.is_horizontal();
    let shown = move |frame: &Frame<Shapes>| step(frame, horizontal);
    let frame = animate(target, Timing { on: animated, begin: 0.0, duration: 400.0 }, shown);
    let bars = Memo::new(move |_| frame.with(|frame| frame.as_ref().map(shown)).unwrap_or_default());

    let track = background.paint().cloned();
    if let Some(track) = track {
        chart.draw(layer::TRACK, move || {
            let (track, paint) = (track.clone(), ChartPaint::new().fill("#eee"));
            let tracks = move || {
                let area = chart.place.with(|place| place.area);
                let tracks = target.get().unwrap_or_default().into_iter().map(|bar| {
                    let (x, y, width, height) = if horizontal {
                        (bar.x, area.top, bar.width, area.height)
                    } else {
                        (area.left, bar.y, area.width, bar.height)
                    };
                    let paint = paint.clone().merge(&track);
                    group("recharts-inactive-bar", rect(x, y, width, height, BarRadius::default(), paint))
                });
                tracks.collect_view()
            };
            tracks.into_any()
        });
    }

    chart.draw(layer::BAR, move || {
        let (shape, paint) = (shape.clone(), paint.clone());
        let each = move |of: AnyView| group("recharts-bar-rectangle", group("recharts-inactive-bar", of));
        let bars = match shape {
            // Une forme garde son état tant que sa barre ne bouge pas.
            Some(shape) => {
                let key = |bar: &BarShape| (bar.index, [bar.x, bar.y, bar.width, bar.height].map(f64::to_bits));
                view! { <For each=move || bars.get() key children=move |bar| each(shape.draw(bar)) /> }.into_any()
            }
            None => {
                let rects = move || {
                    let rects = bars.get().into_iter().map(|bar| {
                        let paint = paint.clone().merge(&row_paint(&bar.row));
                        each(rect(bar.x, bar.y, bar.width, bar.height, radius, paint))
                    });
                    rects.collect_view()
                };
                rects.into_any()
            }
        };
        let name =
            ChartPaint::new().attr("class", "recharts-layer recharts-bar").attr("id", format!("recharts-bar-{id}"));
        svg::g().add_any_attr(name).child(group("recharts-bar-rectangles", group("", bars))).into_any()
    });
}

/// Attributs portés par une ligne de données.
pub(crate) fn row_paint(row: &ChartRow) -> ChartPaint {
    ["fill", "stroke", "name"].into_iter().fold(ChartPaint::new(), |paint, key| paint.maybe(key, row.text(key)))
}

fn rect(x: f64, y: f64, width: f64, height: f64, radius: BarRadius, paint: ChartPaint) -> AnyView {
    if width == 0.0 || height == 0.0 {
        return ().into_any();
    }
    let size = match radius {
        BarRadius::Same(radius) => Some(radius),
        BarRadius::Corners(_) => None,
    };
    let place = ChartPaint::new().attr("x", round4(x)).attr("y", round4(y));
    let place = place.attr("width", round4(width)).attr("height", round4(height)).maybe("radius", size);
    let paint = paint.merge(&place).attr("class", "recharts-rectangle");
    svg::path().add_any_attr(paint.attr("d", rectangle(x, y, width, height, radius))).into_any()
}

/// Barres d'une image de l'animation : elles poussent depuis l'axe, ou glissent depuis leur dernière place.
fn step(Frame { from, to, t }: &Frame<Shapes>, horizontal: bool) -> Shapes {
    if *t >= 1.0 {
        return to.clone();
    }
    let t = *t;
    let each = |(i, bar): (usize, &BarShape)| {
        let mut bar = bar.clone();
        match from.as_ref().and_then(|from| from.get(i)) {
            Some(old) => {
                bar.x = interpolate(old.x, bar.x, t);
                bar.y = interpolate(old.y, bar.y, t);
                bar.width = interpolate(old.width, bar.width, t);
                bar.height = interpolate(old.height, bar.height, t);
            }
            None if horizontal => {
                bar.height = interpolate(0.0, bar.height, t);
                bar.y = interpolate(bar.start, bar.y, t);
            }
            None => {
                bar.width = interpolate(0.0, bar.width, t);
                bar.x = interpolate(bar.start, bar.x, t);
            }
        }
        bar
    };
    to.iter().enumerate().map(each).collect()
}
