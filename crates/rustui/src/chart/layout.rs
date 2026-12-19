//! Géométrie d'un graphique, calculée sans navigateur : d'après les sélecteurs de Recharts (MIT).

use super::path::{Point, SectorShape, polar, sign};
use super::scale::{Scale, d3_ticks, fixed_ticks, nice_ticks, unique};
use super::value::{ChartRow, ChartValue};

/// Longueur en pixels, ou en pourcentage de la place disponible (`"20%"`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChartSize {
    Px(f64),
    Percent(f64),
}

impl ChartSize {
    pub(crate) fn of(self, total: f64) -> f64 {
        match self {
            Self::Px(n) => n,
            Self::Percent(n) => total * n / 100.0,
        }
    }
}

impl From<f64> for ChartSize {
    fn from(n: f64) -> Self {
        Self::Px(n)
    }
}

impl From<i32> for ChartSize {
    fn from(n: i32) -> Self {
        Self::Px(n.into())
    }
}

impl From<&str> for ChartSize {
    /// Un texte illisible vaut zéro.
    fn from(text: &str) -> Self {
        match text.strip_suffix('%') {
            Some(n) => Self::Percent(n.trim().parse().unwrap_or_default()),
            None => Self::Px(text.trim().parse().unwrap_or_default()),
        }
    }
}

/// Espace laissé autour du dessin, en pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartMargin {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Default for ChartMargin {
    fn default() -> Self {
        Self::all(5.0)
    }
}

impl ChartMargin {
    pub const fn all(n: f64) -> Self {
        Self { top: n, right: n, bottom: n, left: n }
    }

    pub const fn new(top: f64, right: f64, bottom: f64, left: f64) -> Self {
        Self { top, right, bottom, left }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Layout {
    #[default]
    Horizontal,
    Vertical,
    /// Angle pour les catégories : radar.
    Centric,
    /// Rayon pour les catégories : barres radiales.
    Radial,
}

/// Nature des valeurs d'un axe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisType {
    Category,
    Number,
}

/// Borne d'un axe numérique.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AxisBound {
    /// Valeur extrême des données, arrondie à la graduation suivante.
    Auto,
    /// Valeur extrême des données, telle quelle.
    Data,
    Value(f64),
}

impl From<f64> for AxisBound {
    fn from(n: f64) -> Self {
        Self::Value(n)
    }
}

impl From<i32> for AxisBound {
    fn from(n: i32) -> Self {
        Self::Value(n.into())
    }
}

/// Ce qui situe un axe ; son dessin est ailleurs.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AxisSpec {
    pub key: Option<String>,
    pub category: bool,
    pub duplicates: bool,
    pub decimals: bool,
    pub domain: Option<[AxisBound; 2]>,
    pub tick_count: Option<usize>,
    pub reversed: bool,
    /// Marges intérieures, au début et à la fin de l'axe.
    pub padding: [f64; 2],
    /// Le côté opposé : en haut, à droite.
    pub opposite: bool,
    pub size: f64,
    pub hide: bool,
}

