//! Aires et lignes, d'après Recharts (MIT).

use super::layout::{Drawn, ItemKind, Spot};
use super::motion::{Frame, Timing, animate};
use super::paint::{ChartPaint, ChartPart};
use super::path::{CurveType, Point, area, line};
use super::surface::{Chart, Series, group, layer, next_id};
use super::value::{interpolate, js};
use leptos::prelude::*;
use leptos::svg;
use leptos::tachys::html::node_ref::NodeRefAttribute;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::SvgGeometryElement;
use std::sync::Arc;

/// Points d'une série, avec la base d'une aire.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Trace {
    pub spots: Vec<Spot>,
    pub bases: bool,
}

/// Points d'une image : chacun glisse depuis le point de même rang relatif du dessin précédent.
fn step(Frame { from, to, t }: &Frame<Trace>, horizontal: bool) -> Trace {
    let Some(from) = from else { return to.clone() };
    let t = *t;
    let ratio = from.spots.len() as f64 / to.spots.len() as f64;
    let between = |a: Point, b: Point| Point { x: interpolate(a.x, b.x, t), y: interpolate(a.y, b.y, t) };
    let each = |(i, spot): (usize, &Spot)| {
        let mut spot = spot.clone();
        if let Some(old) = from.spots.get((i as f64 * ratio).floor() as usize) {
            // À l'arrivée, Recharts arrondit encore la base, mais plus la ligne.
            spot.at = spot.at.map(|at| old.at.filter(|_| t < 1.0).map_or(at, |old| between(old, at)));
            spot.base = between(old.base, spot.base);
            if let Some(at) = spot.at.filter(|_| !to.bases) {
                *(if horizontal { &mut spot.base.x } else { &mut spot.base.y }) = if horizontal { at.x } else { at.y };
            }
        }
        spot
    };
    Trace { spots: to.spots.iter().enumerate().map(each).collect(), bases: to.bases }
}

pub(crate) fn trace(drawn: Memo<Option<Drawn>>) -> Signal<Option<Trace>> {
    Signal::derive(move || match drawn.get()? {
        Drawn::Spots { spots, bases } => Some(Trace { spots, bases }).filter(|trace| !trace.spots.is_empty()),
        _ => None,
    })
}

/// Attributs de taille que Recharts recopie sur les tracés.
fn sized(chart: Chart, paint: &ChartPaint) -> ChartPaint {
    let area = chart.place.with(|place| place.area);
    ChartPaint::new().attr("height", area.height).attr("width", area.width).merge(paint)
}

