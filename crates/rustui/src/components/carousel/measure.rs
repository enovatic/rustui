//! Mesures du carrousel : positions d'arrêt, limites, diapositives à déplacer en boucle. Sans accès à la page.

use super::options::{CarouselAlign, CarouselContain, CarouselDirection, CarouselGroup, CarouselOptions};
use crate::overlay::dom::RoundUp;
use std::ops::Range;

/// Écart, en pixels, que les arrondis du navigateur peuvent causer.
const PIXEL_TOLERANCE: f64 = 2.0;

pub(super) fn sign(n: f64) -> f64 {
    if n == 0.0 || n.is_nan() { 0.0 } else { n.signum() }
}

/// Part dont `b` dépasse `a`, en valeur absolue.
pub(super) fn excess(b: f64, a: f64) -> f64 {
    if b == 0.0 || a == 0.0 || b.abs() <= a.abs() { 0.0 } else { ((b.abs() - a.abs()) / b).abs() }
}

/// Place d'un élément dans son parent, telle que la mesurent `offsetLeft` et ses voisins.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Rect {
    pub top: f64,
    pub left: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Axis {
    pub vertical: bool,
    rtl: bool,
}

impl Axis {
    pub fn new(vertical: bool, direction: CarouselDirection) -> Self {
        Self { vertical, rtl: direction == CarouselDirection::Rtl }
    }

    pub fn size(self, rect: Rect) -> f64 {
        if self.vertical { rect.height } else { rect.width }
    }

    fn start(self, rect: Rect) -> f64 {
        match (self.vertical, self.rtl) {
            (true, _) => rect.top,
            (false, false) => rect.left,
            (false, true) => rect.left + rect.width,
        }
    }

    fn end(self, rect: Rect) -> f64 {
        match (self.vertical, self.rtl) {
            (true, _) => rect.top + rect.height,
            (false, false) => rect.left + rect.width,
            (false, true) => rect.left,
        }
    }

    /// Nom du côté où finit le contenu.
    pub fn end_edge(self) -> &'static str {
        match (self.vertical, self.rtl) {
            (true, _) => "bottom",
            (false, false) => "right",
            (false, true) => "left",
        }
    }

    pub fn direction(self, n: f64) -> f64 {
        if !self.vertical && self.rtl { -n } else { n }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Limit {
    pub min: f64,
    pub max: f64,
}

impl Limit {
    pub fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }

    pub fn length(self) -> f64 {
        (self.min - self.max).abs()
    }

    pub fn reached_min(self, n: f64) -> bool {
        n < self.min
    }

    pub fn reached_max(self, n: f64) -> bool {
        n > self.max
    }

    pub fn reached_any(self, n: f64) -> bool {
        self.reached_min(n) || self.reached_max(n)
    }

    pub fn constrain(self, n: f64) -> f64 {
        if self.reached_min(n) {
            self.min
        } else if self.reached_max(n) {
            self.max
        } else {
            n
        }
    }

    /// Ramène une position dans les limites en ôtant des tours entiers.
    pub fn remove_offset(self, n: f64) -> f64 {
        let length = self.length();
        if length == 0.0 { n } else { n - length * ((n - self.max) / length).ceil() }
    }

    /// Avancement, de 0 au début à 1 à la fin.
    pub fn progress(self, n: f64) -> f64 {
        let length = self.length();
        if length == 0.0 { 0.0 } else { (self.max - n) / length }
    }
}

/// Rang parmi `count` positions, borné ou en boucle.
pub(super) fn wrap(n: isize, count: usize, looped: bool) -> usize {
    let last = count.saturating_sub(1) as isize;
    let end = last + 1;
    if looped { ((end + n) % end).unsigned_abs() } else { n.clamp(0, last) as usize }
}

/// Diapositive qui change de côté pour que la boucle n'ait pas de trou.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LoopPoint {
    pub slide: usize,
    pub at: f64,
    /// Décalage avant et après ce point.
    pub before: f64,
    pub after: f64,
}

