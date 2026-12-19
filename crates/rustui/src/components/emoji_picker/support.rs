//! Emojis que l'appareil sait dessiner.

use super::data::{EmojiPickerData, EmojiPickerEmoji};
use leptos::prelude::*;
use leptos::wasm_bindgen::{Clamped, JsCast, JsValue};
use leptos::web_sys::{CanvasRenderingContext2d, ContextAttributes2d, HtmlCanvasElement};
use std::cell::RefCell;
use std::sync::{Arc, Weak};

/// Apple d'abord, puis le Twemoji de Firefox, qui a les drapeaux sous Windows, puis Windows et Android.
const EMOJI_FONT: &str =
    r#""Apple Color Emoji", "Twemoji Mozilla", "Segoe UI Emoji", "Segoe UI Symbol", "Noto Color Emoji", sans-serif"#;
/// Taille d'essai, en pixels.
const PROBE: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Support {
    /// Version d'Emoji la plus récente que l'appareil dessine.
    pub version: f64,
    pub flags: bool,
}

pub(super) const FULL_SUPPORT: Support = Support { version: f64::INFINITY, flags: true };

thread_local! {
    static KNOWN: RefCell<Vec<(Weak<EmojiPickerData>, Support)>> = RefCell::default();
}

/// Drapeaux de pays (deux indicateurs régionaux) et de régions (drapeau noir et lettres invisibles) : ceux que Windows
/// écrit en lettres.
pub(super) fn is_regional_flag(text: &str) -> bool {
    let letters: Vec<char> = text.chars().collect();
    match letters.as_slice() {
        ['\u{1f3f4}', tags @ ..] => !tags.is_empty() && tags.iter().all(|c| ('\u{e0060}'..='\u{e007f}').contains(c)),
        pair @ [_, _] => pair.iter().all(|c| ('\u{1f1e6}'..='\u{1f1ff}').contains(c)),
        _ => false,
    }
}

/// Un dessin en couleurs ignore la couleur du texte : en rouge et en bleu, il est identique. Le carré qui remplace un
/// dessin absent, lui, prend la couleur. Une suite que la police ne sait pas réunir donne plusieurs dessins, donc plus large.
fn draws_as_emoji(context: &CanvasRenderingContext2d, text: &str) -> Option<bool> {
    let (side, double) = (f64::from(PROBE), f64::from(PROBE * 2));
    let draw = |color: &str| {
        context.clear_rect(0.0, 0.0, double, double);
        context.set_fill_style_str(color);
        context.fill_text(text, 0.0, 0.0).ok()?;
        let Clamped(pixels) = context.get_image_data(0.0, 0.0, double, side).ok()?.data();
        Some(pixels)
    };
    let (red, blue) = (draw("#f00")?, draw("#00f")?);
    let mut ink = false;
    for (red, blue) in red.chunks_exact(4).zip(blue.chunks_exact(4)) {
        if red[3] == 0 && blue[3] == 0 {
            continue;
        }
        ink = true;
        if red[0] != blue[0] || red[2] != blue[2] {
            return Some(false);
        }
    }
    Some(ink && context.measure_text(text).ok()?.width() < side * 1.6)
}

/// Essaie le premier emoji de chaque version, de la plus récente à la plus ancienne, puis un drapeau.
///
/// Un essai qui échoue jusqu'au bout n'est pas fiable (dessin bloqué ou brouillé) : tout est alors montré, plutôt que rien.
fn probe(emojis: &[Arc<EmojiPickerEmoji>]) -> Option<Support> {
    let canvas: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(PROBE * 2);
    canvas.set_height(PROBE * 2);
    let options = ContextAttributes2d::new();
    options.set_will_read_frequently(true);
    let context = canvas.get_context_with_context_options("2d", &JsValue::from(options)).ok().flatten()?;
    let context: CanvasRenderingContext2d = context.dyn_into().ok()?;
    context.set_font(&format!("{PROBE}px {EMOJI_FONT}"));
    context.set_text_baseline("top");

    let mut samples: Vec<(f64, &str)> = Vec::new();
    for emoji in emojis.iter().filter(|emoji| emoji.src.is_none() && !is_regional_flag(&emoji.emoji)) {
        if samples.iter().all(|(version, _)| *version != emoji.version) {
            samples.push((emoji.version, &emoji.emoji));
        }
    }
    samples.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    let newest = samples.first()?.0;
    let (found, _) = samples.into_iter().find(|(_, text)| draws_as_emoji(&context, text) == Some(true))?;
    Some(Support {
        version: if found == newest { f64::INFINITY } else { found },
        flags: draws_as_emoji(&context, "\u{1f1ea}\u{1f1fa}") == Some(true),
    })
}

/// Ce que l'appareil dessine de ces données. L'essai n'a lieu qu'une fois.
pub(super) fn detect_support(data: &Arc<EmojiPickerData>) -> Support {
    let same = |known: &Weak<EmojiPickerData>| known.as_ptr() == Arc::as_ptr(data);
    let known = KNOWN.with_borrow(|all| all.iter().find(|(known, _)| same(known)).map(|(_, support)| *support));
    known.unwrap_or_else(|| {
        let support = probe(&data.emojis).unwrap_or(FULL_SUPPORT);
        KNOWN.with_borrow_mut(|all| all.push((Arc::downgrade(data), support)));
        support
    })
}
