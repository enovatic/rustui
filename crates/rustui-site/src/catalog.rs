//! Plan du site : familles, catégories et titres des exemples.

use crate::lang::{Route, Text, t};

/// Catégorie de composants qui a sa page.
#[derive(Clone, Copy, Debug)]
pub struct Category {
    pub slug: &'static str,
    pub name: &'static str,
    pub about: Text,
}

pub struct Family {
    pub name: Text,
    pub categories: &'static [Category],
}

const fn c(slug: &'static str, name: &'static str, en: &'static str, fr: &'static str) -> Category {
    Category { slug, name, about: Text { en, fr } }
}

pub static FAMILIES: &[Family] = &[
    Family {
        name: Text { en: "Actions", fr: "Actions" },
        categories: &[
            c(
                "button",
                "Button",
                "Triggers an action. Six variants, eight sizes, loading and error states.",
                "Déclenche une action. Six variantes, huit tailles, états de chargement et d'erreur.",
            ),
            c(
                "button-group",
                "Button Group",
                "Joins buttons, fields and text into a single block.",
                "Réunit des boutons, des champs et du texte en un seul bloc.",
            ),
            c(
                "toggle",
                "Toggle",
                "A button with two states, pressed or not.",
                "Bouton à deux états, enfoncé ou relâché.",
            ),
            c(
                "toggle-group",
                "Toggle Group",
                "A set of toggles, single or multiple choice.",
                "Ensemble de bascules, à choix unique ou multiple.",
            ),
            c("kbd", "Kbd", "Shows a key or a keyboard shortcut.", "Affiche une touche ou un raccourci clavier."),
        ],
    },
    Family {
        name: Text { en: "Forms", fr: "Saisie" },
        categories: &[
            c(
                "input",
                "Input",
                "Single-line field for every native type: text, date, file, colour and more.",
                "Champ d'une ligne, pour tous les types natifs : texte, date, fichier, couleur…",
            ),
            c(
                "input-group",
                "Input Group",
                "A field with an icon, text, button or shortcut attached.",
                "Champ accompagné d'une icône, d'un texte, d'un bouton ou d'un raccourci.",
            ),
            c("textarea", "Textarea", "A field with several lines.", "Champ de plusieurs lignes."),
            c(
                "native-select",
                "Native Select",
                "The browser's own dropdown, styled like the other fields.",
                "Liste déroulante du navigateur, habillée comme les autres champs.",
            ),
            c(
                "checkbox",
                "Checkbox",
                "A box to tick, with an indeterminate state.",
                "Case à cocher, avec état indéterminé.",
            ),
            c(
                "select",
                "Select",
                "A dropdown list, single or multiple choice.",
                "Liste de choix déroulante, à choix unique ou multiple.",
            ),
            c(
                "autocomplete",
                "Autocomplete",
                "Free text field with suggestions, filtered locally or by a server.",
                "Champ de texte libre avec des suggestions, filtrées sur place ou par un serveur.",
            ),
            c(
                "combobox",
                "Combobox",
                "A searchable list, single or multiple choice.",
                "Liste de choix avec recherche, à choix unique ou multiple.",
            ),
            c(
                "cascader",
                "Cascader",
                "Pick from a hierarchy level by level, with a search across all levels.",
                "Choix dans une arborescence, niveau par niveau, avec recherche sur tous les niveaux.",
            ),
            c(
                "color-picker",
                "Color Picker",
                "Pick a colour: square, sliders, wheel, any CSS colour typed in, and swatches.",
                "Choix d'une couleur : carré, curseurs, roue, saisie de toute couleur CSS et pastilles.",
            ),
            c(
                "radio-group",
                "Radio Group",
                "One choice among options that are all visible.",
                "Choix unique parmi des options toutes visibles.",
            ),
            c(
                "switch",
                "Switch",
                "Turns a setting on or off, effective at once.",
                "Active ou coupe un réglage, avec effet immédiat.",
            ),
            c(
                "slider",
                "Slider",
                "Sets a value or a range by dragging a thumb.",
                "Règle une valeur ou un intervalle en faisant glisser un curseur.",
            ),
            c(
                "number-field",
                "Number Field",
                "A number typed in, stepped with buttons or scrubbed on its label.",
                "Nombre saisi au clavier, aux boutons ou en glissant sur le libellé.",
            ),
            c(
                "calendar",
                "Calendar",
                "Pick one day, several days or a range.",
                "Choix d'un jour, de plusieurs jours ou d'une période.",
            ),
            c(
                "date-selector",
                "Date Selector",
                "Day, month, quarter, half-year or year: on, before, after or between two dates.",
                "Jour, mois, trimestre, semestre ou année : cette date, avant, après ou entre deux.",
            ),
            c(
                "time-picker",
                "Time Picker",
                "Time in columns or typed, 12 or 24 hours, with steps, limits and excluded slots.",
                "Heure en colonnes ou tapée, sur 12 ou 24 heures, avec pas, bornes et créneaux exclus.",
            ),
            c(
                "signature-pad",
                "Signature Pad",
                "Sign with a mouse, finger or pen, then undo, replay and export.",
                "Signature à la souris, au doigt ou au stylet, à annuler, rejouer et exporter.",
            ),
            c(
                "file-upload",
                "File Upload",
                "Files picked or dropped: previews, limits, errors and upload progress.",
                "Fichiers choisis ou déposés : aperçus, limites, erreurs et suivi de l'envoi.",
            ),
            c(
                "emoji-picker",
                "Emoji Picker",
                "Emojis by category, search in 29 languages and skin tones.",
                "Emojis par catégorie, recherche dans 29 langues et teintes de peau.",
            ),
            c(
                "questionnaire",
                "Questionnaire",
                "A form asked one question at a time, by keyboard or mouse.",
                "Formulaire posé une question à la fois, au clavier comme à la souris.",
            ),
            c(
                "phone-input",
                "Phone Input",
                "A phone number formatted as you type, with a country list.",
                "Numéro mis en forme pendant la frappe, avec choix du pays.",
            ),
            c(
                "input-otp",
                "Input OTP",
                "One-time code, one box per character.",
                "Code à usage unique, une case par caractère.",
            ),
            c("label", "Label", "The text attached to a field.", "Libellé rattaché à un champ."),
            c(
                "field",
                "Field",
                "Puts together a label, a field, help text and errors.",
                "Assemble libellé, champ, aide et erreurs.",
            ),
            c("rating", "Rating", "A star rating, to read or to give.", "Note en étoiles, à lire ou à donner."),
        ],
    },
    Family {
        name: Text { en: "Menus", fr: "Menus" },
        categories: &[
            c(
                "dropdown-menu",
                "Dropdown Menu",
                "A menu opened by a button: actions, checkboxes, choices and submenus.",
                "Menu ouvert par un bouton : actions, cases, choix et sous-menus.",
            ),
            c(
                "context-menu",
                "Context Menu",
                "A menu opened by right click or long press.",
                "Menu ouvert au clic droit, ou par un appui long.",
            ),
            c(
                "menubar",
                "Menubar",
                "A bar of menus, like at the top of a desktop application.",
                "Barre de menus, comme en haut d'un logiciel.",
            ),
            c(
                "navigation-menu",
                "Navigation Menu",
                "Site navigation with panels of links.",
                "Navigation d'un site, avec des panneaux de liens.",
            ),
            c(
                "command",
                "Command",
                "Command palette: type, and the list sorts itself.",
                "Palette de commandes : on tape, la liste se trie.",
            ),
        ],
    },
    Family {
        name: Text { en: "Overlays", fr: "Fenêtres" },
        categories: &[
            c(
                "dialog",
                "Dialog",
                "A window above the page that keeps the focus.",
                "Fenêtre posée sur la page, qui retient le focus.",
            ),
            c(
                "alert-dialog",
                "Alert Dialog",
                "Asks for confirmation before an important action.",
                "Demande une confirmation avant une action importante.",
            ),
            c("sheet", "Sheet", "A panel attached to one edge of the screen.", "Panneau attaché à un bord de l'écran."),
            c(
                "drawer",
                "Drawer",
                "A drawer pulled open or pushed away with a finger.",
                "Tiroir que l'on tire ou que l'on referme du doigt.",
            ),
            c(
                "popover",
                "Popover",
                "A surface opened on click, next to its button.",
                "Surface ouverte au clic, à côté de son bouton.",
            ),
            c(
                "hover-card",
                "Hover Card",
                "A preview shown when hovering a link.",
                "Aperçu affiché au survol d'un lien.",
            ),
            c(
                "tooltip",
                "Tooltip",
                "The name or help text of a button, on hover and keyboard focus.",
                "Nom ou aide d'un bouton, au survol et au clavier.",
            ),
        ],
    },
    Family {
        name: Text { en: "Content", fr: "Contenu" },
        categories: &[
            c(
                "badge",
                "Badge",
                "A short label: status, category or count.",
                "Étiquette courte : état, catégorie ou compteur.",
            ),
            c(
                "avatar",
                "Avatar",
                "A person's picture, with initials when the image is missing.",
                "Portrait d'une personne, avec initiales si l'image manque.",
            ),
            c("icon-tile", "Icon Tile", "An icon on a coloured tile.", "Icône posée sur une tuile de couleur."),
            c("card", "Card", "Groups content with its actions.", "Regroupe un contenu et ses actions."),
            c("frame", "Frame", "A frame with panels, separate or joined.", "Cadre à panneaux, séparés ou accolés."),
            c("item", "Item", "A list row: media, text and actions.", "Ligne de liste : média, texte et actions."),
            c("table", "Table", "Data in rows and columns.", "Données en lignes et colonnes."),
            c(
                "data-grid",
                "Data Grid",
                "Data table: sorting, pages, selection, column settings, expandable rows.",
                "Tableau de données : tri, pages, sélection, colonnes à régler, lignes à déplier.",
            ),
            c(
                "sortable",
                "Sortable",
                "A list or grid reordered by mouse, finger or keyboard.",
                "Liste ou grille dont on change l'ordre à la souris, au doigt ou au clavier.",
            ),
            c(
                "kanban",
                "Kanban",
                "Cards moved from one column to another, and columns to reorder.",
                "Cartes que l'on fait passer d'une colonne à l'autre, et colonnes à réordonner.",
            ),
            c(
                "event-calendar",
                "Event calendar",
                "Events by month, week, day, resource or agenda: move, resize and draw them.",
                "Évènements au mois, à la semaine, au jour, par ressource ou en liste : à déplacer, étirer et tracer.",
            ),
            c(
                "gantt",
                "Gantt",
                "A schedule in bars: move, resize and link tasks, compare with the baseline.",
                "Planning en barres : déplacer, étirer, relier des tâches, comparer au prévu.",
            ),
            c(
                "tree",
                "Tree",
                "A hierarchy to expand, browsed by keyboard like a file explorer.",
                "Arborescence à déplier, parcourue au clavier comme un explorateur de fichiers.",
            ),
            c(
                "filters",
                "Filters",
                "Filters as chips, or a query builder with “and” / “or” groups.",
                "Filtres en puces, ou constructeur de requête avec des groupes « et » / « ou ».",
            ),
            c(
                "chart",
                "Chart",
                "Bars, areas, lines, pies, radars: legend and values on hover.",
                "Barres, aires, courbes, camemberts, radars : légende et valeurs au survol.",
            ),
            c(
                "timeline",
                "Timeline",
                "Steps in order, vertical or horizontal.",
                "Étapes dans l'ordre, verticales ou horizontales.",
            ),
            c(
                "code-block",
                "Code Block",
                "Highlighted code: copy, diff, selected lines, folding, live streaming.",
                "Code coloré : copie, diff, lignes choisies, parties repliables, arrivée en direct.",
            ),
            c(
                "file-type",
                "File Type",
                "A file's icon, from its name or type.",
                "Icône d'un fichier, d'après son nom ou son type.",
            ),
            c(
                "icon-stack",
                "Icon Stack",
                "An icon on stacked planes in perspective, to illustrate an empty state.",
                "Icône posée sur des plans en perspective, pour illustrer un état vide.",
            ),
            c(
                "carousel",
                "Carousel",
                "Slides moved by button, finger, keyboard or on their own.",
                "Diapositives qui défilent au bouton, au doigt, au clavier ou toutes seules.",
            ),
            c(
                "scroll-area",
                "Scroll Area",
                "A scrolling area whose bars match the style.",
                "Zone qui défile, avec des barres aux couleurs du style.",
            ),
            c(
                "resizable",
                "Resizable",
                "Panels whose divider moves by mouse or keyboard.",
                "Panneaux dont on déplace la séparation, à la souris ou au clavier.",
            ),
            c("separator", "Separator", "A line between two pieces of content.", "Trait entre deux contenus."),
            c(
                "aspect-ratio",
                "Aspect Ratio",
                "Keeps the proportions of an image or video.",
                "Garde les proportions d'une image ou d'une vidéo.",
            ),
        ],
    },
    Family {
        name: Text { en: "Navigation", fr: "Navigation" },
        categories: &[
            c(
                "tabs",
                "Tabs",
                "Several views in the same space, one shown at a time.",
                "Plusieurs vues dans le même espace, une seule affichée.",
            ),
            c("accordion", "Accordion", "Collapsible sections, stacked.", "Sections repliables, empilées."),
            c("collapsible", "Collapsible", "One area that opens and closes.", "Une zone qui s'ouvre et se ferme."),
            c(
                "stepper",
                "Stepper",
                "The steps of a process, with the current one.",
                "Étapes d'un parcours, avec celle en cours.",
            ),
            c(
                "scrollspy",
                "Scrollspy",
                "A table of contents that follows the visible section.",
                "Sommaire qui suit la section affichée.",
            ),
            c(
                "sidebar",
                "Sidebar",
                "Application navigation: collapsible, reduced to icons, or a drawer on small screens.",
                "Navigation d'une application : repliable, réduite aux icônes, ou en tiroir sur petit écran.",
            ),
            c(
                "breadcrumb",
                "Breadcrumb",
                "Where the page sits in the hierarchy.",
                "Chemin de la page dans l'arborescence.",
            ),
            c(
                "pagination",
                "Pagination",
                "Moves from one page of results to the next.",
                "Passage d'une page de résultats à l'autre.",
            ),
        ],
    },
    Family {
        name: Text { en: "Feedback", fr: "États" },
        categories: &[
            c(
                "alert",
                "Alert",
                "An important message, in the flow of the page.",
                "Message important, placé dans le flux de la page.",
            ),
            c(
                "sonner",
                "Sonner",
                "A brief notification shown above the page.",
                "Notification brève, posée par-dessus la page.",
            ),
            c("progress", "Progress", "How far a measurable task has got.", "Avancement d'une tâche mesurable."),
            c("spinner", "Spinner", "A wait whose length is unknown.", "Attente dont on ne connaît pas la durée."),
            c(
                "skeleton",
                "Skeleton",
                "The outline of content while it loads.",
                "Silhouette du contenu pendant son chargement.",
            ),
            c(
                "empty",
                "Empty",
                "What to show when there is nothing to show.",
                "Ce qu'on montre quand il n'y a rien à montrer.",
            ),
        ],
    },
    Family {
        name: Text { en: "Conversation", fr: "Conversation" },
        categories: &[
            c(
                "message",
                "Message",
                "One line of an exchange: author, content and delivery status.",
                "Ligne d'un échange : auteur, contenu et état d'envoi.",
            ),
            c(
                "message-scroller",
                "Message Scroller",
                "A scrolling conversation: follows the reply being written without moving a reader who scrolled up.",
                "Conversation défilante : suit la réponse en cours, sans déplacer un lecteur remonté plus haut.",
            ),
            c("bubble", "Bubble", "A text bubble, with reactions.", "Bulle de texte, avec réactions."),
            c(
                "attachment",
                "Attachment",
                "An attached file, with preview and actions.",
                "Fichier joint, avec aperçu et actions.",
            ),
            c(
                "trace",
                "Trace",
                "An agent's work, line by line, with details to expand.",
                "Travail d'un agent, ligne par ligne, avec le détail à déplier.",
            ),
            c(
                "marker",
                "Marker",
                "A marker in a thread: date, event, tool call.",
                "Repère dans un fil : date, événement, appel d'outil.",
            ),
        ],
    },
];