/// Ce que le carrousel doit savoir lire sur la page avant de calculer.
pub(super) struct Boxes {
    pub container: Rect,
    pub slides: Vec<Rect>,
    /// Marge extérieure de la dernière diapositive, au bord de fin.
    pub end_margin: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Layout {
    pub axis: Axis,
    pub looped: bool,
    /// Taille visible.
    pub view: f64,
    /// Taille de toutes les diapositives, écarts compris.
    pub content: f64,
    /// Positions d'arrêt.
    pub snaps: Vec<f64>,
    pub limit: Limit,
    /// Diapositives que montre chaque position d'arrêt.
    pub registry: Vec<Vec<usize>>,
    pub loop_points: Vec<LoopPoint>,
    can_loop: bool,
}

impl Layout {
    /// Sans assez de diapositives pour boucler, le carrousel ne boucle pas.
    pub fn new(options: &CarouselOptions, axis: Axis, boxes: &Boxes) -> Self {
        let layout = Self::measure(options, axis, boxes, options.r#loop);
        if layout.looped && !layout.can_loop { Self::measure(options, axis, boxes, false) } else { layout }
    }

    fn measure(options: &CarouselOptions, axis: Axis, boxes: &Boxes, looped: bool) -> Self {
        let slides = &boxes.slides;
        let contained = options.contain_scroll != CarouselContain::Off;
        let contain = !looped && contained;
        let container = boxes.container;
        let view = axis.size(container);
        let last = slides.len().saturating_sub(1);

        let edge_gap = !slides.is_empty() && (looped || contained);
        let start_gap = if edge_gap { (axis.start(container) - axis.start(slides[0])).abs() } else { 0.0 };
        let end_gap = if edge_gap { boxes.end_margin } else { 0.0 };
        let sizes: Vec<f64> = slides.iter().map(|rect| axis.size(*rect)).collect();
        let with_gaps: Vec<f64> = (0..slides.len())
            .map(|i| {
                let size = match i {
                    0 => sizes[0] + start_gap,
                    i if i == last => sizes[i] + end_gap,
                    _ => axis.start(slides[i + 1]) - axis.start(slides[i]),
                };
                size.abs()
            })
            .collect();

        let groups = match options.slides_to_scroll {
            CarouselGroup::Count(count) => {
                let count = count.max(1);
                (0..slides.len()).step_by(count).map(|i| i..(i + count).min(slides.len())).collect()
            }
            CarouselGroup::Auto => {
                let gaps = if looped { (0.0, 0.0) } else { (axis.direction(start_gap), axis.direction(end_gap)) };
                fitting_groups(axis, view, container, slides, gaps)
            }
        };

        let slide_snaps: Vec<f64> =
            slides.iter().map(|rect| -(axis.start(container) - axis.start(*rect)).abs()).collect();
        let aligned: Vec<f64> = groups
            .iter()
            .enumerate()
            .map(|(i, group)| {
                let size = (axis.end(slides[group.end - 1]) - axis.start(slides[group.start])).abs();
                slide_snaps[group.start] + align(&options.align, view, size, i)
            })
            .collect();

        let content = match slides.is_empty() {
            true => 0.0,
            false => with_gaps[last] - slide_snaps[last],
        };
        let (bounded, kept) = bound(&aligned, view, content);
        let snaps = match contain {
            false => aligned,
            true if slides.is_empty() => Vec::new(),
            true if content <= view + PIXEL_TOLERANCE => vec![0.0],
            true if options.contain_scroll == CarouselContain::KeepSnaps => bounded,
            true => bounded[kept.clone()].to_vec(),
        };

        let max = snaps.first().copied().unwrap_or(0.0);
        let min = if looped { max - content } else { snaps.last().copied().unwrap_or(0.0) };
        let trims = contain && options.contain_scroll == CarouselContain::TrimSnaps;
        let (loop_points, can_loop) = loop_points(view, content, &sizes, &with_gaps, &slide_snaps, max);
        Self {
            axis,
            looped,
            view,
            content,
            registry: register(&groups, slides.len(), snaps.len(), trims.then_some(kept)),
            snaps,
            limit: Limit::new(min, max),
            loop_points,
            can_loop,
        }
    }

    pub fn wrap(&self, n: isize) -> usize {
        wrap(n, self.snaps.len(), self.looped)
    }

    /// Distance la plus courte : en boucle, l'autre sens peut l'être. Un sens peut être imposé, `1` ou `-1`.
    pub fn shortcut(&self, target: f64, direction: f64) -> f64 {
        if !self.looped {
            return target;
        }
        let targets = [target, target + self.content, target - self.content];
        let nearest = |list: &[f64]| list.iter().copied().min_by(|a, b| a.abs().total_cmp(&b.abs()));
        if direction == 0.0 {
            return nearest(&targets).unwrap_or(target);
        }
        let matching: Vec<f64> = targets.into_iter().filter(|target| sign(*target) == direction).collect();
        nearest(&matching).unwrap_or(target - self.content * 2.0)
    }

    /// Distance de `from` à une position d'arrêt.
    pub fn by_index(&self, from: f64, index: usize, direction: f64) -> f64 {
        self.snaps.get(index).map_or(0.0, |snap| self.shortcut(snap - from, direction))
    }

    /// Position d'arrêt la plus proche de `from + distance`, et la distance qui y mène si `snap` le demande.
    pub fn by_distance(&self, from: f64, distance: f64, snap: bool) -> (usize, f64) {
        let target = from + distance;
        let inside = if self.looped { self.limit.remove_offset(target) } else { self.limit.constrain(target) };
        let gaps = self.snaps.iter().map(|snap| self.shortcut(snap - inside, 0.0).abs()).enumerate();
        let index = gaps.min_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |(index, _)| index);
        if !snap || (!self.looped && self.limit.reached_any(target)) {
            return (index, distance);
        }
        (index, distance + self.by_index(inside, index, 0.0))
    }
}

fn align(align: &CarouselAlign, view: f64, size: f64, index: usize) -> f64 {
    match align {
        CarouselAlign::Start => 0.0,
        CarouselAlign::Center => (view - size) / 2.0,
        CarouselAlign::End => view - size,
        CarouselAlign::Custom(measure) => measure(view, size, index),
    }
}

/// Groupes d'autant de diapositives que la zone en montre en entier.
fn fitting_groups(axis: Axis, view: f64, container: Rect, slides: &[Rect], gaps: (f64, f64)) -> Vec<Range<usize>> {
    let mut starts = vec![0];
    for (i, slide) in slides.iter().enumerate().skip(1) {
        let first = starts[starts.len() - 1];
        let from = axis.start(container) - axis.start(slides[first]);
        let to = axis.start(container) - axis.end(*slide);
        let before = if first == 0 { gaps.0 } else { 0.0 };
        let after = if i == slides.len() - 1 { gaps.1 } else { 0.0 };
        if (to - after - (from + before)).abs() > view + PIXEL_TOLERANCE {
            starts.push(i);
        }
    }
    let ends = starts.iter().copied().skip(1).chain([slides.len()]);
    starts.iter().copied().zip(ends).map(|(from, to)| from..to).filter(|group| !group.is_empty()).collect()
}

/// Positions ramenées au contenu, et celles qui restent quand on ôte les doublons des deux bouts.
fn bound(aligned: &[f64], view: f64, content: f64) -> (Vec<f64>, Range<usize>) {
    let limit = Limit::new(view - content, 0.0);
    let last = aligned.len().saturating_sub(1);
    let bounded: Vec<f64> = aligned
        .iter()
        .enumerate()
        .map(|(i, snap)| {
            let snap = limit.constrain(*snap);
            let snap = match i {
                0 => limit.max,
                i if i == last => limit.min,
                _ if (limit.min - snap).abs() <= 1.0 => limit.min,
                _ if (limit.max - snap).abs() <= 1.0 => limit.max,
                _ => snap,
            };
            sign(snap) * (snap.abs() * 1000.0).round_ties_up() / 1000.0
        })
        .collect();
    let (Some(first), Some(end)) = (bounded.first(), bounded.last()) else { return (bounded, 0..0) };
    let from = bounded.iter().rposition(|snap| snap == first).unwrap_or(0);
    let to = bounded.iter().position(|snap| snap == end).unwrap_or(0) + 1;
    (bounded, from..to.max(from))
}

fn register(groups: &[Range<usize>], slides: usize, snaps: usize, kept: Option<Range<usize>>) -> Vec<Vec<usize>> {
    if snaps == 1 {
        return vec![(0..slides).collect()];
    }
    let Some(kept) = kept else { return groups.iter().map(|group| group.clone().collect()).collect() };
    // Les diapositives que cachent les doublons ôtés rejoignent la première et la dernière position.
    let groups = &groups[kept];
    let last = groups.len().saturating_sub(1);
    let range = |(i, group): (usize, &Range<usize>)| match i {
        0 => (0..group.end).collect(),
        i if i == last => (group.start..slides).collect(),
        _ => group.clone().collect(),
    };
    groups.iter().enumerate().map(range).collect()
}

/// Diapositives à déplacer en boucle, et s'il y en a assez pour que le vide ne se voie jamais.
fn loop_points(
    view: f64,
    content: f64,
    sizes: &[f64],
    with_gaps: &[f64],
    snaps: &[f64],
    first: f64,
) -> (Vec<LoopPoint>, bool) {
    const ROUNDING: f64 = 0.5;
    let filling = |order: &mut dyn Iterator<Item = usize>, gap: f64| {
        let mut left = gap;
        let mut chosen = Vec::new();
        for i in order {
            if left > 0.0 {
                chosen.push(i);
                left -= with_gaps[i];
            }
        }
        chosen
    };
    let before = filling(&mut (0..sizes.len()).rev(), first);
    let after = filling(&mut (0..sizes.len()), view - first - 1.0);
    let points: Vec<LoopPoint> = before
        .into_iter()
        .map(|slide| LoopPoint {
            slide,
            at: snaps[slide] - sizes[slide] + ROUNDING + content,
            before: -content,
            after: 0.0,
        })
        .chain(after.into_iter().map(|slide| LoopPoint {
            slide,
            at: snaps[slide] + view - ROUNDING - content,
            before: 0.0,
            after: content,
        }))
        .collect();
    let total: f64 = with_gaps.iter().sum();
    let can_loop = points.iter().all(|point| view - (total - with_gaps[point.slide]) <= 0.1);
    (points, can_loop)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Corners = (f64, f64, f64, f64);

    struct Reference {
        vertical: bool,
        rtl: bool,
        align: CarouselAlign,
        contain: CarouselContain,
        group: CarouselGroup,
        looped: bool,
        container: Corners,
        slides: &'static [Corners],
        end_margin: f64,
        loops: bool,
        content: f64,
        snaps: &'static [f64],
        progress: &'static [f64],
        registry: &'static [&'static [usize]],
        loop_points: &'static [(usize, f64, f64, f64)],
        from: f64,
        moves: &'static [(f64, bool, usize, f64)],
        jumps: &'static [(usize, f64, f64)],
    }

