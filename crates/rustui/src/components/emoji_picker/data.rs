//! Données des emojis : lecture des fichiers `emojibase-data` (MIT), chargement partagé et valeurs.

use super::search::SearchIndex;
use crate::overlay::dom::cleanup;
use futures::FutureExt;
use futures::future::{LocalBoxFuture, Shared, join_all, join3};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Response;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, OnceLock};
use wasm_bindgen_futures::JsFuture;

/// Version d'emojibase-data chargée par défaut. Un numéro exact reste en cache pour de bon.
pub const EMOJI_PICKER_DATA_URL: &str = "https://cdn.jsdelivr.net/npm/emojibase-data@17.0.0";

/// Catégories Unicode, dans leur ordre habituel.
pub const EMOJI_PICKER_CATEGORIES: [&str; 9] =
    ["smileys", "people", "nature", "food", "travel", "activities", "objects", "symbols", "flags"];

/// Numéros de groupe d'emojibase. Le groupe 2 contient les teintes et coiffures seules.
const GROUPS: [Option<&str>; 10] = [
    Some("smileys"),
    Some("people"),
    None,
    Some("nature"),
    Some("food"),
    Some("travel"),
    Some("activities"),
    Some("objects"),
    Some("symbols"),
    Some("flags"),
];

fn group_of_message(key: &str) -> Option<&'static str> {
    Some(match key {
        "smileys-emotion" => "smileys",
        "people-body" => "people",
        "animals-nature" => "nature",
        "food-drink" => "food",
        "travel-places" => "travel",
        _ => return ["activities", "objects", "symbols", "flags"].into_iter().find(|name| *name == key),
    })
}

/// Un emoji, Unicode ou personnalisé.
#[derive(Clone, Debug, Default)]
pub struct EmojiPickerEmoji {
    /// Code hexadécimal d'un emoji Unicode, comme `1F44D` ; identifiant donné d'un emoji personnalisé.
    pub id: String,
    /// L'emoji lui-même, dans sa teinte par défaut. Vide pour un emoji personnalisé.
    pub emoji: String,
    /// Nom en minuscules dans la langue des données, comme `thumbs up`.
    pub label: String,
    /// Mots de recherche dans la langue des données.
    pub tags: Vec<String>,
    /// Codes sans leurs deux-points, comme `+1` et `thumbsup`.
    pub shortcodes: Vec<String>,
    /// Clé d'une catégorie, ou identifiant d'une catégorie personnalisée.
    pub category: String,
    /// Version d'Emoji qui l'a ajouté. 0 pour un emoji personnalisé.
    pub version: f64,
    /// Les cinq teintes, de claire à foncée, quand l'emoji en a.
    pub skins: Option<[String; 5]>,
    /// Version d'Emoji qui a ajouté les teintes, si elles sont venues après l'emoji.
    pub skin_version: Option<f64>,
    /// Adresse de l'image d'un emoji personnalisé.
    pub src: Option<String>,
    pub(super) index: OnceLock<SearchIndex>,
}

impl PartialEq for EmojiPickerEmoji {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.emoji == other.emoji
            && self.category == other.category
            && self.version == other.version
            && self.skins == other.skins
            && self.skin_version == other.skin_version
            && self.src == other.src
            && self.label == other.label
            && self.tags == other.tags
            && self.shortcodes == other.shortcodes
    }
}

/// Emoji propre à l'application, dessiné par une image.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmojiPickerCustomEmoji {
    pub id: String,
    pub label: String,
    /// Adresse de l'image. Carrée et d'au moins 64 px, elle reste nette à toutes les tailles.
    pub src: String,
    pub tags: Vec<String>,
    /// L'identifiant par défaut. Le premier code donne la valeur : `:partyparrot:`.
    pub shortcodes: Vec<String>,
    /// Identifiant d'une [`EmojiPickerCustomCategory`](super::EmojiPickerCustomCategory). `custom` par défaut.
    pub category: Option<String>,
}

impl From<EmojiPickerCustomEmoji> for EmojiPickerEmoji {
    fn from(custom: EmojiPickerCustomEmoji) -> Self {
        let EmojiPickerCustomEmoji { id, label, src, tags, shortcodes, category } = custom;
        Self {
            shortcodes: if shortcodes.is_empty() { vec![id.clone()] } else { shortcodes },
            category: category.unwrap_or_else(|| "custom".to_string()),
            src: Some(src),
            id,
            label,
            tags,
            ..Self::default()
        }
    }
}

/// Emojis d'une langue, prêts à être cherchés et affichés.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmojiPickerData {
    pub locale: String,
    pub emojis: Vec<Arc<EmojiPickerEmoji>>,
    /// Noms des catégories dans la langue des données.
    pub categories: HashMap<String, String>,
}

