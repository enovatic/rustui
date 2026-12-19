//! Axes droits et quadrillage, d'après Recharts (MIT).

use super::layout::{Area, AxisBound, AxisSpec, AxisType, Label, TickInterval, fit};
use super::paint::{ChartPaint, ChartPart};
use super::surface::{AxisLook, Chart, group, layer};
use super::text::{Anchor, Font, label};
use super::value::ChartValue;
use leptos::prelude::*;
use leptos::svg;
use leptos::tachys::html::node_ref::NodeRefAttribute;
use leptos::web_sys::Element;

/// Dimension d'un axe dans le dessin.
#[derive(Clone, Copy, PartialEq)]
struct Side {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Police du premier texte d'un groupe.
fn font_of(group: &Element) -> Option<Font> {
    let text = group.query_selector("text").ok()??;
    let style = window().get_computed_style(&text).ok()??;
    let read = |name| style.get_property_value(name).unwrap_or_default();
    Some(Font { size: read("font-size"), spacing: read("letter-spacing") })
}

/// Graduations écrites d'un axe, pour une police donnée.
fn labels(chart: Chart, i: usize, look: &AxisLook, font: &Font) -> Vec<Label> {
    if look.tick.paint().is_none() {
        return vec![];
    }
    let ticks = chart.place.with(|place| place.axes[i].as_ref().map(|axis| axis.ticks.clone()).unwrap_or_default());
    let size = chart.spec.with(|spec| if i == 0 { spec.width } else { spec.height });
    fit(&ticks, look.interval, [0.0, size], look.gap, |tick, _| look.size(&tick.value, i == 0, font))
}

/// Réglages communs aux deux axes droits.
struct Axis {
    i: usize,
    spec: AxisSpec,
    look: AxisLook,
    tick_line: ChartPart,
    axis_line: ChartPart,
    tick_size: f64,
    tick_margin: f64,
    stroke: String,
}

impl Axis {
    fn mount(self) {
        let chart = Chart::expect(if self.i == 0 { "XAxis" } else { "YAxis" });
        let Self { i, spec, look, tick_line, axis_line, tick_size, tick_margin, stroke } = self;
        let (hide, opposite, size) = (spec.hide, spec.opposite, spec.size);
        chart.set_axis(i, spec);
        chart.set_look(i, look.clone());
        if hide {
            return;
        }
        let font = RwSignal::new(Font::default());
        let written = {
            let look = look.clone();
            Memo::new(move |_| font.with(|font| labels(chart, i, &look, font)))
        };
        let side = Memo::new(move |_| {
            let Area { left, top, width, height } = chart.place.with(|place| place.area);
            match (i, opposite) {
                (0, false) => Side { x: left, y: top + height, width, height: size },
                (0, true) => Side { x: left, y: top - size, width, height: size },
                (_, false) => Side { x: left - size, y: top, width: size, height },
                (_, true) => Side { x: left + width, y: top, width: size, height },
            }
        });
        let orientation = match (i, opposite) {
            (0, false) => "bottom",
            (0, true) => "top",
            (_, false) => "left",
            (_, true) => "right",
        };
        let base = move |Side { width, height, .. }: Side| {
            ChartPaint::new().attr("orientation", orientation).attr("width", width).attr("height", height)
        };
        // Le trait d'une graduation part de l'axe et s'en éloigne ; le texte suit.
        let away = if opposite == (i == 0) { -1.0 } else { 1.0 };
        let edge = move |side: Side| match (i, opposite) {
            (0, false) => side.y,
            (0, true) => side.y + side.height,
            (_, false) => side.x + side.width,
            (_, true) => side.x,
        };
        let name = if i == 0 { "xAxis" } else { "yAxis" };
        let shown = Memo::new(move |_| side.with(|side| side.width > 0.0 && side.height > 0.0));
        let any = Memo::new(move |_| shown.get() && written.with(|written| !written.is_empty()));

        let line_stroke = stroke.clone();
        chart.draw(layer::AXIS, move || {
            let (tick_line, axis_line, stroke) = (tick_line.clone(), axis_line.clone(), line_stroke.clone());
            let line_base = move |side: Side| base(side).stroke(stroke.clone()).attr("x", side.x).attr("y", side.y);
            let whole = {
                let line_base = line_base.clone();
                move || {
                    let (side, paint) = (side.get(), axis_line.paint()?);
                    let at = edge(side);
                    let paint = line_base(side).merge(paint).fill("none").attr("class", "recharts-cartesian-axis-line");
                    let paint = if i == 0 {
                        paint.attr("x1", side.x).attr("y1", at).attr("x2", side.x + side.width).attr("y2", at)
                    } else {
                        paint.attr("x1", at).attr("y1", side.y).attr("x2", at).attr("y2", side.y + side.height)
                    };
                    Some(svg::line().add_any_attr(paint))
                }
            };
            let ticks = move || {
                let (side, tick_line) = (side.get(), tick_line.paint().cloned());
                let ticks = written.get().into_iter().map(|Label { tick, .. }| {
                    let line = tick_line.as_ref().map(|paint| {
                        let near = edge(side);
                        let far = near + away * tick_size;
                        let paint = line_base(side).fill("none").merge(paint);
                        let paint = if i == 0 {
                            paint.attr("x1", tick.at).attr("y1", far).attr("x2", tick.at).attr("y2", near)
                        } else {
                            paint.attr("x1", far).attr("y1", tick.at).attr("x2", near).attr("y2", tick.at)
                        };
                        svg::line().add_any_attr(paint.attr("class", "recharts-cartesian-axis-tick-line"))
                    });
                    group("recharts-cartesian-axis-tick", line)
                });
                let ticks = ticks.collect_view();
                let class = format!("recharts-cartesian-axis-tick-lines recharts-{name}-tick-lines");
                any.get().then(|| svg::g().attr("class", class).child(ticks))
            };
            let class = format!("recharts-cartesian-axis-ticks recharts-{name}-ticks");
            let class_of_axis = if i == 0 {
                "recharts-cartesian-axis recharts-xAxis xAxis"
            } else {
                "recharts-cartesian-axis recharts-yAxis yAxis"
            };
            let parts = move || (whole.clone(), svg::g().attr("class", class.clone()).child(ticks.clone()));
            (move || shown.get().then(|| group(class_of_axis, parts()))).into_any()
        });

        chart.draw(layer::LABEL, move || {
            let node = NodeRef::<svg::G>::new();
            Effect::new(move || {
                let seen = node.get().and_then(|node| font_of(&node));
                if let Some(seen) = seen.filter(|seen| font.with_untracked(|font| font != seen)) {
                    font.set(seen);
                }
            });
            let (look, stroke) = (look.clone(), stroke.clone());
            let texts = move || {
                let side = side.get();
                let depth = edge(side) + away * (tick_size + tick_margin);
                let texts = written.get().into_iter().map(|Label { tick, text_at }| {
                    let (x, y) = if i == 0 { (text_at, depth) } else { (depth, text_at) };
                    let (across, down) = match (i, opposite) {
                        (0, false) => ("middle", Anchor::Start),
                        (0, true) => ("middle", Anchor::End),
                        (_, false) => ("end", Anchor::Middle),
                        (_, true) => ("start", Anchor::Middle),
                    };
                    let paint = base(side).attr("text-anchor", across).stroke("none").fill(stroke.clone());
                    let paint = paint.merge(look.tick.paint().unwrap_or(&ChartPaint::new()));
                    let paint = paint.attr("class", "recharts-cartesian-axis-tick-value");
                    let text = label(&look.text(&tick.value), x, y, down, paint);
                    group("recharts-cartesian-axis-tick-label", text)
                });
                texts.collect_view()
            };
            let class = format!("recharts-cartesian-axis-tick-labels recharts-{name}-tick-labels");
            let all = move || svg::g().attr("class", class.clone()).child(texts.clone()).node_ref(node);
            (move || any.get().then(&all)).into_any()
        });
    }
}

/// Axe horizontal.
#[component]
pub fn XAxis(
    /// Clé des valeurs portées par l'axe.
    #[prop(into, optional)]
    data_key: Option<String>,
    #[prop(default = AxisType::Category)] axis_type: AxisType,
    /// Garde l'axe pour l'échelle sans le dessiner.
    #[prop(optional)]
    hide: bool,
    /// Place l'axe en haut.
    #[prop(optional)]
    top: bool,
    #[prop(into, default = 30.0)] height: f64,
    #[prop(into, default = true.into())] tick: ChartPart,
    #[prop(into, default = true.into())] tick_line: ChartPart,
    #[prop(into, default = true.into())] axis_line: ChartPart,
    #[prop(into, default = 6.0)] tick_size: f64,
    /// Écart entre le trait d'une graduation et son texte.
    #[prop(into, default = 2.0)]
    tick_margin: f64,
    #[prop(default = 5)] tick_count: usize,
    /// Texte d'une graduation.
    #[prop(into, optional)]
    tick_formatter: Option<Callback<ChartValue, String>>,
    #[prop(into, optional)] unit: Option<String>,
    #[prop(into, optional)] interval: TickInterval,
    #[prop(into, default = 5.0)] min_tick_gap: f64,
    #[prop(optional)] domain: Option<[AxisBound; 2]>,
    /// Marge intérieure, à gauche puis à droite.
    #[prop(optional)]
    padding: [f64; 2],
    #[prop(optional)] reversed: bool,
    #[prop(default = true)] allow_decimals: bool,
    #[prop(default = true)] allow_duplicated_category: bool,
    #[prop(into, default = "#666".into())] stroke: String,
) -> impl IntoView {
    let spec = AxisSpec {
        key: data_key,
        category: axis_type == AxisType::Category,
        duplicates: allow_duplicated_category,
        decimals: allow_decimals,
        domain,
        tick_count: Some(tick_count),
        reversed,
        padding,
        opposite: top,
        size: height,
        hide,
    };
    let look = AxisLook { interval, gap: min_tick_gap, formatter: tick_formatter, unit, tick };
    Axis { i: 0, spec, look, tick_line, axis_line, tick_size, tick_margin, stroke }.mount();
}

/// Axe vertical.
#[component]
pub fn YAxis(
    #[prop(into, optional)] data_key: Option<String>,
    #[prop(default = AxisType::Number)] axis_type: AxisType,
    /// Garde l'axe pour l'échelle sans le dessiner.
    #[prop(optional)]
    hide: bool,
    /// Place l'axe à droite.
    #[prop(optional)]
    right: bool,
    #[prop(into, default = 60.0)] width: f64,
    #[prop(into, default = true.into())] tick: ChartPart,
    #[prop(into, default = true.into())] tick_line: ChartPart,
    #[prop(into, default = true.into())] axis_line: ChartPart,
    #[prop(into, default = 6.0)] tick_size: f64,
    #[prop(into, default = 2.0)] tick_margin: f64,
    #[prop(default = 5)] tick_count: usize,
    #[prop(into, optional)] tick_formatter: Option<Callback<ChartValue, String>>,
    #[prop(into, optional)] unit: Option<String>,
    #[prop(into, optional)] interval: TickInterval,
    #[prop(into, default = 5.0)] min_tick_gap: f64,
    /// Bornes de l'axe. Sans elles, de zéro au plus grand.
    #[prop(optional)]
    domain: Option<[AxisBound; 2]>,
    /// Marge intérieure, en haut puis en bas.
    #[prop(optional)]
    padding: [f64; 2],
    #[prop(optional)] reversed: bool,
    #[prop(default = true)] allow_decimals: bool,
    #[prop(default = true)] allow_duplicated_category: bool,
    #[prop(into, default = "#666".into())] stroke: String,
) -> impl IntoView {
    let spec = AxisSpec {
        key: data_key,
        category: axis_type == AxisType::Category,
        duplicates: allow_duplicated_category,
        decimals: allow_decimals,
        domain,
        tick_count: Some(tick_count),
        reversed,
        padding,
        opposite: right,
        size: width,
        hide,
    };
    let look = AxisLook { interval, gap: min_tick_gap, formatter: tick_formatter, unit, tick };
    Axis { i: 1, spec, look, tick_line, axis_line, tick_size, tick_margin, stroke }.mount();
}

/// Lignes de repère derrière les séries.
#[component]
pub fn CartesianGrid(
    #[prop(default = true)] horizontal: bool,
    #[prop(default = true)] vertical: bool,
    #[prop(into, default = "#ccc".into())] stroke: String,
    /// Pointillés : `"3 3"`.
    #[prop(into, optional)]
    stroke_dasharray: Option<String>,
    /// Couleur du fond.
    #[prop(into, optional)]
    fill: Option<String>,
    /// Autres attributs des lignes.
    #[prop(optional)]
    paint: ChartPaint,
) -> impl IntoView {
    let chart = Chart::expect("CartesianGrid");
    let paint = ChartPaint::new().stroke(stroke).maybe("stroke-dasharray", stroke_dasharray).merge(&paint);
    let points = move |i: usize, start: f64, length: f64| {
        let look = chart.look(i);
        let mut points: Vec<f64> =
            labels(chart, i, &look, &Font::default()).into_iter().map(|label| label.tick.at).collect();
        for end in [start, start + length] {
            if !points.contains(&end) {
                points.push(end);
            }
        }
        points
    };
    chart.draw(layer::GRID, move || {
        let (paint, fill) = (paint.clone(), fill.clone());
        let drawn = move || {
            let Area { left, top, width, height } = chart.place.with(|place| place.area);
            if width <= 0.0 || height <= 0.0 {
                return None;
            }
            let base = paint.clone().attr("x", left).attr("y", top).attr("width", width).attr("height", height);
            let ground = fill.clone().filter(|fill| fill != "none").map(|fill| {
                let ground = ChartPaint::new().attr("x", left).attr("y", top).attr("width", width);
                let ground = ground.attr("height", height).stroke("none").fill(fill);
                let ground = ground.maybe("fill-opacity", paint.get("fill-opacity").map(str::to_string));
                svg::rect().add_any_attr(ground.attr("class", "recharts-cartesian-grid-bg"))
            });
            let line = |[x1, y1, x2, y2]: [f64; 4]| {
                let paint = base.clone().attr("x1", x1).attr("y1", y1).attr("x2", x2).attr("y2", y2);
                svg::line().add_any_attr(paint.fill("none"))
            };
            let rows = horizontal.then(|| {
                let lines = points(1, top, height).into_iter().map(|y| line([left, y, left + width, y]));
                svg::g().attr("class", "recharts-cartesian-grid-horizontal").child(lines.collect_view())
            });
            let columns = vertical.then(|| {
                let lines = points(0, left, width).into_iter().map(|x| line([x, top, x, top + height]));
                svg::g().attr("class", "recharts-cartesian-grid-vertical").child(lines.collect_view())
            });
            Some(svg::g().attr("class", "recharts-cartesian-grid").child((ground, rows, columns)))
        };
        drawn.into_any()
    });
}