pub fn categories() -> impl Iterator<Item = &'static Category> {
    FAMILIES.iter().flat_map(|f| f.categories)
}

pub fn category(slug: &str) -> Option<&'static Category> {
    categories().find(|c| c.slug == slug)
}

/// Titre d'un exemple dans la langue de la page.
pub struct Title {
    pub category: &'static str,
    pub number: &'static str,
    pub text: &'static str,
}

impl Title {
    pub fn id(&self) -> String {
        format!("c-{}-{}", self.category, self.number)
    }
}

/// Titres dans l'ordre des pages. Les anglais viennent de ReUI, par `tools/codegen/titles.mjs`.
pub fn titles() -> impl Iterator<Item = Title> {
    let mut category = "";
    t(include_str!("../data/titles.en.txt"), include_str!("../data/titles.fr.txt")).lines().filter_map(move |line| {
        if let Some(name) = line.strip_prefix('#') {
            category = name;
            return None;
        }
        let (number, text) = line.split_once(' ')?;
        Some(Title { category, number, text })
    })
}

pub fn title(id: &str) -> Option<&'static str> {
    titles().find(|t| t.id() == id).map(|t| t.text)
}

pub fn page(slug: &'static str) -> String {
    Route::Component(slug).href()
}

/// Minuscules sans accents, pour comparer une recherche à un texte.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            '-' | '\u{2019}' | '\'' => ' ',
            c => c,
        })
        .collect()
}

/// Vrai si chaque mot de la recherche figure dans le texte.
pub fn matches(query: &str, text: &str) -> bool {
    let text = fold(text);
    fold(query).split_whitespace().all(|word| text.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::{Lang, with_lang};

    #[test]
    fn chaque_exemple_interactif_ou_non_a_un_titre_et_une_page() {
        for (id, slug, _) in rustui_examples::EXAMPLES {
            for lang in Lang::ALL {
                assert!(with_lang(lang, || title(id)).is_some(), "titre manquant : {id}");
            }
            assert!(category(slug).is_some(), "catégorie absente du plan : {slug}");
        }
    }

    #[test]
    fn la_recherche_ignore_accents_et_tirets() {
        assert!(matches("etat vide", "Dans un état vide"));
        assert!(matches("button group", "button-group"));
        assert!(!matches("calendrier", "Dans un état vide"));
    }
}
