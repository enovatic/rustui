//! Axes et quadrillage des graphiques circulaires, d'après Recharts (MIT).

use super::layout::{AxisBound, AxisSpec, AxisType, PolarBox, Tick};
use super::paint::{ChartPaint, ChartPart};
use super::path::{Point, polar, polygon, web};
use super::surface::{Chart, ChartView, Kind, group, layer};
use super::text::{Anchor, label};
use super::value::ChartValue;
use leptos::prelude::*;
use leptos::svg;

/// Contour d'un quadrillage ou d'un axe circulaire.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PolarShape {
    #[default]
    Polygon,
    Circle,
}

/// Graduations d'un axe, sans celles qui se superposent après un tour complet.
fn ticks(chart: Chart, i: usize) -> Vec<Tick> {
    chart.place.with(|place| {
        let mut kept: Vec<Tick> = vec![];
        for tick in place.axes[i].iter().flat_map(|axis| &axis.ticks) {
            let same = |at: f64| if i == 0 { at.rem_euclid(360.0) == tick.at.rem_euclid(360.0) } else { at == tick.at };
            if i == 1 || !kept.iter().any(|kept| same(kept.at)) {
                kept.push(tick.clone());
            }
        }
        kept
    })
}

/// Axe des angles, autour du graphique : les catégories d'un radar, les valeurs de barres radiales.
#[component]
pub fn PolarAngleAxis(
    /// Clé des valeurs portées par l'axe.
    #[prop(into, optional)]
    data_key: Option<String>,
    /// Sans elle, des catégories, sauf autour de barres radiales.
    #[prop(optional)]
    axis_type: Option<AxisType>,
    #[prop(optional)] domain: Option<[AxisBound; 2]>,
    #[prop(optional)] tick_count: Option<usize>,
    /// Texte des graduations.
    #[prop(into, default = true.into())]
    tick: ChartPart,
    #[prop(into, default = true.into())] tick_line: ChartPart,
    /// Contour du graphique.
    #[prop(into, default = true.into())]
    axis_line: ChartPart,
    #[prop(optional)] axis_line_type: PolarShape,
    #[prop(into, default = 8.0)] tick_size: f64,
    #[prop(into, optional)] tick_formatter: Option<Callback<ChartValue, String>>,
    #[prop(into, optional)] stroke: Option<String>,
    #[prop(optional)] reversed: bool,
) -> impl IntoView {
    let chart = Chart::expect("PolarAngleAxis");
    let category = axis_type.map_or(chart.kind != Kind::RadialBar, |kind| kind == AxisType::Category);
    chart.set_axis(
        0,
        AxisSpec {
            key: data_key,
            duplicates: false,
            decimals: false,
            domain,
            tick_count,
            reversed,
            ..AxisSpec::new(category, 0.0)
        },
    );
    chart.draw(layer::AXIS, move || {
        let (tick, tick_line, axis_line) = (tick.clone(), tick_line.clone(), axis_line.clone());
        let stroke = stroke.clone();
        let drawn = move || {
            let PolarBox { cx, cy, outer_radius: radius, .. } = chart.place.with(|place| place.polar);
            let ticks = ticks(chart, 0);
            if ticks.is_empty() {
                return None;
            }
            let base =
                ChartPaint::new().attr("cx", cx).attr("cy", cy).attr("orientation", "outer").attr("radius", radius);
            let base = base.maybe("stroke", stroke.clone());
            let lines = base.clone().attr("angle", 0).fill("none");
            let contour = axis_line.paint().map(|paint| {
                let paint = lines.clone().merge(paint);
                if axis_line_type == PolarShape::Circle {
                    let paint = paint.r(radius).attr("class", "recharts-dot recharts-polar-angle-axis-line");
                    return svg::circle().add_any_attr(paint).into_any();
                }
                let points: Vec<Point> = ticks.iter().map(|tick| polar(cx, cy, radius, tick.at)).collect();
                let paint = paint.attr("class", "recharts-polygon recharts-polar-angle-axis-line");
                svg::path().add_any_attr(paint.attr("d", polygon(&points))).into_any()
            });
            let each = ticks.into_iter().map(|one| {
                let (near, far) = (polar(cx, cy, radius, one.at), polar(cx, cy, radius + tick_size, one.at));
                let line = tick_line.paint().map(|paint| {
                    let paint = lines.clone().merge(paint).attr("x1", near.x).attr("y1", near.y);
                    let paint = paint.attr("x2", far.x).attr("y2", far.y);
                    svg::line().add_any_attr(paint.attr("class", "recharts-polar-angle-axis-tick-line"))
                });
                let text = tick.paint().map(|paint| {
                    let (across, down) = around(one.at);
                    let own = base.clone().attr("text-anchor", across).stroke("none").maybe("fill", stroke.clone());
                    let own = own.merge(paint).attr("class", "recharts-polar-angle-axis-tick-value");
                    let text = tick_formatter.map_or_else(|| one.value.to_string(), |of| of.run(one.value.clone()));
                    label(&text, far.x, far.y, down, own)
                });
                group("recharts-polar-angle-axis-tick", (line, text))
            });
            let each = group("recharts-polar-angle-axis-ticks", each.collect_view());
            Some(group("recharts-polar-angle-axis angleAxis", (contour, each)))
        };
        drawn.into_any()
    });
}

