//! Tracés : courbes de d3-shape (ISC), rectangles, secteurs et polygones de Recharts (MIT).

use super::value::{js, js_round, round4};
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

/// Forme d'une courbe entre deux points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurveType {
    #[default]
    Linear,
    Natural,
    /// Sans dépasser les valeurs, dans le sens de l'axe des catégories.
    Monotone,
    Step,
    StepBefore,
    StepAfter,
}

/// Chemin de d3 : trois décimales au plus.
#[derive(Default)]
struct Path(String);

impl Path {
    fn push(&mut self, command: char, values: &[f64]) {
        self.0.push(command);
        for (i, n) in values.iter().enumerate() {
            let comma = if i == 0 { "" } else { "," };
            let _ = write!(self.0, "{comma}{}", js(js_round(n * 1e3) / 1e3));
        }
    }
}

/// Trace un segment ; `join` relie son premier point au précédent.
fn segment(path: &mut Path, kind: CurveType, flip: bool, points: &[Point], join: bool) {
    let Some(first) = points.first() else { return };
    path.push(if join { 'L' } else { 'M' }, &[first.x, first.y]);
    match kind {
        CurveType::Linear => points[1..].iter().for_each(|p| path.push('L', &[p.x, p.y])),
        CurveType::Natural => natural(path, points),
        CurveType::Monotone => monotone(path, points, flip),
        CurveType::Step | CurveType::StepBefore | CurveType::StepAfter => {
            let t = match kind {
                CurveType::StepBefore => 0.0,
                CurveType::StepAfter => 1.0,
                _ => 0.5,
            };
            // La ligne de base d'une aire est parcourue à l'envers.
            let t = if join { 1.0 - t } else { t };
            for pair in points.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                if t <= 0.0 {
                    path.push('L', &[a.x, b.y]);
                    path.push('L', &[b.x, b.y]);
                } else {
                    let x = a.x * (1.0 - t) + b.x * t;
                    path.push('L', &[x, a.y]);
                    path.push('L', &[x, b.y]);
                }
            }
            if 0.0 < t && t < 1.0 && points.len() >= 2 {
                let last = points[points.len() - 1];
                path.push('L', &[last.x, last.y]);
            }
        }
    }
}

fn natural(path: &mut Path, points: &[Point]) {
    if points.len() == 2 {
        path.push('L', &[points[1].x, points[1].y]);
    }
    if points.len() < 3 {
        return;
    }
    fn controls(x: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let n = x.len() - 1;
        let (mut a, mut b, mut r) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        (a[0], b[0], r[0]) = (0.0, 2.0, x[0] + 2.0 * x[1]);
        for i in 1..n - 1 {
            (a[i], b[i], r[i]) = (1.0, 4.0, 4.0 * x[i] + 2.0 * x[i + 1]);
        }
        (a[n - 1], b[n - 1], r[n - 1]) = (2.0, 7.0, 8.0 * x[n - 1] + x[n]);
        for i in 1..n {
            let m = a[i] / b[i - 1];
            b[i] -= m;
            r[i] -= m * r[i - 1];
        }
        a[n - 1] = r[n - 1] / b[n - 1];
        for i in (0..n - 1).rev() {
            a[i] = (r[i] - a[i + 1]) / b[i];
        }
        b[n - 1] = (x[n] + a[n - 1]) / 2.0;
        for i in 0..n - 1 {
            b[i] = 2.0 * x[i + 1] - a[i + 1];
        }
        (a, b)
    }
    let (xa, xb) = controls(&points.iter().map(|p| p.x).collect::<Vec<_>>());
    let (ya, yb) = controls(&points.iter().map(|p| p.y).collect::<Vec<_>>());
    for (i, p) in points[1..].iter().enumerate() {
        path.push('C', &[xa[i], ya[i], xb[i], yb[i], p.x, p.y]);
    }
}

