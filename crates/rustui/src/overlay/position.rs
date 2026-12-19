//! Placement d'une surface flottante par rapport à son ancre.
//!
//! Portage des algorithmes de Floating UI 1.8 (MIT, © Floating UI contributors) dans la configuration de Base UI 1.5 :
//! décalage, retournement, glissement, tailles disponibles, flèche, origine de transformation et ancre masquée.

use super::dom::{
    Frame, RoundUp, Slot, Timer, body, cleanup, css, hold, html, is_webkit, listen, num, prop, px, rounded_for_screen,
    screen_ratio, set_style, style_of,
};
use leptos::prelude::*;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{self, Element, Event, EventTarget, HtmlElement, IntersectionObserver, ResizeObserver};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

// ------------------------------------------------------------------ vocabulaire

/// Côté de l'ancre où la surface s'ouvre. `InlineStart` et `InlineEnd` suivent le sens de lecture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
    InlineStart,
    InlineEnd,
}

impl Side {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
        }
    }

    fn physical(self, rtl: bool) -> Self {
        match self {
            Self::InlineStart if rtl => Self::Right,
            Self::InlineStart => Self::Left,
            Self::InlineEnd if rtl => Self::Left,
            Self::InlineEnd => Self::Right,
            other => other,
        }
    }

    /// Côté rendu, exprimé comme l'appelant l'avait demandé.
    fn logical(self, asked: Self, rtl: bool) -> Self {
        match (asked, self) {
            (Self::InlineStart | Self::InlineEnd, Self::Right) => {
                if rtl {
                    Self::InlineStart
                } else {
                    Self::InlineEnd
                }
            }
            (Self::InlineStart | Self::InlineEnd, Self::Left) => {
                if rtl {
                    Self::InlineEnd
                } else {
                    Self::InlineStart
                }
            }
            (_, side) => side,
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            _ => Self::Left,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Top => 0,
            Self::Right => 1,
            Self::Bottom => 2,
            _ => 3,
        }
    }

    /// Axe perpendiculaire au côté.
    fn axis(self) -> Axis {
        if matches!(self, Self::Top | Self::Bottom) { Axis::Y } else { Axis::X }
    }
}

/// Alignement de la surface le long de l'ancre.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

impl Align {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::Start => Self::End,
            Self::End => Self::Start,
            Self::Center => Self::Center,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    X,
    Y,
}

impl Axis {
    fn other(self) -> Self {
        if self == Self::X { Self::Y } else { Self::X }
    }
}

/// Emplacement essayé et ses dépassements, bord par bord.
type Attempt = (Placement, Vec<f64>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Placement {
    side: Side,
    align: Align,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn right(self) -> f64 {
        self.x + self.width
    }
    pub fn bottom(self) -> f64 {
        self.y + self.height
    }
    fn start(self, axis: Axis) -> f64 {
        if axis == Axis::X { self.x } else { self.y }
    }
    fn length(self, axis: Axis) -> f64 {
        if axis == Axis::X { self.width } else { self.height }
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    fn get(self, axis: Axis) -> f64 {
        if axis == Axis::X { self.x } else { self.y }
    }
    fn set(&mut self, axis: Axis, value: f64) {
        if axis == Axis::X {
            self.x = value;
        } else {
            self.y = value;
        }
    }
}

/// Marges dans l'ordre haut, droite, bas, gauche.
type Sides = [f64; 4];

/// Ce à quoi la surface est accrochée.
#[derive(Clone)]
pub(crate) enum Anchor {
    Element(HtmlElement),
    /// Texte qui peut courir sur plusieurs lignes : la surface vise la ligne survolée.
    Inline(HtmlElement, Option<LinePoint>),
    /// Zone de la fenêtre, par exemple le point d'un clic droit.
    Area(Rect),
}

impl Anchor {
    fn element(&self) -> Option<&HtmlElement> {
        match self {
            Self::Element(el) | Self::Inline(el, _) => Some(el),
            Self::Area(_) => None,
        }
    }

    pub fn rect(&self, side: Side) -> Rect {
        match self {
            Self::Element(el) => viewport_rect(el),
            Self::Inline(el, point) => line_rect(el, side, *point).unwrap_or_else(|| viewport_rect(el)),
            Self::Area(rect) => *rect,
        }
    }
}

/// Dernière position du pointeur sur un texte de plusieurs lignes, et la ligne qu'il touchait.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct LinePoint {
    x: f64,
    y: f64,
    line: Option<usize>,
}

impl LinePoint {
    pub fn on(el: &Element, x: f64, y: f64) -> Option<Self> {
        let lines = line_rects(el);
        (lines.len() > 1).then(|| Self { x, y, line: line_at(&lines, x, y) })
    }
}

fn joined(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect { x, y, width: a.right().max(b.right()) - x, height: a.bottom().max(b.bottom()) - y }
}

fn line_rects(el: &Element) -> Vec<Rect> {
    let list = el.get_client_rects();
    let mut rects: Vec<Rect> = (0..list.length())
        .filter_map(|i| list.item(i))
        .map(|r| Rect { x: r.left(), y: r.top(), width: r.width(), height: r.height() })
        .collect();
    rects.sort_by(|a, b| a.y.total_cmp(&b.y));
    let mut lines: Vec<Rect> = Vec::new();
    let mut previous: Option<Rect> = None;
    for rect in rects {
        match lines.last_mut() {
            Some(line) if previous.is_some_and(|p| rect.y - p.y <= p.height / 2.0) => *line = joined(*line, rect),
            _ => lines.push(rect),
        }
        previous = Some(rect);
    }
    lines
}

fn line_at(lines: &[Rect], x: f64, y: f64) -> Option<usize> {
    lines.iter().position(|l| x > l.x - 2.0 && x < l.right() + 2.0 && y > l.y - 2.0 && y < l.bottom() + 2.0)
}

/// Rectangle visé dans un texte de plusieurs lignes ; rien s'il tient sur une seule.
fn line_rect(el: &Element, side: Side, point: Option<LinePoint>) -> Option<Rect> {
    let lines = line_rects(el);
    let (first, last) = (*lines.first()?, *lines.last()?);
    if lines.len() < 2 {
        return None;
    }
    if let Some(point) = point {
        let line = point.line.filter(|i| *i < lines.len()).or_else(|| line_at(&lines, point.x, point.y));
        if let Some(line) = line {
            return Some(lines[line]);
        }
        if lines.len() == 2 && first.x > last.right() {
            return Some(joined(first, last));
        }
    }
    if matches!(side, Side::Top | Side::Bottom) {
        let target = if side == Side::Top { first } else { last };
        return Some(Rect { x: target.x, y: first.y, width: target.width, height: last.bottom() - first.y });
    }
    let edge = |r: &Rect| if side == Side::Left { -r.x } else { r.right() };
    let furthest = lines.iter().map(edge).fold(f64::NEG_INFINITY, f64::max);
    let mut extreme = lines.iter().filter(|r| edge(r) == furthest);
    let (from, all) = (*extreme.next()?, lines.iter().copied().reduce(joined)?);
    let to = extreme.next_back().copied().unwrap_or(from);
    Some(Rect { x: all.x, y: from.y, width: all.width, height: to.bottom() - from.y })
}

/// Réglages de placement, avec les valeurs par défaut de Base UI.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Options {
    pub side: Side,
    pub align: Align,
    pub side_offset: f64,
    pub align_offset: f64,
    pub fixed: bool,
    /// Essaie aussi l'axe perpendiculaire quand aucun des deux côtés ne convient.
    pub other_axis: bool,
    /// La surface glisse aussi vers l'ancre au lieu de changer de côté (menus contextuels).
    pub shift_both: bool,
    pub arrow_padding: f64,
    pub padding: f64,
    /// Ancre la surface par son bord opposé, pour que ses changements de taille partent du bon côté.
    pub adaptive_origin: bool,
    /// Passée de l'autre côté faute de place, la surface y reste même si elle raccourcit.
    pub keep_side: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 0.0,
            align_offset: 0.0,
            fixed: false,
            other_axis: true,
            shift_both: false,
            arrow_padding: 5.0,
            padding: 5.0,
            adaptive_origin: false,
            keep_side: false,
        }
    }
}

