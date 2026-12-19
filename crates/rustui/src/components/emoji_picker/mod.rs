//! Sélecteur d'emojis : d'après `emoji-picker.tsx` (MIT, Keenthemes Inc).

mod data;
mod labels;
mod layout;
mod list;
mod parts;
mod search;
mod store;
mod support;

pub use data::*;
pub use labels::*;
pub use layout::EmojiPickerSize;
pub use list::*;
pub use parts::*;
pub use search::search_emojis;
pub use store::EmojiPickerRecentEntry;

use super::picker::{FormField, form_field, on_form_reset};
use super::popover::Popover;
use crate::behavior::{Controlled, Values, auto_id};
use crate::icons::{IconData, lucide};
use crate::overlay::dom::{Slot, current_of};
use crate::overlay::parts::live;
use data::{bare, follow_data};
use layout::{At, Layout, Section, TabIcon, Tokens, VISIBLE_ROWS};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::KeyboardEvent;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use std::sync::Arc;
use store::{parse_recent, parse_tone, stored, write, write_recent};
use support::{FULL_SUPPORT, Support, detect_support, is_regional_flag};

/// Nombre d'emojis gardés dans la liste des récents.
const RECENT_CAP: usize = 48;
const DEFAULT_COLUMNS: usize = 8;

type Text = Signal<Option<String>>;
type Emoji = Arc<EmojiPickerEmoji>;

/// Résultat d'un calcul, comparé par adresse : recalculé, il compte comme nouveau sans être parcouru.
struct Computed<T>(Arc<T>);

impl<T> Computed<T> {
    fn new(value: T) -> Self {
        Self(Arc::new(value))
    }
}

impl<T> Clone for Computed<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T> PartialEq for Computed<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> Deref for Computed<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// Ce que rend un choix.
#[derive(Clone, Debug, PartialEq)]
pub struct EmojiPickerSelection {
    /// L'emoji dans sa teinte, ou `:code:` pour un emoji personnalisé.
    pub value: String,
    pub emoji: Arc<EmojiPickerEmoji>,
    /// De 0, sans teinte, à 5, la plus foncée. Toujours 0 pour un emoji qui n'en a pas.
    pub skin_tone: u8,
}

/// Catégorie propre à l'application, avec son onglet.
#[derive(Clone)]
pub struct EmojiPickerCustomCategory {
    pub id: String,
    pub label: String,
    /// Icône de l'onglet. Une étincelle par défaut.
    pub icon: Option<ViewFn>,
}

/// Classement des emojis récents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmojiPickerRecentMode {
    /// Les plus utilisés d'abord.
    #[default]
    Frequent,
    /// Les derniers utilisés d'abord.
    Recent,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    /// Les flèches amènent la case à l'écran et gardent gauche et droite dans la grille.
    Keyboard,
    Pointer,
}

