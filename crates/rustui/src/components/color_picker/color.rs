//! Couleurs : lecture, écriture et conversions, d'après `color-picker.tsx` (MIT, Keenthemes Inc).

use crate::number::to_fixed;
use crate::overlay::dom::{RoundUp, num};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// Écriture d'une couleur : celle de la valeur rendue, et celle des champs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColorPickerFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Hsb,
    Oklch,
}

impl ColorPickerFormat {
    pub const ALL: &'static [Self] = &[Self::Hex, Self::Rgb, Self::Hsl, Self::Hsb, Self::Oklch];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Rgb => "rgb",
            Self::Hsl => "hsl",
            Self::Hsb => "hsb",
            Self::Oklch => "oklch",
        }
    }

    /// Nom affiché : `HEX`, `RGB`…
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Hsb => "HSB",
            Self::Oklch => "OKLCH",
        }
    }
}

/// Espace dans lequel les composantes sont exprimées. HSB y porte son nom mathématique, HSV.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorPickerColorSpace {
    Rgb,
    Hsl,
    Hsv,
    Oklch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorPickerChannel {
    Hue,
    Saturation,
    Brightness,
    Lightness,
    Chroma,
    Red,
    Green,
    Blue,
    Alpha,
}

impl ColorPickerChannel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hue => "hue",
            Self::Saturation => "saturation",
            Self::Brightness => "brightness",
            Self::Lightness => "lightness",
            Self::Chroma => "chroma",
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Alpha => "alpha",
        }
    }
}

/// Couleur lue.
///
/// Les composantes restent dans l'espace où elles ont été données ou modifiées : la teinte d'un gris et une couleur
/// OKLCH hors de sRGB survivent à un aller-retour. `Rgb` va de 0 à 255 ; `Hsl` et `Hsv` ont une teinte de 0 à 360 et le
/// reste de 0 à 100 ; `Oklch` a une clarté de 0 à 100, un chroma de 0 à 0,4 et une teinte de 0 à 360. `alpha` va de 0 à 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorPickerColor {
    pub space: ColorPickerColorSpace,
    pub channels: [f64; 3],
    pub alpha: f64,
}

impl ColorPickerColor {
    /// Couleur opaque.
    pub const fn new(space: ColorPickerColorSpace, channels: [f64; 3]) -> Self {
        Self { space, channels, alpha: 1.0 }
    }

    /// La même couleur, à une autre opacité.
    pub const fn with_alpha(self, alpha: f64) -> Self {
        Self { alpha, ..self }
    }
}

type Triple = [f64; 3];
type Matrix = [Triple; 3];

impl ColorPickerColorSpace {
    pub(super) const fn channels(self) -> [ColorPickerChannel; 3] {
        use ColorPickerChannel::{Blue, Brightness, Chroma, Green, Hue, Lightness, Red, Saturation};
        match self {
            Self::Rgb => [Red, Green, Blue],
            Self::Hsl => [Hue, Saturation, Lightness],
            Self::Hsv => [Hue, Saturation, Brightness],
            Self::Oklch => [Lightness, Chroma, Hue],
        }
    }

    pub(super) fn position(self, channel: ColorPickerChannel) -> Option<usize> {
        self.channels().iter().position(|own| *own == channel)
    }
}

// ------------------------------------------------------------------ nombres

pub(super) fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

pub(super) fn wrap_hue(hue: f64) -> f64 {
    ((hue % 360.0) + 360.0) % 360.0
}

/// Sans zéros finaux, et jamais « -0 ».
pub(super) fn fixed(value: f64, digits: usize) -> String {
    num(to_fixed(value, digits).parse().unwrap_or(value))
}

/// Écrit un nombre comme JavaScript, qui passe à l'exposant sous un millionième.
pub(super) fn js(value: f64) -> String {
    if value != 0.0 && value.abs() < 1e-6 { format!("{value:e}") } else { num(value) }
}

// ------------------------------------------------------------------ conversions