// ------------------------------------------------------------------ mesures

pub(crate) fn viewport_rect(el: &Element) -> Rect {
    let rect = el.get_bounding_client_rect();
    Rect { x: rect.left(), y: rect.top(), width: rect.width(), height: rect.height() }
}

/// Largeur et hauteur en pixels CSS, hors transformation. Le troisième membre signale un repli sur les valeurs entières.
pub(crate) fn css_size(el: &HtmlElement) -> (f64, f64, bool) {
    let style = style_of(el);
    let (width, height) = (px(&css(&style, "width")), px(&css(&style, "height")));
    let (offset_width, offset_height) = (f64::from(el.offset_width()), f64::from(el.offset_height()));
    if width.round_ties_up() != offset_width || height.round_ties_up() != offset_height {
        (offset_width, offset_height, true)
    } else {
        (width, height, false)
    }
}

pub(crate) type Scale = Point;

pub(crate) fn scale_of(el: &HtmlElement) -> Scale {
    let rect = viewport_rect(el);
    let (width, height, rounded) = css_size(el);
    let ratio = |shown: f64, natural: f64| {
        let value = if rounded { shown.round_ties_up() } else { shown } / natural;
        if value.is_finite() && value != 0.0 { value } else { 1.0 }
    };
    Point { x: ratio(rect.width, width), y: ratio(rect.height, height) }
}

pub(crate) fn is_overflow_element(el: &Element) -> bool {
    let style = style_of(el);
    let display = css(&style, "display");
    if matches!(display.as_str(), "inline" | "contents") {
        return false;
    }
    ["overflow-x", "overflow-y"]
        .iter()
        .any(|axis| matches!(css(&style, axis).as_str(), "auto" | "scroll" | "overlay" | "hidden" | "clip"))
}

fn is_top_layer(el: &Element) -> bool {
    el.matches(":popover-open").unwrap_or(false) || el.matches(":modal").unwrap_or(false)
}

fn is_last(el: &Element) -> bool {
    matches!(el.tag_name().as_str(), "HTML" | "BODY")
}

fn is_containing_block(el: &Element) -> bool {
    let style = style_of(el);
    let set = |name: &str| {
        let value = css(&style, name);
        !value.is_empty() && value != "none"
    };
    let mentions = |name: &str, words: &[&str]| {
        let value = css(&style, name);
        words.iter().any(|word| value.contains(word))
    };
    ["transform", "translate", "scale", "rotate", "perspective"].iter().any(|name| set(name))
        || (!is_webkit() && (set("backdrop-filter") || set("filter")))
        || mentions("will-change", &["transform", "translate", "scale", "rotate", "perspective", "filter"])
        || mentions("contain", &["paint", "layout", "strict", "content"])
}

/// Élément par rapport auquel les coordonnées de la surface sont exprimées, ou `None` pour la fenêtre.
fn offset_parent(el: &HtmlElement) -> Option<HtmlElement> {
    if is_top_layer(el) {
        return None;
    }
    let positioned = |el: &HtmlElement| -> Option<HtmlElement> {
        if css(&style_of(el), "position") == "fixed" {
            return None;
        }
        let parent: HtmlElement = el.offset_parent()?.dyn_into().ok()?;
        Some(if parent.tag_name() == "HTML" { body() } else { parent })
    };
    let is_static = |el: &HtmlElement| css(&style_of(el), "position") == "static";
    let mut parent = positioned(el);
    while let Some(table) = parent.clone().filter(|p| matches!(p.tag_name().as_str(), "TABLE" | "TD" | "TH")) {
        if !is_static(&table) {
            break;
        }
        parent = positioned(&table);
    }
    match parent {
        Some(p) if is_last(&p) && is_static(&p) && !is_containing_block(&p) => None,
        Some(p) => Some(p),
        None => {
            let mut current = el.parent_element();
            while let Some(node) = current.filter(|n| !is_last(n)) {
                if is_containing_block(&node) {
                    return node.dyn_into().ok();
                }
                if is_top_layer(&node) {
                    return None;
                }
                current = node.parent_element();
            }
            None
        }
    }
}