fn monotone(path: &mut Path, points: &[Point], flip: bool) {
    let turn = |p: Point| if flip { Point { x: p.y, y: p.x } } else { p };
    let mut p: Vec<Point> = points.iter().copied().map(turn).collect();
    p.dedup();
    let sign = |n: f64| if n < 0.0 { -1.0 } else { 1.0 };
    let slope = |a: Point, b: Point| if b.x == a.x { 0.0 } else { (b.y - a.y) / (b.x - a.x) };
    // Pente au point du milieu, puis aux extrémités.
    let inner = |a: Point, b: Point, c: Point| {
        let (h0, h1, s0, s1) = (b.x - a.x, c.x - b.x, slope(a, b), slope(b, c));
        let mean = (s0 * h1 + s1 * h0) / (h0 + h1);
        let t: f64 = (sign(s0) + sign(s1)) * s0.abs().min(s1.abs()).min(0.5 * mean.abs());
        if t.is_nan() { 0.0 } else { t }
    };
    let outer = |a: Point, b: Point, t: f64| if b.x == a.x { t } else { (3.0 * slope(a, b) - t) / 2.0 };
    let mut push = |a: Point, b: Point, t0: f64, t1: f64| {
        let dx = (b.x - a.x) / 3.0;
        let (c1, c2) = (Point { x: a.x + dx, y: a.y + dx * t0 }, Point { x: b.x - dx, y: b.y - dx * t1 });
        let (c1, c2, b) = (turn(c1), turn(c2), turn(b));
        path.push('C', &[c1.x, c1.y, c2.x, c2.y, b.x, b.y]);
    };
    match p.len() {
        0 | 1 => {}
        2 => path.push('L', &[points[points.len() - 1].x, points[points.len() - 1].y]),
        n => {
            let mut t0 = 0.0;
            for i in 1..n - 1 {
                let t1 = inner(p[i - 1], p[i], p[i + 1]);
                push(p[i - 1], p[i], if i == 1 { outer(p[0], p[1], t1) } else { t0 }, t1);
                t0 = t1;
            }
            push(p[n - 2], p[n - 1], t0, outer(p[n - 2], p[n - 1], t0));
        }
    }
}

/// Suites de points présents ; `connect` passe par-dessus les trous.
fn runs(points: &[Option<Point>], connect: bool) -> Vec<std::ops::Range<usize>> {
    let mut runs: Vec<std::ops::Range<usize>> = vec![];
    for (i, _) in points.iter().enumerate().filter(|(_, p)| p.is_some()) {
        match runs.last_mut() {
            Some(run) if run.end == i || connect => run.end = i + 1,
            _ => runs.push(i..i + 1),
        }
    }
    runs
}

/// Ligne passant par les points ; une valeur absente la coupe.
pub(crate) fn line(kind: CurveType, flip: bool, points: &[Option<Point>], connect: bool) -> String {
    let mut path = Path::default();
    for run in runs(points, connect) {
        let run: Vec<Point> = points[run].iter().copied().flatten().collect();
        segment(&mut path, kind, flip, &run, false);
        if run.len() == 1 {
            path.0.push('Z');
        }
    }
    path.0
}

/// Aire entre la ligne et sa base, point par point.
pub(crate) fn area(kind: CurveType, flip: bool, top: &[Option<Point>], base: &[Point], connect: bool) -> String {
    let mut path = Path::default();
    for run in runs(top, connect) {
        let (over, mut under): (Vec<Point>, Vec<Point>) = run.filter_map(|i| Some((top[i]?, *base.get(i)?))).unzip();
        under.reverse();
        segment(&mut path, kind, flip, &over, false);
        segment(&mut path, kind, flip, &under, true);
        path.0.push('Z');
    }
    path.0
}

/// Arrondi des coins d'une barre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarRadius {
    Same(f64),
    /// Haut gauche, haut droit, bas droit, bas gauche.
    Corners([f64; 4]),
}

impl Default for BarRadius {
    fn default() -> Self {
        Self::Same(0.0)
    }
}

impl From<f64> for BarRadius {
    fn from(radius: f64) -> Self {
        Self::Same(radius)
    }
}

impl From<i32> for BarRadius {
    fn from(radius: i32) -> Self {
        Self::Same(radius.into())
    }
}

impl From<[i32; 4]> for BarRadius {
    fn from(corners: [i32; 4]) -> Self {
        Self::Corners(corners.map(f64::from))
    }
}

fn r(n: f64) -> String {
    js(round4(n))
}