fn rgb_to_hsv([red, green, blue]: Triple, fallback_hue: f64) -> Triple {
    let (r, g, b) = (red / 255.0, green / 255.0, blue / 255.0);
    let max = r.max(g).max(b);
    let delta = max - r.min(g).min(b);
    let mut hue = fallback_hue;
    if delta > 1e-9 {
        hue = if max == r {
            ((g - b) / delta) % 6.0
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        hue = wrap_hue(hue * 60.0);
    }
    [hue, if max == 0.0 { 0.0 } else { (delta / max) * 100.0 }, max * 100.0]
}

fn hsv_to_rgb([hue, saturation, brightness]: Triple) -> Triple {
    let (s, v) = (saturation / 100.0, brightness / 100.0);
    let channel = |n: f64| {
        let k = (n + hue / 60.0) % 6.0;
        (v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0
    };
    [channel(5.0), channel(3.0), channel(1.0)]
}

/// HSL et HSB partagent leur teinte, reprise telle quelle : un gris garde la sienne.
fn hsv_to_hsl([hue, saturation, brightness]: Triple) -> Triple {
    let (s, v) = (saturation / 100.0, brightness / 100.0);
    let l = v * (1.0 - s / 2.0);
    let sl = if l == 0.0 || l == 1.0 { 0.0 } else { (v - l) / l.min(1.0 - l) };
    [hue, sl * 100.0, l * 100.0]
}

fn hsl_to_hsv([hue, saturation, lightness]: Triple) -> Triple {
    let (s, l) = (saturation / 100.0, lightness / 100.0);
    let v = l + s * l.min(1.0 - l);
    [hue, if v == 0.0 { 0.0 } else { 2.0 * (1.0 - l / v) * 100.0 }, v * 100.0]
}

fn to_linear(channel: f64) -> f64 {
    let c = channel / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn from_linear(channel: f64) -> f64 {
    255.0 * if channel <= 0.0031308 { 12.92 * channel } else { 1.055 * channel.powf(1.0 / 2.4) - 0.055 }
}

/// OKLab de Björn Ottosson, avec les matrices de CSS Color 4. Le sRVB linéaire n'est pas borné : une couleur à large
/// gamut se convertit sans être coupée.
fn linear_to_oklab([r, g, b]: Triple) -> Triple {
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

/// OKLab vers OKLCH, la clarté de 0 à 100.
fn oklab_to_oklch([lightness, a, b]: Triple, fallback_hue: f64) -> Triple {
    let chroma = (a * a + b * b).sqrt();
    let hue = if chroma < 1e-4 { fallback_hue } else { wrap_hue((b.atan2(a) * 180.0) / PI) };
    [lightness * 100.0, chroma, hue]
}

fn rgb_to_oklch(rgb: Triple, fallback_hue: f64) -> Triple {
    oklab_to_oklch(linear_to_oklab(rgb.map(to_linear)), fallback_hue)
}

fn oklch_to_linear([lightness, chroma, hue]: Triple) -> Triple {
    let angle = (hue * PI) / 180.0;
    let light = lightness / 100.0;
    let (a, b) = (chroma * angle.cos(), chroma * angle.sin());
    let l = (light + 0.3963377774 * a + 0.2158037573 * b).powf(3.0);
    let m = (light - 0.1055613458 * a - 0.0638541728 * b).powf(3.0);
    let s = (light - 0.0894841775 * a - 1.291485548 * b).powf(3.0);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ]
}

fn in_srgb(linear: Triple) -> bool {
    linear.iter().all(|channel| (-1e-4..=1.0 + 1e-4).contains(channel))
}

fn clip_linear(linear: Triple) -> Triple {
    linear.map(|channel| clamp(channel, 0.0, 1.0))
}

/// Distance, dans OKLab, entre une couleur coupée et la couleur OKLCH qu'elle remplace.
fn clip_error(clipped: Triple, [lightness, chroma, hue]: Triple) -> f64 {
    let [l, a, b] = linear_to_oklab(clipped);
    let angle = (hue * PI) / 180.0;
    let (dl, da, db) = (l - lightness / 100.0, a - chroma * angle.cos(), b - chroma * angle.sin());
    (dl * dl + da * da + db * db).sqrt()
}

/// Passage dans sRGB selon CSS Color 4 : le chroma baisse, à clarté et teinte égales, jusqu'à ce que couper le reste
/// déplace la couleur de moins qu'une différence perceptible (0,02 dans OKLab).
fn oklch_to_rgb([lightness, chroma, hue]: Triple) -> Triple {
    let encode = |linear: Triple| linear.map(from_linear);
    if lightness >= 100.0 {
        return [255.0; 3];
    }
    if lightness <= 0.0 {
        return [0.0; 3];
    }
    let target = [lightness, chroma.max(0.0), hue];
    let origin = oklch_to_linear(target);
    let mut clipped = clip_linear(origin);
    if in_srgb(origin) || clip_error(clipped, target) < 0.02 {
        return encode(clipped);
    }
    let (mut low, mut high, mut low_in_gamut) = (0.0, target[1], true);
    while high - low > 1e-4 {
        let mid = (low + high) / 2.0;
        let current = [lightness, mid, hue];
        let linear = oklch_to_linear(current);
        if low_in_gamut && in_srgb(linear) {
            low = mid;
            continue;
        }
        clipped = clip_linear(linear);
        let error = clip_error(clipped, current);
        if error < 0.02 {
            if 0.02 - error < 1e-4 {
                break;
            }
            low_in_gamut = false;
            low = mid;
        } else {
            high = mid;
        }
    }
    encode(clipped)
}

fn to_rgb(color: &ColorPickerColor) -> Triple {
    match color.space {
        ColorPickerColorSpace::Rgb => color.channels,
        ColorPickerColorSpace::Hsv => hsv_to_rgb(color.channels),
        ColorPickerColorSpace::Hsl => hsv_to_rgb(hsl_to_hsv(color.channels)),
        ColorPickerColorSpace::Oklch => oklch_to_rgb(color.channels),
    }
}

/// Composantes d'une couleur dans un autre espace.
pub(super) fn to_space(color: &ColorPickerColor, space: ColorPickerColorSpace) -> Triple {
    use ColorPickerColorSpace::{Hsl, Hsv, Oklch, Rgb};
    let channels = color.channels;
    let hue = match color.space {
        Rgb => 0.0,
        Oklch => channels[2],
        Hsl | Hsv => channels[0],
    };
    match (color.space, space) {
        (from, to) if from == to => channels,
        (Hsv, Hsl) => hsv_to_hsl(channels),
        (Hsl, Hsv) => hsl_to_hsv(channels),
        (_, Rgb) => to_rgb(color),
        (_, Hsv) => rgb_to_hsv(to_rgb(color), hue),
        (_, Hsl) => hsv_to_hsl(rgb_to_hsv(to_rgb(color), hue)),
        (_, Oklch) => rgb_to_oklch(to_rgb(color), hue),
    }
}

/// Vrai si la couleur tient dans sRGB. Une couleur OKLCH peut en sortir ; le sélecteur l'y ramène alors comme CSS.
pub fn is_color_in_srgb(color: &ColorPickerColor) -> bool {
    color.space != ColorPickerColorSpace::Oklch || in_srgb(oklch_to_linear(color.channels))
}

// ------------------------------------------------------------------ lecture

/// Les 148 couleurs nommées de CSS, chacune suivie de son code hexadécimal.
const NAMED_COLORS: &str = "\
    alicebluef0f8ff antiquewhitefaebd7 aqua00ffff aquamarine7fffd4 azuref0ffff beigef5f5dc bisqueffe4c4 \
    black000000 blanchedalmondffebcd blue0000ff blueviolet8a2be2 browna52a2a burlywooddeb887 cadetblue5f9ea0 \
    chartreuse7fff00 chocolated2691e coralff7f50 cornflowerblue6495ed cornsilkfff8dc crimsondc143c cyan00ffff \
    darkblue00008b darkcyan008b8b darkgoldenrodb8860b darkgraya9a9a9 darkgreen006400 darkgreya9a9a9 \
    darkkhakibdb76b darkmagenta8b008b darkolivegreen556b2f darkorangeff8c00 darkorchid9932cc darkred8b0000 \
    darksalmone9967a darkseagreen8fbc8f darkslateblue483d8b darkslategray2f4f4f darkslategrey2f4f4f \
    darkturquoise00ced1 darkviolet9400d3 deeppinkff1493 deepskyblue00bfff dimgray696969 dimgrey696969 \
    dodgerblue1e90ff firebrickb22222 floralwhitefffaf0 forestgreen228b22 fuchsiaff00ff gainsborodcdcdc \
    ghostwhitef8f8ff goldffd700 goldenroddaa520 gray808080 green008000 greenyellowadff2f grey808080 \
    honeydewf0fff0 hotpinkff69b4 indianredcd5c5c indigo4b0082 ivoryfffff0 khakif0e68c lavendere6e6fa \
    lavenderblushfff0f5 lawngreen7cfc00 lemonchiffonfffacd lightblueadd8e6 lightcoralf08080 lightcyane0ffff \
    lightgoldenrodyellowfafad2 lightgrayd3d3d3 lightgreen90ee90 lightgreyd3d3d3 lightpinkffb6c1 \
    lightsalmonffa07a lightseagreen20b2aa lightskyblue87cefa lightslategray778899 lightslategrey778899 \
    lightsteelblueb0c4de lightyellowffffe0 lime00ff00 limegreen32cd32 linenfaf0e6 magentaff00ff maroon800000 \
    mediumaquamarine66cdaa mediumblue0000cd mediumorchidba55d3 mediumpurple9370db mediumseagreen3cb371 \
    mediumslateblue7b68ee mediumspringgreen00fa9a mediumturquoise48d1cc mediumvioletredc71585 midnightblue191970 \
    mintcreamf5fffa mistyroseffe4e1 moccasinffe4b5 navajowhiteffdead navy000080 oldlacefdf5e6 olive808000 \
    olivedrab6b8e23 orangeffa500 orangeredff4500 orchidda70d6 palegoldenrodeee8aa palegreen98fb98 \
    paleturquoiseafeeee palevioletreddb7093 papayawhipffefd5 peachpuffffdab9 perucd853f pinkffc0cb plumdda0dd \
    powderblueb0e0e6 purple800080 rebeccapurple663399 redff0000 rosybrownbc8f8f royalblue4169e1 \
    saddlebrown8b4513 salmonfa8072 sandybrownf4a460 seagreen2e8b57 seashellfff5ee siennaa0522d silverc0c0c0 \
    skyblue87ceeb slateblue6a5acd slategray708090 slategrey708090 snowfffafa springgreen00ff7f steelblue4682b4 \
    tand2b48c teal008080 thistled8bfd8 tomatoff6347 turquoise40e0d0 violetee82ee wheatf5deb3 whiteffffff \
    whitesmokef5f5f5 yellowffff00 yellowgreen9acd32";

fn named_color(name: &str) -> Option<&'static str> {
    NAMED_COLORS
        .split(' ')
        .map(|entry| entry.split_at(entry.len() - 6))
        .find_map(|(known, hex)| (known == name).then_some(hex))
}

fn parse_hex(text: &str) -> Option<ColorPickerColor> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    if !matches!(digits.len(), 3 | 4 | 6 | 8) || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let digits: String =
        if digits.len() <= 4 { digits.chars().flat_map(|digit| [digit, digit]).collect() } else { digits.into() };
    let byte = |index: usize| u8::from_str_radix(&digits[index..index + 2], 16).map_or(0.0, f64::from);
    let alpha = if digits.len() == 8 { byte(6) / 255.0 } else { 1.0 };
    Some(ColorPickerColor::new(ColorPickerColorSpace::Rgb, [byte(0), byte(2), byte(4)]).with_alpha(alpha))
}

/// Vrai pour un nombre de CSS : `12`, `1.`, `.5`, `-3e2`.
fn is_number(text: &str) -> bool {
    let text = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (mantissa, exponent) = text.split_once('e').map_or((text, None), |(m, e)| (m, Some(e)));
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let (whole, decimals) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let exponent_ok = exponent.is_none_or(|exponent| {
        let power = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        !power.is_empty() && digits(power)
    });
    digits(whole) && digits(decimals) && !(whole.is_empty() && decimals.is_empty()) && exponent_ok
}

/// Sépare un nombre de son unité.
pub(super) fn split_unit<'a>(token: &'a str, units: &[&'static str]) -> (&'a str, Option<&'static str>) {
    let found = units.iter().find_map(|unit| token.strip_suffix(unit).map(|value| (value, Some(*unit))));
    found.unwrap_or((token, None))
}

/// Un nombre de CSS : 100 % vaut `percent_of` ; les unités d'angle ne sont admises que pour un angle.
fn read_number(token: &str, percent_of: f64, angle: bool) -> Option<f64> {
    if token == "none" {
        return Some(0.0);
    }
    let (value, unit) = split_unit(token, &["%", "deg", "grad", "rad", "turn"]);
    if !is_number(value) {
        return None;
    }
    let value = value.parse::<f64>().ok().filter(|value| value.is_finite())?;
    match unit {
        None => Some(value),
        Some("%") => (!angle).then(|| (value * percent_of) / 100.0),
        Some(_) if !angle => None,
        Some("rad") => Some((value * 180.0) / PI),
        Some("grad") => Some(value * 0.9),
        Some("turn") => Some(value * 360.0),
        Some(_) => Some(value),
    }
}

fn multiply(matrix: &Matrix, [x, y, z]: Triple) -> Triple {
    matrix.map(|row| row[0] * x + row[1] * y + row[2] * z)
}

fn compose(outer: &Matrix, inner: &Matrix) -> Matrix {
    outer.map(|row| {
        [0, 1, 2].map(|column| row[0] * inner[0][column] + row[1] * inner[1][column] + row[2] * inner[2][column])
    })
}

// Matrices de CSS Color 4 : XYZ D65 vers sRGB linéaire, et Bradford depuis D50, le blanc de `lab()`, `lch()` et ProPhoto.
const XYZ_TO_SRGB: Matrix = [
    [12831.0 / 3959.0, -329.0 / 214.0, -1974.0 / 3959.0],
    [-851781.0 / 878810.0, 1648619.0 / 878810.0, 36519.0 / 878810.0],
    [705.0 / 12673.0, -2585.0 / 12673.0, 705.0 / 667.0],
];
const D50_TO_D65: Matrix = [
    [0.955473421488075, -0.02309845494876471, 0.06325924320057072],
    [-0.0283697093338637, 1.0099953980813041, 0.021041441191917323],
    [0.012314014864481998, -0.020507649298898964, 1.330365926242124],
];
static D50_TO_SRGB: LazyLock<Matrix> = LazyLock::new(|| compose(&XYZ_TO_SRGB, &D50_TO_D65));

const P3_TO_XYZ: Matrix = [
    [0.4865709486482162, 0.26566769316909306, 0.1982172852343625],
    [0.2289745640697488, 0.6917385218365064, 0.079286914093745],
    [0.0, 0.04511338185890264, 1.043944368900976],
];
const A98_TO_XYZ: Matrix = [
    [573536.0 / 994567.0, 263643.0 / 1420810.0, 187206.0 / 994567.0],
    [591459.0 / 1989134.0, 6239551.0 / 9945670.0, 374412.0 / 4972835.0],
    [53769.0 / 1989134.0, 351524.0 / 4972835.0, 4929758.0 / 4972835.0],
];
const PROPHOTO_TO_XYZ: Matrix = [
    [0.7977666449006423, 0.13518129740053308, 0.0313477341283922],
    [0.2880748288194013, 0.711835234241873, 0.00008993693872564],
    [0.0, 0.0, 0.8251046025104602],
];
const REC2020_TO_XYZ: Matrix = [
    [0.6369580483012914, 0.14461690358620832, 0.1688809751641721],
    [0.2627002120112671, 0.6779980715188708, 0.05930171646986196],
    [0.0, 0.028072693049087428, 1.060985057710791],
];

/// `Math.sign` : zéro pour zéro, quand `signum` rend un.
fn sign(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value.signum() }
}