struct Parent {
    el: Option<HtmlElement>,
    scale: Point,
    /// Déplacement à retrancher pour passer des coordonnées de la fenêtre à celles du parent.
    origin: Point,
}

fn describe_parent(floating: &HtmlElement, fixed: bool) -> Parent {
    let el = offset_parent(floating);
    let root = html();
    let mut scroll = Point::default();
    let mut origin = Point::default();
    let mut scale = Point { x: 1.0, y: 1.0 };
    match &el {
        Some(parent) => {
            if parent.tag_name() != "BODY" || is_overflow_element(&root) {
                scroll = Point { x: parent.scroll_left().into(), y: parent.scroll_top().into() };
            }
            scale = scale_of(parent);
            let rect = viewport_rect(parent);
            origin = Point {
                x: rect.x / scale.x + f64::from(parent.client_left()),
                y: rect.y / scale.y + f64::from(parent.client_top()),
            };
        }
        None if !fixed => {
            scroll = Point { x: window().scroll_x().unwrap_or(0.0), y: window().scroll_y().unwrap_or(0.0) };
        }
        None => {}
    }
    // Coordonnée dans le parent = coordonnée dans la fenêtre + défilement − origine.
    Parent { el, scale, origin: Point { x: origin.x - scroll.x, y: origin.y - scroll.y } }
}

fn clipping_ancestors(el: &Element) -> Vec<HtmlElement> {
    if is_top_layer(el) {
        return Vec::new();
    }
    let position = |el: &Element| css(&style_of(el), "position");
    let is_fixed = position(el) == "fixed";
    let mut result = Vec::new();
    let mut kept = if is_fixed { "fixed".to_string() } else { String::new() };
    let mut current = if is_fixed { el.parent_element() } else { Some(el.clone()) };
    while let Some(node) = current.filter(|n| !is_last(n)) {
        let own = position(&node);
        let dropped = !is_containing_block(&node) && (kept == "fixed" || (kept == "absolute" && own == "static"));
        if !dropped {
            kept = own;
            if node != *el
                && is_overflow_element(&node)
                && let Some(node) = node.dyn_ref::<HtmlElement>()
            {
                result.push(node.clone());
            }
        }
        current = node.parent_element();
    }
    result
}

fn page_rect(fixed: bool) -> Rect {
    const SCROLLBAR_MAX: f64 = 25.0;
    let root = html();
    let mut rect = Rect { width: root.client_width().into(), height: root.client_height().into(), ..Rect::default() };
    let visual = prop(&window(), "visualViewport");
    if visual.is_object() {
        let value = |name: &str| prop(&visual, name).as_f64().unwrap_or(0.0);
        rect.width = value("width");
        rect.height = value("height");
        if !is_webkit() || fixed {
            rect.x = value("offsetLeft");
            rect.y = value("offsetTop");
        }
    }
    let scrollbar_x = viewport_rect(&root).x + f64::from(root.scroll_left());
    if scrollbar_x <= 0.0 {
        let page = body();
        let style = style_of(&page);
        let margins = px(&css(&style, "margin-left")) + px(&css(&style, "margin-right"));
        let reserved = (f64::from(root.client_width()) - f64::from(page.client_width()) - margins).abs();
        let both = css(&style_of(&root), "scrollbar-gutter") == "stable both-edges";
        let gutter = if both { reserved / 2.0 } else { reserved };
        if gutter <= SCROLLBAR_MAX {
            rect.width -= gutter;
        }
    }
    rect
}

fn inner_rect(el: &HtmlElement) -> Rect {
    let scale = scale_of(el);
    let rect = viewport_rect(el);
    Rect {
        x: (rect.x / scale.x + f64::from(el.client_left())) * scale.x,
        y: (rect.y / scale.y + f64::from(el.client_top())) * scale.y,
        width: f64::from(el.client_width()) * scale.x,
        height: f64::from(el.client_height()) * scale.y,
    }
}

fn clipping_rect(ancestors: &[HtmlElement], page: Rect) -> Rect {
    let (mut left, mut top, mut right, mut bottom) = (page.x, page.y, page.right(), page.bottom());
    for ancestor in ancestors {
        let rect = inner_rect(ancestor);
        left = left.max(rect.x);
        top = top.max(rect.y);
        right = right.min(rect.right());
        bottom = bottom.min(rect.bottom());
    }
    Rect { x: left, y: top, width: right - left, height: bottom - top }
}

// ------------------------------------------------------------------ calcul

struct Scene<'a> {
    anchor: &'a Anchor,
    floating: &'a HtmlElement,
    fixed: bool,
    parent: Parent,
    reference: Rect,
    size: (f64, f64),
    floating_clip: Rect,
    reference_clip: Rect,
}

impl<'a> Scene<'a> {
    fn new(anchor: &'a Anchor, floating: &'a HtmlElement, fixed: bool, side: Side) -> Self {
        let page = page_rect(fixed);
        let reference_clip = match anchor.element() {
            Some(el) => clipping_rect(&clipping_ancestors(el), page),
            None => page,
        };
        let mut scene = Self {
            anchor,
            floating,
            fixed,
            parent: describe_parent(floating, fixed),
            reference: Rect::default(),
            size: (0.0, 0.0),
            floating_clip: clipping_rect(&clipping_ancestors(floating), page),
            reference_clip,
        };
        scene.measure(side);
        scene
    }

    fn measure(&mut self, side: Side) {
        self.parent = describe_parent(self.floating, self.fixed);
        let (rect, scale, origin) = (self.anchor.rect(side), self.parent.scale, self.parent.origin);
        self.reference = Rect {
            x: rect.x / scale.x - origin.x,
            y: rect.y / scale.y - origin.y,
            width: rect.width / scale.x,
            height: rect.height / scale.y,
        };
        let (width, height, _) = css_size(self.floating);
        self.size = (width, height);
    }

