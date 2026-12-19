//! Pages de documentation.

use super::{Heading, Snippet};
use crate::browser::STYLES;
use crate::catalog;
use crate::chrome::ButtonLink;
use crate::lang::{Route, Text, t};
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
fn Section(#[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-4">
            <h2 class="text-xl font-semibold tracking-tight">{title}</h2>
            {children()}
        </section>
    }
}

const CLONE: &str = "git clone https://github.com/enovatic/rustui";

const CARGO: &str = r#"
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
rustui = { path = "../rustui/crates/rustui", features = ["csr"] }
"#;

const TAILWIND: &str = r#"
@import "tailwindcss";
@import "../../rustui/crates/rustui/styles/style-nova.css" layer(base);
@import "../../rustui/crates/rustui/styles/base.css";
@source "../src";
"#;

const FIRST: &str = r#"
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn main() {
    leptos::mount::mount_to_body(|| {
        view! {
            <Alert variant=AlertVariant::Success>
                <Icon icon=lucide::CIRCLE_CHECK_ICON />
                <AlertTitle>"Version publiée"</AlertTitle>
                <AlertDescription>"tessel 0.4.0 est disponible."</AlertDescription>
            </Alert>
        }
    });
}
"#;

const RENDER: &str = r#"
<Badge variant=BadgeVariant::Outline render=As::a().attr("href", "/versions/")>
    "Version 0.4.0"
</Badge>
"#;

const FLAGS: &str = r#"
[build]
rustflags = ["--cfg", "erase_components"]
"#;

pub fn installation() -> AnyView {
    view! {
        <div class="flex max-w-3xl flex-col gap-12">
            <Heading
                title="Installation"
                about=t("A Leptos 0.8 and Tailwind CSS 4 project is required. The library is not on crates.io: you refer to it by its path.", "Il faut un projet Leptos 0.8 et Tailwind CSS 4. La bibliothèque n'est pas publiée sur crates.io : on la référence par son chemin.")
            />
            <Section title=t("Get the code", "Récupérer le code")>
                <div class="prose">
                    <p>{t("Clone the repository next to your project. The paths below assume both folders are side by side.", "Clonez le dépôt à côté de votre projet. Les chemins qui suivent supposent les deux dossiers côte à côte.")}</p>
                </div>
                <Snippet id="clone" place=t("Terminal, in the parent folder", "Terminal, dans le dossier parent") code=CLONE />
            </Section>
            <Section title=t("Add the dependency", "Ajouter la dépendance")>
                <div class="prose">
                    <p>
                        {t("Turn on the same feature as your project: ", "Activez la même fonctionnalité que votre projet : ")} <code>"csr"</code>
                        {t(" for an application rendered in the browser, ", " pour une application rendue dans le navigateur, ")} <code>"ssr"</code> {t(" and ", " et ")} <code>"hydrate"</code>
                        {t(" with a server.", " avec un serveur.")}
                    </p>
                </div>
                <Snippet id="cargo" place="Cargo.toml" code=CARGO />
            </Section>
            <Section title=t("Import a style", "Importer un style")>
                <div class="prose">
                    <p>
                        {t("Pick one of the eight styles. Paths start from your Tailwind sheet. With the standalone ", "Choisissez l'un des huit styles. Les chemins partent de votre feuille Tailwind. Avec l'exécutable autonome ")}
                        <code>"tailwindcss"</code> {t(" binary, no npm package is needed.", ", aucun paquet npm n'est nécessaire.")}
                    </p>
                </div>
                <Snippet id="tailwind" place="style/main.css" code=TAILWIND />
                <Frame>
                    <FramePanel class="overflow-hidden p-0!">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead class="pl-4">"Style"</TableHead>
                                    <TableHead>{t("Class", "Classe")}</TableHead>
                                    <TableHead class="pr-4">{t("Traits", "Particularités")}</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {STYLES
                                    .iter()
                                    .map(|s| {
                                        view! {
                                            <TableRow>
                                                <TableCell class="pl-4 font-medium">{s.name}</TableCell>
                                                <TableCell class="font-mono text-[0.8125rem]">
                                                    {format!("style-{}", s.slug)}
                                                </TableCell>
                                                <TableCell class="pr-4 whitespace-normal">{s.traits.get()}</TableCell>
                                            </TableRow>
                                        }
                                    })
                                    .collect_view()}
                            </TableBody>
                        </Table>
                    </FramePanel>
                </Frame>
            </Section>
            <Section title=t("Turn the style on", "Activer le style dans la page")>
                <div class="prose">
                    <p>
                        {t("The style class goes on ", "La classe du style se pose sur ")} <code>"<html>"</code> {t(" or ", " ou ")} <code>"<body>"</code> {t(". Add ", ". Ajoutez ")}
                        <code>"dark"</code> {t(" to ", " sur ")} <code>"<html>"</code> {t(" for the dark theme.", " pour le thème sombre.")}
                    </p>
                </div>
                <Snippet id="html" place="index.html" code=r#"<html lang="en" class="style-nova dark">"# />
            </Section>
            <Section title=t("Write a first component", "Écrire un premier composant")>
                <Snippet id="premier" place="src/main.rs" code=FIRST />
            </Section>
            <Section title=t("Adapt", "Adapter")>
                <div class="prose flex flex-col gap-3">
                    <p>
                        {t("Classes passed to ", "Les classes passées à ")} <code>"class"</code>
                        {t(" win over those of the component, as with Tailwind Merge. Colours and radii are CSS variables: ", " l'emportent sur celles du composant, comme avec Tailwind Merge. Les couleurs et les arrondis sont des variables CSS : ")}
                        <code>"--primary"</code> ", " <code>"--radius"</code> ", " <code>"--border"</code>
                        {t("… Redefine them after the imports.", "… Redéfinissez-les après les imports.")}
                    </p>
                    <p>
                        {t("The property ", "La propriété ")} <code>"render"</code>
                        {t(" changes the HTML element, for instance a badge that becomes a link.", " change l'élément HTML produit, par exemple un badge qui devient un lien.")}
                    </p>
                </div>
                <Snippet id="render" place=t("Badge as a link", "Badge en lien") code=RENDER />
            </Section>
            <Section title=t("Compile faster", "Accélérer la compilation")>
                <div class="prose">
                    <p>
                        {t("This Leptos option simplifies the generated types. It shortens compilation without changing the result.", "Cette option de Leptos simplifie les types générés. Elle raccourcit la compilation sans changer le rendu.")}
                    </p>
                </div>
                <Snippet id="flags" place=".cargo/config.toml" code=FLAGS />
            </Section>
        </div>
    }
    .into_any()
}