/// Courbe de sRGB, prolongée par symétrie hors de 0 à 1, comme `color()` l'autorise.
fn decode_srgb(value: f64) -> f64 {
    let size = value.abs();
    sign(value) * if size <= 0.04045 { size / 12.92 } else { ((size + 0.055) / 1.055).powf(2.4) }
}

fn decode_prophoto(value: f64) -> f64 {
    let size = value.abs();
    if size <= 16.0 / 512.0 { value / 16.0 } else { sign(value) * size.powf(1.8) }
}

fn decode_rec2020(value: f64) -> f64 {
    let size = value.abs();
    if size < 0.018053968510807 * 4.5 {
        value / 4.5
    } else {
        sign(value) * ((size + 0.09929682680944) / 1.09929682680944).powf(1.0 / 0.45)
    }
}

/// Composantes de `color(espace …)` vers sRGB linéaire.
fn color_to_linear(space: &str, channels: Triple) -> Option<Triple> {
    Some(match space {
        "srgb" => channels.map(decode_srgb),
        "srgb-linear" => channels,
        "display-p3" => multiply(&compose(&XYZ_TO_SRGB, &P3_TO_XYZ), channels.map(decode_srgb)),
        "a98-rgb" => {
            let decoded = channels.map(|value| sign(value) * value.abs().powf(563.0 / 256.0));
            multiply(&compose(&XYZ_TO_SRGB, &A98_TO_XYZ), decoded)
        }
        "prophoto-rgb" => multiply(&compose(&D50_TO_SRGB, &PROPHOTO_TO_XYZ), channels.map(decode_prophoto)),
        "rec2020" => multiply(&compose(&XYZ_TO_SRGB, &REC2020_TO_XYZ), channels.map(decode_rec2020)),
        "xyz" | "xyz-d65" => multiply(&XYZ_TO_SRGB, channels),
        "xyz-d50" => multiply(&D50_TO_SRGB, channels),
        _ => return None,
    })
}