    fn size(&self, axis: Axis) -> f64 {
        if axis == Axis::X { self.size.0 } else { self.size.1 }
    }

    fn coords(&self, placement: Placement, rtl: bool) -> Point {
        let (reference, (width, height)) = (self.reference, self.size);
        let middle = Point {
            x: reference.x + reference.width / 2.0 - width / 2.0,
            y: reference.y + reference.height / 2.0 - height / 2.0,
        };
        let mut coords = match placement.side {
            Side::Top => Point { x: middle.x, y: reference.y - height },
            Side::Bottom => Point { x: middle.x, y: reference.bottom() },
            Side::Right => Point { x: reference.right(), y: middle.y },
            _ => Point { x: reference.x - width, y: middle.y },
        };
        if placement.align != Align::Center {
            let axis = placement.side.axis().other();
            let shift = reference.length(axis) / 2.0 - self.size(axis) / 2.0;
            let sign = if placement.align == Align::End { 1.0 } else { -1.0 };
            let reading = if rtl && placement.side.axis() == Axis::Y { -1.0 } else { 1.0 };
            coords.set(axis, coords.get(axis) + shift * sign * reading);
        }
        coords
    }

    fn in_viewport(&self, rect: Rect) -> Rect {
        let (scale, origin) = (self.parent.scale, self.parent.origin);
        Rect {
            x: (rect.x + origin.x) * scale.x,
            y: (rect.y + origin.y) * scale.y,
            width: rect.width * scale.x,
            height: rect.height * scale.y,
        }
    }

    /// Dépassement de chaque côté : positif quand la limite est franchie.
    fn overflow(&self, rect: Rect, clip: Rect, padding: Sides) -> Sides {
        let (shown, scale) = (self.in_viewport(rect), self.parent.scale);
        [
            (clip.y - shown.y + padding[0]) / scale.y,
            (shown.right() - clip.right() + padding[1]) / scale.x,
            (shown.bottom() - clip.bottom() + padding[2]) / scale.y,
            (clip.x - shown.x + padding[3]) / scale.x,
        ]
    }

    fn floating_overflow(&self, at: Point, clip: Rect, padding: Sides) -> Sides {
        self.overflow(Rect { x: at.x, y: at.y, width: self.size.0, height: self.size.1 }, clip, padding)
    }

    fn alignment_sides(&self, placement: Placement, rtl: bool) -> (Side, Side) {
        let axis = placement.side.axis().other();
        let mut side = if axis == Axis::X {
            let start = if rtl { Align::End } else { Align::Start };
            if placement.align == start { Side::Right } else { Side::Left }
        } else if placement.align == Align::Start {
            Side::Bottom
        } else {
            Side::Top
        };
        if self.reference.length(axis) > self.size(axis) {
            side = side.opposite();
        }
        (side, side.opposite())
    }
}

fn clamp(min: f64, value: f64, max: f64) -> f64 {
    min.max(value.min(max))
}