pub(crate) fn rectangle(x: f64, y: f64, width: f64, height: f64, radius: BarRadius) -> String {
    let (w, h) = (round4(width), round4(height));
    let most = (w.abs() / 2.0).min(h.abs() / 2.0);
    let (sx, sy) = (if w >= 0.0 { 1.0 } else { -1.0 }, if h >= 0.0 { 1.0 } else { -1.0 });
    let turn = u8::from((h >= 0.0) == (w >= 0.0));
    let (right, bottom) = (x + width, y + height);
    match radius {
        BarRadius::Corners(corners) if most > 0.0 => {
            let [a, b, c, d] = corners.map(|n| n.min(most));
            let mut path = format!("M{},{}", r(x), r(y + sy * a));
            let arc = |n: f64, gap: &str, x: f64, y: f64| {
                if n > 0.0 { format!("A {0},{0},0,0,{turn},{gap}{1},{2}", r(n), r(x), r(y)) } else { String::new() }
            };
            const GAP: &str = "\n        ";
            path += &arc(a, "", x + sx * a, y);
            let _ = write!(path, "L {},{}", r(right - sx * b), r(y));
            path += &arc(b, GAP, right, y + sy * b);
            let _ = write!(path, "L {},{}", r(right), r(bottom - sy * c));
            path += &arc(c, GAP, right - sx * c, bottom);
            let _ = write!(path, "L {},{}", r(x + sx * d), r(bottom));
            path += &arc(d, GAP, x, bottom - sy * d);
            path + "Z"
        }
        BarRadius::Same(radius) if most > 0.0 && radius > 0.0 => {
            let n = radius.min(most);
            let arc = |x: f64, y: f64| format!("\n            A {0},{0},0,0,{turn},{1},{2}", r(n), r(x), r(y));
            let side = |x: f64, y: f64| format!("\n            L {},{}", r(x), r(y));
            [
                format!("M {},{}", r(x), r(y + sy * n)),
                arc(x + sx * n, y),
                side(right - sx * n, y),
                arc(right, y + sy * n),
                side(right, bottom - sy * n),
                arc(right - sx * n, bottom),
                side(x + sx * n, bottom),
                arc(x, bottom - sy * n),
                " Z".into(),
            ]
            .concat()
        }
        _ => format!("M {},{} h {} v {} h {} Z", r(x), r(y), r(width), r(height), r(-width)),
    }
}

/// Point d'un cercle ; les angles montent dans le sens inverse des aiguilles d'une montre, depuis la droite.
pub(crate) fn polar(cx: f64, cy: f64, radius: f64, angle: f64) -> Point {
    let turn = -std::f64::consts::PI / 180.0 * angle;
    Point { x: cx + turn.cos() * radius, y: cy + turn.sin() * radius }
}

/// Part d'un anneau ou d'un disque. Angles en degrés.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SectorShape {
    pub cx: f64,
    pub cy: f64,
    pub inner_radius: f64,
    pub outer_radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
    pub corner_radius: f64,
}

pub(crate) fn sign(n: f64) -> f64 {
    if n == 0.0 {
        0.0
    } else if n > 0.0 {
        1.0
    } else {
        -1.0
    }
}

impl SectorShape {
    /// Tracé SVG ; rien pour une part sans épaisseur ni angle.
    pub fn path(&self) -> Option<String> {
        let &Self { inner_radius: inner, outer_radius: outer, start_angle: start, end_angle: end, .. } = self;
        if outer < inner || start == end {
            return None;
        }
        let depth = outer - inner;
        let corner = self.corner_radius.min(depth);
        Some(if corner > 0.0 && (start - end).abs() < 360.0 {
            self.rounded(corner.min(depth / 2.0))
        } else {
            self.plain()
        })
    }