/// Jeux de codes courts d'emojibase. Ceux de GitHub et de Slack n'existent qu'en anglais.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmojiPickerShortcodePreset {
    Github,
    /// Codes de Slack.
    Iamcal,
    Emojibase,
    Cldr,
}

impl EmojiPickerShortcodePreset {
    fn name(self) -> &'static str {
        match self {
            Self::Github => "github",
            Self::Iamcal => "iamcal",
            Self::Emojibase => "emojibase",
            Self::Cldr => "cldr",
        }
    }

    fn file(self, locale: &str) -> String {
        let folder = if matches!(self, Self::Github | Self::Iamcal) { "en" } else { locale };
        format!("{folder}/shortcodes/{}.json", self.name())
    }
}

/// Pourquoi les emojis n'ont pas pu être chargés.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmojiPickerDataError(String);

impl fmt::Display for EmojiPickerDataError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EmojiPickerDataError {}

fn strings(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => items.iter().filter_map(Value::as_str).map(String::from).collect(),
        Value::String(text) => vec![text.clone()],
        _ => Vec::new(),
    }
}

pub(super) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |first| first.to_uppercase().chain(chars).collect())
}

impl EmojiPickerData {
    /// Lit les fichiers `data.json`, `messages.json` et `shortcodes/*.json` d'emojibase-data.
    ///
    /// Seul le premier est indispensable : sans les autres, les catégories gardent leur nom anglais et les codes
    /// manquent. Ce qui ne peut pas être lu est laissé de côté.
    pub fn from_emojibase(
        locale: &str,
        data: &str,
        messages: Option<&str>,
        shortcodes: &[&str],
    ) -> Result<Self, EmojiPickerDataError> {
        let unexpected = || EmojiPickerDataError("Unexpected emoji data".to_string());
        let Value::Array(raw) = serde_json::from_str(data).map_err(|_| unexpected())? else {
            return Err(unexpected());
        };
        let mut codes: HashMap<String, Vec<String>> = HashMap::new();
        for file in shortcodes {
            let Ok(Value::Object(file)) = serde_json::from_str(file) else { continue };
            for (hexcode, value) in file {
                let known = codes.entry(hexcode).or_default();
                let added: Vec<_> = strings(&value).into_iter().filter(|code| !known.contains(code)).collect();
                known.extend(added);
            }
        }
        let mut sorted: Vec<(f64, EmojiPickerEmoji)> = raw
            .iter()
            .filter_map(|item| Some((item["order"].as_f64().unwrap_or(0.0), read_emoji(item, &codes)?)))
            .collect();
        sorted.sort_by(|(a, _), (b, _)| a.total_cmp(b));

        let mut categories = HashMap::new();
        let messages = messages.and_then(|text| serde_json::from_str::<Value>(text).ok()).unwrap_or_default();
        for group in messages["groups"].as_array().into_iter().flatten() {
            let name = group["message"].as_str().filter(|name| !name.is_empty());
            if let (Some(key), Some(name)) = (group["key"].as_str().and_then(group_of_message), name) {
                categories.insert(key.to_string(), capitalized(name));
            }
        }
        let emojis = sorted.into_iter().map(|(_, emoji)| Arc::new(emoji)).collect();
        Ok(Self { locale: locale.to_string(), emojis, categories })
    }
}

fn read_emoji(item: &Value, codes: &HashMap<String, Vec<String>>) -> Option<EmojiPickerEmoji> {
    let group = usize::try_from(item["group"].as_u64()?).ok()?;
    let category = (*GROUPS.get(group)?)?;
    let (emoji, id) = (item["emoji"].as_str()?, item["hexcode"].as_str()?);
    let mut skins: [Option<String>; 5] = Default::default();
    let mut skin_version = 0.0_f64;
    for skin in item["skins"].as_array().into_iter().flatten() {
        // Deux personnes de teintes différentes : un seul choix de teinte ne peut pas les désigner.
        let Some(tone) = skin["tone"].as_u64().and_then(|tone| usize::try_from(tone).ok()) else { continue };
        let (Some(slot), Some(emoji)) = (tone.checked_sub(1).and_then(|at| skins.get_mut(at)), skin["emoji"].as_str())
        else {
            continue;
        };
        *slot = Some(emoji.to_string());
        skin_version = skin_version.max(skin["version"].as_f64().unwrap_or(0.0));
    }
    let version = item["version"].as_f64().unwrap_or(0.0);
    let skins: Option<Vec<String>> = skins.into_iter().collect();
    let skins: Option<[String; 5]> = skins.and_then(|skins| skins.try_into().ok());
    Some(EmojiPickerEmoji {
        id: id.to_string(),
        emoji: emoji.to_string(),
        label: item["label"].as_str().unwrap_or_default().to_string(),
        tags: strings(&item["tags"]),
        shortcodes: codes.get(id).cloned().unwrap_or_default(),
        category: category.to_string(),
        version,
        skin_version: skins.as_ref().map(|_| skin_version).filter(|skin_version| *skin_version > version),
        skins,
        ..EmojiPickerEmoji::default()
    })
}