/// CIE Lab, blanc D50, vers XYZ D50, comme l'écrit CSS Color 4.
fn lab_to_xyz([lightness, a, b]: Triple) -> Triple {
    const KAPPA: f64 = 24389.0 / 27.0;
    const EPSILON: f64 = 216.0 / 24389.0;
    let fy = (lightness + 16.0) / 116.0;
    let (fx, fz) = (a / 500.0 + fy, fy - b / 200.0);
    let unpack = |f: f64| if f.powf(3.0) > EPSILON { f.powf(3.0) } else { (116.0 * f - 16.0) / KAPPA };
    let y = if lightness > KAPPA * EPSILON { fy.powf(3.0) } else { lightness / KAPPA };
    [unpack(fx) * (0.3457 / 0.3585), y, unpack(fz) * ((1.0 - 0.3457 - 0.3585) / 0.3585)]
}

/// Une couleur qui peut sortir de sRGB est gardée en OKLCH : rien n'est coupé avant qu'un format ou un écran l'exige.
fn from_linear_srgb(linear: Triple) -> Triple {
    oklab_to_oklch(linear_to_oklab(linear), 0.0)
}

/// Composantes d'une fonction CSS, dans l'un des espaces du sélecteur.
fn read_channels(name: &str, parts: &[&str]) -> Option<(ColorPickerColorSpace, Triple)> {
    use ColorPickerColorSpace::{Hsl, Hsv, Oklch, Rgb};
    let read = |index: usize, percent_of: f64| read_number(parts[index], percent_of, false);
    let angle = |index: usize| read_number(parts[index], 1.0, true);
    match name {
        "rgb" => Some((Rgb, [read(0, 255.0)?, read(1, 255.0)?, read(2, 255.0)?].map(|value| clamp(value, 0.0, 255.0)))),
        "hsl" | "hsv" | "hsb" | "hwb" => {
            let (hue, x, y) = (angle(0)?, clamp(read(1, 100.0)?, 0.0, 100.0), clamp(read(2, 100.0)?, 0.0, 100.0));
            match name {
                "hsl" => return Some((Hsl, [hue, x, y])),
                "hwb" => {}
                _ => return Some((Hsv, [hue, x, y])),
            }
            // Blanc et noir sont la saturation et la luminosité de HSB lues par l'autre bout ; au-delà de 100 %, un gris.
            let total = x + y;
            if total >= 100.0 {
                return Some((Hsv, [hue, 0.0, (x / total) * 100.0]));
            }
            let brightness = 100.0 - y;
            Some((Hsv, [hue, (1.0 - x / brightness) * 100.0, brightness]))
        }
        "oklch" => Some((Oklch, [clamp(read(0, 1.0)?, 0.0, 1.0) * 100.0, read(1, 0.4)?.max(0.0), angle(2)?])),
        "oklab" => Some((Oklch, oklab_to_oklch([clamp(read(0, 1.0)?, 0.0, 1.0), read(1, 0.4)?, read(2, 0.4)?], 0.0))),
        "lab" | "lch" => {
            let lightness = clamp(read(0, 100.0)?, 0.0, 100.0);
            let (a, b) = if name == "lab" {
                (read(1, 125.0)?, read(2, 125.0)?)
            } else {
                let (chroma, angle) = (read(1, 150.0)?.max(0.0), (angle(2)? * PI) / 180.0);
                (chroma * angle.cos(), chroma * angle.sin())
            };
            Some((Oklch, from_linear_srgb(multiply(&D50_TO_SRGB, lab_to_xyz([lightness, a, b])))))
        }
        "color" => {
            let channels = [read(1, 1.0)?, read(2, 1.0)?, read(3, 1.0)?];
            let linear = color_to_linear(parts[0], channels)?;
            if parts[0] == "srgb" && channels.iter().all(|channel| (-1e-6..=1.0 + 1e-6).contains(channel)) {
                return Some((Rgb, channels.map(|value| clamp(value, 0.0, 1.0) * 255.0)));
            }
            Some((Oklch, from_linear_srgb(linear)))
        }
        _ => None,
    }
}