/// Ancrage d'un texte posé autour d'un cercle : il s'écarte toujours du centre.
fn around(angle: f64) -> (&'static str, Anchor) {
    let (sin, cos) = (-angle).to_radians().sin_cos();
    let across = match cos {
        cos if cos > 1e-5 => "start",
        cos if cos < -1e-5 => "end",
        _ => "middle",
    };
    let down = match sin {
        _ if cos.abs() > std::f64::consts::FRAC_1_SQRT_2 + 1e-12 => Anchor::Middle,
        sin if sin > 0.0 => Anchor::Start,
        _ => Anchor::End,
    };
    (across, down)
}

/// Côté d'un axe des rayons où s'écrivent ses graduations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadiusSide {
    Left,
    Middle,
    #[default]
    Right,
}

/// Axe des rayons, du centre vers le bord : les valeurs d'un radar, les catégories de barres radiales.
#[component]
pub fn PolarRadiusAxis(
    #[prop(into, optional)] data_key: Option<String>,
    /// Sans elle, des nombres, sauf sous des barres radiales.
    #[prop(optional)]
    axis_type: Option<AxisType>,
    /// Direction de l'axe, en degrés.
    #[prop(into, optional)]
    angle: f64,
    #[prop(optional)] domain: Option<[AxisBound; 2]>,
    #[prop(default = 5)] tick_count: usize,
    #[prop(into, default = true.into())] tick: ChartPart,
    #[prop(into, default = true.into())] axis_line: ChartPart,
    #[prop(optional)] side: RadiusSide,
    #[prop(into, optional)] tick_formatter: Option<Callback<ChartValue, String>>,
    #[prop(into, default = "#ccc".into())] stroke: String,
    #[prop(optional)] reversed: bool,
) -> impl IntoView {
    let chart = Chart::expect("PolarRadiusAxis");
    let category = axis_type.map_or(chart.kind == Kind::RadialBar, |kind| kind == AxisType::Category);
    chart.set_axis(
        1,
        AxisSpec { key: data_key, domain, tick_count: Some(tick_count), reversed, ..AxisSpec::new(category, 0.0) },
    );
    chart.draw(layer::AXIS, move || {
        let (tick, axis_line, stroke) = (tick.clone(), axis_line.clone(), stroke.clone());
        let drawn = move || {
            let PolarBox { cx, cy, .. } = chart.place.with(|place| place.polar);
            let ticks = ticks(chart, 1);
            if ticks.is_empty() {
                return None;
            }
            let base = ChartPaint::new().attr("cx", cx).attr("cy", cy);
            let line = axis_line.paint().map(|paint| {
                let reach = ticks.iter().map(|tick| tick.at);
                let near = polar(cx, cy, reach.clone().fold(f64::INFINITY, f64::min), angle);
                let far = polar(cx, cy, reach.fold(f64::NEG_INFINITY, f64::max), angle);
                let paint = base.clone().stroke(stroke.clone()).fill("none").merge(paint);
                let paint = paint.attr("x1", near.x).attr("y1", near.y).attr("x2", far.x).attr("y2", far.y);
                svg::line().add_any_attr(paint.attr("class", "recharts-polar-radius-axis-line"))
            });
            let texts = tick.paint().map(|paint| {
                let texts = ticks.iter().map(|one| {
                    let at = polar(cx, cy, one.at, angle);
                    let across = match side {
                        RadiusSide::Left => "end",
                        RadiusSide::Middle => "middle",
                        RadiusSide::Right => "start",
                    };
                    let own = base.clone().attr("text-anchor", across).stroke("none").fill(stroke.clone()).merge(paint);
                    let own = own.attr("angle", 90.0 - angle).attr("class", "recharts-polar-radius-axis-tick-value");
                    let text = tick_formatter.map_or_else(|| one.value.to_string(), |of| of.run(one.value.clone()));
                    group("recharts-polar-radius-axis-tick", label(&text, at.x, at.y, Anchor::End, own))
                });
                group("recharts-polar-radius-axis-ticks", texts.collect_view())
            });
            Some(group("recharts-polar-radius-axis radiusAxis", (line, texts)))
        };
        drawn.into_any()
    });
}