const fn x(en: &'static str, fr: &'static str) -> Text {
    Text { en, fr }
}

static TOOLS: &[(&str, &str, Text)] = &[
    (
        "setup",
        "style",
        x(
            "The lines to add to Cargo.toml and to the Tailwind sheet",
            "Les lignes à ajouter à Cargo.toml et à la feuille Tailwind",
        ),
    ),
    (
        "search",
        "query, category, limit",
        x("The examples that match keywords, in English", "Les exemples qui correspondent à des mots-clés, en anglais"),
    ),
    (
        "list",
        "category",
        x("The categories, or the detail of one of them", "Les catégories, ou le détail de l'une d'elles"),
    ),
    (
        "get_component",
        "name, include_source",
        x(
            "What a component does, its properties explained, the ones that go with it and its code",
            "Le rôle d'un composant, ses propriétés expliquées, ceux qui vont avec et son code",
        ),
    ),
    ("get_example", "id", x("The complete Rust code of an example", "Le code Rust complet d'un exemple")),
    (
        "get_dashboard",
        "name, language",
        x(
            "The complete code of a dashboard, with its texts in English or French",
            "Le code complet d'un tableau de bord, avec ses textes en anglais ou en français",
        ),
    ),
];

pub const MCP_CONFIG: &str = r#"
{
  "mcpServers": {
    "rustui": { "command": "rustui-mcp" }
  }
}
"#;

