//! Export en SVG, en image et en JSON.

use super::ink::{SignaturePadStroke, signature_pad_bounds, signature_pad_stroke_path};
use crate::overlay::dom::num;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Blob, CanvasRenderingContext2d, HtmlCanvasElement, Path2d};

/// Une URL `data:` pour les images, les traits bruts pour `Json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignaturePadFormat {
    Png,
    Jpeg,
    #[default]
    Svg,
    Json,
}

/// Format d'une image en pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SignaturePadImageType {
    #[default]
    Png,
    Jpeg,
    Webp,
}

impl SignaturePadImageType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// Réglages d'un export. Ceux par défaut recadrent l'image sur l'encre, avec 8 pixels autour.
#[derive(Clone, Debug, PartialEq)]
pub struct SignaturePadExportOptions {
    /// Avec `height`, cadre fixe depuis le coin de la zone, sans recadrage.
    pub width: Option<f64>,
    pub height: Option<f64>,
    /// Espace gardé autour de l'encre.
    pub padding: f64,
    /// Faux : garde le coin de la zone au lieu de recadrer sur l'encre.
    pub crop: bool,
    /// Encre des traits sans couleur propre. Noir par défaut : un export finit le plus souvent sur du papier.
    pub color: Option<String>,
    pub background: Option<String>,
    /// Images seulement : pixels par pixel CSS.
    pub scale: f64,
    /// Images seulement.
    pub image_type: SignaturePadImageType,
    /// Images JPEG et WebP seulement, de 0 à 1.
    pub quality: Option<f64>,
}

impl Default for SignaturePadExportOptions {
    fn default() -> Self {
        Self {
            width: None,
            height: None,
            padding: 8.0,
            crop: true,
            color: None,
            background: None,
            scale: 2.0,
            image_type: SignaturePadImageType::Png,
            quality: None,
        }
    }
}

/// Partie exportée : `x`, `y`, largeur et hauteur.
pub(super) fn resolve_frame(strokes: &[SignaturePadStroke], options: &SignaturePadExportOptions) -> [f64; 4] {
    let SignaturePadExportOptions { width, height, padding, crop, .. } = *options;
    if let (Some(width), Some(height)) = (width, height) {
        return [0.0, 0.0, width, height];
    }
    let Some(bounds) = signature_pad_bounds(strokes) else {
        return [0.0, 0.0, width.unwrap_or(1.0), height.unwrap_or(1.0)];
    };
    let right = (bounds.x + bounds.width + padding).ceil();
    let bottom = (bounds.y + bounds.height + padding).ceil();
    if !crop {
        return [0.0, 0.0, width.unwrap_or(right), height.unwrap_or(bottom)];
    }
    // Les bords sont arrondis, pas la taille : sinon l'encre dépasserait parfois d'un pixel à droite et en bas.
    let (x, y) = ((bounds.x - padding).floor(), (bounds.y - padding).floor());
    [x, y, right - x, bottom - y]
}

fn escape(value: &str) -> String {
    value.chars().fold(String::new(), |mut out, c| {
        match c {
            '&' | '"' | '<' | '>' => out += &format!("&#{};", u32::from(c)),
            _ => out.push(c),
        }
        out
    })
}

/// Document SVG complet.
pub fn signature_pad_to_svg(strokes: &[SignaturePadStroke], options: &SignaturePadExportOptions) -> String {
    let [x, y, width, height] = resolve_frame(strokes, options).map(num);
    let color = options.color.as_deref().unwrap_or("#000000");
    let background =
        options.background.as_deref().filter(|fill| !fill.is_empty()).map(|fill| {
            format!(r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" fill="{}"/>"#, escape(fill))
        });
    let paths: String = strokes
        .iter()
        .filter(|stroke| !stroke.points.is_empty())
        .map(|stroke| {
            let fill = escape(stroke.color.as_deref().unwrap_or(color));
            format!(r#"<path d="{}" fill="{fill}"/>"#, signature_pad_stroke_path(stroke))
        })
        .collect();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {width} {height}" width="{width}" height="{height}">{}{paths}</svg>"#,
        background.unwrap_or_default()
    )
}

fn draw(strokes: &[SignaturePadStroke], options: &SignaturePadExportOptions) -> Result<HtmlCanvasElement, JsValue> {
    let [x, y, width, height] = resolve_frame(strokes, options);
    let canvas: HtmlCanvasElement = document().create_element("canvas")?.unchecked_into();
    canvas.set_width((width * options.scale).round().max(1.0) as u32);
    canvas.set_height((height * options.scale).round().max(1.0) as u32);
    let Some(context) = canvas.get_context("2d")? else { return Ok(canvas) };
    let context: CanvasRenderingContext2d = context.unchecked_into();
    context.scale(options.scale, options.scale)?;
    context.translate(-x, -y)?;
    // Un JPEG n'a pas de transparence : sans fond, l'encre tomberait sur du noir.
    let paper = (options.image_type == SignaturePadImageType::Jpeg).then_some("#ffffff");
    if let Some(fill) = options.background.as_deref().or(paper).filter(|fill| !fill.is_empty()) {
        context.set_fill_style_str(fill);
        context.fill_rect(x, y, width, height);
    }
    for stroke in strokes.iter().filter(|stroke| !stroke.points.is_empty()) {
        context.set_fill_style_str(stroke.color.as_deref().or(options.color.as_deref()).unwrap_or("#000000"));
        context.fill_with_path_2d(&Path2d::new_with_path_string(&signature_pad_stroke_path(stroke))?);
    }
    Ok(canvas)
}

fn quality(options: &SignaturePadExportOptions) -> JsValue {
    options.quality.map_or(JsValue::UNDEFINED, JsValue::from_f64)
}

/// Image sous forme d'URL `data:`. Navigateur seulement : à appeler depuis un gestionnaire ou un effet.
pub fn signature_pad_to_data_url(strokes: &[SignaturePadStroke], options: &SignaturePadExportOptions) -> String {
    draw(strokes, options)
        .and_then(|canvas| {
            canvas.to_data_url_with_type_and_encoder_options(options.image_type.as_str(), &quality(options))
        })
        .unwrap_or_default()
}

/// Image sous forme de fichier, sans le surpoids d'une URL `data:`. Navigateur seulement.
pub async fn signature_pad_to_blob(
    strokes: &[SignaturePadStroke],
    options: &SignaturePadExportOptions,
) -> Option<Blob> {
    let canvas = draw(strokes, options).ok()?;
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let kind = options.image_type.as_str();
        if let Err(error) = canvas.to_blob_with_type_and_encoder_options(&resolve, kind, &quality(options)) {
            let _ = reject.call1(&JsValue::UNDEFINED, &error);
        }
    });
    wasm_bindgen_futures::JsFuture::from(promise).await.ok()?.dyn_into().ok()
}