/// Emplacements à essayer, du préféré au dernier recours.
fn candidates(first: Placement, other_axis: bool, rtl: bool) -> Vec<Placement> {
    let Placement { side, align } = first;
    let opposite = side.opposite();
    let mut list = vec![first];
    if align == Align::Center {
        list.push(Placement { side: opposite, align });
    } else {
        list.push(Placement { side, align: align.opposite() });
        list.push(Placement { side: opposite, align });
        list.push(Placement { side: opposite, align: align.opposite() });
    }
    if other_axis {
        let sides = match side {
            Side::Top | Side::Bottom if rtl => [Side::Left, Side::Right],
            Side::Top | Side::Bottom => [Side::Right, Side::Left],
            _ => [Side::Bottom, Side::Top],
        };
        list.extend(sides.map(|side| Placement { side, align }));
        if align != Align::Center {
            list.extend(sides.map(|side| Placement { side, align: align.opposite() }));
        }
    }
    list
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
struct ArrowAt {
    x: Option<f64>,
    y: Option<f64>,
    center_offset: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Outcome {
    x: f64,
    y: f64,
    placement: Placement,
    arrow: ArrowAt,
    hidden: bool,
    /// Bords d'ancrage quand l'origine s'adapte : (droite, bas).
    origin: (bool, bool),
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Offset,
    Flip,
    Shift,
    Size,
    Arrow,
}

fn compute(
    anchor: &Anchor,
    floating: &HtmlElement,
    arrow: Option<&HtmlElement>,
    opt: &Options,
    kept: Option<Side>,
) -> Outcome {
    let rtl = css(&style_of(floating), "direction") == "rtl";
    let first = Placement { side: kept.unwrap_or_else(|| opt.side.physical(rtl)), align: opt.align };
    let mut scene = Scene::new(anchor, floating, opt.fixed, first.side);
    let choices = candidates(first, opt.other_axis, rtl);

    // Un pixel de marge en plus sur le côté opposé favorise le côté demandé.
    let bias = |side: Side| if opt.side == side { 1.0 } else { 0.0 };
    let padding = [
        opt.padding + bias(Side::Bottom),
        opt.padding + bias(Side::Left),
        opt.padding + bias(Side::Top),
        opt.padding + bias(Side::Right),
    ];
    let flip_padding = padding.map(|p| p + 1.0);
    let shift_clip = if opt.shift_both {
        let root = html();
        let page = Rect { width: root.client_width().into(), height: root.client_height().into(), ..Rect::default() };
        clipping_rect(&clipping_ancestors(floating), page)
    } else {
        scene.floating_clip
    };

    let steps: [Step; 5] = if opt.align == Align::Center {
        [Step::Offset, Step::Shift, Step::Flip, Step::Size, Step::Arrow]
    } else {
        [Step::Offset, Step::Flip, Step::Shift, Step::Size, Step::Arrow]
    };
    let mut placement = first;
    let mut at = scene.coords(placement, rtl);
    let mut offset_at: Option<(Placement, Point)> = None;
    let mut shifted = Point::default();
    let mut shift_seen = false;
    let mut tried: Vec<Attempt> = Vec::new();
    let mut choice = 0;
    let mut pointer = ArrowAt::default();
    let mut realigned = None::<f64>;
    let mut arrow_seen = false;
    let mut resets = 0;
    let mut i = 0;

    while i < steps.len() {
        let mut reset = false;
        match steps[i] {
            Step::Offset => {
                let (side_offset, align_offset) = (opt.side_offset, opt.align_offset);
                let main = if matches!(placement.side, Side::Left | Side::Top) { -side_offset } else { side_offset };
                let cross = if placement.align == Align::End { -align_offset } else { align_offset };
                let vertical = placement.side.axis() == Axis::Y;
                let diff = if vertical {
                    Point { x: cross * if rtl { -1.0 } else { 1.0 }, y: main }
                } else {
                    Point { x: main, y: cross }
                };
                let already = offset_at.is_some_and(|(p, _)| p == placement) && realigned.is_some_and(|a| a != 0.0);
                if !already {
                    at.x += diff.x;
                    at.y += diff.y;
                    offset_at = Some((placement, diff));
                }
            }
            Step::Flip if realigned.is_none_or(|a| a == 0.0) => {
                let overflow = scene.floating_overflow(at, scene.floating_clip, flip_padding);
                let (a, b) = scene.alignment_sides(placement, rtl);
                let mut own = Vec::with_capacity(3);
                if !opt.shift_both {
                    own.push(overflow[placement.side.index()]);
                }
                own.extend([overflow[a.index()], overflow[b.index()]]);
                let fits = own.iter().all(|o| *o <= 0.0);
                tried.push((placement, own));
                let mut retried = false;
                if !fits {
                    let axis = first.side.axis();
                    let next = choices.get(choice + 1).copied().filter(|next| {
                        next.side.axis() == axis || tried.iter().all(|(p, o)| p.side.axis() != axis || o[0] > 0.0)
                    });
                    if let Some(next) = next {
                        choice += 1;
                        retried = true;
                        placement = next;
                        reset = true;
                    } else {
                        let by = |key: fn(&[f64]) -> f64, keep: &dyn Fn(&Attempt) -> bool| {
                            tried
                                .iter()
                                .filter(|entry| keep(entry))
                                .min_by(|a, b| key(&a.1).total_cmp(&key(&b.1)))
                                .map(|entry| entry.0)
                        };
                        let best = by(|o| o[1], &|entry| entry.1[0] <= 0.0).or_else(|| {
                            by(|o| o.iter().filter(|o| **o > 0.0).sum(), &|entry| {
                                !opt.other_axis || entry.0.side.axis() == axis || entry.0.side.axis() == Axis::Y
                            })
                        });
                        if let Some(best) = best.filter(|best| *best != placement) {
                            placement = best;
                            reset = true;
                        }
                    }
                }
                // Seuls les essais suivis d'un autre comptent dans la comparaison finale.
                if !retried {
                    tried.pop();
                }
            }
            Step::Flip => {}
            Step::Shift => {
                let overflow = scene.floating_overflow(at, shift_clip, padding);
                let cross = placement.side.axis();
                let main = cross.other();
                let slide = |axis: Axis, value: f64| {
                    let (before, after) = if axis == Axis::Y { (0, 2) } else { (3, 1) };
                    clamp(value + overflow[before], value, value - overflow[after])
                };
                let mut moved = at;
                moved.set(main, slide(main, at.get(main)));
                if opt.shift_both {
                    moved.set(cross, slide(cross, at.get(cross)));
                } else {
                    limit_shift(&mut moved, &scene, placement, offset_at.map(|o| o.1), arrow, padding);
                }
                shifted = Point { x: moved.x - at.x, y: moved.y - at.y };
                shift_seen = true;
                at = moved;
            }
            Step::Size => {
                let overflow = scene.floating_overflow(at, scene.floating_clip, padding);
                let (width, height) = scene.size;
                let vertical = placement.side.axis() == Axis::Y;
                let (height_side, width_side) = if vertical {
                    let end = if rtl { Align::Start } else { Align::End };
                    (placement.side, if placement.align == end { Side::Left } else { Side::Right })
                } else {
                    (if placement.align == Align::End { Side::Top } else { Side::Bottom }, placement.side)
                };
                let max_height = height - overflow[0] - overflow[2];
                let max_width = width - overflow[3] - overflow[1];
                let mut free_height = (height - overflow[height_side.index()]).min(max_height);
                let mut free_width = (width - overflow[width_side.index()]).min(max_width);
                // Le glissement libère toute la place de l'axe où il agit.
                if shift_seen && (vertical || opt.shift_both) {
                    free_width = max_width;
                }
                if shift_seen && (!vertical || opt.shift_both) {
                    free_height = max_height;
                }
                set_style(floating, "--available-width", Some(&format!("{}px", num(free_width))));
                set_style(floating, "--available-height", Some(&format!("{}px", num(free_height))));
                let (dpr, area) = (screen_ratio(), scene.reference);
                let snapped = |start: f64, length: f64| {
                    (((start + length) * dpr).round_ties_up() - (start * dpr).round_ties_up()) / dpr
                };
                let (anchor_width, anchor_height) = (snapped(area.x, area.width), snapped(area.y, area.height));
                set_style(floating, "--anchor-width", Some(&format!("{}px", num(anchor_width))));
                set_style(floating, "--anchor-height", Some(&format!("{}px", num(anchor_height))));
                let (new_width, new_height, _) = css_size(floating);
                if (new_width, new_height) != (width, height) {
                    scene.measure(placement.side);
                    reset = true;
                }
            }
            Step::Arrow => {
                let axis = placement.side.axis().other();
                let length = arrow.map_or(0.0, |el| {
                    let (width, height, _) = css_size(el);
                    if axis == Axis::X { width } else { height }
                });
                let reference = scene.reference;
                let end = reference.length(axis) + reference.start(axis) - at.get(axis) - scene.size(axis);
                let start = at.get(axis) - reference.start(axis);
                let client =
                    f64::from(if axis == Axis::Y { floating.client_height() } else { floating.client_width() });
                let client = if client == 0.0 { scene.size(axis) } else { client };
                let padding = opt.arrow_padding.min(client / 2.0 - length / 2.0 - 1.0);
                let max = client - length - padding;
                let center = client / 2.0 - length / 2.0 + end / 2.0 - start / 2.0;
                let offset = clamp(padding, center, max);
                let realign = !arrow_seen
                    && placement.align != Align::Center
                    && center != offset
                    && reference.length(axis) / 2.0 - padding - length / 2.0 < 0.0;
                let correction = match (realign, center < padding) {
                    (false, _) => 0.0,
                    (true, true) => center - padding,
                    (true, false) => center - max,
                };
                at.set(axis, at.get(axis) + correction);
                if axis == Axis::X {
                    pointer.x = Some(offset);
                } else {
                    pointer.y = Some(offset);
                }
                pointer.center_offset = center - offset - correction;
                arrow_seen = true;
                if realign {
                    realigned = Some(correction);
                    reset = true;
                }
            }
        }
        if reset && resets < 50 {
            resets += 1;
            // Le recalage d'une flèche garde les coordonnées obtenues, tout autre changement repart de zéro.
            if steps[i] != Step::Arrow {
                if matches!(anchor, Anchor::Inline(..)) {
                    scene.measure(placement.side);
                }
                at = scene.coords(placement, rtl);
            }
            i = 0;
        } else {
            i += 1;
        }
    }

    set_transform_origin(&scene, floating, arrow, opt, placement, at, pointer, shifted);
    let reference = anchor.rect(placement.side);
    let hidden = {
        let overflow = scene.overflow(scene.reference, scene.reference_clip, [0.0; 4]);
        let (width, height) = (scene.reference.width, scene.reference.height);
        overflow[0] - height >= 0.0
            || overflow[1] - width >= 0.0
            || overflow[2] - height >= 0.0
            || overflow[3] - width >= 0.0
            || reference == Rect::default()
    };
    let mut origin = (false, false);
    if opt.adaptive_origin {
        (at, origin) = adaptive(&scene, floating, placement, at);
    }
    Outcome { x: at.x, y: at.y, placement, arrow: pointer, hidden, origin }
}

/// Empêche la surface de se détacher de son ancre en glissant.
fn limit_shift(
    at: &mut Point,
    scene: &Scene<'_>,
    placement: Placement,
    offset: Option<Point>,
    arrow: Option<&HtmlElement>,
    padding: Sides,
) {
    let cross = placement.side.axis();
    let main = cross.other();
    let reserve = arrow.map_or(0.0, |el| {
        let rect = viewport_rect(el);
        if cross == Axis::Y {
            rect.width / 2.0 + (padding[3] + padding[1]) / 2.0
        } else {
            rect.height / 2.0 + (padding[0] + padding[2]) / 2.0
        }
    });
    let reference = scene.reference;
    let hold_within = |value: f64, min: f64, max: f64| {
        if value < min {
            min
        } else if value > max {
            max
        } else {
            value
        }
    };
    let min = reference.start(main) - scene.size(main) + reserve;
    let max = reference.start(main) + reference.length(main) - reserve;
    at.set(main, hold_within(at.get(main), min, max));
    let before = matches!(placement.side, Side::Top | Side::Left);
    let distance = offset.map_or(0.0, |o| o.get(cross));
    let min = reference.start(cross) - scene.size(cross) + if before { distance } else { 0.0 };
    let max = reference.start(cross) + reference.length(cross) + if before { 0.0 } else { distance };
    at.set(cross, hold_within(at.get(cross), min, max));
}

#[allow(clippy::too_many_arguments)]
fn set_transform_origin(
    scene: &Scene<'_>,
    floating: &HtmlElement,
    arrow: Option<&HtmlElement>,
    opt: &Options,
    placement: Placement,
    at: Point,
    pointer: ArrowAt,
    shifted: Point,
) {
    let half = |size: fn(&Element) -> i32| arrow.map_or(0.0, |el| f64::from(size(el)) / 2.0);
    let x = num(pointer.x.unwrap_or(0.0) + half(Element::client_width));
    let y = num(pointer.y.unwrap_or(0.0) + half(Element::client_height));
    let gap = num(opt.side_offset);
    let inverse = num(-opt.side_offset);
    let overlaps = opt.shift_both && placement.side.axis() == Axis::Y && shifted.y.abs() > opt.side_offset;
    let origin = match placement.side {
        _ if overlaps => format!("{x}px {}px", num(scene.reference.y + scene.reference.height / 2.0 - at.y)),
        Side::Top => format!("{x}px calc(100% + {gap}px)"),
        Side::Bottom => format!("{x}px {inverse}px"),
        Side::Left => format!("calc(100% + {gap}px) {y}px"),
        _ => format!("{inverse}px {y}px"),
    };
    set_style(floating, "--transform-origin", Some(&origin));
}

/// Exprime la position depuis le bord droit ou bas quand la surface s'ouvre vers la gauche ou le haut.
fn adaptive(scene: &Scene<'_>, floating: &HtmlElement, placement: Placement, at: Point) -> (Point, (bool, bool)) {
    let style = style_of(floating);
    let animated = css(&style, "transition-duration");
    if animated == "0s" || animated.is_empty() {
        return (at, (false, false));
    }
    let root = html();
    let frame = match &scene.parent.el {
        Some(parent) => (f64::from(parent.offset_width()), f64::from(parent.offset_height())),
        None => (f64::from(root.client_width()), f64::from(root.client_height())),
    };
    let mut point = at;
    let mut origin = (false, false);
    if placement.side == Side::Left {
        point.x = frame.0 - (at.x + scene.size.0);
        origin.0 = true;
    }
    if placement.side == Side::Top {
        point.y = frame.1 - (at.y + scene.size.1);
        origin.1 = true;
    }
    (point, origin)
}

// ------------------------------------------------------------------ suivi de l'ancre

fn scroll_sources(el: &Element, found: &mut Vec<EventTarget>) {
    let mut current = el.parent_element();
    while let Some(node) = current {
        if is_last(&node) {
            break;
        }
        if is_overflow_element(&node) {
            found.push(node.clone().into());
        }
        current = node.parent_element();
    }
    found.push(window().into());
    if let Ok(visual) = prop(&window(), "visualViewport").dyn_into::<EventTarget>() {
        found.push(visual);
    }
    if is_overflow_element(&body()) {
        found.push(body().into());
    }
}

struct Observed<T>(T, #[allow(dead_code)] Closure<dyn FnMut(js_sys::Array)>, fn(&T));
impl<T> Drop for Observed<T> {
    fn drop(&mut self) {
        (self.2)(&self.0);
    }
}

/// Signale les déplacements de l'élément que ni le défilement ni un changement de taille ne révèlent.
struct MoveWatch {
    el: HtmlElement,
    on_move: Rc<dyn Fn()>,
    current: RefCell<Option<Observed<IntersectionObserver>>>,
    retry: Timer,
}

impl MoveWatch {
    fn refresh(self: &Rc<Self>, silent: bool, threshold: f64) {
        self.retry.clear();
        self.current.borrow_mut().take();
        let rect = viewport_rect(&self.el);
        if !silent {
            (self.on_move)();
        }
        if rect.width == 0.0 || rect.height == 0.0 {
            return;
        }
        let root = html();
        let inset = |value: f64| num(-value.floor());
        let margin = format!(
            "{}px {}px {}px {}px",
            inset(rect.y),
            inset(f64::from(root.client_width()) - rect.right()),
            inset(f64::from(root.client_height()) - rect.bottom()),
            inset(rect.x),
        );
        let options = web_sys::IntersectionObserverInit::new();
        options.set_root_margin(&margin);
        let wanted = threshold.clamp(0.0, 1.0);
        options.set_threshold(&JsValue::from_f64(if wanted == 0.0 { 1.0 } else { wanted }));
        options.set_root(Some(&document().unchecked_into::<Element>()));
        let (watch, first) = (Rc::downgrade(self), Cell::new(true));
        let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            let Some(watch) = Weak::upgrade(&watch) else { return };
            let ratio = prop(&entries.get(0), "intersectionRatio").as_f64().unwrap_or(0.0);
            if viewport_rect(&watch.el) != rect {
                return watch.later(false, 1.0);
            }
            if ratio != threshold {
                if !first.get() {
                    return watch.later(false, 1.0);
                }
                if ratio == 0.0 {
                    let again = Rc::clone(&watch);
                    watch.retry.start(1000.0, move || again.refresh(false, 1e-7));
                } else {
                    return watch.later(false, ratio);
                }
            }
            first.set(false);
        });
        let Ok(observer) = IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options) else {
            return;
        };
        observer.observe(&self.el);
        *self.current.borrow_mut() = Some(Observed(observer, callback, IntersectionObserver::disconnect));
    }

    /// L'observateur ne peut pas être remplacé pendant son propre rappel.
    fn later(self: &Rc<Self>, silent: bool, threshold: f64) {
        let watch = Rc::clone(self);
        super::dom::microtask(move || watch.refresh(silent, threshold));
    }
}

