//! Liste posée sur son déclencheur, de sorte que l'élément choisi recouvre la valeur affichée.

use super::dom::{css, html, num, px, set_scroll, set_style, style_of};
use super::position::{Rect, Scale, scale_of, viewport_rect};
use leptos::prelude::*;
use leptos::web_sys::{self, HtmlElement};

/// Écart, en pixels, en dessous duquel un défilement compte comme arrivé au bord.
const EDGE: f64 = 1.0;

pub(crate) struct Parts {
    pub trigger: HtmlElement,
    /// Valeur affichée dans le déclencheur.
    pub value: Option<HtmlElement>,
    /// Texte de l'élément choisi, ou du premier si rien n'est choisi.
    pub text: Option<HtmlElement>,
    pub positioner: HtmlElement,
    pub surface: HtmlElement,
    /// Élément qui défile.
    pub list: HtmlElement,
}

#[derive(Clone, Copy)]
pub(crate) struct Fit {
    placed: StoredValue<bool>,
    /// La liste occupe toute la hauteur permise : elle ne grandit plus en défilant.
    full: StoredValue<bool>,
}

/// Défilement ramené au bord quand il en est à moins d'un pixel.
pub(crate) fn snapped_scroll(value: f64, max: f64) -> f64 {
    if max <= 0.0 {
        return 0.0;
    }
    let value = value.clamp(0.0, max);
    let (to_start, to_end) = (value, max - value);
    match (to_start <= EDGE, to_end <= EDGE) {
        (true, true) if to_start > to_end => max,
        (true, _) => 0.0,
        (_, true) => max,
        _ => value,
    }
}

pub(crate) fn max_scroll(el: &HtmlElement) -> f64 {
    f64::from(el.scroll_height() - el.client_height()).max(0.0)
}

pub(crate) fn scroll_of(el: &HtmlElement) -> f64 {
    super::dom::prop(el, "scrollTop").as_f64().unwrap_or(0.0)
}

fn unscaled(rect: Rect, scale: Scale) -> Rect {
    Rect { x: rect.x / scale.x, y: rect.y / scale.y, width: rect.width / scale.x, height: rect.height / scale.y }
}

fn max_height_of(surface: &HtmlElement) -> f64 {
    let value = css(&style_of(surface), "max-height");
    let limit = if value.ends_with("px") { px(&value) } else { 0.0 };
    if limit > 0.0 { limit } else { f64::INFINITY }
}

fn pixels(value: f64) -> String {
    format!("{}px", num(value))
}

/// Neutralise les transformations d'entrée pendant la mesure, puis les rétablit.
struct Untransformed<'a> {
    el: &'a HtmlElement,
    before: Vec<(&'static str, String)>,
}

impl<'a> Untransformed<'a> {
    fn new(el: &'a HtmlElement) -> Self {
        let style = web_sys::HtmlElement::style(el);
        let before = [("transform", "none"), ("scale", "1"), ("translate", "0 0")]
            .into_iter()
            .map(|(name, neutral)| {
                let value = style.get_property_value(name).unwrap_or_default();
                let _ = style.set_property_with_priority(name, neutral, "important");
                (name, value)
            })
            .collect();
        Self { el, before }
    }
}

impl Drop for Untransformed<'_> {
    fn drop(&mut self) {
        for (name, value) in &self.before {
            set_style(self.el, name, Some(value.as_str()).filter(|value| !value.is_empty()));
        }
    }
}

impl Fit {
    pub fn new() -> Self {
        Self { placed: StoredValue::new(false), full: StoredValue::new(false) }
    }

    /// Rend la main au placement habituel.
    pub fn clear(self, positioner: &HtmlElement) {
        self.placed.set_value(false);
        self.full.set_value(false);
        set_style(positioner, "top", Some("0"));
        set_style(positioner, "left", Some("0"));
        for name in ["right", "height", "bottom", "min-height", "max-height", "margin-top", "margin-bottom"] {
            set_style(positioner, name, None);
        }
    }

    pub fn is_placed(self) -> bool {
        self.placed.get_value()
    }

    /// La surface est placée par le moteur habituel.
    pub fn skip(self, surface: &HtmlElement) {
        self.placed.set_value(true);
        set_style(surface, "--transform-origin", None);
    }

