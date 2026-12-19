//! Textes d'un graphique : mesure dans la page et retour à la ligne, d'après Recharts (MIT).

use super::paint::ChartPaint;
use super::value::js;
use crate::behavior::in_browser;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use std::cell::RefCell;
use std::collections::HashMap;

const SPAN: &str = "recharts_measurement_span";
const SPAN_STYLE: &str = "position: absolute; top: -20000px; left: 0px; padding: 0px; margin: 0px; border: none; \
                          white-space: pre;";

/// Police des textes mesurés. Vide : celle de la page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Font {
    pub size: String,
    pub spacing: String,
}

thread_local! {
    static SIZES: RefCell<HashMap<(String, Font), [f64; 2]>> = RefCell::default();
}

/// Largeur et hauteur d'un texte. Nulles hors du navigateur.
pub(crate) fn measure(text: &str, font: &Font) -> [f64; 2] {
    if !in_browser() {
        return [0.0; 2];
    }
    let key = (text.to_string(), font.clone());
    if let Some(size) = SIZES.with_borrow(|sizes| sizes.get(&key).copied()) {
        return size;
    }
    let size = measure_in_page(text, font).unwrap_or_default();
    SIZES.with_borrow_mut(|sizes| {
        // Des libellés toujours nouveaux, une horloge par exemple, ne doivent pas s'accumuler.
        if sizes.len() >= 2000 {
            sizes.clear();
        }
        sizes.insert(key, size);
    });
    size
}

fn measure_in_page(text: &str, font: &Font) -> Option<[f64; 2]> {
    let page = document();
    let span: HtmlElement = match page.get_element_by_id(SPAN) {
        Some(span) => span.dyn_into().ok()?,
        None => {
            let span = page.create_element("span").ok()?;
            span.set_attribute("id", SPAN).ok()?;
            span.set_attribute("aria-hidden", "true").ok()?;
            page.body()?.append_child(&span).ok()?;
            span.dyn_into().ok()?
        }
    };
    let Font { size, spacing } = font;
    span.style().set_css_text(&format!("{SPAN_STYLE} font-size: {size}; letter-spacing: {spacing}"));
    span.set_text_content(Some(text));
    let rect = span.get_bounding_client_rect();
    Some([rect.width(), rect.height()])
}

/// Largeur occupée par un texte tourné de `angle` degrés.
pub(crate) fn turned_width([width, height]: [f64; 2], angle: f64) -> f64 {
    let angle = angle.rem_euclid(180.0).to_radians();
    let limit = (height / width).atan();
    if angle > limit && angle < std::f64::consts::PI - limit {
        (height / angle.sin()).abs()
    } else {
        (width / angle.cos()).abs()
    }
}

/// Coupe un texte en lignes qui tiennent dans `width`.
fn lines(text: &str, width: Option<f64>) -> Vec<String> {
    let words = text.split([' ', '\u{c}', '\n', '\r', '\t', '\u{b}', '\u{2028}', '\u{2029}']);
    let words: Vec<&str> = words.enumerate().filter(|(i, word)| *i == 0 || !word.is_empty()).map(|(_, w)| w).collect();
    let Some(width) = width.filter(|width| *width != 0.0) else { return vec![words.join(" ")] };
    let font = Font::default();
    let space = measure("\u{a0}", &font)[0];
    let mut lines: Vec<(String, f64)> = vec![];
    for word in words {
        let size = measure(word, &font)[0];
        match lines.last_mut().filter(|line| line.1 + size + space < width) {
            Some(line) => {
                line.0 = format!("{} {word}", line.0);
                line.1 += size + space;
            }
            None => lines.push((word.to_string(), size)),
        }
    }
    lines.into_iter().map(|(line, _)| line).collect()
}

/// Position verticale d'un texte par rapport à son point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Anchor {
    /// Sous le point.
    Start,
    Middle,
    /// Au-dessus du point.
    End,
}

/// Élément `<text>` centré sur un point, une ligne par `<tspan>`.
pub(crate) fn label(text: &str, x: f64, y: f64, anchor: Anchor, paint: ChartPaint) -> AnyView {
    let lines = lines(text, paint.number("width"));
    let extra = lines.len() as f64 - 1.0;
    let shift = match anchor {
        Anchor::Start => 0.71,
        Anchor::Middle => -(extra / 2.0) + 0.71 / 2.0,
        Anchor::End => -extra,
    };
    let angle = paint.number("angle").filter(|angle| *angle != 0.0);
    let turn = angle.map(|angle| format!("rotate({}, {}, {})", js(angle), js(x), js(y)));
    // Un dégradé ou un motif rendrait le texte illisible.
    let fill = paint.get("fill").filter(|fill| !fill.contains("url")).unwrap_or("#808080").to_string();
    let class = paint.get("class").unwrap_or_default();
    let class = format!("recharts-text {class}").trim_end().to_string();
    let paint = paint.without("angle").maybe("transform", turn).with("fill", fill.into()).with("class", class.into());
    let lines = lines.into_iter().enumerate().map(|(i, line)| {
        let dy = if i == 0 { format!("{}em", js(round(shift))) } else { "1em".into() };
        leptos::svg::tspan().add_any_attr(ChartPaint::new().attr("x", x).attr("dy", dy)).child(line)
    });
    leptos::svg::text().add_any_attr(paint.attr("x", x).attr("y", y)).child(lines.collect_view()).into_any()
}

/// Efface l'erreur binaire d'une longueur en `em`.
fn round(n: f64) -> f64 {
    (n * 1e9).round() / 1e9
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turned_text_takes_its_height_when_upright() {
        assert_eq!(turned_width([40.0, 10.0], 0.0), 40.0);
        assert!((turned_width([40.0, 10.0], 90.0) - 10.0).abs() < 1e-9);
        assert!((turned_width([40.0, 10.0], -45.0) - 10.0 * 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn text_without_width_stays_on_one_line() {
        assert_eq!(lines("New  York", None), ["New York"]);
        assert_eq!(lines("", None), [""]);
    }
}