/// Relance `update` à chaque changement qui peut déplacer l'ancre ou la surface, jusqu'au prochain nettoyage.
fn auto_update(anchor: Option<&HtmlElement>, floating: &HtmlElement, update: Rc<dyn Fn()>) {
    let mut sources = Vec::new();
    if let Some(anchor) = anchor {
        scroll_sources(anchor, &mut sources);
    }
    scroll_sources(floating, &mut sources);
    for source in &sources {
        for name in ["scroll", "resize"] {
            let update = Rc::clone(&update);
            hold(listen::<Event>(source, name, false, move |_| update()));
        }
    }

    if let Some(anchor) = anchor {
        let watch = Rc::new(MoveWatch {
            el: anchor.clone(),
            on_move: Rc::clone(&update),
            current: RefCell::new(None),
            retry: Timer::new(),
        });
        watch.refresh(true, 1.0);
        let again = Rc::clone(&watch);
        hold(listen::<Event>(&window(), "resize", false, move |_| again.refresh(true, 1.0)));
        cleanup(move || drop(watch.current.borrow_mut().take()));
    }

    let frame = Frame::new();
    let reference: Option<Element> = anchor.map(|el| (**el).clone());
    let (tracked, again) = (floating.clone(), Rc::clone(&update));
    let observer: Rc<RefCell<Option<ResizeObserver>>> = Rc::default();
    let own = Rc::clone(&observer);
    let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        let target: Option<Element> = prop(&entries.get(0), "target").dyn_into().ok();
        if target.is_some()
            && target == reference
            && let Some(observer) = own.borrow().clone()
        {
            // La surface suit souvent la taille de l'ancre : on évite la boucle de notifications.
            observer.unobserve(&tracked);
            let tracked = tracked.clone();
            frame.request(move || observer.observe(&tracked));
        }
        again();
    });
    if let Ok(resize) = ResizeObserver::new(callback.as_ref().unchecked_ref()) {
        if let Some(anchor) = anchor {
            resize.observe(anchor);
        }
        resize.observe(floating);
        *observer.borrow_mut() = Some(resize.clone());
        hold(Observed(resize, callback, ResizeObserver::disconnect));
        cleanup(move || drop(observer.borrow_mut().take()));
    }
    update();
}