    fn plain(&self) -> String {
        let &Self { cx, cy, inner_radius: inner, outer_radius: outer, start_angle: start, .. } = self;
        let angle = sign(self.end_angle - start) * (self.end_angle - start).abs().min(359.999);
        let end = start + angle;
        let large = u8::from(angle.abs() > 180.0);
        let at = |radius, angle| {
            let p = polar(cx, cy, radius, angle);
            (r(p.x), r(p.y))
        };
        let ((x0, y0), (x1, y1), o) = (at(outer, start), at(outer, end), r(outer));
        let sweep = u8::from(start > end);
        let path = format!("M {x0},{y0}\n    A {o},{o},0,\n    {large},{sweep},\n    {x1},{y1}\n  ");
        if inner > 0.0 {
            let ((x0, y0), (x1, y1), i) = (at(inner, start), at(inner, end), r(inner));
            let sweep = u8::from(start <= end);
            let gap = "\n            ";
            format!("{path}L {x1},{y1}{gap}A {i},{i},0,{gap}{large},{sweep},{gap}{x0},{y0} Z")
        } else {
            format!("{path}L {},{} Z", r(cx), r(cy))
        }
    }

    fn rounded(&self, corner: f64) -> String {
        let &Self { cx, cy, inner_radius: inner, outer_radius: outer, start_angle: start, end_angle: end, .. } = self;
        let turn = sign(end - start);
        // Cercle tangent au bord de la part et à l'un de ses côtés : contact sur l'arc, contact sur le côté, angle pris.
        let tangent = |radius: f64, angle: f64, turn: f64, outside: bool| {
            let center = radius + if outside { corner } else { -corner };
            let theta = (corner / center).asin() / (std::f64::consts::PI / 180.0);
            let side = center * (theta * (std::f64::consts::PI / 180.0)).cos();
            (polar(cx, cy, radius, angle + turn * theta), polar(cx, cy, side, angle), theta)
        };
        let (so_arc, so_side, so) = tangent(outer, start, turn, false);
        let (eo_arc, eo_side, eo) = tangent(outer, end, -turn, false);
        let outer_arc = (start - end).abs() - so - eo;
        if outer_arc < 0.0 {
            return self.plain();
        }
        let p = |p: Point| format!("{},{}", r(p.x), r(p.y));
        let (c, back, forth) = (r(corner), u8::from(turn < 0.0), u8::from(turn > 0.0));
        let mut path = format!(
            "M {}\n    A{c},{c},0,0,{back},{}\n    A{o},{o},0,{},{back},{}\n    A{c},{c},0,0,{back},{}\n  ",
            p(so_side),
            p(so_arc),
            u8::from(outer_arc > 180.0),
            p(eo_arc),
            p(eo_side),
            o = r(outer),
        );
        if inner > 0.0 {
            let (si_arc, si_side, si) = tangent(inner, start, turn, true);
            let (ei_arc, ei_side, ei) = tangent(inner, end, -turn, true);
            let inner_arc = (start - end).abs() - si - ei;
            let gap = "\n      ";
            let _ = write!(
                path,
                "L{}{gap}A{c},{c},0,0,{back},{}{gap}A{i},{i},0,{},{forth},{}{gap}A{c},{c},0,0,{back},{}Z",
                p(ei_side),
                p(ei_arc),
                u8::from(inner_arc > 180.0),
                p(si_arc),
                p(si_side),
                i = r(inner),
            );
        } else {
            let _ = write!(path, "L{},{}Z", r(cx), r(cy));
        }
        path
    }
}

/// Polygone fermé ; Recharts revient au premier point avant de fermer.
pub(crate) fn polygon(points: &[Point]) -> String {
    let mut path = String::new();
    for (i, p) in points.iter().chain(points.first()).enumerate() {
        let _ = write!(path, "{}{},{}", if i == 0 { 'M' } else { 'L' }, r(p.x), r(p.y));
    }
    path + "Z"
}

/// Anneau d'une grille polaire, sans arrondi.
pub(crate) fn web(cx: f64, cy: f64, radius: f64, angles: &[f64]) -> String {
    let mut path = String::new();
    for (i, angle) in angles.iter().enumerate() {
        let p = polar(cx, cy, radius, *angle);
        let _ = write!(path, "{} {},{}", if i == 0 { 'M' } else { 'L' }, js(p.x), js(p.y));
    }
    path + "Z"
}