/// Lit une couleur CSS.
///
/// Sont reconnus : le code hexadécimal à 3, 4, 6 ou 8 chiffres, avec ou sans `#` ; les 148 couleurs nommées et
/// `transparent` ; `rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()` et `color()` dans tous les espaces
/// de CSS Color 4, ainsi que `hsb()` et `hsv()`, en syntaxe moderne ou à virgules, avec ou sans opacité. Le reste, dont
/// `var()` et `currentColor`, donne `None`.
///
/// ```
/// use rustui::{ColorPickerFormat, format_color, parse_color};
/// let tomato = parse_color("tomato").unwrap();
/// assert_eq!(format_color(&tomato, ColorPickerFormat::Hex), "#ff6347");
/// ```
pub fn parse_color(input: &str) -> Option<ColorPickerColor> {
    let text = input.trim().to_lowercase();
    if text == "transparent" {
        return Some(ColorPickerColor::new(ColorPickerColorSpace::Rgb, [0.0; 3]).with_alpha(0.0));
    }
    if let Some(color) = parse_hex(named_color(&text).unwrap_or(&text)) {
        return Some(color);
    }
    let (name, inside) = text.strip_suffix(')')?.split_once('(')?;
    let starts_well = name.starts_with(|first: char| first.is_ascii_lowercase());
    if !starts_well || !name.bytes().all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-')) {
        return None;
    }
    let name = name.strip_suffix('a').unwrap_or(name);
    let mut halves = inside.split('/');
    let (main, slash) = (halves.next()?, halves.next());
    if halves.next().is_some() {
        return None;
    }
    let parts: Vec<&str> =
        main.split(|c: char| c.is_whitespace() || c == ',').filter(|part| !part.is_empty()).collect();
    // `color()` nomme d'abord son espace, et ne prend l'opacité qu'après une barre.
    let named_space = name == "color";
    let count = if named_space { 4 } else { 3 };
    let comma_alpha = !named_space && slash.is_none() && parts.len() == 4;
    if parts.len() != count && !comma_alpha {
        return None;
    }
    let alpha = match slash.map(str::trim).or(comma_alpha.then(|| parts[3])) {
        Some(token) => read_number(token, 1.0, false)?,
        None => 1.0,
    };
    let (space, mut channels) = read_channels(name, &parts[..count])?;
    if channels.iter().any(|channel| !channel.is_finite()) {
        return None;
    }
    if let Some(hue) = space.position(ColorPickerChannel::Hue) {
        channels[hue] = wrap_hue(channels[hue]);
    }
    Some(ColorPickerColor { space, channels, alpha: clamp(alpha, 0.0, 1.0) })
}