    fn rect((top, left, width, height): Corners) -> Rect {
        Rect { top, left, width, height }
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    /// Les mesures et les distances sont celles d'Embla, sur des carrousels tirés au hasard.
    #[test]
    fn measures_like_the_original() {
        for (i, case) in include!("measure_reference.in").into_iter().enumerate() {
            let direction = if case.rtl { CarouselDirection::Rtl } else { CarouselDirection::Ltr };
            let options = CarouselOptions {
                align: case.align,
                contain_scroll: case.contain,
                slides_to_scroll: case.group,
                direction,
                r#loop: case.looped,
                ..CarouselOptions::default()
            };
            let boxes = Boxes {
                container: rect(case.container),
                slides: case.slides.iter().copied().map(rect).collect(),
                end_margin: case.end_margin,
            };
            let layout = Layout::new(&options, Axis::new(case.vertical, direction), &boxes);
            assert_eq!(layout.looped, case.loops, "cas {i} : boucle");
            assert!(near(layout.limit.length(), case.content), "cas {i} : longueur {:?}", layout.limit);
            assert_eq!(layout.snaps.len(), case.snaps.len(), "cas {i} : {:?} {:?}", layout.snaps, case.snaps);
            let progress = layout.snaps.iter().map(|snap| layout.limit.progress(*snap));
            assert!(layout.snaps.iter().zip(case.snaps).all(|(a, b)| near(*a, *b)), "cas {i} : {:?}", layout.snaps);
            assert!(progress.zip(case.progress).all(|(a, b)| near(a, *b)), "cas {i} : avancement");
            assert_eq!(layout.registry, case.registry, "cas {i} : groupes");
            if case.loops {
                let points: Vec<_> = layout.loop_points.iter().map(|p| (p.slide, p.at, p.before, p.after)).collect();
                assert_eq!(points, case.loop_points, "cas {i} : points de boucle");
            }
            for (distance, snap, index, result) in case.moves {
                let (at, moved) = layout.by_distance(case.from, *distance, *snap);
                assert!(
                    at == *index && near(moved, *result),
                    "cas {i} : {distance} donne {at} {moved}, {index} {result}"
                );
            }
            for (index, direction, result) in case.jumps {
                let moved = layout.by_index(case.from, *index, *direction);
                assert!(near(moved, *result), "cas {i} : position {index}, {moved} au lieu de {result}");
            }
        }
    }

    #[test]
    fn index_stays_in_range() {
        assert_eq!([wrap(-1, 5, false), wrap(7, 5, false), wrap(0, 0, false)], [0, 4, 0]);
        assert_eq!([wrap(-1, 5, true), wrap(5, 5, true), wrap(6, 5, true)], [4, 0, 1]);
    }

    #[test]
    fn empty_carousel_has_no_snap() {
        let boxes = Boxes { container: rect((0.0, 0.0, 300.0, 200.0)), slides: Vec::new(), end_margin: 0.0 };
        let axis = Axis::new(false, CarouselDirection::Ltr);
        for looped in [false, true] {
            let options = CarouselOptions { r#loop: looped, ..CarouselOptions::default() };
            let layout = Layout::new(&options, axis, &boxes);
            assert!(layout.snaps.is_empty() && layout.registry.is_empty());
            assert_eq!(layout.by_distance(0.0, 40.0, true).0, 0);
        }
    }
}