/// Toile derrière un radar.
#[component]
pub fn PolarGrid(
    #[prop(optional)] grid_type: PolarShape,
    /// Traits du centre vers chaque catégorie.
    #[prop(default = true)]
    radial_lines: bool,
    #[prop(into, default = "#ccc".into())] stroke: String,
    /// Pointillés : `"3 3"`.
    #[prop(into, optional)]
    stroke_dasharray: Option<String>,
    /// Couleur du fond.
    #[prop(into, optional)]
    fill: Option<String>,
    /// Autres attributs des traits.
    #[prop(optional)]
    paint: ChartPaint,
) -> impl IntoView {
    let chart = Chart::expect("PolarGrid");
    let own = ChartPaint::new().stroke(stroke).stroke_width(1).maybe("stroke-dasharray", stroke_dasharray);
    let paint = own.merge(&paint);
    chart.draw(layer::GRID, move || {
        let (paint, fill) = (paint.clone(), fill.clone());
        let drawn = move || {
            let PolarBox { cx, cy, inner_radius, outer_radius, .. } = chart.place.with(|place| place.polar);
            if outer_radius <= 0.0 {
                return None;
            }
            let angles: Vec<f64> = ticks(chart, 0).into_iter().map(|tick| tick.at).collect();
            let radii: Vec<f64> = ticks(chart, 1).into_iter().map(|tick| tick.at).collect();
            let base = paint.clone().attr("cx", cx).attr("cy", cy);
            let ring = |radius: f64, fill: String| match grid_type {
                PolarShape::Circle => {
                    let paint = base.clone().fill(fill).r(radius);
                    svg::circle().add_any_attr(paint.attr("class", "recharts-polar-grid-concentric-circle")).into_any()
                }
                PolarShape::Polygon => {
                    let paint = base.clone().fill(fill).attr("radius", radius);
                    let paint = paint.attr("class", "recharts-polar-grid-concentric-polygon");
                    svg::path().add_any_attr(paint.attr("d", web(cx, cy, radius, &angles))).into_any()
                }
            };
            let ground = fill.clone().filter(|fill| fill != "none");
            let ground = ground.map(|fill| ring(radii.iter().copied().fold(0.0, f64::max), fill));
            let rings = radii.iter().map(|radius| ring(*radius, "none".into())).collect_view();
            let rings = svg::g().attr("class", "recharts-polar-grid-concentric").child((ground, rings));
            let rays = radial_lines.then(|| {
                let rays = angles.iter().map(|angle| {
                    let (near, far) = (polar(cx, cy, inner_radius, *angle), polar(cx, cy, outer_radius, *angle));
                    let paint = base.clone().fill(fill.clone().unwrap_or("none".into()));
                    let paint = paint.attr("x1", near.x).attr("y1", near.y).attr("x2", far.x).attr("y2", far.y);
                    svg::line().add_any_attr(paint)
                });
                svg::g().attr("class", "recharts-polar-grid-angle").child(rays.collect_view())
            });
            Some(svg::g().attr("class", "recharts-polar-grid").child((rings, rays)))
        };
        drawn.into_any()
    });
}

/// Texte ou dessin posé au centre d'un graphique circulaire.
///
/// ```ignore
/// <ChartLabel content=|center: PolarBox| view! {
///     <text x=center.cx y=center.cy text-anchor="middle">"12 400"</text>
/// } />
/// ```
#[component]
pub fn ChartLabel(
    /// Dessin, d'après le centre et les rayons du graphique.
    #[prop(into)]
    content: ChartView<PolarBox>,
) -> impl IntoView {
    let chart = Chart::expect("ChartLabel");
    let circle = Memo::new(move |_| chart.place.with(|place| place.polar));
    move || content.draw(circle.get())
}