// ------------------------------------------------------------------ écriture

/// Écrit une couleur.
///
/// Le code hexadécimal gagne un quatrième octet, et les autres un `/ opacité`, seulement si la couleur est translucide.
/// `Oklch` garde les composantes hors de sRGB ; les autres formats ramènent la couleur dans sRGB comme CSS.
pub fn format_color(color: &ColorPickerColor, format: ColorPickerFormat) -> String {
    let alpha = clamp(color.alpha, 0.0, 1.0);
    // Décidé sur l'opacité arrondie : 0,996 n'écrit pas « / 1 ».
    let tail = match fixed(alpha, 2).as_str() {
        "1" => String::new(),
        rounded => format!(" / {rounded}"),
    };
    match format {
        ColorPickerFormat::Hex | ColorPickerFormat::Rgb => {
            let [r, g, b] = to_rgb(color).map(|channel| clamp(channel, 0.0, 255.0).round_ties_up() as u8);
            if format == ColorPickerFormat::Rgb {
                return format!("rgb({r} {g} {b}{tail})");
            }
            match (alpha * 255.0).round_ties_up() as u8 {
                255 => format!("#{r:02x}{g:02x}{b:02x}"),
                opacity => format!("#{r:02x}{g:02x}{b:02x}{opacity:02x}"),
            }
        }
        ColorPickerFormat::Oklch => {
            let [l, c, h] = to_space(color, ColorPickerColorSpace::Oklch);
            // Une teinte arrondie à 360 vaut 0.
            let hue = fixed(wrap_hue(to_fixed(h, 3).parse().unwrap_or(h)), 3);
            format!("oklch({}% {} {hue}{tail})", fixed(l, 2), fixed(c.max(0.0), 5))
        }
        ColorPickerFormat::Hsl | ColorPickerFormat::Hsb => {
            let hsl = format == ColorPickerFormat::Hsl;
            let space = if hsl { ColorPickerColorSpace::Hsl } else { ColorPickerColorSpace::Hsv };
            let [h, s, third] = to_space(color, space);
            format!("{}({} {}% {}%{tail})", format.as_str(), fixed(h, 1), fixed(s, 1), fixed(third, 1))
        }
    }
}