impl AxisSpec {
    pub fn new(category: bool, size: f64) -> Self {
        Self {
            key: None,
            category,
            duplicates: true,
            decimals: true,
            domain: None,
            tick_count: Some(5),
            reversed: false,
            padding: [0.0; 2],
            opposite: false,
            size,
            hide: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ItemKind {
    Bar(BarSpec),
    Area,
    Line,
    Pie(PieSpec),
    Radar,
    Radial(BarSpec),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BarSpec {
    pub size: Option<ChartSize>,
    pub max_size: Option<f64>,
    pub min_point: f64,
    /// Une forme maison reçoit aussi les barres vides.
    pub custom: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PieSpec {
    pub name_key: String,
    pub data: Vec<ChartRow>,
    pub cx: ChartSize,
    pub cy: ChartSize,
    pub inner: ChartSize,
    pub outer: ChartSize,
    pub start: f64,
    pub end: f64,
    pub min_angle: f64,
    pub padding: f64,
    pub corner: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ItemSpec {
    pub id: usize,
    pub kind: ItemKind,
    pub key: String,
    pub stack: Option<String>,
    pub hide: bool,
    /// Une aire relie les points de part et d'autre d'un trou.
    pub connect: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PolarSpec {
    pub cx: ChartSize,
    pub cy: ChartSize,
    pub inner: ChartSize,
    pub outer: ChartSize,
    pub start: f64,
    pub end: f64,
}

/// Place réservée à la légende.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LegendRoom {
    pub top: bool,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Spec {
    pub layout: Layout,
    /// Les catégories sont des points et non des bandes.
    pub points: bool,
    pub width: f64,
    pub height: f64,
    pub margin: ChartMargin,
    pub data: Vec<ChartRow>,
    /// Axes posés par l'appelant : X et Y, ou angle et rayon.
    pub axes: [Option<AxisSpec>; 2],
    pub items: Vec<ItemSpec>,
    pub legend: Option<LegendRoom>,
    pub bar_gap: ChartSize,
    pub category_gap: ChartSize,
    pub bar_size: Option<ChartSize>,
    pub polar: PolarSpec,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Area {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tick {
    pub value: ChartValue,
    pub at: f64,
    /// Rang dans les données.
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AxisPlace {
    pub scale: Scale,
    pub ticks: Vec<Tick>,
    /// Positions qui reçoivent les barres et les points, sans décalage de bande.
    pub slots: Vec<Tick>,
    pub category: bool,
}

/// Barre placée dans le dessin. C'est aussi ce que reçoit une forme maison.
#[derive(Clone, Debug, PartialEq)]
pub struct BarShape {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub fill: String,
    pub data_key: String,
    /// Rang de la barre dans les données.
    pub index: usize,
    pub row: ChartRow,
    /// Vrai pour la barre survolée.
    pub active: bool,
    pub(crate) start: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Spot {
    pub at: Option<Point>,
    pub base: Point,
    pub value: ChartValue,
    pub row: ChartRow,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sector {
    pub shape: SectorShape,
    pub name: ChartValue,
    pub value: ChartValue,
    pub row: ChartRow,
    /// Écart laissé avant la part, signé.
    pub padding: f64,
    /// Anneau complet derrière une barre radiale.
    pub track: Option<SectorShape>,
}

impl Sector {
    /// Milieu de la part : c'est là que se pose sa bulle.
    pub fn middle(&self) -> Point {
        let s = &self.shape;
        polar(s.cx, s.cy, (s.inner_radius + s.outer_radius) / 2.0, (s.start_angle + s.end_angle) / 2.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Drawn {
    Bars(Vec<BarShape>),
    /// `bases` : la base suit une autre série au lieu d'un niveau fixe.
    Spots {
        spots: Vec<Spot>,
        bases: bool,
    },
    Sectors(Vec<Sector>),
}

/// Centre et rayons d'un graphique polaire.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PolarBox {
    pub cx: f64,
    pub cy: f64,
    pub inner_radius: f64,
    pub outer_radius: f64,
    pub start_angle: f64,
    pub end_angle: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    pub area: Area,
    pub axes: [Option<AxisPlace>; 2],
    pub polar: PolarBox,
    pub items: Vec<(usize, Option<Drawn>)>,
}

impl Spec {
    /// Rang de l'axe qui porte les catégories.
    pub fn main_axis(&self) -> usize {
        usize::from(matches!(self.layout, Layout::Vertical | Layout::Radial))
    }

    /// Vrai si la flèche droite recule d'une valeur. Recharts inverse aussi les graphiques verticaux.
    pub fn goes_back(&self) -> bool {
        match self.layout {
            Layout::Horizontal => self.axes[0].as_ref().is_some_and(|axis| axis.reversed),
            Layout::Vertical => true,
            Layout::Centric | Layout::Radial => false,
        }
    }

    pub fn is_polar(&self) -> bool {
        matches!(self.layout, Layout::Centric | Layout::Radial)
    }

    pub fn area(&self) -> Area {
        let ChartMargin { mut top, mut right, mut bottom, mut left } = self.margin;
        if !self.is_polar() {
            for (i, axis) in self.axes.iter().enumerate() {
                let Some(axis) = axis.as_ref().filter(|axis| !axis.hide) else { continue };
                *match (i, axis.opposite) {
                    (0, false) => &mut bottom,
                    (0, true) => &mut top,
                    (_, false) => &mut left,
                    (_, true) => &mut right,
                } += axis.size;
            }
        }
        if let Some(LegendRoom { top: above, height }) = self.legend {
            *if above { &mut top } else { &mut bottom } += height;
        }
        Area { left, top, width: (self.width - left - right).max(0.0), height: (self.height - top - bottom).max(0.0) }
    }

    fn axis(&self, i: usize) -> AxisSpec {
        if let Some(axis) = &self.axes[i] {
            return axis.clone();
        }
        let main = i == self.main_axis();
        match (self.layout, i) {
            (Layout::Horizontal | Layout::Vertical, 0) => AxisSpec::new(true, 30.0),
            (Layout::Horizontal | Layout::Vertical, _) => AxisSpec::new(false, 60.0),
            (_, 0) => AxisSpec { duplicates: false, decimals: false, tick_count: None, ..AxisSpec::new(main, 0.0) },
            _ => AxisSpec { decimals: false, ..AxisSpec::new(main, 0.0) },
        }
    }

    fn shown(&self) -> impl Iterator<Item = &ItemSpec> {
        self.items.iter().filter(|item| !item.hide && !matches!(item.kind, ItemKind::Pie(_)))
    }

    /// Bornes de la part d'une série dans sa pile, ligne par ligne.
    fn stack(&self, item: &ItemSpec) -> Option<Vec<[f64; 2]>> {
        let stack = item.stack.as_ref()?;
        let mut totals = vec![0.0; self.data.len()];
        for other in self.shown().filter(|other| other.stack.as_ref() == Some(stack)) {
            let part: Vec<[f64; 2]> = self
                .data
                .iter()
                .zip(&mut totals)
                .map(|(row, total)| {
                    let from = *total;
                    *total += row.get(&other.key).number().unwrap_or_default();
                    [from, *total]
                })
                .collect();
            if other.id == item.id {
                return Some(part);
            }
        }
        None
    }

    fn numbers(&self, axis: &AxisSpec, main: bool) -> Option<[f64; 2]> {
        let mut found: Option<[f64; 2]> = None;
        let mut add = |n: f64| found = Some(found.map_or([n, n], |[a, b]| [a.min(n), b.max(n)]));
        for item in self.shown() {
            match self.stack(item) {
                Some(parts) if !main => parts.into_iter().flatten().for_each(&mut add),
                _ => {
                    let key = axis.key.as_ref().unwrap_or(&item.key);
                    self.data.iter().filter_map(|row| row.get(key).number()).for_each(&mut add);
                }
            }
        }
        let data = found?;
        let bound = |bound: AxisBound, own: f64| match bound {
            AxisBound::Value(n) => n,
            AxisBound::Auto | AxisBound::Data => own,
        };
        let [low, high] = axis.domain.unwrap_or([AxisBound::Value(0.0), AxisBound::Auto]);
        Some([bound(low, data[0]).min(data[0]), bound(high, data[1]).max(data[1])])
    }

    fn place_axis(&self, i: usize, range: [f64; 2]) -> Option<AxisPlace> {
        let axis = self.axis(i);
        let main = i == self.main_axis();
        let range = if axis.reversed { [range[1], range[0]] } else { range };
        let angle = self.is_polar() && i == 0;
        // Sur un cercle, une graduation se décale dans le sens du tracé.
        let turn = if angle { sign(range[0] - range[1]) * 2.0 } else { 1.0 };
        let tick = |scale: &Scale, (index, value): (usize, ChartValue), offset: f64| {
            let at = scale.map(&value)? + offset;
            at.is_finite().then_some(Tick { value, at, index })
        };
        if axis.category || (main && axis.key.is_none()) {
            let ranks = || (0..self.data.len()).map(|i| ChartValue::Number(i as f64)).collect::<Vec<_>>();
            let mut values: Vec<ChartValue> = match &axis.key {
                Some(key) => self.data.iter().map(|row| row.get(key)).filter(|v| !v.is_empty()).collect(),
                None if main => ranks(),
                None => self.shown().flat_map(|item| self.data.iter().map(|row| row.get(&item.key))).collect(),
            };
            // Deux lignes du même nom gardent chacune leur place : l'échelle porte alors les rangs.
            let names = (main && axis.duplicates && unique(&values).len() < values.len()).then(|| values.clone());
            if names.is_some() {
                values = ranks();
            }
            let scale = Scale::band(&values, range, self.points);
            let offset = scale.bandwidth().unwrap_or_default() / 2.0 * turn;
            let place = |offset: f64| -> Vec<Tick> {
                let ticks = scale.domain().into_iter().enumerate().filter_map(|entry| tick(&scale, entry, offset));
                ticks
                    .map(|tick| match &names {
                        Some(names) => Tick { value: names[tick.index].clone(), ..tick },
                        None => tick,
                    })
                    .collect()
            };
            let (ticks, slots) = (place(offset), place(0.0));
            return Some(AxisPlace { scale, ticks, slots, category: true });
        }
        let mut domain = self.numbers(&axis, main)?;
        let free = axis.domain.is_none_or(|domain| domain.contains(&AxisBound::Auto));
        let marks = axis.tick_count.map(|count| {
            if free { nice_ticks(domain, count, axis.decimals) } else { fixed_ticks(domain, count, axis.decimals) }
        });
        if let Some([first, .., last]) = marks.as_deref().filter(|_| !angle) {
            domain = [domain[0].min(*first), domain[1].max(*last)];
        }
        let scale = Scale::linear(domain, range);
        let place = |values: Vec<f64>| -> Vec<Tick> {
            let values = values.into_iter().map(ChartValue::Number).enumerate();
            values.filter_map(|entry| tick(&scale, entry, 0.0)).collect()
        };
        let natural = || d3_ticks(domain[0], domain[1], axis.tick_count.map_or(10.0, |count| count as f64));
        let ticks = place(marks.unwrap_or_else(natural));
        let slots = match axis.key.as_deref().filter(|_| main) {
            // Un axe numérique qui porte les lignes : une place par valeur.
            Some(key) => {
                let values = self.data.iter().map(|row| row.get(key)).enumerate();
                values.filter_map(|entry| tick(&scale, entry, 0.0)).collect()
            }
            None => place(natural()),
        };
        Some(AxisPlace { scale, ticks, slots, category: false })
    }

    pub fn place(&self) -> Place {
        let area = self.area();
        let radius = area.width.min(area.height) / 2.0;
        let PolarSpec { cx, cy, inner, outer, start, end } = self.polar;
        let polar = PolarBox {
            cx: cx.of(self.width),
            cy: cy.of(self.height),
            inner_radius: inner.of(radius),
            outer_radius: outer.of(radius),
            start_angle: start,
            end_angle: end,
        };
        let ranges = if self.is_polar() {
            [[start, end], [polar.inner_radius, polar.outer_radius]]
        } else {
            let padding = |i: usize| self.axes[i].as_ref().map_or([0.0; 2], |axis| axis.padding);
            let ([left, right], [top, bottom]) = (padding(0), padding(1));
            let across = [area.left + left, area.left + area.width - right];
            let down = [area.top + top, area.top + area.height - bottom];
            [across, if self.layout == Layout::Horizontal { [down[1], down[0]] } else { down }]
        };
        let axes = [0, 1].map(|i| self.place_axis(i, ranges[i]));
        let items = self.items.iter().map(|item| (item.id, self.draw(item, &area, &polar, &axes))).collect();
        Place { area, axes, polar, items }
    }

    fn draw(&self, item: &ItemSpec, area: &Area, circle: &PolarBox, axes: &[Option<AxisPlace>; 2]) -> Option<Drawn> {
        if item.hide {
            return None;
        }
        if let ItemKind::Pie(pie) = &item.kind {
            return Some(Drawn::Sectors(self.pie(item, pie, area)));
        }
        let main = axes[self.main_axis()].as_ref()?;
        let other = axes[1 - self.main_axis()].as_ref()?;
        match &item.kind {
            ItemKind::Bar(bar) => Some(Drawn::Bars(self.bars(item, bar, main, other))),
            ItemKind::Area | ItemKind::Line => {
                let stack = self.stack(item).filter(|_| item.kind == ItemKind::Area);
                Some(Drawn::Spots { bases: stack.is_some(), spots: self.spots(item, stack, main, other) })
            }
            ItemKind::Radar => {
                let center = Point { x: circle.cx, y: circle.cy };
                let spots = self.data.iter().enumerate().map(|(i, row)| {
                    let value = row.get(&item.key);
                    let angle = main.ticks.iter().find(|tick| tick.index == i).map_or(0.0, |tick| tick.at);
                    let radius = other.scale.map(&value).unwrap_or_default();
                    Spot { at: Some(polar(circle.cx, circle.cy, radius, angle)), base: center, value, row: row.clone() }
                });
                Some(Drawn::Spots { spots: spots.collect(), bases: false })
            }
            ItemKind::Radial(bar) => Some(Drawn::Sectors(self.radial(item, bar, circle, main, other))),
            ItemKind::Pie(_) => None,
        }
    }

    /// Décalage et épaisseur des barres d'une série dans sa bande.
    fn bar_slot(&self, item: &ItemSpec, bar: &BarSpec, main: &AxisPlace) -> Option<(f64, f64)> {
        // Une pile compte pour une barre ; les piles passent avant les barres seules.
        let mut groups: Vec<(Option<&String>, usize, Option<ChartSize>)> = vec![];
        for stacked in [true, false] {
            for other in self.shown().filter(|other| other.stack.is_some() == stacked) {
                let (ItemKind::Bar(spec) | ItemKind::Radial(spec)) = &other.kind else { continue };
                if stacked && groups.iter().any(|(stack, ..)| *stack == other.stack.as_ref()) {
                    continue;
                }
                groups.push((other.stack.as_ref(), other.id, spec.size.or(self.bar_size)));
            }
        }
        let rank = groups.iter().position(|(stack, id, _)| match &item.stack {
            Some(own) => *stack == Some(own),
            None => *id == item.id,
        })?;
        let axis_band = band(main, false).unwrap_or_default();
        let width = band(main, true).or(bar.max_size).unwrap_or_default();
        let count = groups.len() as f64;
        let mut gap = self.bar_gap.of(width).min(width);
        let area = self.area();
        let total = if self.main_axis() == 0 { area.width } else { area.height };
        let (offset, thickness) = if groups[0].2.is_some() {
            let mut sizes: Vec<f64> = groups.iter().map(|group| group.2.map_or(0.0, |size| size.of(total))).collect();
            let mut sum = sizes.iter().sum::<f64>() + (count - 1.0) * gap;
            if sum >= width {
                sum -= (count - 1.0) * gap;
                gap = 0.0;
            }
            if sum >= width && width > 0.0 {
                let full = width / count * 0.9;
                sizes.fill(full);
                sum = count * full;
            }
            let start = ((width - sum) / 2.0).trunc();
            (start + sizes[..rank].iter().map(|size| size + gap).sum::<f64>(), sizes[rank])
        } else {
            let side = self.category_gap.of(width).min(width);
            if width - 2.0 * side - (count - 1.0) * gap <= 0.0 {
                gap = 0.0;
            }
            let mut own = (width - 2.0 * side - (count - 1.0) * gap) / count;
            if own > 1.0 {
                own = own.trunc();
            }
            let size = bar.max_size.map_or(own, |max| own.min(max));
            (side + (own + gap) * rank as f64 + (own - size) / 2.0, size)
        };
        Some((if width == axis_band { offset } else { offset - width / 2.0 }, thickness))
    }

    fn bars(&self, item: &ItemSpec, bar: &BarSpec, main: &AxisPlace, other: &AxisPlace) -> Vec<BarShape> {
        let Some((offset, size)) = self.bar_slot(item, bar, main) else { return vec![] };
        let base = base_of_bars(&other.scale);
        let start = other.scale.at(base);
        let stack = self.stack(item);
        let horizontal = self.layout == Layout::Horizontal;
        let shape = |(index, row): (usize, &ChartRow)| {
            let [from, to] = match &stack {
                Some(parts) => parts[index],
                None => [base, row.get(&item.key).number()?],
            };
            let at = main.slots.iter().find(|slot| slot.index == index)?.at + offset;
            let (from, to) = (other.scale.at(from), other.scale.at(to));
            let (x, y, width, height) = if horizontal {
                let more = missing(from - to, bar.min_point);
                (at, to - more, size, from - to + more)
            } else {
                (from, at, to - from + missing(to - from, bar.min_point), size)
            };
            (bar.custom || (width != 0.0 && height != 0.0)).then(|| BarShape {
                x,
                y,
                width,
                height,
                fill: String::new(),
                data_key: item.key.clone(),
                index,
                row: row.clone(),
                active: false,
                start,
            })
        };
        self.data.iter().enumerate().filter_map(shape).collect()
    }

    fn spots(&self, item: &ItemSpec, stack: Option<Vec<[f64; 2]>>, main: &AxisPlace, other: &AxisPlace) -> Vec<Spot> {
        let level = match other.scale.extent() {
            Some([_, high]) if high < 0.0 => high,
            Some([low, _]) => low.max(0.0),
            None => 0.0,
        };
        let width = if main.category { band(main, false).unwrap_or_default() } else { 0.0 };
        let horizontal = self.layout == Layout::Horizontal;
        let point = |a: f64, b: f64| if horizontal { Point { x: a, y: b } } else { Point { x: b, y: a } };
        let spot = |(index, row): (usize, &ChartRow)| {
            let value = row.get(&item.key);
            let at = main.slots.iter().find(|slot| slot.index == index).map(|slot| slot.at + width / 2.0);
            let part = stack.as_ref().map(|parts| parts[index]);
            let top = match part {
                Some([_, top]) if !value.is_empty() || item.connect => Some(top),
                Some(_) => None,
                None => value.number(),
            };
            Spot {
                at: at.zip(top).map(|(at, top)| point(at, other.scale.at(top))),
                base: point(at.unwrap_or_default(), other.scale.at(part.map_or(level, |[from, _]| from))),
                value,
                row: row.clone(),
            }
        };
        self.data.iter().enumerate().map(spot).collect()
    }

    fn pie(&self, item: &ItemSpec, pie: &PieSpec, area: &Area) -> Vec<Sector> {
        let rows = if pie.data.is_empty() { &self.data } else { &pie.data };
        let most = area.width.min(area.height) / 2.0;
        let (cx, cy) = (area.left + pie.cx.of(area.width), area.top + pie.cy.of(area.height));
        let way = sign(pie.end - pie.start);
        let whole = (pie.end - pie.start).abs().min(360.0);
        let numbers: Vec<f64> = rows.iter().map(|row| row.get(&item.key).number().unwrap_or_default()).collect();
        let sum: f64 = numbers.iter().sum();
        if sum <= 0.0 {
            return vec![];
        }
        let filled = numbers.iter().filter(|n| **n != 0.0).count() as f64;
        let padding = if rows.len() <= 1 { 0.0 } else { pie.padding };
        let gaps = (if whole >= 360.0 { filled } else { filled - 1.0 }) * padding;
        let least = pie.min_angle.abs();
        let least = if numbers.iter().any(|n| *n != 0.0 && n / sum * whole < least) { least } else { 0.0 };
        let shared = whole - filled * least - gaps;
        let mut end = pie.start;
        let part = |(i, (row, n)): (usize, (&ChartRow, f64))| {
            let filled = if n == 0.0 { 0.0 } else { 1.0 };
            let start = if i == 0 { pie.start } else { end + way * padding * filled };
            end = start + way * (filled * least + n / sum * shared);
            let name = row.get(&pie.name_key);
            Sector {
                shape: SectorShape {
                    cx,
                    cy,
                    inner_radius: pie.inner.of(most),
                    outer_radius: pie.outer.of(most),
                    start_angle: start,
                    end_angle: end,
                    corner_radius: pie.corner,
                },
                name: if name.is_empty() { ChartValue::Number(i as f64) } else { name },
                value: row.get(&item.key),
                row: row.clone(),
                padding: way * padding * filled,
                track: None,
            }
        };
        rows.iter().zip(numbers).enumerate().map(part).collect()
    }

    fn radial(
        &self,
        item: &ItemSpec,
        bar: &BarSpec,
        circle: &PolarBox,
        main: &AxisPlace,
        other: &AxisPlace,
    ) -> Vec<Sector> {
        let Some((offset, size)) = self.bar_slot(item, bar, main) else { return vec![] };
        let base = base_of_bars(&other.scale);
        let stack = self.stack(item);
        let sector = |(index, row): (usize, &ChartRow)| {
            let value = row.get(&item.key);
            let [from, to] = match &stack {
                Some(parts) => parts[index].map(|n| other.scale.at(n)),
                None => [other.scale.at(base), value.number().map_or(circle.end_angle, |n| other.scale.at(n))],
            };
            let inner = main.slots.iter().find(|slot| slot.index == index)?.at + offset;
            let track = SectorShape {
                cx: circle.cx,
                cy: circle.cy,
                inner_radius: inner,
                outer_radius: inner + size,
                start_angle: circle.start_angle,
                end_angle: circle.end_angle,
                corner_radius: 0.0,
            };
            Some(Sector {
                shape: SectorShape { start_angle: from, end_angle: to + missing(to - from, bar.min_point), ..track },
                name: row.get("name"),
                value,
                row: row.clone(),
                padding: 0.0,
                track: Some(track),
            })
        };
        self.data.iter().enumerate().filter_map(sector).collect()
    }
}

/// Ce qui manque à une barre trop courte pour atteindre la longueur minimale.
fn missing(length: f64, least: f64) -> f64 {
    if least == 0.0 || length.abs() >= least.abs() {
        return 0.0;
    }
    sign(if length == 0.0 { least } else { length }) * (least.abs() - length.abs())
}

/// Largeur d'une place sur l'axe des catégories ; sur un axe numérique, l'écart le plus serré.
pub(crate) fn band(axis: &AxisPlace, bars: bool) -> Option<f64> {
    if let Some(width) = axis.scale.bandwidth().filter(|width| !bars || *width > 0.0) {
        return Some(width);
    }
    let mut at: Vec<f64> = axis.slots.iter().map(|slot| slot.at).collect();
    if at.len() < 2 {
        return (!bars).then_some(0.0);
    }
    at.sort_by(f64::total_cmp);
    Some(at.windows(2).map(|pair| pair[1] - pair[0]).fold(f64::INFINITY, f64::min))
}

/// Valeur d'où partent les barres : zéro s'il est sur l'axe, sinon la borne la plus proche.
fn base_of_bars(scale: &Scale) -> f64 {
    match scale.extent() {
        Some([low, high]) if low <= 0.0 && high >= 0.0 => 0.0,
        Some([_, high]) if high < 0.0 => high,
        Some([low, _]) => low,
        None => 0.0,
    }
}

/// Choix des graduations écrites quand la place manque.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TickInterval {
    /// Garde la dernière ; enlève celles qui gênent en remontant.
    #[default]
    PreserveEnd,
    PreserveStart,
    PreserveStartEnd,
    /// Une graduation sur `n + 1`, sans mesurer.
    Every(usize),
}

impl From<i32> for TickInterval {
    fn from(n: i32) -> Self {
        Self::Every(n.max(0) as usize)
    }
}

/// Graduation retenue et position de son texte, ramenée dans le cadre.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Label {
    pub tick: Tick,
    pub text_at: f64,
}

/// Choisit les graduations écrites. `size` mesure le texte d'une graduation, `bounds` est le cadre.
pub(crate) fn fit(
    ticks: &[Tick],
    interval: TickInterval,
    bounds: [f64; 2],
    gap: f64,
    size: impl Fn(&Tick, usize) -> f64,
) -> Vec<Label> {
    let way = match ticks {
        [a, b, ..] => sign(b.at - a.at),
        _ => 1.0,
    };
    let [mut start, mut end] = if way == 1.0 { bounds } else { [bounds[1], bounds[0]] };
    let visible = |at: f64, size: f64, start: f64, end: f64| {
        way * at >= way * start
            && way * at <= way * end
            && way * (at - way * size / 2.0 - start) >= 0.0
            && way * (at + way * size / 2.0 - end) <= 0.0
    };
    // Le texte de la dernière graduation recule s'il dépasse du cadre.
    let pulled = |tick: &Tick, size: f64, end: f64| tick.at - (way * (tick.at + way * size / 2.0 - end)).max(0.0) * way;
    let mut kept: Vec<(usize, Label)> = vec![];
    let mut keep = |i: usize, text_at: f64| kept.push((i, Label { tick: ticks[i].clone(), text_at }));
    match interval {
        TickInterval::Every(n) => ticks.iter().enumerate().step_by(n + 1).for_each(|(i, tick)| keep(i, tick.at)),
        TickInterval::PreserveEnd => {
            for (i, tick) in ticks.iter().enumerate().rev() {
                let size = size(tick, i);
                let at = if i == ticks.len() - 1 { pulled(tick, size, end) } else { tick.at };
                if visible(at, size, start, end) {
                    end = at - way * (size / 2.0 + gap);
                    keep(i, at);
                }
            }
        }
        TickInterval::PreserveStart | TickInterval::PreserveStartEnd => {
            let mut count = ticks.len();
            if interval == TickInterval::PreserveStartEnd && count > 0 {
                count -= 1;
                let size = size(&ticks[count], count);
                let at = pulled(&ticks[count], size, end);
                if visible(at, size, start, end) {
                    end = at - way * (size / 2.0 + gap);
                    keep(count, at);
                }
            }
            for (i, tick) in ticks[..count].iter().enumerate() {
                let size = size(tick, i);
                let short = if i == 0 { (way * (tick.at - way * size / 2.0 - start)).min(0.0) } else { 0.0 };
                let at = tick.at - short * way;
                if visible(at, size, start, end) {
                    start = at + way * (size / 2.0 + gap);
                    keep(i, at);
                }
            }
        }
    }
    kept.sort_by_key(|(i, _)| *i);
    kept.into_iter().map(|(_, label)| label).collect()
}