    /// Pose la liste sur le déclencheur. Renvoie `false` si la place manque.
    pub fn place(self, parts: &Parts) -> bool {
        const DEFAULT_MARGIN: f64 = 10.0;
        const DEFAULT_MIN_HEIGHT: f64 = 100.0;
        const SIDE_PADDING: f64 = 5.0;
        /// Trop près d'un bord de la fenêtre, la liste n'aurait pas la place de s'étendre.
        const TOO_CLOSE: f64 = 20.0;
        let Parts { trigger, value, text, positioner, surface, list } = parts;
        let _neutral = Untransformed::new(surface);
        set_style(surface, "--transform-origin", None);

        let (positioner_style, surface_style) = (style_of(positioner), style_of(surface));
        let or = |name: &str, default: f64| match px(&css(&positioner_style, name)) {
            0.0 => default,
            value => value,
        };
        let rtl = css(&style_of(trigger), "direction") == "rtl";
        let scale = scale_of(trigger);
        let near = unscaled(viewport_rect(trigger), scale);
        let frame = unscaled(viewport_rect(positioner), scale);
        let content_height = f64::from(list.scroll_height());
        let border_bottom = px(&css(&surface_style, "border-bottom-width"));
        let (margin_top, margin_bottom) = (or("margin-top", DEFAULT_MARGIN), or("margin-bottom", DEFAULT_MARGIN));
        let min_height = or("min-height", DEFAULT_MIN_HEIGHT);
        let max_surface = max_height_of(surface);
        let view_height = f64::from(html().client_height()) - margin_top - margin_bottom;
        let view_width = f64::from(html().client_width());

        let mut left = if rtl { near.right() - frame.width } else { near.x };
        let mut offset = 0.0;
        let text = text.as_ref().zip(value.as_ref()).map(|(text, value)| {
            let value = unscaled(viewport_rect(value), scale);
            let text = unscaled(viewport_rect(text), scale);
            left = frame.x + if rtl { value.right() - text.right() } else { value.x - text.x };
            let value_center = value.y - near.y + value.height / 2.0;
            let text_center = text.y - frame.y + text.height / 2.0;
            offset = text_center - value_center;
            text
        });
        let ideal = view_height - near.bottom() + near.height + offset + margin_bottom + border_bottom;
        let mut height = view_height.min(ideal);
        let scroll = ideal - height;

        let max_left = view_width - SIDE_PADDING - frame.width;
        set_style(positioner, "left", Some(&pixels(left.min(max_left).max(SIDE_PADDING))));
        set_style(positioner, "height", Some(&pixels(height)));
        set_style(positioner, "max-height", Some("auto"));
        set_style(positioner, "margin-top", Some(&pixels(margin_top)));
        set_style(positioner, "margin-bottom", Some(&pixels(margin_bottom)));
        set_style(surface, "height", Some("100%"));

        let limit = max_scroll(list);
        let from_top = scroll >= limit - EDGE;
        if from_top {
            height = view_height.min(frame.height) - (scroll - limit);
        }
        let cramped = near.y < TOO_CLOSE
            || near.bottom() > view_height - TOO_CLOSE
            || height.ceil() + EDGE < content_height.min(min_height);
        if cramped {
            self.clear(positioner);
            self.placed.set_value(true);
            return false;
        }

        if from_top {
            let top = if frame.height >= view_height - margin_top - margin_bottom {
                "0".to_string()
            } else {
                pixels((view_height - ideal).max(0.0))
            };
            set_style(positioner, "top", Some(&top));
            set_style(positioner, "height", Some(&pixels(height)));
            set_scroll(list, max_scroll(list));
        } else {
            set_style(positioner, "bottom", Some("0"));
            set_scroll(list, scroll);
        }
        if let Some(text) = text {
            let center = text.y + text.height / 2.0;
            let origin = if frame.height > 0.0 { (center - frame.y) / frame.height * 100.0 } else { 50.0 };
            set_style(surface, "--transform-origin", Some(&format!("50% {}%", num(origin.clamp(0.0, 100.0)))));
        }
        if min_height.max(height) == view_height || height >= max_surface {
            self.full.set_value(true);
        }
        self.placed.set_value(true);
        true
    }

    /// Posée contre un bord de la fenêtre, la liste s'agrandit à mesure qu'on la fait défiler.
    pub fn scrolled(self, positioner: &HtmlElement, surface: &HtmlElement, list: &HtmlElement, aligned: bool) {
        if !self.placed.get_value() || self.full.get_value() || !aligned {
            return;
        }
        let inline = web_sys::HtmlElement::style(positioner);
        let at_edge = |name: &str| inline.get_property_value(name).is_ok_and(|value| value == "0px");
        let (top, bottom) = (at_edge("top"), at_edge("bottom"));
        if !top && !bottom {
            return;
        }
        let style = style_of(positioner);
        let margins = px(&css(&style, "margin-top")) + px(&css(&style, "margin-bottom"));
        let current = viewport_rect(positioner).height / scale_of(positioner).y;
        let available = (f64::from(html().client_height()) - margins).min(max_height_of(surface));
        let (scroll, limit) = (scroll_of(list), max_scroll(list));
        let missing = if top { limit - scroll } else { scroll };
        let set_height = |height: f64| set_style(positioner, "height", Some(&pixels(height)));
        if missing <= EDGE {
            let growth = missing.min(available - current).max(0.0);
            if growth > 0.0 {
                set_height(current + growth);
            }
            set_scroll(list, if top { limit } else { 0.0 });
            if available - (current + growth) <= EDGE {
                self.full.set_value(true);
            }
            return;
        }
        let wanted = (current + missing).min(available);
        let mut target = None;
        let mut full = false;
        if available - wanted > EDGE {
            target = Some(if top { f64::INFINITY } else { 0.0 });
        } else {
            full = true;
            if bottom && scroll < limit {
                let overshoot = current + missing - available;
                target = Some(scroll - (missing - overshoot));
            }
        }
        let height = wanted.ceil();
        if height != 0.0 {
            set_height(height);
        }
        if let Some(target) = target {
            let target = target.max(0.0).min(max_scroll(list));
            if (scroll_of(list) - target).abs() > EDGE {
                set_scroll(list, target);
            }
        }
        if full || height >= available - EDGE {
            self.full.set_value(true);
        }
    }
}
