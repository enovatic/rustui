use super::color::{ColorPickerChannel, ColorPickerColor, name_color};

/// Textes du sélecteur, à traduire en partant de [`DEFAULT_COLOR_PICKER_LABELS`].
///
/// ```
/// use rustui::{ColorPickerLabels, DEFAULT_COLOR_PICKER_LABELS};
/// const FRANCAIS: ColorPickerLabels =
///     ColorPickerLabels { placeholder: "Choisir une couleur", clear: "Effacer", ..DEFAULT_COLOR_PICKER_LABELS };
/// ```
#[derive(Clone, Copy)]
pub struct ColorPickerLabels {
    /// Texte du bouton tant que la valeur est vide.
    pub placeholder: &'static str,
    /// Nom du panneau.
    pub panel: &'static str,
    /// Nom de la pastille de [`ColorPickerInput`](super::ColorPickerInput).
    pub open_picker: &'static str,
    /// Nom du carré de saturation et de luminosité.
    pub area: &'static str,
    pub hue: &'static str,
    pub saturation: &'static str,
    pub brightness: &'static str,
    pub lightness: &'static str,
    pub chroma: &'static str,
    pub red: &'static str,
    pub green: &'static str,
    pub blue: &'static str,
    pub alpha: &'static str,
    pub hex: &'static str,
    pub format: &'static str,
    pub eye_dropper: &'static str,
    pub copy: &'static str,
    pub copied: &'static str,
    pub clear: &'static str,
    pub swatches: &'static str,
    /// Nomme une couleur pour les lecteurs d'écran, dans le carré, les curseurs et les pastilles sans nom.
    pub color_name: fn(&ColorPickerColor) -> String,
}

pub const DEFAULT_COLOR_PICKER_LABELS: ColorPickerLabels = ColorPickerLabels {
    placeholder: "Select color",
    panel: "Choose color",
    open_picker: "Open color picker",
    area: "Color",
    hue: "Hue",
    saturation: "Saturation",
    brightness: "Brightness",
    lightness: "Lightness",
    chroma: "Chroma",
    red: "Red",
    green: "Green",
    blue: "Blue",
    alpha: "Opacity",
    hex: "Hex",
    format: "Color format",
    eye_dropper: "Pick a color from the screen",
    copy: "Copy color",
    copied: "Copied",
    clear: "Clear",
    swatches: "Swatches",
    color_name: name_color,
};

impl ColorPickerLabels {
    pub(super) const fn channel(&self, channel: ColorPickerChannel) -> &'static str {
        match channel {
            ColorPickerChannel::Hue => self.hue,
            ColorPickerChannel::Saturation => self.saturation,
            ColorPickerChannel::Brightness => self.brightness,
            ColorPickerChannel::Lightness => self.lightness,
            ColorPickerChannel::Chroma => self.chroma,
            ColorPickerChannel::Red => self.red,
            ColorPickerChannel::Green => self.green,
            ColorPickerChannel::Blue => self.blue,
            ColorPickerChannel::Alpha => self.alpha,
        }
    }
}