/// Courbe `ease` telle que Recharts la résout, précision comprise.
pub(crate) fn ease(t: f64) -> f64 {
    const ACCURACY: f64 = 1e-4;
    let factors = |c1: f64, c2: f64| [0.0, 3.0 * c1, 3.0 * c2 - 6.0 * c1, 3.0 * c1 - 3.0 * c2 + 1.0];
    let at = |f: [f64; 4], x: f64| f[0] + f[1] * x + f[2] * x.powi(2) + f[3] * x.powi(3);
    let (fx, fy) = (factors(0.25, 0.25), factors(0.1, 1.0));
    let slope = [fx[1], fx[2] * 2.0, fx[3] * 3.0, 0.0];
    let t = t.min(1.0);
    let mut x = t;
    for _ in 0..8 {
        let (value, derived) = (at(fx, x) - t, at(slope, x));
        if (value - t).abs() < ACCURACY || derived < ACCURACY {
            break;
        }
        x = (x - value / derived).clamp(0.0, 1.0);
    }
    at(fy, x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Résultats de Recharts et de d3, écrits par `tools/parity/chart-fixtures.mjs`.
    fn fixtures(name: &str) -> Vec<Value> {
        let all: Value = serde_json::from_str(include_str!("fixtures.json")).unwrap();
        all[name].as_array().unwrap().clone()
    }

    fn n(value: &Value) -> f64 {
        value.as_f64().unwrap()
    }

    fn points(value: &Value) -> Vec<Option<Point>> {
        let pairs = value.as_array().unwrap();
        pairs.iter().map(|p| p.is_array().then(|| Point { x: n(&p[0]), y: n(&p[1]) })).collect()
    }

    #[test]
    fn curves_match_d3() {
        for case in fixtures("curves") {
            let (kind, flip) = match case["type"].as_str().unwrap() {
                "natural" => (CurveType::Natural, false),
                "monotoneX" => (CurveType::Monotone, false),
                "monotoneY" => (CurveType::Monotone, true),
                "step" => (CurveType::Step, false),
                "stepBefore" => (CurveType::StepBefore, false),
                "stepAfter" => (CurveType::StepAfter, false),
                _ => (CurveType::Linear, false),
            };
            let top = points(&case["points"]);
            let base: Vec<Point> = points(&case["base"]).into_iter().flatten().collect();
            assert_eq!(line(kind, flip, &top, false), case["line"].as_str().unwrap(), "{kind:?} {top:?}");
            assert_eq!(area(kind, flip, &top, &base, false), case["area"].as_str().unwrap(), "{kind:?} {top:?}");
        }
    }

    #[test]
    fn shapes_match_recharts() {
        for case in fixtures("rectangles") {
            let a = |i: usize| n(&case["at"][i]);
            let radius = match &case["radius"] {
                Value::Array(c) => BarRadius::Corners([n(&c[0]), n(&c[1]), n(&c[2]), n(&c[3])]),
                radius => BarRadius::Same(n(radius)),
            };
            assert_eq!(rectangle(a(0), a(1), a(2), a(3), radius), case["path"].as_str().unwrap());
        }
        for case in fixtures("sectors") {
            let a = |i: usize| n(&case["at"][i]);
            let shape = SectorShape {
                cx: a(0),
                cy: a(1),
                inner_radius: a(2),
                outer_radius: a(3),
                start_angle: a(4),
                end_angle: a(5),
                corner_radius: a(6),
            };
            assert_eq!(shape.path().as_deref(), case["path"].as_str(), "{shape:?}");
        }
    }

    #[test]
    fn ease_matches_recharts() {
        for case in fixtures("ease") {
            assert!((ease(n(&case[0])) - n(&case[1])).abs() < 1e-12);
        }
    }

    #[test]
    fn ticks_match_recharts() {
        let numbers = |value: &Value| value.as_array().unwrap().iter().map(n).collect::<Vec<_>>();
        for case in fixtures("ticks") {
            let (domain, decimals) = ([n(&case[0]), n(&case[1])], case[2].as_bool().unwrap());
            assert_eq!(
                super::super::scale::nice_ticks(domain, 5, decimals),
                numbers(&case[3]),
                "{domain:?} {decimals}"
            );
            assert_eq!(
                super::super::scale::fixed_ticks(domain, 5, decimals),
                numbers(&case[4]),
                "{domain:?} {decimals}"
            );
            assert_eq!(super::super::scale::d3_ticks(domain[0], domain[1], 5.0), numbers(&case[5]), "{domain:?}");
        }
    }
}