// ------------------------------------------------------------------ valeurs

/// Texte sans le sélecteur de variante : emojibase l'écrit toujours, les textes enregistrés pas forcément.
pub(super) fn bare(text: &str) -> String {
    text.replace('\u{fe0f}', "")
}

impl EmojiPickerEmoji {
    /// Ce qu'enregistre un choix : l'emoji dans sa teinte, ou `:code:` pour un emoji personnalisé.
    ///
    /// `skin_tone` va de 0, sans teinte, à 5, la plus foncée.
    pub fn value(&self, skin_tone: u8) -> String {
        if self.src.is_some() {
            return format!(":{}:", self.shortcodes.first().unwrap_or(&self.id));
        }
        let toned = usize::from(skin_tone).checked_sub(1).and_then(|at| self.skins.as_ref()?.get(at));
        toned.unwrap_or(&self.emoji).clone()
    }

    /// Vrai si `value` désigne cet emoji, quelle que soit sa teinte.
    pub fn matches(&self, value: &str) -> bool {
        let value = bare(value);
        bare(&self.value(0)) == value || self.skins.iter().flatten().any(|skin| bare(skin) == value)
    }
}

/// Emoji d'où vient une valeur, quelle que soit sa teinte.
pub fn find_emoji(emojis: &[Arc<EmojiPickerEmoji>], value: &str) -> Option<Arc<EmojiPickerEmoji>> {
    if value.is_empty() {
        return None;
    }
    emojis.iter().find(|emoji| emoji.matches(value)).cloned()
}

// ------------------------------------------------------------------ chargement

/// Où trouver les données, et lesquelles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmojiPickerDataOptions {
    /// Langue d'emojibase : `en`, `fr`, `de`, `ja`, `pt`, `zh-hant` et d'autres.
    pub locale: String,
    /// Adresse d'une copie d'emojibase-data, pour l'héberger soi-même.
    pub url: String,
    /// Jeux de codes courts à charger. Aucun : la demande n'est pas faite.
    pub shortcodes: Vec<EmojiPickerShortcodePreset>,
}

impl Default for EmojiPickerDataOptions {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            url: EMOJI_PICKER_DATA_URL.to_string(),
            shortcodes: vec![EmojiPickerShortcodePreset::Github],
        }
    }
}

impl EmojiPickerDataOptions {
    fn key(&self) -> String {
        let presets: Vec<_> = self.shortcodes.iter().map(|preset| preset.name()).collect();
        [self.url.as_str(), self.locale.as_str(), &presets.join("+")].join("|")
    }

    /// La langue entre dans une adresse : seule une forme de code de langue est acceptée.
    fn has_valid_locale(&self) -> bool {
        let mut parts = self.locale.split('-');
        let alphabetic = |part: &str| part.chars().all(|c| c.is_ascii_alphabetic());
        parts.next().is_some_and(|part| (2..=3).contains(&part.len()) && alphabetic(part))
            && parts.all(|part| (2..=8).contains(&part.len()) && part.chars().all(|c| c.is_ascii_alphanumeric()))
    }
}

type Loaded = Result<Arc<EmojiPickerData>, EmojiPickerDataError>;
type Loading = Shared<LocalBoxFuture<'static, Loaded>>;

thread_local! {
    static LOADING: RefCell<HashMap<String, Loading>> = RefCell::default();
    /// Chargements finis, lus pendant le rendu : un second sélecteur ne montre pas d'attente pour rien.
    static READY: RefCell<HashMap<String, Arc<EmojiPickerData>>> = RefCell::default();
}

async fn text(url: String) -> Result<String, EmojiPickerDataError> {
    let failed = |error: JsValue| EmojiPickerDataError(js_sys::Object::from(error).to_string().into());
    let response = JsFuture::from(window().fetch_with_str(&url)).await.map_err(failed)?;
    let response: Response = response.unchecked_into();
    if !response.ok() {
        return Err(EmojiPickerDataError(format!("{} for {url}", response.status())));
    }
    let text = JsFuture::from(response.text().map_err(failed)?).await.map_err(failed)?;
    Ok(text.as_string().unwrap_or_default())
}