#[derive(Clone, PartialEq)]
struct ActiveCell {
    section: String,
    id: String,
    source: Source,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Move {
    Next,
    Prev,
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
    Visible,
}

fn icon_of(category: &str) -> IconData {
    match category {
        "recent" => lucide::CLOCK_ICON,
        "smileys" => lucide::SMILE_ICON,
        "people" => lucide::USER_ROUND_ICON,
        "nature" => lucide::LEAF_ICON,
        "food" => lucide::COFFEE_ICON,
        "travel" => lucide::CAR_ICON,
        "activities" => lucide::VOLLEYBALL_ICON,
        "objects" => lucide::LIGHTBULB_ICON,
        "symbols" => lucide::HEART_ICON,
        "flags" => lucide::FLAG_ICON,
        _ => lucide::SPARKLES_ICON,
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    id: Text,
    list_id: Text,
    loading: EmojiPickerDataState,
    /// Une partie affichée a besoin des données.
    wanted: RwSignal<bool>,
    labels: Signal<EmojiPickerLabels>,
    size: Memo<Tokens>,
    auto_columns: Signal<bool>,
    columns: Memo<usize>,
    measured: RwSignal<Option<usize>>,
    query: Signal<String>,
    own_query: RwSignal<String>,
    controls_query: Signal<bool>,
    on_query_change: Option<Callback<String>>,
    skin_tone: Signal<u8>,
    set_skin_tone: Callback<u8>,
    emojis: Memo<Computed<Vec<Emoji>>>,
    by_value: Memo<Computed<HashMap<String, Emoji>>>,
    /// Les onglets : toute catégorie qui a des emojis, quelle que soit la recherche.
    tabs: Memo<Computed<Vec<Section>>>,
    /// Remplaçants désactivés tant que les données manquent, pour que la ligne ne saute pas.
    placeholder_tabs: Memo<Computed<Vec<Section>>>,
    searching: Memo<bool>,
    layout: Memo<Computed<Layout>>,
    active: RwSignal<Option<ActiveCell>>,
    position: Memo<Option<At>>,
    active_section: RwSignal<Option<String>>,
    /// Section à amener en haut de la grille.
    jump: RwSignal<Option<String>>,
    page_rows: StoredValue<usize>,
    /// Colonne que visent haut et bas, gardée en passant par une ligne plus courte.
    goal_column: StoredValue<Option<usize>>,
    /// La recherche ou la grille a le focus : le repère du clavier se voit.
    focused: RwSignal<bool>,
    values: Signal<Vec<String>>,
    set_values: Callback<Vec<String>>,
    selected: Memo<HashSet<String>>,
    multiple: bool,
    value_mode: Signal<bool>,
    /// `max` est atteint : les autres cases refusent un choix.
    full: Signal<bool>,
    recent: Signal<Vec<EmojiPickerRecentEntry>>,
    set_recent: Callback<Vec<EmojiPickerRecentEntry>>,
    /// Les récents d'avant le premier choix. La section les garde jusqu'à la prochaine ouverture : un choix ne décale pas
    /// la grille sous le pointeur.
    pinned: RwSignal<Option<Vec<EmojiPickerRecentEntry>>>,
    close_on_select: bool,
    on_select: Option<Callback<EmojiPickerSelection>>,
    render_emoji: Option<Callback<(Arc<EmojiPickerEmoji>, String), AnyView>>,
    announcement: RwSignal<String>,
    disabled: Signal<bool>,
    invalid: Signal<bool>,
    label: MaybeProp<String>,
    labelled_by: MaybeProp<String>,
    described_by: MaybeProp<String>,
    open: Controlled<bool>,
    search: Slot,
    list: Slot,
    /// Bouton qui reçoit le focus quand le formulaire refuse une valeur vide.
    trigger: Slot,
}

fn ctx() -> Ctx {
    expect_context::<Ctx>()
}

impl Ctx {
    fn labels(self) -> EmojiPickerLabels {
        self.labels.get()
    }

    fn set_open(self, open: bool) {
        if !(open && self.disabled.get_untracked()) {
            self.open.set(open);
        }
    }

    fn set_query(self, query: String) {
        if !self.controls_query.get_untracked() {
            self.own_query.set(query.clone());
        }
        if let Some(changed) = self.on_query_change {
            changed.run(query);
        }
        self.active.set(None);
        self.announcement.set(String::new());
    }

    /// Valeur d'un choix : dans la teinte courante si l'emoji en a.
    fn toned(self, emoji: &EmojiPickerEmoji) -> String {
        emoji.value(if emoji.skins.is_some() { self.skin_tone.get() } else { 0 })
    }

    fn find(self, value: &str) -> Option<Emoji> {
        self.by_value.with(|all| all.get(&bare(value)).cloned())
    }

    fn active_emoji(self) -> Option<Emoji> {
        self.position.get().and_then(|at| self.layout.with(|layout| layout.emoji(at)))
    }

    fn is_selected(self, emoji: &EmojiPickerEmoji) -> bool {
        self.selected.with(|selected| {
            selected.contains(&bare(&emoji.value(0)))
                || emoji.skins.iter().flatten().any(|skin| selected.contains(&bare(skin)))
        })
    }

    /// Identifiant d'une case, que la recherche et la grille désignent comme active.
    fn option_id(self, (row, col): At) -> Option<String> {
        self.list_id.get().map(|list| format!("{list}-{row}-{col}"))
    }

    fn commit(self, next: Vec<String>) {
        if self.values.with_untracked(|values| *values != next) {
            self.set_values.run(next);
        }
    }

    fn record_recent(self, id: &str) {
        let entries = self.recent.get_untracked();
        if self.pinned.with_untracked(Option::is_none) {
            self.pinned.set(Some(entries.clone()));
        }
        let count = entries.iter().find(|entry| entry.id == id).map_or(0, |entry| entry.count);
        let first = EmojiPickerRecentEntry { id: id.to_string(), count: count.saturating_add(1) };
        let others = entries.into_iter().filter(|entry| entry.id != id);
        self.set_recent.run(std::iter::once(first).chain(others).take(RECENT_CAP).collect());
    }

    /// Choisit un emoji. `keep_open` laisse le sélecteur ouvert malgré `close_on_select`.
    fn pick(self, emoji: &Emoji, keep_open: bool) {
        if self.disabled.get_untracked() {
            return;
        }
        let mut values = self.values.get_untracked();
        if self.multiple && untrack(|| self.is_selected(emoji)) {
            values.retain(|value| !emoji.matches(value));
            self.commit(values);
            return;
        }
        if self.full.get_untracked() {
            return;
        }
        let value = untrack(|| self.toned(emoji));
        if !self.multiple {
            values.clear();
        }
        values.push(value.clone());
        self.commit(values);
        if let Some(on_select) = self.on_select {
            let skin_tone = if emoji.skins.is_some() { self.skin_tone.get_untracked() } else { 0 };
            on_select.run(EmojiPickerSelection { value, emoji: Arc::clone(emoji), skin_tone });
        }
        self.record_recent(&emoji.id);
        if self.close_on_select && !keep_open && self.open.get_untracked() {
            self.set_open(false);
        } else {
            let labels = self.labels.get_untracked();
            self.announcement.set((labels.format_selected)(&(labels.format_label)(&emoji.label)));
        }
    }

    fn set_active(self, cell: Option<ActiveCell>) {
        self.goal_column.set_value(None);
        self.active.set(cell);
    }

    fn jump_to(self, section: String) {
        if self.searching.get_untracked() {
            self.set_query(String::new());
        }
        self.set_active(None);
        self.jump.set(Some(section));
    }

    /// Un défilement que le clavier n'a pas fait rend le repère au pointeur.
    fn release_keyboard(self) {
        let held =
            self.active.with_untracked(|active| active.as_ref().is_some_and(|cell| cell.source == Source::Keyboard));
        if held {
            self.active.update(|active| {
                if let Some(cell) = active {
                    cell.source = Source::Pointer;
                }
            });
        }
    }

    fn moved(self, to: Move) {
        let layout = self.layout.get_untracked();
        let Some(last) = layout.rows.len().checked_sub(1) else { return };
        let at = self.position.get_untracked();
        // Sans repère, le clavier part de la première ligne visible sous le titre : il reprend là où un onglet a mené.
        let to = if at.is_none() && !matches!(to, Move::First | Move::Last) { Move::Visible } else { to };
        let width = |row: usize| layout.rows[row].cells.len();
        let mut goal = None;
        let (row, col) = match (to, at) {
            (Move::Visible, _) | (_, None) if !matches!(to, Move::First | Move::Last) => {
                let top = self.list.peek().map_or(0, |list| list.scroll_top());
                let offset = f64::from(top) + self.size.get_untracked().header - 1.0;
                let row = layout.row_at(offset);
                (if layout.rows[row].top < offset && row < last { row + 1 } else { row }, 0)
            }
            (Move::Last, _) => (last, width(last) - 1),
            (Move::First, _) | (_, None) => (0, 0),
            (Move::Next, Some((row, col))) if col + 1 < width(row) => (row, col + 1),
            (Move::Next, Some((row, _))) if row < last => (row + 1, 0),
            (Move::Prev, Some((row, col))) if col > 0 => (row, col - 1),
            (Move::Prev, Some((row, _))) if row > 0 => (row - 1, width(row - 1) - 1),
            (Move::Next | Move::Prev, Some(at)) => at,
            (_, Some((row, col))) => {
                let page = self.page_rows.get_value();
                let aimed = self.goal_column.get_value().unwrap_or(col);
                goal = Some(aimed);
                // Haut depuis la première ligne rend les flèches au curseur de la recherche.
                if to == Move::Up && row == 0 && !self.searching.get_untracked() {
                    self.active.set(None);
                    return;
                }
                let row = match to {
                    Move::Up => row.saturating_sub(1),
                    Move::PageUp => row.saturating_sub(page),
                    Move::PageDown => (row + page).min(last),
                    _ => (row + 1).min(last),
                };
                (row, aimed.min(width(row) - 1))
            }
        };
        self.goal_column.set_value(goal);
        let row = &layout.rows[row];
        self.active.set(Some(ActiveCell {
            section: layout.sections[row.section].id.clone(),
            id: row.cells[col].id.clone(),
            source: Source::Keyboard,
        }));
    }

    /// Touches communes à la recherche et à la grille.
    fn navigate(self, ev: &KeyboardEvent, from_search: bool) {
        if ev.is_composing() || ev.alt_key() || ev.ctrl_key() || ev.meta_key() {
            return;
        }
        let placed = self.position.get_untracked().is_some();
        // Gauche et droite sont au curseur du texte tant que les flèches ne sont pas entrées dans la grille.
        let in_grid = !from_search
            || self.active.with_untracked(|cell| cell.as_ref().is_some_and(|cell| cell.source == Source::Keyboard));
        let key = ev.key();
        let to = match key.as_str() {
            "ArrowDown" if placed => Move::Down,
            "ArrowDown" => Move::Visible,
            "ArrowUp" if placed => Move::Up,
            "ArrowUp" if !from_search => Move::Visible,
            "ArrowRight" | "ArrowLeft" if in_grid => {
                let rtl = current_of(ev).is_some_and(|el| {
                    let style = window().get_computed_style(&el).ok().flatten();
                    style.and_then(|style| style.get_property_value("direction").ok()).as_deref() == Some("rtl")
                });
                if (key == "ArrowRight") == rtl { Move::Prev } else { Move::Next }
            }
            "PageDown" => Move::PageDown,
            "PageUp" => Move::PageUp,
            "Home" if !from_search => Move::First,
            "End" if !from_search => Move::Last,
            "Enter" | " " if key == "Enter" || !from_search => {
                if let Some(emoji) = untrack(|| self.active_emoji()) {
                    ev.prevent_default();
                    self.pick(&emoji, ev.shift_key());
                }
                return;
            }
            _ => return,
        };
        ev.prevent_default();
        self.moved(to);
    }
}

/// État et actions du sélecteur, rendus par [`use_emoji_picker`].
#[derive(Clone, Copy)]
pub struct EmojiPickerApi(Ctx);

impl EmojiPickerApi {
    pub fn data(self) -> Option<Arc<EmojiPickerData>> {
        self.0.loading.data.get()
    }

    pub fn status(self) -> EmojiPickerDataStatus {
        self.0.loading.status.get()
    }

    /// Redemande les données après un échec.
    pub fn retry(self) {
        self.0.loading.retry();
    }

    /// Ce que la grille peut montrer : les emojis personnalisés, puis ceux que la version, l'appareil et `filter` gardent.
    pub fn emojis(self) -> Vec<Arc<EmojiPickerEmoji>> {
        self.0.emojis.with(|emojis| emojis.to_vec())
    }

    pub fn query(self) -> String {
        self.0.query.get()
    }

    pub fn set_query(self, query: impl Into<String>) {
        self.0.set_query(query.into());
    }

    /// De 0, sans teinte, à 5, la plus foncée.
    pub fn skin_tone(self) -> u8 {
        self.0.skin_tone.get()
    }

    pub fn set_skin_tone(self, tone: u8) {
        self.0.set_skin_tone.run(tone.min(5));
    }

    /// L'emoji désigné : survolé, ou atteint avec les flèches.
    pub fn active_emoji(self) -> Option<Arc<EmojiPickerEmoji>> {
        self.0.active_emoji()
    }

    /// La valeur, ou la première de la liste.
    pub fn value(self) -> Option<String> {
        self.0.values.with(|values| values.first().cloned())
    }

    pub fn values(self) -> Vec<String> {
        self.0.values.get()
    }

    /// Les emojis de la section des récents, dans l'ordre affiché.
    pub fn recent(self) -> Vec<Arc<EmojiPickerEmoji>> {
        self.0
            .tabs
            .with(|tabs| tabs.iter().find(|tab| tab.id == "recent").map(|tab| tab.emojis.clone()).unwrap_or_default())
    }

    /// Comme un clic sur la case de l'emoji.
    pub fn select(self, emoji: &Arc<EmojiPickerEmoji>) {
        self.0.pick(emoji, false);
    }

    /// Vide la valeur.
    pub fn clear(self) {
        self.0.commit(Vec::new());
    }

    pub fn is_open(self) -> bool {
        self.0.open.get()
    }

    pub fn set_open(self, open: bool) {
        self.0.set_open(open);
    }
}

/// État et actions du sélecteur, à l'intérieur d'un [`EmojiPicker`].
pub fn use_emoji_picker() -> EmojiPickerApi {
    EmojiPickerApi(ctx())
}

/// Emojis que l'appareil dessine et que l'application garde. Un emoji dont les teintes sont trop récentes perd les siennes.
fn supported(data: &EmojiPickerData, support: Support, keeps: impl Fn(&Emoji) -> bool) -> Vec<Emoji> {
    let shown = data.emojis.iter().filter(|emoji| {
        emoji.version <= support.version && (support.flags || !is_regional_flag(&emoji.emoji)) && keeps(emoji)
    });
    let without_tones = |emoji: &Emoji| {
        if emoji.skin_version.is_some_and(|version| version > support.version) {
            let plain = EmojiPickerEmoji { skins: None, skin_version: None, ..EmojiPickerEmoji::clone(emoji) };
            return Arc::new(plain);
        }
        Arc::clone(emoji)
    };
    shown.map(without_tones).collect()
}

/// Sélecteur d'emojis.
///
/// Sans enfants, il affiche un bouton et le panneau qui s'ouvre dessous. Les données viennent d'emojibase, demandées au
/// survol du bouton ; `data` ou `data_url` évitent le réseau de diffusion public. La racine n'a pas d'élément à elle :
/// `label`, `labelled_by`, `described_by` et `id` vont au bouton.
#[component]
pub fn EmojiPicker(
    /// Valeur imposée : un emoji, ou `:code:` pour un emoji personnalisé. `None` est vide. Sans cette prop, le sélecteur
    /// gère la sienne.
    #[prop(into, optional)]
    value: Option<Signal<Option<String>>>,
    /// Valeur de départ. Un texte vide indique que le sélecteur porte une valeur, vide au départ.
    #[prop(into, optional)]
    default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Option<String>>>,
    /// Chaque choix entre dans une liste ou en sort, et le sélecteur reste ouvert. Utiliser alors `values`,
    /// `default_values` et `on_values_change`.
    #[prop(optional)]
    multiple: bool,
    #[prop(into, optional)] values: Option<Signal<Vec<String>>>,
    #[prop(into, optional)] default_values: Values,
    #[prop(into, optional)] on_values_change: Option<Callback<Vec<String>>>,
    /// Nombre de valeurs au-delà duquel les autres cases refusent un choix.
    #[prop(into, optional)]
    max: MaybeProp<usize>,
    /// Prévenu à chaque choix, même quand la valeur ne change pas. C'est ici qu'on insère un emoji dans un texte.
    #[prop(into, optional)]
    on_emoji_select: Option<Callback<EmojiPickerSelection>>,
    /// Ouverture imposée. Sans cette prop, le sélecteur gère la sienne.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Ferme le panneau après un choix. Vrai par défaut, faux avec `multiple`. Maj+clic le laisse toujours ouvert.
    #[prop(optional)]
    close_on_select: Option<bool>,
    /// Données déjà là, embarquées dans l'application par exemple. Rien n'est alors demandé.
    #[prop(into, optional)]
    data: Option<Arc<EmojiPickerData>>,
    /// Langue d'emojibase : elle donne les noms, les mots de recherche et les catégories.
    #[prop(into, default = "en".into())]
    locale: Signal<String>,
    /// Adresse d'une copie d'emojibase-data, pour l'héberger soi-même.
    #[prop(into, default = EMOJI_PICKER_DATA_URL.to_string())]
    data_url: String,
    /// Jeux de codes courts cherchés et affichés. Une liste vide évite la demande.
    #[prop(into, default = vec![EmojiPickerShortcodePreset::Github])]
    shortcodes: Vec<EmojiPickerShortcodePreset>,
    /// Cache les emojis plus récents que cette version d'Emoji. Par défaut, ceux que l'appareil ne sait pas dessiner.
    #[prop(into, optional)]
    emoji_version: MaybeProp<f64>,
    /// Sections affichées, dans l'ordre : `recent`, des catégories personnalisées et celles de
    /// [`EMOJI_PICKER_CATEGORIES`]. La recherche porte toujours sur tous les emojis ; `filter` en retire pour de bon.
    #[prop(into, optional)]
    categories: Option<Values>,
    /// Faux pour un emoji à retirer.
    #[prop(into, optional)]
    filter: Option<Callback<Arc<EmojiPickerEmoji>, bool>>,
    #[prop(into, optional)] custom_emojis: Signal<Vec<EmojiPickerCustomEmoji>>,
    #[prop(into, optional)] custom_categories: Vec<EmojiPickerCustomCategory>,
    #[prop(optional)] recent_mode: EmojiPickerRecentMode,
    /// Nombre d'emojis récents affichés. Deux lignes par défaut ; 0 cache la section.
    #[prop(into, optional)]
    recent_limit: MaybeProp<usize>,
    /// Liste des récents imposée, pour la garder dans un compte.
    #[prop(into, optional)]
    recent: Option<Signal<Vec<EmojiPickerRecentEntry>>>,
    #[prop(optional)] default_recent: Vec<EmojiPickerRecentEntry>,
    #[prop(into, optional)] on_recent_change: Option<Callback<Vec<EmojiPickerRecentEntry>>>,
    /// Clé du `localStorage` pour les récents. Vide, ils restent en mémoire.
    #[prop(into, default = "rustui-emoji-picker-recent".to_string())]
    recent_storage_key: String,
    /// Teinte imposée, de 0, sans teinte, à 5, la plus foncée.
    #[prop(into, optional)]
    skin_tone: MaybeProp<u8>,
    #[prop(optional)] default_skin_tone: u8,
    #[prop(into, optional)] on_skin_tone_change: Option<Callback<u8>>,
    /// Clé du `localStorage` pour la teinte. Vide, elle reste en mémoire.
    #[prop(into, default = "rustui-emoji-picker-skin-tone".to_string())]
    skin_tone_storage_key: String,
    /// Texte de recherche imposé.
    #[prop(into, optional)]
    query: MaybeProp<String>,
    #[prop(into, optional)] on_query_change: Option<Callback<String>>,
    #[prop(into, optional)] size: Signal<EmojiPickerSize>,
    /// Cases par ligne.
    #[prop(into, default = DEFAULT_COLUMNS.into())]
    columns: Signal<usize>,
    /// Remplit la largeur du panneau, au lieu de suivre `columns`.
    #[prop(into, optional)]
    auto_columns: Signal<bool>,
    /// Dessine un emoji autrement : jeu d'images, police de marque.
    #[prop(into, optional)]
    render_emoji: Option<Callback<(Arc<EmojiPickerEmoji>, String), AnyView>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    /// Nom envoyé avec le formulaire ; plusieurs valeurs sont séparées par des virgules.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// Identifiant du formulaire, s'il n'entoure pas le sélecteur.
    #[prop(into, optional)]
    form: MaybeProp<String>,
    #[prop(into, optional)] required: Signal<bool>,
    /// Identifiant du bouton, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] label: MaybeProp<String>,
    #[prop(into, optional)] labelled_by: MaybeProp<String>,
    #[prop(into, optional)] described_by: MaybeProp<String>,
    #[prop(into, default = DEFAULT_EMOJI_PICKER_LABELS.into())] labels: Signal<EmojiPickerLabels>,
    /// Classes du bouton par défaut.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let live = live();

    // Valeurs.
    let holds_value = value.is_some() || values.is_some() || default_value.is_some() || multiple;
    let initial = if multiple {
        default_values.0
    } else {
        default_value.into_iter().filter(|value| !value.is_empty()).collect::<Vec<_>>()
    };
    let one = move |value: Option<String>| value.into_iter().filter(|value| !value.is_empty()).collect::<Vec<_>>();
    let imposed = move || {
        if multiple { values.map(|values| values.get()) } else { value.map(|value| one(value.get())) }
    };
    let state = Controlled::new(
        imposed,
        initial.clone(),
        Some(Callback::new(move |next: Vec<String>| {
            if multiple {
                if let Some(changed) = on_values_change {
                    changed.run(next);
                }
            } else if let Some(changed) = on_value_change {
                changed.run(next.into_iter().next());
            }
        })),
    );
    let values = Memo::new(move |_| state.get());
    let selected = Memo::new(move |_| values.with(|values| values.iter().map(|value| bare(value)).collect()));

    // Données.
    let open = Controlled::new(move || open.get(), default_open, on_open_change);
    let wanted = RwSignal::new(false);
    let options = Signal::derive(move || EmojiPickerDataOptions {
        locale: locale.get(),
        url: data_url.clone(),
        shortcodes: shortcodes.clone(),
    });
    let loading = follow_data(options, Signal::derive(move || wanted.get() || open.get()), data);
    let data = loading.data;
    let support = Memo::new(move |_| match emoji_version.get() {
        Some(version) => Support { version, flags: true },
        None if live.get() => data.read().as_ref().map_or(FULL_SUPPORT, detect_support),
        None => FULL_SUPPORT,
    });
    let keeps = move |emoji: &Emoji| filter.is_none_or(|filter| filter.run(Arc::clone(emoji)));
    let custom = Memo::new(move |_| {
        let emojis = custom_emojis.get().into_iter().map(|emoji| Arc::new(EmojiPickerEmoji::from(emoji)));
        Computed::new(emojis.filter(keeps).collect::<Vec<_>>())
    });
    let emojis = Memo::new(move |_| {
        let mut all = custom.with(|custom| custom.to_vec());
        if let Some(data) = data.get() {
            all.extend(supported(&data, support.get(), keeps));
        }
        Computed::new(all)
    });
    let by_id = Memo::new(move |_| {
        let emojis = emojis.get();
        Computed::new(emojis.iter().map(|emoji| (emoji.id.clone(), Arc::clone(emoji))).collect::<HashMap<_, _>>())
    });
    // Toutes les valeurs que les données peuvent donner, même retirées de la grille : il faut savoir les afficher.
    let by_value = Memo::new(move |_| {
        let (custom, data) = (custom.get(), data.get());
        let mut all = HashMap::new();
        for emoji in custom.iter().chain(data.iter().flat_map(|data| &data.emojis)) {
            for value in std::iter::once(&emoji.value(0)).chain(emoji.skins.iter().flatten()) {
                all.insert(bare(value), Arc::clone(emoji));
            }
        }
        Computed::new(all)
    });

    // Récents et teinte : imposés, enregistrés dans le navigateur, ou en mémoire.
    let saved = move |key: &str| if live.get() && !key.is_empty() { stored(key).get() } else { None };
    let memory = RwSignal::new(default_recent.clone());
    let recent_key = StoredValue::new(recent_storage_key);
    let own_recent = move || {
        if recent_key.with_value(String::is_empty) {
            return memory.get();
        }
        saved(&recent_key.read_value()).as_deref().and_then(parse_recent).unwrap_or_else(|| default_recent.clone())
    };
    let is_recent_imposed = recent.is_some();
    let recent = Memo::new(move |_| recent.map_or_else(&own_recent, |recent| recent.get()));
    let set_recent = Callback::new(move |next: Vec<EmojiPickerRecentEntry>| {
        if !is_recent_imposed {
            if recent_key.with_value(String::is_empty) {
                memory.set(next.clone());
            } else {
                write(&recent_key.read_value(), write_recent(&next));
            }
        }
        if let Some(changed) = on_recent_change {
            changed.run(next);
        }
    });
    let tone_key = StoredValue::new(skin_tone_storage_key);
    let tone_memory = RwSignal::new(default_skin_tone.min(5));
    let tone = Memo::new(move |_| {
        if let Some(tone) = skin_tone.get() {
            return tone.min(5);
        }
        if tone_key.with_value(String::is_empty) {
            return tone_memory.get();
        }
        saved(&tone_key.read_value()).as_deref().and_then(parse_tone).unwrap_or(default_skin_tone.min(5))
    });
    let set_skin_tone = Callback::new(move |tone: u8| {
        if skin_tone.get_untracked().is_none() {
            if tone_key.with_value(String::is_empty) {
                tone_memory.set(tone);
            } else {
                write(&tone_key.read_value(), tone.to_string());
            }
        }
        if let Some(changed) = on_skin_tone_change {
            changed.run(tone);
        }
    });

    // Sections.
    let measured = RwSignal::new(None);
    let columns =
        Memo::new(
            move |_| {
                if auto_columns.get() { measured.get().unwrap_or(DEFAULT_COLUMNS) } else { columns.get().max(1) }
            },
        );
    let pinned = RwSignal::new(None::<Vec<EmojiPickerRecentEntry>>);
    let shown_entries = Memo::new(move |_| {
        let mut entries = pinned.get().unwrap_or_else(|| recent.get());
        if recent_mode == EmojiPickerRecentMode::Frequent {
            entries.sort_by_key(|entry| std::cmp::Reverse(entry.count));
        }
        entries
    });
    let recent_limit = Memo::new(move |_| recent_limit.get().unwrap_or_else(|| columns.get() * 2));
    let categories = StoredValue::new(categories.map(|Values(categories)| categories));
    let custom_categories = StoredValue::new(custom_categories);
    let tabs = Memo::new(move |_| {
        let (emojis, labels, data) = (emojis.get(), labels.get(), data.get());
        let mut grouped: HashMap<&str, Vec<Emoji>> = HashMap::new();
        for emoji in emojis.iter() {
            grouped.entry(&emoji.category).or_default().push(Arc::clone(emoji));
        }
        let recent: Vec<Emoji> = by_id.with(|by_id| {
            let entries = shown_entries.read();
            entries.iter().filter_map(|entry| by_id.get(&entry.id).cloned()).take(recent_limit.get()).collect()
        });
        grouped.insert("recent", recent);

        let known = custom_categories.get_value();
        let order = categories.get_value().unwrap_or_else(|| {
            let own = known.iter().map(|category| category.id.clone());
            let used = custom.with(|custom| custom.iter().map(|emoji| emoji.category.clone()).collect::<Vec<_>>());
            let unicode = EMOJI_PICKER_CATEGORIES.map(String::from);
            std::iter::once("recent".to_string()).chain(own).chain(used).chain(unicode).collect()
        });
        // Retirer la catégorie au passage évite de montrer deux fois celle qui est citée deux fois.
        let sections = order.into_iter().filter_map(|id| {
            let emojis = grouped.remove(id.as_str()).filter(|emojis| !emojis.is_empty())?;
            let category = known.iter().find(|category| category.id == id);
            let label = match (id.as_str(), category) {
                ("recent", _) if recent_mode == EmojiPickerRecentMode::Frequent => labels.frequent.to_string(),
                ("recent", _) => labels.recent.to_string(),
                (_, Some(category)) => category.label.clone(),
                _ => labels.category(&id, data.as_deref()).unwrap_or_else(|| labels.custom.to_string()),
            };
            let icon = category.and_then(|category| category.icon.clone());
            let icon = icon.map_or_else(|| TabIcon::Known(icon_of(&id)), TabIcon::Custom);
            Some(Section { id, label, emojis, icon })
        });
        Computed::new(sections.collect::<Vec<_>>())
    });
    let placeholder_tabs = Memo::new(move |_| {
        let labels = labels.get();
        let order = categories.get_value().unwrap_or_else(|| EMOJI_PICKER_CATEGORIES.map(String::from).to_vec());
        let sections = order.into_iter().filter_map(|id| {
            let (label, icon) = (labels.category(&id, None)?, TabIcon::Known(icon_of(&id)));
            Some(Section { id, label, emojis: Vec::new(), icon })
        });
        Computed::new(sections.collect::<Vec<_>>())
    });

    // Recherche et grille.
    let (own_query, imposed_query) = (RwSignal::new(String::new()), query);
    let query = Memo::new(move |_| imposed_query.get().unwrap_or_else(|| own_query.get()));
    let searching = Memo::new(move |_| !query.read().trim().is_empty());
    let size = Memo::new(move |_| size.get().tokens());
    let layout = Memo::new(move |_| {
        let (columns, size) = (columns.get(), size.get());
        if !searching.get() {
            return Computed::new(tabs.with(|tabs| Layout::new(tabs, columns, size)));
        }
        let emojis = emojis.with(|emojis| search_emojis(emojis, &query.read()));
        let results = (!emojis.is_empty()).then(|| Section {
            id: "search".to_string(),
            label: labels.get().search_results.to_string(),
            emojis,
            icon: TabIcon::Known(lucide::SEARCH_ICON),
        });
        Computed::new(Layout::new(results.as_slice(), columns, size))
    });
    let active = RwSignal::new(None::<ActiveCell>);
    // Pendant une recherche, le premier résultat est désigné d'office : Entrée choisit le meilleur.
    let position = Memo::new(move |_| {
        let layout = layout.get();
        let found = active.with(|active| active.as_ref().and_then(|cell| layout.position(&cell.section, &cell.id)));
        found.or_else(|| (searching.get() && !layout.rows.is_empty()).then_some((0, 0)))
    });

    let id = auto_id(id);
    let ctx = Ctx {
        id,
        list_id: Signal::derive(move || id.get().map(|id| format!("{id}-list"))),
        loading,
        wanted,
        labels,
        size,
        auto_columns,
        columns,
        measured,
        query: query.into(),
        own_query,
        controls_query: Signal::derive(move || imposed_query.read().is_some()),
        on_query_change,
        skin_tone: tone.into(),
        set_skin_tone,
        emojis,
        by_value,
        tabs,
        placeholder_tabs,
        searching,
        layout,
        active,
        position,
        active_section: RwSignal::new(None),
        jump: RwSignal::new(None),
        page_rows: StoredValue::new(VISIBLE_ROWS),
        goal_column: StoredValue::new(None),
        focused: RwSignal::new(false),
        values: values.into(),
        set_values: Callback::new(move |next| state.set(next)),
        selected,
        multiple,
        value_mode: Signal::derive(move || holds_value || name.read().is_some()),
        full: Signal::derive(move || multiple && max.get().is_some_and(|max| values.read().len() >= max)),
        recent: recent.into(),
        set_recent,
        pinned,
        close_on_select: close_on_select.unwrap_or(!multiple),
        on_select: on_emoji_select,
        render_emoji,
        announcement: RwSignal::new(String::new()),
        disabled,
        invalid,
        label,
        labelled_by,
        described_by,
        open,
        search: Slot::new(),
        list: Slot::new(),
        trigger: Slot::new(),
    };

    // Chaque ouverture et chaque fermeture repart de zéro : ni ancienne recherche, ni ancien repère.
    Effect::new(move |before: Option<bool>| {
        let open = open.get();
        if before.is_some_and(|before| before != open) {
            own_query.set(String::new());
            active.set(None);
            ctx.focused.set(false);
            ctx.jump.set(None);
            ctx.announcement.set(String::new());
            pinned.set(None);
        }
        open
    });
    // La dernière annonce est dans l'ancienne langue.
    Effect::new(move |before: Option<String>| {
        let locale = locale.get();
        if before.is_some_and(|before| before != locale) {
            ctx.announcement.set(String::new());
        }
        locale
    });

    let field = Slot::new();
    on_form_reset(field, move || ctx.commit(initial.clone()));
    let has_field = Memo::new(move |_| name.read().is_some() || required.get());
    let hidden = move || {
        let target = move || ctx.trigger.peek().or_else(|| ctx.search.peek());
        let value = Signal::derive(move || values.read().join(","));
        form_field(field, FormField { data_slot: "emoji-picker-field", name, form, value, required, disabled }, target)
    };
    view! {
        <Provider value=ctx>
            <Popover
                open=Signal::derive(move || Some(ctx.open.get()))
                on_open_change=move |open| ctx.set_open(open)
            >
                {match children {
                    Some(children) => children(),
                    None => {
                        view! {
                            <EmojiPickerTrigger class=class />
                            <EmojiPickerContent />
                        }
                            .into_any()
                    }
                }}
            </Popover>
            {move || has_field.get().then(hidden)}
        </Provider>
    }
}