// ------------------------------------------------------------------ état réactif

/// Position d'une surface, tenue à jour tant que l'ancre et la surface sont présentes.
#[derive(Clone, Copy)]
pub(crate) struct Position {
    pub side: RwSignal<Side>,
    pub align: RwSignal<Align>,
    pub hidden: RwSignal<bool>,
    pub placed: RwSignal<bool>,
    pub arrow: Slot,
    pub uncentered: RwSignal<bool>,
    /// Côté de l'écran, indépendant du sens de lecture.
    rendered: StoredValue<Side>,
    kept: StoredValue<Option<Side>>,
    /// L'appelant place la surface lui-même.
    pub detached: RwSignal<bool>,
    turn: RwSignal<u32>,
    /// Change à chaque nouvelle place de la surface.
    moves: RwSignal<u32>,
}

impl Position {
    /// `rendered` reçoit le côté de l'écran où la surface est affichée.
    pub fn new(
        floating: Slot,
        rendered: StoredValue<Side>,
        anchor: impl Fn() -> Option<Anchor> + Send + Sync + 'static,
        options: impl Fn() -> Options + Send + Sync + 'static,
    ) -> Self {
        let start = untrack(&options);
        let position = Self {
            side: RwSignal::new(start.side),
            align: RwSignal::new(start.align),
            hidden: RwSignal::new(false),
            placed: RwSignal::new(false),
            arrow: Slot::new(),
            uncentered: RwSignal::new(false),
            rendered,
            kept: StoredValue::new(None),
            detached: RwSignal::new(false),
            turn: RwSignal::new(0),
            moves: RwSignal::new(0),
        };
        Effect::new(move |_| {
            position.turn.get();
            let options = options();
            let Some(el) = floating.get() else {
                position.kept.set_value(None);
                position.placed.set(false);
                position.side.set(options.side);
                position.align.set(options.align);
                return;
            };
            let Some(anchor) = anchor() else {
                position.reset(&el, &options);
                return;
            };
            let last = Cell::new(None::<Outcome>);
            let (target, watched) = (el.clone(), anchor.clone());
            let update = move || {
                let kept = position.kept.get_value().filter(|_| options.keep_side);
                let outcome = compute(&watched, &target, position.arrow.peek().as_ref(), &options, kept);
                position.kept.set_value(Some(outcome.placement.side));
                if last.replace(Some(outcome)) != Some(outcome) {
                    position.apply(&target, &options, outcome);
                    position.moves.update(|moves| *moves += 1);
                }
            };
            auto_update(anchor.element(), &el, Rc::new(update));
        });
        position
    }