async fn fetch(options: EmojiPickerDataOptions) -> Loaded {
    if !options.has_valid_locale() {
        return Err(EmojiPickerDataError(format!("Invalid emoji locale: {}", options.locale)));
    }
    let base = options.url.trim_end_matches('/');
    let file = |path: String| text(format!("{base}/{path}"));
    let codes = join_all(options.shortcodes.iter().map(|preset| file(preset.file(&options.locale))));
    let (data, messages, codes) =
        join3(file(format!("{}/data.json", options.locale)), file(format!("{}/messages.json", options.locale)), codes)
            .await;
    let codes: Vec<_> = codes.iter().flatten().map(String::as_str).collect();
    EmojiPickerData::from_emojibase(&options.locale, &data?, messages.ok().as_deref(), &codes).map(Arc::new)
}

/// Charge des emojis, une seule fois par adresse, langue et jeux de codes : toute la page partage la demande.
/// Un échec est oublié, pour que l'appel suivant réessaie.
pub async fn load_emoji_picker_data(options: EmojiPickerDataOptions) -> Loaded {
    let key = options.key();
    let started = LOADING.with_borrow(|loading| loading.get(&key).cloned());
    let loading = started.unwrap_or_else(|| {
        let loading = fetch(options).boxed_local().shared();
        LOADING.with_borrow_mut(|all| all.insert(key.clone(), loading.clone()));
        loading
    });
    let loaded = loading.await;
    match &loaded {
        Ok(data) => drop(READY.with_borrow_mut(|ready| ready.insert(key, Arc::clone(data)))),
        Err(_) => drop(LOADING.with_borrow_mut(|loading| loading.remove(&key))),
    }
    loaded
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmojiPickerDataStatus {
    /// Rien n'a encore été demandé.
    #[default]
    Idle,
    Loading,
    Ready,
    Error,
}

/// Avancement d'un chargement suivi par [`use_emoji_picker_data`].
#[derive(Clone, Copy)]
pub struct EmojiPickerDataState {
    pub data: Signal<Option<Arc<EmojiPickerData>>>,
    pub status: Signal<EmojiPickerDataStatus>,
    pub error: Signal<Option<EmojiPickerDataError>>,
    attempt: RwSignal<usize>,
}

impl EmojiPickerDataState {
    /// Redemande les données après un échec.
    pub fn retry(self) {
        self.attempt.update(|count| *count += 1);
    }
}

/// Charge les emojis pour une autre surface que le sélecteur : des suggestions pendant la frappe, par exemple.
pub fn use_emoji_picker_data(options: EmojiPickerDataOptions) -> EmojiPickerDataState {
    follow_data(Signal::stored(options), Signal::stored(true), None)
}

/// `provided` remplace le chargement, qui attend sinon que `enabled` soit vrai.
pub(super) fn follow_data(
    options: Signal<EmojiPickerDataOptions>,
    enabled: Signal<bool>,
    provided: Option<Arc<EmojiPickerData>>,
) -> EmojiPickerDataState {
    let result: RwSignal<Option<(String, Loaded)>> = RwSignal::new(None);
    let attempt = RwSignal::new(0_usize);
    let has_data = provided.is_some();
    Effect::new(move |_| {
        let (options, _) = (options.get(), attempt.get());
        let key = options.key();
        if has_data || !enabled.get() || READY.with_borrow(|ready| ready.contains_key(&key)) {
            return;
        }
        result.set(None);
        let alive = Arc::new(());
        let here = Arc::downgrade(&alive);
        cleanup(move || drop(alive));
        leptos::task::spawn_local(async move {
            let loaded = load_emoji_picker_data(options).await;
            if here.strong_count() > 0 {
                result.try_set(Some((key, loaded)));
            }
        });
    });
    let outcome = Memo::new(move |_| {
        let key = options.read().key();
        let loaded =
            result.with(|result| result.as_ref().filter(|(own, _)| *own == key).map(|(_, loaded)| loaded.clone()));
        let ready = || READY.with_borrow(|ready| ready.get(&key).cloned()).map(Ok);
        provided.clone().map(Ok).or(loaded).or_else(ready)
    });
    let status = move || match outcome.read().as_ref() {
        Some(Ok(_)) => EmojiPickerDataStatus::Ready,
        Some(Err(_)) => EmojiPickerDataStatus::Error,
        None if enabled.get() => EmojiPickerDataStatus::Loading,
        None => EmojiPickerDataStatus::Idle,
    };
    EmojiPickerDataState {
        data: Signal::derive(move || outcome.read().as_ref().and_then(|loaded| loaded.as_ref().ok().cloned())),
        status: Memo::new(move |_| status()).into(),
        error: Signal::derive(move || outcome.read().as_ref().and_then(|loaded| loaded.as_ref().err().cloned())),
        attempt,
    }
}