/// Ce que CSS peint : une couleur OKLCH telle quelle, pour qu'un écran à large gamut la montre.
pub(super) fn to_css(color: &ColorPickerColor) -> String {
    let wide = color.space == ColorPickerColorSpace::Oklch;
    format_color(color, if wide { ColorPickerFormat::Oklch } else { ColorPickerFormat::Rgb })
}

// ------------------------------------------------------------------ contraste

fn luminance(rgb: Triple) -> f64 {
    let [r, g, b] = rgb.map(to_linear);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Couleur translucide posée sur une couleur opaque.
fn over(top: &ColorPickerColor, bottom: Triple) -> Triple {
    let rgb = to_rgb(top);
    [0, 1, 2].map(|index| rgb[index] * top.alpha + bottom[index] * (1.0 - top.alpha))
}

const WHITE: Triple = [255.0; 3];

/// Contraste WCAG 2, de 1 à 21.
///
/// Un texte translucide est posé sur le fond, et un fond translucide sur du blanc.
pub fn get_contrast_ratio(foreground: &ColorPickerColor, background: &ColorPickerColor) -> f64 {
    let base = over(background, WHITE);
    let (a, b) = (luminance(over(foreground, base)), luminance(base));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Luminance où textes clair et sombre se lisent à peu près aussi bien : le même choix qu'APCA sur les teintes 300 à 700
/// de Tailwind.
const FOREGROUND_SWITCH: f64 = 0.36;

/// Couleur de texte la plus lisible sur un fond : `#ffffff`, ou `#0a0a0a`.
pub fn get_foreground_color(background: &ColorPickerColor) -> &'static str {
    pick_foreground_color(background, "#ffffff", "#0a0a0a")
}

/// Comme [`get_foreground_color`], avec ses propres textes clair et sombre.
///
/// Le texte clair doit aussi atteindre 3:1, le seuil AA des grands textes et des icônes.
pub fn pick_foreground_color<'a>(background: &ColorPickerColor, light: &'a str, dark: &'a str) -> &'a str {
    let enough = || parse_color(light).is_some_and(|light| get_contrast_ratio(&light, background) >= 3.0);
    if luminance(over(background, WHITE)) < FOREGROUND_SWITCH && enough() { light } else { dark }
}

// ------------------------------------------------------------------ nom

/// Teintes OKLCH, chacune jusqu'à sa borne haute.
const HUE_NAMES: [(f64, &str); 13] = [
    (15.0, "pink"),
    (45.0, "red"),
    (80.0, "orange"),
    (120.0, "yellow"),
    (135.0, "lime"),
    (165.0, "green"),
    (205.0, "cyan"),
    (250.0, "sky blue"),
    (280.0, "blue"),
    (300.0, "violet"),
    (320.0, "purple"),
    (345.0, "magenta"),
    (360.0, "pink"),
];

/// Nom anglais approché : « dark vibrant blue », « light gray ».
pub(super) fn name_color(color: &ColorPickerColor) -> String {
    let [lightness, chroma, hue] = to_space(color, ColorPickerColorSpace::Oklch);
    let l = lightness / 100.0;
    if chroma < 0.025 {
        let gray = match l {
            l if l < 0.2 => "black",
            l if l < 0.45 => "dark gray",
            l if l < 0.75 => "gray",
            l if l < 0.95 => "light gray",
            _ => "white",
        };
        return gray.to_string();
    }
    let name = if l < 0.6 && (40.0..100.0).contains(&hue) {
        "brown"
    } else if l < 0.6 && (100.0..135.0).contains(&hue) {
        "olive"
    } else {
        HUE_NAMES.iter().find(|(end, _)| hue < *end).map_or("pink", |(_, name)| name)
    };
    let tone = match chroma {
        c if c < 0.07 => "grayish ",
        c if c > 0.2 => "vibrant ",
        _ => "",
    };
    let shade = match l {
        l if l < 0.45 => "dark ",
        l if l > 0.82 => "light ",
        _ => "",
    };
    format!("{shade}{tone}{name}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Ce que lit et écrit l'original, relevé par `tools/codegen/colors.mjs`.
    #[test]
    fn identique_a_l_original() {
        let seen: Value = serde_json::from_str(include_str!("../../../tests/fixtures/colors.json")).unwrap();
        let mut wrong = Vec::new();
        for case in seen["read"].as_array().unwrap() {
            let text = case["text"].as_str().unwrap();
            let got = parse_color(text).map(|color| {
                let mut out: Vec<String> =
                    ColorPickerFormat::ALL.iter().map(|format| format_color(&color, *format)).collect();
                out.push(name_color(&color));
                out.push(get_foreground_color(&color).to_string());
                out.push(is_color_in_srgb(&color).to_string());
                out.push(fixed(get_contrast_ratio(&color, &parse_color("#336699").unwrap()), 6));
                out
            });
            let expected = case["out"]
                .as_array()
                .map(|out| out.iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>());
            if got != expected {
                wrong.push(format!("{text} : attendu {expected:?}, obtenu {got:?}"));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} écarts\n{}",
            wrong.len(),
            wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}