pub fn mcp() -> AnyView {
    view! {
        <div class="flex max-w-3xl flex-col gap-12">
            <Heading
                title=t("MCP server", "Serveur MCP")
                about=t("A coding assistant can find an example, read the properties of a component and fetch the Rust code without leaving your project.", "Un assistant de code peut chercher un exemple, lire les propriétés d'un composant et récupérer le code Rust, sans quitter votre projet.")
            />
            <Section title=t("Install the server", "Installer le serveur")>
                <div class="prose">
                    <p>{t("The catalogue is built into the executable: it works offline.", "Le catalogue est inclus dans l'exécutable : il fonctionne hors connexion.")}</p>
                </div>
                <Snippet
                    id="mcp-installer"
                    place=t("Terminal", "Terminal")
                    code="cargo install --git https://github.com/enovatic/rustui rustui-mcp"
                />
            </Section>
            <Section title=t("Declare it in a project", "Le déclarer dans un projet")>
                <Snippet id="mcp-json" place=".mcp.json" code=MCP_CONFIG />
                <div class="prose">
                    <p>
                        {t("Claude Code reads this file at the root of the project. Other MCP clients expect the same command, over stdio.", "Claude Code lit ce fichier à la racine du projet. Les autres clients MCP attendent la même commande, en transport stdio.")}
                    </p>
                </div>
            </Section>
            <Section title=t("Tools", "Outils")>
                <Frame>
                    <FramePanel class="overflow-hidden p-0!">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead class="pl-4">{t("Tool", "Outil")}</TableHead>
                                    <TableHead class="max-sm:hidden">{t("Parameters", "Paramètres")}</TableHead>
                                    <TableHead class="pr-4">{t("Answer", "Réponse")}</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {TOOLS
                                    .iter()
                                    .map(|(name, args, answer)| {
                                        view! {
                                            <TableRow>
                                                <TableCell class="pl-4 align-top font-mono text-[0.8125rem]">{*name}</TableCell>
                                                <TableCell class="text-muted-foreground align-top font-mono text-[0.8125rem] whitespace-normal max-sm:hidden">
                                                    {*args}
                                                </TableCell>
                                                <TableCell class="pr-4 align-top whitespace-normal">{answer.get()}</TableCell>
                                            </TableRow>
                                        }
                                    })
                                    .collect_view()}
                            </TableBody>
                        </Table>
                    </FramePanel>
                </Frame>
            </Section>
            <Section title=t("A sample request", "Exemple de demande")>
                <MessageGroup>
                    <Message align=MessageAlign::End>
                        <MessageContent>
                            <Bubble>
                                <BubbleContent>
                                    {t("Add a table of the members with their role and status, using RustUI.", "Ajoute un tableau des membres avec leur rôle et leur état, à partir de RustUI.")}
                                </BubbleContent>
                            </Bubble>
                        </MessageContent>
                    </Message>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::SEARCH_ICON />
                        </MarkerIcon>
                        <MarkerContent>"search : « team members table »"</MarkerContent>
                    </Marker>
                    <Marker>
                        <MarkerIcon>
                            <Icon icon=lucide::CODE_ICON />
                        </MarkerIcon>
                        <MarkerContent>"get_example : c-table-6"</MarkerContent>
                    </Marker>
                </MessageGroup>
                <div class="prose">
                    <p>
                        {t("The example it finds is on the page ", "L'exemple obtenu est celui de la page ")} <a href=format!("{}#c-table-6", catalog::page("table")) class="lien">"Table"</a> "."
                    </p>
                </div>
            </Section>
        </div>
    }
    .into_any()
}