/// Points posés sur une série.
pub(crate) fn dots(
    chart: Chart,
    trace: Memo<Trace>,
    dot: ChartPart,
    paint: impl Fn() -> ChartPaint + Clone + Send + Sync + 'static,
    [layer_class, dot_class]: [&'static str; 2],
) {
    let shown = dot.paint().is_some();
    let dot = dot.paint().cloned().unwrap_or_default();
    let visible =
        Memo::new(move |_| trace.with(|trace| shown || trace.spots.len() == 1) && !trace.read().spots.is_empty());
    chart.draw(layer::DOT, move || {
        let (dot, paint) = (dot.clone(), paint.clone());
        let circles = move || {
            let paint = ChartPaint::new().r(3).merge(&paint()).merge(&dot);
            let circles = trace.get().spots.into_iter().filter_map(|spot| spot.at).map(|Point { x, y }| {
                let paint = paint.clone().attr("cx", x).attr("cy", y);
                svg::circle().add_any_attr(paint.attr("class", format!("recharts-dot {dot_class}")))
            });
            circles.collect_view()
        };
        (move || visible.get().then(|| group(layer_class, circles.clone()))).into_any()
    });
}

/// Point mis en avant sous la bulle.
pub(crate) fn active_dot(chart: Chart, target: Signal<Option<Trace>>, dot: ChartPart, color: String) {
    let Some(dot) = dot.paint().cloned() else { return };
    let at = Memo::new(move |_| {
        let row = chart.active_row()?;
        target.get()?.spots.into_iter().find(|spot| spot.row.is(&row))?.at
    });
    chart.draw(layer::ACTIVE_DOT, move || {
        let paint = ChartPaint::new().r(4).fill(color.clone()).stroke_width(2).stroke("#fff").merge(&dot);
        let circle = move || {
            let Point { x, y } = at.get()?;
            let paint = paint.clone().attr("cx", x).attr("cy", y).attr("class", "recharts-dot");
            Some(group("recharts-active-dot", svg::circle().add_any_attr(paint)))
        };
        circle.into_any()
    });
}

/// Série en aire d'un [`AreaChart`](super::AreaChart) ou d'un [`ComposedChart`](super::ComposedChart).
#[component]
pub fn Area(
    /// Clé des valeurs. Elle nomme aussi la série.
    #[prop(into)]
    data_key: String,
    #[prop(into, optional)] name: Option<String>,
    /// Façon de relier les points.
    #[prop(optional)]
    curve: CurveType,
    #[prop(into, default = "#3182bd".into())] fill: String,
    #[prop(into, default = 0.6)] fill_opacity: f64,
    /// Couleur du trait ; `"none"` l'enlève.
    #[prop(into, default = "#3182bd".into())]
    stroke: String,
    #[prop(into, default = 1.0)] stroke_width: f64,
    #[prop(into, optional)] stroke_dasharray: Option<String>,
    /// Les séries de même nom s'empilent.
    #[prop(into, optional)]
    stack_id: Option<String>,
    /// Relie les points de part et d'autre d'une valeur absente.
    #[prop(optional)]
    connect_nulls: bool,
    #[prop(into, default = false.into())] dot: ChartPart,
    /// Point de la valeur survolée.
    #[prop(into, default = true.into())]
    active_dot: ChartPart,
    #[prop(into, optional)] hide: Signal<bool>,
    #[prop(default = true)] in_legend: bool,
    #[prop(default = true)] in_tooltip: bool,
    #[prop(default = true)] animated: bool,
    /// Autres attributs des tracés.
    #[prop(optional)]
    paint: ChartPaint,
) -> impl IntoView {
    let chart = Chart::expect("Area");
    let id = next_id();
    let color = if stroke == "none" { fill.clone() } else { stroke.clone() };
    chart.add_series(Series {
        id,
        key: data_key,
        kind: Arc::new(|| ItemKind::Area),
        stack: stack_id,
        connect: connect_nulls,
        hide,
        name: name.clone(),
        color: Some(color.clone()),
        in_legend,
        in_tooltip,
    });
    let outlined = stroke != "none";
    let paint = ChartPaint::new()
        .fill(fill)
        .fill_opacity(fill_opacity)
        .stroke(stroke)
        .stroke_width(stroke_width)
        .maybe("stroke-dasharray", stroke_dasharray)
        .maybe("name", name)
        .merge(&paint);
    let horizontal = chart.is_horizontal();
    let target = trace(chart.drawn(id));
    let shown = move |frame: &Frame<Trace>| step(frame, horizontal);
    let frame = animate(target, Timing { on: animated, begin: 0.0, duration: 1500.0 }, shown);
    let now = Memo::new(move |_| frame.with(|frame| frame.as_ref().map(shown)).unwrap_or_default());
    // La première fois, l'aire se découvre de gauche à droite au lieu de se déformer.
    let reveal = Memo::new(move |_| frame.with(|frame| frame.as_ref().is_some_and(|f| f.from.is_none() && f.t < 1.0)));
    let visible = Memo::new(move |_| frame.with(Option::is_some));

    let curve_paint = paint.clone();
    chart.draw(layer::AREA, move || {
        let paint = curve_paint.clone();
        let curves = move || {
            let trace = now.get();
            let points: Vec<Option<Point>> = trace.spots.iter().map(|spot| spot.at).collect();
            let bases: Vec<Point> = trace.spots.iter().map(|spot| spot.base).collect();
            (points.len() > 1).then(|| {
                let paint = sized(chart, &paint);
                let top = outlined.then(|| line(curve, !horizontal, &points, connect_nulls));
                let ground = paint.clone().stroke("none").attr("id", format!("recharts-area-{id}"));
                let ground = ground.attr("class", "recharts-curve recharts-area-area");
                let ground = ground.attr("d", area(curve, !horizontal, &points, &bases, connect_nulls));
                let top = top.map(|d| {
                    let paint = paint.fill("none").attr("class", "recharts-curve recharts-area-curve");
                    svg::path().add_any_attr(paint.attr("d", d))
                });
                group("", (svg::path().add_any_attr(ground), top))
            })
        };
        let name = format!("animationClipPath-recharts-area-{id}");
        let content = move || {
            if !reveal.get() {
                return curves.clone().into_any();
            }
            let window = move || {
                let t = frame.with(|frame| frame.as_ref().map_or(1.0, |frame| frame.t));
                now.with(|trace| window(trace, t, stroke_width.trunc(), horizontal))
                    .map(|paint| svg::rect().add_any_attr(paint))
            };
            let clip = svg::defs().child(svg::clipPath().attr("id", name.clone()).child(window));
            let clipped = ChartPaint::new().attr("class", "recharts-layer").attr("clip-path", format!("url(#{name})"));
            group("", (clip, svg::g().add_any_attr(clipped).child(curves.clone())))
        };
        (move || visible.get().then(|| group("recharts-area", content.clone()))).into_any()
    });
    dots(chart, now, dot, move || sized(chart, &paint), ["recharts-area-dots", "recharts-area-dot"]);
    self::active_dot(chart, target, active_dot, color);
}

/// Fenêtre qui découvre une aire, ouverte à la fraction `t`.
fn window(trace: &Trace, t: f64, stroke: f64, horizontal: bool) -> Option<ChartPaint> {
    let (first, last) = (trace.spots.first()?.at?, trace.spots.last()?.at?);
    let flat = |p: Point| if horizontal { (p.x, p.y) } else { (p.y, p.x) };
    let (start, end) = (flat(first).0, flat(last).0);
    let long = t * (start - end).abs();
    let from = if start < end { start } else { start - long };
    let reach = trace.spots.iter().flat_map(|spot| spot.at.into_iter().chain([spot.base]));
    let deep = reach.map(|p| flat(p).1).fold(0.0, f64::max) + if stroke == 0.0 { 1.0 } else { stroke };
    let paint = ChartPaint::new();
    Some(if horizontal {
        paint.attr("x", from).attr("y", 0).attr("width", long).attr("height", deep.floor())
    } else {
        paint.attr("x", 0).attr("y", from).attr("width", deep).attr("height", long.floor())
    })
}

/// Série en ligne d'un [`LineChart`](super::LineChart) ou d'un [`ComposedChart`](super::ComposedChart).
#[component]
pub fn Line(
    /// Clé des valeurs. Elle nomme aussi la série.
    #[prop(into)]
    data_key: String,
    #[prop(into, optional)] name: Option<String>,
    /// Façon de relier les points.
    #[prop(optional)]
    curve: CurveType,
    #[prop(into, default = "#3182bd".into())] stroke: String,
    #[prop(into, default = 1.0)] stroke_width: f64,
    #[prop(into, optional)] stroke_dasharray: Option<String>,
    /// Relie les points de part et d'autre d'une valeur absente.
    #[prop(optional)]
    connect_nulls: bool,
    #[prop(into, default = true.into())] dot: ChartPart,
    /// Point de la valeur survolée.
    #[prop(into, default = true.into())]
    active_dot: ChartPart,
    #[prop(into, optional)] hide: Signal<bool>,
    #[prop(default = true)] in_legend: bool,
    #[prop(default = true)] in_tooltip: bool,
    #[prop(default = true)] animated: bool,
    /// Autres attributs du tracé.
    #[prop(optional)]
    paint: ChartPaint,
) -> impl IntoView {
    let chart = Chart::expect("Line");
    let id = next_id();
    chart.add_series(Series {
        id,
        key: data_key,
        kind: Arc::new(|| ItemKind::Line),
        stack: None,
        connect: connect_nulls,
        hide,
        name: name.clone(),
        color: Some(stroke.clone()),
        in_legend,
        in_tooltip,
    });
    let paint = ChartPaint::new()
        .fill("#fff")
        .stroke(stroke.clone())
        .stroke_width(stroke_width)
        .maybe("stroke-dasharray", stroke_dasharray)
        .maybe("name", name)
        .merge(&paint);
    let horizontal = chart.is_horizontal();
    let target = trace(chart.drawn(id));
    let shown = move |frame: &Frame<Trace>| step(frame, horizontal);
    let frame = animate(target, Timing { on: animated, begin: 0.0, duration: 1500.0 }, shown);
    let now = Memo::new(move |_| frame.with(|frame| frame.as_ref().map(shown)).unwrap_or_default());
    let visible = Memo::new(move |_| now.with(|trace| trace.spots.len() > 1));

    let node = NodeRef::<svg::Path>::new();
    let length = RwSignal::new(0.0);
    // Longueur déjà tracée : une nouvelle animation repart d'elle.
    let (start, reached) = (StoredValue::new(0.0_f64), StoredValue::new(0.0_f64));
    let t = Memo::new(move |_| frame.with(|frame| frame.as_ref().map_or(0.0, |frame| frame.t)));
    Effect::new(move || {
        target.track();
        start.set_value(reached.get_value());
    });
    Effect::new(move || {
        now.track();
        if let Some(path) = node.get() {
            let total = f64::from(path.unchecked_into::<SvgGeometryElement>().get_total_length());
            if length.get_untracked() != total {
                length.set(total);
            }
        }
    });
    let drawn_length = Memo::new(move |_| {
        let (total, start) = (length.get(), start.get_value());
        let drawn = interpolate(start, total + start, t.get()).min(total);
        if t.get() > 0.0 {
            reached.update_value(|reached| *reached = reached.max(drawn));
        }
        drawn
    });

    let curve_paint = paint.clone();
    chart.draw(layer::LINE, move || {
        let paint = curve_paint.clone();
        let dashes = {
            let dashes = paint.get("stroke-dasharray").map(str::to_string);
            move || {
                if animated { Some(dash(drawn_length.get(), length.get(), dashes.as_deref())) } else { dashes.clone() }
            }
        };
        let drawn = move || {
            let points: Vec<Option<Point>> = now.with(|trace| trace.spots.iter().map(|spot| spot.at).collect());
            let paint =
                sized(chart, &paint).fill("none").without("stroke-dasharray").maybe("stroke-dasharray", dashes());
            let paint = paint.attr("id", format!("recharts-line-{id}"));
            let paint = paint.attr("class", "recharts-curve recharts-line-curve");
            let d = line(curve, !horizontal, &points, connect_nulls);
            svg::path().add_any_attr(paint.attr("d", d)).node_ref(node)
        };
        (move || visible.get().then(|| group("recharts-line", group("recharts-shape", drawn.clone())))).into_any()
    });
    dots(chart, now, dot, move || sized(chart, &paint), ["recharts-line-dots", "recharts-line-dot"]);
    self::active_dot(chart, target, active_dot, stroke);
}

/// Pointillés d'une ligne tracée sur `drawn` pixels : les siens, puis un vide.
fn dash(drawn: f64, total: f64, own: Option<&str>) -> String {
    let simple = format!("{}px {}px", js(drawn), js(total));
    let Some(own) = own else { return simple };
    let parts = own.split([',', ' ']).filter(|part| !part.is_empty()).filter_map(|part| part.parse().ok());
    let parts: Vec<f64> = parts.collect();
    let period: f64 = parts.iter().sum();
    if period <= 0.0 {
        return simple;
    }
    let rest = drawn % period;
    let mut dashes = parts.repeat((drawn / period).floor() as usize);
    let (mut sum, mut last) = (0.0, 0);
    for (i, part) in parts.iter().enumerate() {
        if sum + part > rest {
            dashes.extend(&parts[..i]);
            dashes.push(rest - sum);
            last = i + 1;
            break;
        }
        sum += part;
    }
    if last % 2 == 0 {
        dashes.push(0.0);
    }
    dashes.push(total);
    dashes.into_iter().map(|part| format!("{}px", js(part))).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashes_stop_where_the_line_stops() {
        assert_eq!(dash(50.0, 200.0, None), "50px 200px");
        assert_eq!(dash(7.0, 20.0, Some("3 3")), "3px, 3px, 1px, 20px");
        assert_eq!(dash(4.0, 20.0, Some("3 3")), "3px, 1px, 0px, 20px");
    }
}