/// Équivalent de `encodeURIComponent`, qui n'existe pas sur le serveur.
fn encode_uri(text: &str) -> String {
    text.bytes().fold(String::with_capacity(text.len() * 2), |mut out, byte| {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                out.push(char::from(byte));
            }
            _ => out += &format!("%{byte:02X}"),
        }
        out
    })
}

fn quote(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out += &format!("\\u{:04x}", u32::from(c)),
            c => out.push(c),
        }
    }
    out + "\""
}

fn to_json(strokes: &[SignaturePadStroke]) -> String {
    let strokes = strokes.iter().map(|stroke| {
        let points = stroke.points.iter().map(|point| format!("[{}]", point.map(num).join(","))).collect::<Vec<_>>();
        let color = stroke.color.as_deref().map(|color| format!(r#","color":{}"#, quote(color))).unwrap_or_default();
        format!(r#"{{"points":[{}]{color}}}"#, points.join(","))
    });
    format!("[{}]", strokes.collect::<Vec<_>>().join(","))
}

/// Un texte par format, et `""` pour une zone vide : un champ obligatoire est alors refusé. `Png` et `Jpeg` demandent un
/// navigateur.
pub fn serialize_signature_pad(
    strokes: &[SignaturePadStroke],
    format: SignaturePadFormat,
    options: &SignaturePadExportOptions,
) -> String {
    let image =
        |image_type| signature_pad_to_data_url(strokes, &SignaturePadExportOptions { image_type, ..options.clone() });
    match format {
        _ if strokes.is_empty() => String::new(),
        SignaturePadFormat::Json => to_json(strokes),
        SignaturePadFormat::Svg => {
            format!("data:image/svg+xml;charset=utf-8,{}", encode_uri(&signature_pad_to_svg(strokes, options)))
        }
        SignaturePadFormat::Png => image(SignaturePadImageType::Png),
        SignaturePadFormat::Jpeg => image(SignaturePadImageType::Jpeg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strokes() -> Vec<SignaturePadStroke> {
        vec![
            SignaturePadStroke {
                points: vec![[10.0, 10.0, 2.0], [20.0, 12.5, 2.4], [31.3, 9.0, 1.1]],
                color: Some("a\"<b".into()),
            },
            SignaturePadStroke { points: vec![[10.0, 10.0, 2.72]], color: None },
        ]
    }

    /// Document obtenu avec le code d'origine, exécuté par Node.
    #[test]
    fn svg_de_l_original() {
        let options = SignaturePadExportOptions { background: Some("#ffffff".into()), ..Default::default() };
        assert_eq!(signature_pad_to_svg(&strokes(), &options), SVG);
    }

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 22" width="40" height="22"><rect x="0" y="0" width="40" height="22" fill="#ffffff"/><path d="M9.76 10.97Q20.06 13.7 25.76 11.61L31.46 9.53A0.55 0.55 0 0 0 31.14 8.47Q19.94 11.3 15.09 10.17L10.24 9.03A1 1 0 0 0 9.76 10.97Z" fill="a&#34;&#60;b"/><path d="M8.64 10a1.36 1.36 0 1 0 2.72 0a1.36 1.36 0 1 0 -2.72 0Z" fill="#000000"/></svg>"##;

    #[test]
    fn json_et_adresse() {
        let options = SignaturePadExportOptions::default();
        let json = serialize_signature_pad(&strokes(), SignaturePadFormat::Json, &options);
        assert_eq!(
            json,
            r#"[{"points":[[10,10,2],[20,12.5,2.4],[31.3,9,1.1]],"color":"a\"<b"},{"points":[[10,10,2.72]]}]"#
        );
        assert_eq!(encode_uri("<a b=\"é\"/>(1)"), "%3Ca%20b%3D%22%C3%A9%22%2F%3E(1)");
        assert_eq!(serialize_signature_pad(&[], SignaturePadFormat::Svg, &options), "");
    }

    #[test]
    fn cadre_fixe_ou_non_recadre() {
        let options = |width, height, crop| SignaturePadExportOptions { width, height, crop, ..Default::default() };
        assert_eq!(resolve_frame(&strokes(), &options(Some(300.0), Some(90.0), true)), [0.0, 0.0, 300.0, 90.0]);
        assert_eq!(resolve_frame(&strokes(), &options(None, Some(90.0), false)), [0.0, 0.0, 40.0, 90.0]);
        assert_eq!(resolve_frame(&[], &options(None, None, true)), [0.0, 0.0, 1.0, 1.0]);
    }
}