    /// Recalcule la position, par exemple après un déplacement de l'ancre que rien ne signale.
    pub fn refresh(self) {
        self.turn.update(|turn| *turn += 1);
    }

    /// Relance l'effet courant à chaque nouvelle place de la surface.
    pub fn track_moves(self) {
        self.moves.track();
    }

    /// Sans ancre, la surface attend, invisible, d'être placée.
    fn reset(self, floating: &HtmlElement, options: &Options) {
        set_style(floating, "position", Some(if options.fixed { "fixed" } else { "absolute" }));
        set_style(floating, "left", Some("0px"));
        set_style(floating, "top", Some("0px"));
        set_style(floating, "transform", None);
        set_style(floating, "opacity", Some("0"));
        // Le côté et l'alignement annoncés restent ceux du dernier calcul.
        self.kept.set_value(None);
        self.placed.set(false);
    }

    /// Tant que `when` est vrai, l'appelant place la surface ; les variables CSS restent calculées.
    pub fn detach(self, floating: Slot, when: Signal<bool>) {
        self.detached.set(when.get_untracked());
        Effect::new(move |before: Option<bool>| {
            let on = when.get();
            self.detached.set(on);
            let Some(el) = floating.get() else { return on };
            if on {
                set_style(&el, "position", Some("fixed"));
                for name in ["left", "top", "transform", "will-change", "opacity"] {
                    set_style(&el, name, None);
                }
            } else if before == Some(true) {
                self.refresh();
            }
            on
        });
    }

    /// Côté annoncé dans `data-side`.
    pub fn side_name(self) -> &'static str {
        if self.detached.get() { "none" } else { self.side.get().as_str() }
    }

    fn apply(self, floating: &HtmlElement, options: &Options, at: Outcome) {
        if !self.detached.get_untracked() {
            self.write(floating, options, at);
        } else if self.placed.get_untracked() {
            // La hauteur choisie par l'appelant ne doit pas changer le calcul qui l'a précédée.
            return;
        }
        self.publish(floating, options, at);
    }

    fn write(self, floating: &HtmlElement, options: &Options, at: Outcome) {
        set_style(floating, "position", Some(if options.fixed { "fixed" } else { "absolute" }));
        let (x, y) = (rounded_for_screen(at.x), rounded_for_screen(at.y));
        if options.adaptive_origin {
            let edge = |on: bool, yes: &'static str, no: &'static str, value: f64| {
                set_style(floating, if on { no } else { yes }, None);
                set_style(floating, if on { yes } else { no }, Some(&format!("{}px", num(value))));
            };
            edge(at.origin.0, "right", "left", at.x);
            edge(at.origin.1, "bottom", "top", at.y);
        } else {
            set_style(floating, "left", Some("0px"));
            set_style(floating, "top", Some("0px"));
            set_style(floating, "transform", Some(&format!("translate({}px, {}px)", num(x), num(y))));
            set_style(floating, "will-change", (screen_ratio() >= 1.5).then_some("transform"));
        }
        set_style(floating, "opacity", None);
        if let Some(arrow) = self.arrow.peek() {
            let edge = |value: Option<f64>| value.map(|v| format!("{}px", num(v)));
            set_style(&arrow, "position", Some("absolute"));
            set_style(&arrow, "top", edge(at.arrow.y).as_deref());
            set_style(&arrow, "left", edge(at.arrow.x).as_deref());
        }
    }

    fn publish(self, floating: &HtmlElement, options: &Options, at: Outcome) {
        let rtl = css(&style_of(floating), "direction") == "rtl";
        let changed = |signal: RwSignal<bool>, value: bool| {
            if signal.get_untracked() != value {
                signal.set(value);
            }
        };
        self.rendered.try_set_value(at.placement.side);
        let side = at.placement.side.logical(options.side, rtl);
        if self.side.get_untracked() != side {
            self.side.set(side);
        }
        if self.align.get_untracked() != at.placement.align {
            self.align.set(at.placement.align);
        }
        changed(self.hidden, at.hidden);
        changed(self.uncentered, at.arrow.center_offset != 0.0);
        changed(self.placed, true);
    }
}
