use super::data::{EmojiPickerData, capitalized};

/// Textes du sélecteur, à traduire en partant de [`DEFAULT_EMOJI_PICKER_LABELS`].
///
/// ```
/// use rustui::{DEFAULT_EMOJI_PICKER_LABELS, EmojiPickerLabels};
/// const FRANCAIS: EmojiPickerLabels = EmojiPickerLabels {
///     search: "Rechercher un emoji",
///     format_selected: |name| format!("Sélection : {name}"),
///     ..DEFAULT_EMOJI_PICKER_LABELS
/// };
/// ```
#[derive(Clone, Copy)]
pub struct EmojiPickerLabels {
    /// Nom du bouton tant qu'il n'y a pas de valeur.
    pub trigger: &'static str,
    /// Nom du panneau.
    pub panel: &'static str,
    /// Nom et texte de remplacement de la recherche.
    pub search: &'static str,
    pub clear_search: &'static str,
    /// Nom de la grille.
    pub list: &'static str,
    /// Nom des onglets de catégories.
    pub categories: &'static str,
    /// Section des récents, classés par fréquence.
    pub frequent: &'static str,
    /// Section des récents, classés par date.
    pub recent: &'static str,
    pub search_results: &'static str,
    /// Emojis personnalisés sans catégorie à eux.
    pub custom: &'static str,
    /// Nom d'une catégorie Unicode. `None` prend celui des données, dans leur langue.
    pub smileys: Option<&'static str>,
    pub people: Option<&'static str>,
    pub nature: Option<&'static str>,
    pub food: Option<&'static str>,
    pub travel: Option<&'static str>,
    pub activities: Option<&'static str>,
    pub objects: Option<&'static str>,
    pub symbols: Option<&'static str>,
    pub flags: Option<&'static str>,
    pub skin_tone: &'static str,
    /// Sans teinte, puis de claire à foncée.
    pub skin_tones: [&'static str; 6],
    pub empty: &'static str,
    pub empty_hint: &'static str,
    pub loading: &'static str,
    pub error: &'static str,
    pub retry: &'static str,
    /// L'aperçu tant que rien n'est désigné.
    pub preview: &'static str,
    /// Annoncé après une recherche.
    pub format_result_count: fn(usize) -> String,
    /// Annoncé après un choix qui laisse le sélecteur ouvert.
    pub format_selected: fn(&str) -> String,
    /// Nom affiché, d'après le nom en minuscules des données.
    pub format_label: fn(&str) -> String,
}

pub const DEFAULT_EMOJI_PICKER_LABELS: EmojiPickerLabels = EmojiPickerLabels {
    trigger: "Add emoji",
    panel: "Emoji picker",
    search: "Search emoji",
    clear_search: "Clear search",
    list: "Emoji",
    categories: "Emoji categories",
    frequent: "Frequently used",
    recent: "Recently used",
    search_results: "Search results",
    custom: "Custom",
    smileys: None,
    people: None,
    nature: None,
    food: None,
    travel: None,
    activities: None,
    objects: None,
    symbols: None,
    flags: None,
    skin_tone: "Skin tone",
    skin_tones: ["Default", "Light", "Medium-light", "Medium", "Medium-dark", "Dark"],
    empty: "No emoji found",
    empty_hint: "Try another word or a shortcode",
    loading: "Loading emoji",
    error: "Couldn't load emoji",
    retry: "Try again",
    preview: "Pick an emoji",
    format_result_count: |count| if count == 1 { "1 emoji found".to_string() } else { format!("{count} emoji found") },
    format_selected: |label| format!("{label} selected"),
    format_label: capitalized,
};

impl EmojiPickerLabels {
    /// Nom d'une catégorie Unicode : le texte donné, sinon la langue des données, sinon l'anglais.
    pub(super) fn category(&self, key: &str, data: Option<&EmojiPickerData>) -> Option<String> {
        let (given, english) = match key {
            "smileys" => (self.smileys, "Smileys & emotion"),
            "people" => (self.people, "People & body"),
            "nature" => (self.nature, "Animals & nature"),
            "food" => (self.food, "Food & drink"),
            "travel" => (self.travel, "Travel & places"),
            "activities" => (self.activities, "Activities"),
            "objects" => (self.objects, "Objects"),
            "symbols" => (self.symbols, "Symbols"),
            "flags" => (self.flags, "Flags"),
            _ => return None,
        };
        let translated = || data.filter(|data| data.locale != "en")?.categories.get(key).cloned();
        Some(given.map(String::from).or_else(translated).unwrap_or_else(|| english.to_string()))
    }
}