static LICENSES: &[(&str, Text, &str)] = &[
    (
        "ReUI",
        x("Original components and examples", "Composants et exemples d'origine"),
        include_str!("../../../../LICENSES/reui.txt"),
    ),
    (
        "shadcn/ui",
        x("Original components and styles", "Composants et styles d'origine"),
        include_str!("../../../../LICENSES/shadcn-ui.txt"),
    ),
    (
        "Base UI",
        x("Reproduced behaviour", "Comportements reproduits"),
        include_str!("../../../../LICENSES/base-ui.txt"),
    ),
    (
        "Floating UI",
        x("Placement of surfaces and focus handling", "Placement des surfaces et gestion du focus"),
        include_str!("../../../../LICENSES/floating-ui.txt"),
    ),
    (
        "cmdk",
        x("Ranking of Command results", "Classement des résultats de Command"),
        include_str!("../../../../LICENSES/cmdk.txt"),
    ),
    (
        "Sonner",
        x("Behaviour and styles of notifications", "Comportement et styles des notifications"),
        include_str!("../../../../LICENSES/sonner.txt"),
    ),
    (
        "React Resizable Panels",
        x("Layout of resizable panels", "Calcul des panneaux redimensionnables"),
        include_str!("../../../../LICENSES/react-resizable-panels.txt"),
    ),
    (
        "TanStack Table",
        x("Sorting, filters, pages and columns of tables", "Tri, filtres, pages et colonnes des tableaux"),
        include_str!("../../../../LICENSES/tanstack-table.txt"),
    ),
    (
        "TanStack Virtual",
        x("Rows and columns rendered on scroll", "Lignes et colonnes rendues au défilement"),
        include_str!("../../../../LICENSES/tanstack-virtual.txt"),
    ),
    (
        "dnd kit",
        x("Dragging columns and rows", "Déplacement des colonnes et des lignes"),
        include_str!("../../../../LICENSES/dnd-kit.txt"),
    ),
    (
        "Embla Carousel",
        x("Carousel motion", "Défilement du carrousel"),
        include_str!("../../../../LICENSES/embla-carousel.txt"),
    ),
    (
        "input-otp",
        x("Behaviour of the code field", "Comportement du champ à code"),
        include_str!("../../../../LICENSES/input-otp.txt"),
    ),
    ("Lucide", x("Icons", "Icônes"), include_str!("../../../../LICENSES/lucide.txt")),
    (
        "Tailwind Merge",
        x("Class merging", "Fusion des classes"),
        include_str!("../../../../LICENSES/tailwind-merge.txt"),
    ),
    ("cn", x("Class merging", "Fusion des classes"), include_str!("../../../../LICENSES/cn.txt")),
    ("tw-animate-css", x("Animations", "Animations"), include_str!("../../../../LICENSES/tw-animate-css.txt")),
    (
        "date-fns",
        x("Date wording by language", "Textes des dates par langue"),
        include_str!("../../../../LICENSES/date-fns.txt"),
    ),
    (
        "React DayPicker",
        x("Calendar behaviour", "Comportement du calendrier"),
        include_str!("../../../../LICENSES/react-day-picker.txt"),
    ),
    (
        "Recharts",
        x("Chart layout and drawing", "Calcul et tracé des graphiques"),
        include_str!("../../../../LICENSES/recharts.txt"),
    ),
    (
        "D3",
        x("Chart scales and curves", "Échelles et courbes des graphiques"),
        include_str!("../../../../LICENSES/d3.txt"),
    ),
    (
        "Headless Tree",
        x("Tree behaviour", "Comportement de l'arborescence"),
        include_str!("../../../../LICENSES/headless-tree.txt"),
    ),
    (
        "libphonenumber",
        x("Phone number rules by country", "Règles des numéros de téléphone par pays"),
        include_str!("../../../../LICENSES/libphonenumber.txt"),
    ),
    (
        "react-phone-number-input",
        x("Phone field behaviour", "Comportement du champ de téléphone"),
        include_str!("../../../../LICENSES/react-phone-number-input.txt"),
    ),
    (
        "country-flag-icons",
        x("Country flags", "Drapeaux des pays"),
        include_str!("../../../../LICENSES/country-flag-icons.txt"),
    ),
    ("Emojibase", x("Emoji data", "Données des emojis"), include_str!("../../../../LICENSES/emojibase.txt")),
    ("Shiki", x("Code highlighting", "Coloration du code"), include_str!("../../../../LICENSES/shiki.txt")),
    (
        "vscode-textmate",
        x("Grammar engine for highlighting", "Moteur de grammaires de la coloration"),
        include_str!("../../../../LICENSES/vscode-textmate.txt"),
    ),
    (
        "tm-grammars",
        x("Language grammars", "Grammaires des langages"),
        include_str!("../../../../LICENSES/tm-grammars.txt"),
    ),
    ("tm-themes", x("Highlighting themes", "Thèmes de coloration"), include_str!("../../../../LICENSES/tm-themes.txt")),
    ("Archivo", x("Site font", "Police du site"), include_str!("../../../../LICENSES/archivo.txt")),
    ("JetBrains Mono", x("Code font", "Police du code"), include_str!("../../../../LICENSES/jetbrains-mono.txt")),
];

pub fn licenses() -> AnyView {
    view! {
        <div class="flex max-w-3xl flex-col gap-12">
            <Heading
                title=t("Licenses", "Licences")
                about=t("This library derives from open source projects. Their license texts must come with any redistribution.", "Cette bibliothèque dérive de projets libres. Leurs textes de licence doivent accompagner toute redistribution.")
            />
            {LICENSES
                .iter()
                .map(|(name, role, text)| {
                    view! {
                        <section class="flex flex-col gap-3">
                            <div>
                                <h2 class="text-xl font-semibold tracking-tight">{*name}</h2>
                                <p class="text-muted-foreground">{role.get()}</p>
                            </div>
                            <pre
                                lang="en"
                                tabindex="0"
                                role="region"
                                aria-label=format!("{} {name}", t("License", "Licence"))
                                class="code scrollbar max-h-64 overflow-auto whitespace-pre-wrap"
                            >
                                {text.trim()}
                            </pre>
                        </section>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

pub fn not_found() -> AnyView {
    view! {
        <Empty class="min-h-[60dvh]">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon>
                    <Icon icon=lucide::SEARCH_ICON />
                </EmptyMedia>
                <EmptyTitle>
                    <h1>{t("This page does not exist", "Cette page n'existe pas")}</h1>
                </EmptyTitle>
                <EmptyDescription>
                    {t("The address may have changed.", "L'adresse a peut-être changé.")}
                </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <ButtonLink href=Route::Components.href()>{t("See the components", "Voir les composants")}</ButtonLink>
            </EmptyContent>
        </Empty>
    }
    .into_any()
}
