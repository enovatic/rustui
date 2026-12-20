use leptos::prelude::*;
use rustui::*;

/// Emoji names, keywords and category labels come from each locale's data. These are the picker's own strings and the copy
/// around it.
struct Copy {
    locale: &'static str,
    name: &'static str,
    language: &'static str,
    title: &'static str,
    description: &'static str,
    labels: EmojiPickerLabels,
}

const LOCALES: [Copy; 4] = [
    Copy {
        locale: "en",
        name: "English",
        language: "Language",
        title: "Status emoji",
        description: "Shown next to your name.",
        labels: DEFAULT_EMOJI_PICKER_LABELS,
    },
    Copy {
        locale: "de",
        name: "Deutsch",
        language: "Sprache",
        title: "Status-Emoji",
        description: "Wird neben deinem Namen angezeigt.",
        labels: EmojiPickerLabels {
            search: "Emoji suchen",
            clear_search: "Suche löschen",
            list: "Emojis",
            categories: "Emoji-Kategorien",
            frequent: "Häufig verwendet",
            search_results: "Suchergebnisse",
            skin_tone: "Hautfarbe",
            skin_tones: ["Standard", "Hell", "Mittelhell", "Mittel", "Mitteldunkel", "Dunkel"],
            empty: "Keine Emojis gefunden",
            empty_hint: "Versuche ein anderes Wort",
            loading: "Emojis werden geladen",
            error: "Emojis konnten nicht geladen werden",
            retry: "Erneut versuchen",
            preview: "Wähle ein Emoji",
            format_result_count: |count| {
                if count == 1 { "1 Emoji gefunden".to_string() } else { format!("{count} Emojis gefunden") }
            },
            format_selected: |label| format!("{label} ausgewählt"),
            ..DEFAULT_EMOJI_PICKER_LABELS
        },
    },
    Copy {
        locale: "fr",
        name: "Français",
        language: "Langue",
        title: "Emoji de statut",
        description: "Affiché à côté de votre nom.",
        labels: EmojiPickerLabels {
            search: "Rechercher un emoji",
            clear_search: "Effacer la recherche",
            list: "Emojis",
            categories: "Catégories d'emojis",
            frequent: "Fréquemment utilisés",
            search_results: "Résultats",
            skin_tone: "Teint",
            skin_tones: ["Par défaut", "Clair", "Moyennement clair", "Moyen", "Moyennement foncé", "Foncé"],
            empty: "Aucun emoji trouvé",
            empty_hint: "Essayez un autre mot",
            loading: "Chargement des emojis",
            error: "Impossible de charger les emojis",
            retry: "Réessayer",
            preview: "Choisissez un emoji",
            // French plurals start at 2; 0 and 1 stay singular.
            format_result_count: |count| {
                if count > 1 { format!("{count} emojis trouvés") } else { format!("{count} emoji trouvé") }
            },
            // "Sélection" agrees with any label, where "sélectionné" would need the emoji name's gender.
            format_selected: |label| format!("Sélection : {label}"),
            ..DEFAULT_EMOJI_PICKER_LABELS
        },
    },
    Copy {
        locale: "ja",
        name: "日本語",
        language: "言語",
        title: "ステータスの絵文字",
        description: "名前の横に表示されます。",
        labels: EmojiPickerLabels {
            search: "絵文字を検索",
            clear_search: "検索をクリア",
            list: "絵文字",
            categories: "絵文字のカテゴリ",
            frequent: "よく使う絵文字",
            search_results: "検索結果",
            skin_tone: "肌の色",
            skin_tones: ["標準", "明るい", "やや明るい", "中間", "やや暗い", "暗い"],
            empty: "絵文字が見つかりません",
            empty_hint: "別の言葉で検索してください",
            loading: "絵文字を読み込み中",
            error: "絵文字を読み込めませんでした",
            retry: "再試行",
            preview: "絵文字を選択",
            format_result_count: |count| format!("{count}件の絵文字"),
            format_selected: |label| format!("{label}を選択しました"),
            ..DEFAULT_EMOJI_PICKER_LABELS
        },
    },
];

#[component]
pub fn CEmojiPicker8() -> impl IntoView {
    // Boots in German: the localized state is the point, not English.
    let chosen = RwSignal::new(1_usize);
    let copy = move || &LOCALES[chosen.get()];
    let locale = Signal::derive(move || copy().locale.to_string());
    // Controlled so a language switch can clear it: a French word searched against Japanese data finds nothing.
    let query = RwSignal::new(String::new());
    let choose = move |ev| {
        let picked = event_target_value(&ev);
        if let Some(at) = LOCALES.iter().position(|copy| copy.locale == picked) {
            chosen.set(at);
            query.set(String::new());
        }
    };
    view! {
        // `lang` switches the screen reader's voice and gives Japanese a Japanese font.
        <Card size=CardSize::Sm class="w-full max-w-sm pb-0" attr:lang=locale>
            <CardHeader>
                <CardTitle attr:id="c-emoji-picker-8-title">{move || copy().title}</CardTitle>
                <CardDescription>{move || copy().description}</CardDescription>
                <CardAction>
                    <NativeSelect attr:aria-label=move || copy().language value=locale on:change=choose>
                        {LOCALES
                            .iter()
                            .map(|copy| {
                                view! {
                                    <NativeSelectOption value=copy.locale attr:lang=copy.locale>
                                        {copy.name}
                                    </NativeSelectOption>
                                }
                            })
                            .collect_view()}
                    </NativeSelect>
                </CardAction>
            </CardHeader>
            // Each language loads its own data once, shared by every picker on the page. `default_value` keeps the pick
            // across a switch, so the footer shows it under its name in the new language.
            <EmojiPicker
                default_value=""
                locale=locale
                auto_columns=true
                labels=Signal::derive(move || copy().labels)
                query=query
                on_query_change=move |next| query.set(next)
                labelled_by="c-emoji-picker-8-title"
            >
                // The panel takes the card's inset, so the title, the search, the first column and the footer share one
                // edge in every style.
                <EmojiPickerPanel style="--emoji-picker-padding:var(--card-spacing);--emoji-picker-gutter:calc(var(--card-spacing) - (var(--emoji-picker-cell) - var(--emoji-picker-emoji)) / 2)">
                    <div class="px-(--emoji-picker-padding) pb-2">
                        <EmojiPickerSearch />
                    </div>
                    <EmojiPickerCategories />
                    <EmojiPickerList />
                    <EmojiPickerFooter>
                        <EmojiPickerPreview />
                        <EmojiPickerSkinTone />
                    </EmojiPickerFooter>
                </EmojiPickerPanel>
            </EmojiPicker>
        </Card>
    }
}
