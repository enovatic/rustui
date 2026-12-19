//! Recherche d'un texte dans un libellé, sans tenir compte des majuscules, des accents ni de la ponctuation.

use std::ops::Range;

/// Le libellé contient-il le texte cherché ? Un texte vide se trouve partout.
pub(crate) fn contains(label: &str, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let (label, query): (Vec<u16>, Vec<u16>) = (label.encode_utf16().collect(), query.encode_utf16().collect());
    let windows = |size: usize| -> Range<usize> { 0..(label.len() + 1).saturating_sub(size) };
    same_text(&query, windows(query.len()).map(|at| &label[at..at + query.len()]))
}

/// L'un des morceaux équivaut-il au texte, selon les règles de la langue du navigateur ?
#[cfg(target_arch = "wasm32")]
fn same_text<'a>(query: &[u16], mut pieces: impl Iterator<Item = &'a [u16]>) -> bool {
    use leptos::wasm_bindgen::JsValue;
    thread_local!(static COMPARE: js_sys::Function = {
        let options = js_sys::Object::new();
        for (name, value) in [("usage", "search".into()), ("sensitivity", "base".into()), ("ignorePunctuation", JsValue::TRUE)] {
            let _ = js_sys::Reflect::set(&options, &name.into(), &value);
        }
        js_sys::Intl::Collator::new(&js_sys::Array::new(), &options).compare()
    });
    let text = |units: &[u16]| JsValue::from(js_sys::JsString::from_char_code(units));
    let query = text(query);
    COMPARE.with(|compare| {
        pieces.any(|piece| {
            let order = compare.call2(&JsValue::UNDEFINED, &text(piece), &query);
            order.ok().and_then(|order| order.as_f64()) == Some(0.0)
        })
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn same_text<'a>(query: &[u16], mut pieces: impl Iterator<Item = &'a [u16]>) -> bool {
    let lower = |units: &[u16]| String::from_utf16_lossy(units).to_lowercase();
    let query = lower(query);
    pieces.any(|piece| lower(piece) == query)
}

#[cfg(test)]
mod tests {
    use super::contains;

    #[test]
    fn finds_text_anywhere_whatever_the_case() {
        assert!(contains("SvelteKit", "kit"));
        assert!(contains("São Paulo", "são"));
        assert!(contains("Astro", ""));
        assert!(!contains("Astro", "next"));
        assert!(!contains("a", "abc"));
    }
}
