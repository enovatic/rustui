//! Pages du site, rendues en HTML à la génération.

mod components;
mod dashboards;
mod docs;
mod home;
mod previews;

use crate::browser::{DEFAULT_STYLE, STYLES};
use crate::catalog;
use crate::dashboards::{SCREENS, Screen};
use crate::highlight::highlight;
use crate::lang::{BASE, Lang, Route, SOURCE, lang, t, with_lang};
use crate::{Island, SECTIONS};
use leptos::prelude::*;
use rustui::*;
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Registry {
    pub components: Vec<Component>,
    pub examples: Vec<Example>,
    pub missing: Vec<Missing>,
}

#[derive(Deserialize)]
pub struct Component {
    pub name: String,
    pub file: String,
    pub props: Vec<Prop>,
}

#[derive(Deserialize)]
pub struct Prop {
    pub name: String,
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default)]
    pub values: Vec<String>,
    #[serde(default)]
    pub doc: String,
    #[serde(default)]
    pub doc_en: String,
}

#[derive(Deserialize)]
pub struct Example {
    pub id: String,
    pub category: String,
    pub wide: bool,
    pub dom_identical: bool,
    pub source: String,
}

#[derive(Deserialize)]
pub struct Missing {
    pub category: String,
    pub title: String,
}

pub static REGISTRY: LazyLock<Registry> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../rustui-mcp/data/registry.json"))
        .expect("registre produit par registry.mjs")
});

/// Nombre avec ses milliers séparés : virgule en anglais, espace fine insécable en français.
fn number(n: usize) -> String {
    let digits = n.to_string();
    let separator = t(",", "\u{202f}");
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(separator);
        }
        out.push(d);
    }
    out
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{}\u{a0}{}", number(n), if n > 1 { many } else { one })
}

fn example_count(slug: &str) -> usize {
    REGISTRY.examples.iter().filter(|e| e.category == slug).count()
}

/// Posé avant l'affichage pour éviter un changement de style ou de thème visible au chargement. L'adresse racine mène
/// à la version française quand le navigateur, ou la dernière visite, la demande.
/// Les tableaux vides sont ceux que Leptos lit à l'hydratation ; le site n'a aucune ressource serveur.
fn boot(redirect: bool) -> String {
    let styles = STYLES.iter().map(|s| format!("\"{}\"", s.slug)).collect::<Vec<_>>().join(",");
    let code = lang().code();
    let language = if redirect {
        format!(
            r#"if(!document.referrer.startsWith(location.origin+"{BASE}/")&&(g("rustui-lang")||navigator.language||"").startsWith("fr")){{location.replace("{BASE}/fr/"+location.hash)}}else "#
        )
    } else {
        String::new()
    };
    format!(
        r#"(()=>{{const g=k=>{{try{{return localStorage.getItem(k)}}catch{{}}}};let s=g("rustui-style"),t=g("rustui-theme");{language}{{try{{localStorage.setItem("rustui-lang","{code}")}}catch{{}}}}if(![{styles}].includes(s))s="{DEFAULT_STYLE}";const c=document.documentElement.classList;c.add("style-"+s);if(t?t==="dark":matchMedia("(prefers-color-scheme: dark)").matches)c.add("dark");document.write('<link rel="stylesheet" href="{BASE}/css/'+s+'.css">')}})();var __RESOLVED_RESOURCES=[],__SERIALIZED_ERRORS=[],__INCOMPLETE_CHUNKS=[];"#
    )
}

pub struct Page {
    route: Route,
    lang: Lang,
    title: String,
    description: String,
    /// Catégorie ouverte, vide ailleurs.
    current: &'static str,
    body: Box<dyn Fn() -> AnyView>,
    layout: Layout,
}

#[derive(Clone, Copy, PartialEq)]
enum Layout {
    /// La page gère sa largeur.
    Wide,
    /// Liste des composants à gauche.
    Sidebar,
}

impl Page {
    pub fn path(&self) -> String {
        self.route.path(self.lang)
    }

    pub fn html(&self) -> String {
        with_lang(self.lang, || {
            let owner = Owner::new_root(None);
            let body = owner.with(|| self.view().to_html());
            let (title, description, code) = (&self.title, &self.description, self.lang.code());
            let alternates: String = Lang::ALL
                .iter()
                .map(|lang| {
                    format!(
                        "<link rel=\"alternate\" hreflang=\"{}\" href=\"{}\">\n",
                        lang.code(),
                        self.route.path(*lang)
                    )
                })
                .collect();
            format!(
                r#"<!doctype html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="theme-color" content="rgb(12 47 76)">
<link rel="icon" href="{BASE}/favicon.svg" type="image/svg+xml">
{alternates}<link rel="preload" href="{BASE}/fonts/archivo.woff2" as="font" type="font/woff2" crossorigin>
<script>{boot}</script>
<noscript><link rel="stylesheet" href="{BASE}/css/{DEFAULT_STYLE}.css"><style>[data-js]{{display:none!important}}</style></noscript>
<script type="module">import start from "{BASE}/wasm/rustui_site.js"; start();</script>
</head>
<body>{body}</body>
</html>
"#,
                boot = boot(self.route == Route::Home && self.lang == Lang::En),
            )
        })
    }

    fn view(&self) -> AnyView {
        let body = (self.body)();
        let main = match self.layout {
            Layout::Sidebar => view! {
                <div class="mx-auto grid w-full max-w-[92rem] lg:grid-cols-[15rem_minmax(0,1fr)]">
                    <aside
                        class="scrollbar sticky top-15 hidden h-[calc(100dvh-3.75rem)] self-start overflow-y-auto border-r px-4 py-6 lg:block"
                        data-js
                    >
                        <Island name="nav" arg=self.current />
                    </aside>
                    <main id="main" tabindex="-1" class="min-w-0 px-4 py-8 outline-none sm:px-6 lg:px-10 lg:py-10">
                        {body}
                    </main>
                </div>
            }
            .into_any(),
            Layout::Wide => view! { <main id="main" tabindex="-1" class="outline-none">{body}</main> }.into_any(),
        };
        view! {
            <a
                href="#main"
                class="bg-background sr-only z-50 rounded-md border px-3 py-2 text-sm focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
            >
                {t("Skip to content", "Aller au contenu")}
            </a>
            {self.header()}
            {main}
            {footer()}
        }
        .into_any()
    }

    fn header(&self) -> impl IntoView + use<> {
        let open = |route: Route| match self.route {
            Route::Dashboard(_) => route == Route::Dashboards,
            Route::Component(_) => route == Route::Components,
            current => current == route,
        };
        let (other, name) = match self.lang {
            Lang::En => (Lang::Fr, "Français"),
            Lang::Fr => (Lang::En, "English"),
        };
        view! {
            <header class="dark bg-champ text-foreground sticky top-0 z-40">
                <div class="mx-auto flex h-15 w-full max-w-[92rem] items-center gap-2 px-4 sm:px-6 lg:px-8">
                    <a href=Route::Home.href() class="flex items-center gap-2.5 text-xl font-bold tracking-tight" aria-label=t("RustUI, home", "RustUI, accueil")>
                        <Logo />
                        "RustUI"
                    </a>
                    <nav aria-label=t("Site", "Site") class="ml-5 flex items-center gap-1 max-lg:hidden">
                        {SECTIONS
                            .iter()
                            .map(|(route, name)| {
                                view! {
                                    <a
                                        href=route.href()
                                        aria-current=open(*route).then_some("page")
                                        class="text-foreground/80 hover:text-foreground aria-[current=page]:text-foreground aria-[current=page]:decoration-ocre rounded-sm px-2.5 py-2 text-[0.9375rem] underline-offset-8 aria-[current=page]:underline aria-[current=page]:decoration-2"
                                    >
                                        {name.get()}
                                    </a>
                                }
                            })
                            .collect_view()}
                    </nav>
                    <div class="ml-auto flex items-center gap-1">
                        <div data-js>
                            <Island name="toolbar" />
                        </div>
                        <a
                            href=self.route.path(other)
                            hreflang=other.code()
                            lang=other.code()
                            class="text-foreground/80 hover:text-foreground rounded-sm px-2 py-2 text-sm underline-offset-4 hover:underline"
                        >
                            <span class="max-sm:sr-only">{name}</span>
                            <span aria-hidden="true" class="uppercase sm:hidden">{other.code()}</span>
                        </a>
                        <div data-js>
                            <Island name="menu" arg=self.current />
                        </div>
                    </div>
                </div>
            </header>
        }
    }
}

/// Deux barres d'un tableau de bord dans un carré, en ocre sur bleu.
#[component]
fn Logo() -> impl IntoView {
    view! {
        <svg aria-hidden="true" viewBox="0 0 24 24" class="size-6" inner_html=LOGO></svg>
    }
}

const LOGO: &str = r##"<path fill="#e2a83b" d="M0 0h10v24H0z"/><path fill="#e2a83b" d="M13 0h11v11H13z"/><path fill="#c4512d" d="M13 14h11v10H13z"/>"##;

fn footer() -> impl IntoView {
    view! {
        <footer class="dark bg-champ text-foreground">
            <div class="mx-auto flex w-full max-w-[92rem] flex-wrap items-start justify-between gap-x-12 gap-y-6 px-4 py-12 sm:px-6 lg:px-8">
                <p class="text-foreground/80 max-w-[68ch] text-sm leading-relaxed">
                    {t(
                        "An independent Rust port of the MIT components of ReUI and shadcn/ui. The dashboards are original. Not affiliated with Keenthemes; the Pro blocks of ReUI are not part of it.",
                        "Portage indépendant en Rust des composants MIT de ReUI et shadcn/ui. Les tableaux de bord sont originaux. Sans lien avec Keenthemes ; les blocks Pro de ReUI n'en font pas partie.",
                    )}
                </p>
                <nav aria-label=t("Footer", "Pied de page") class="flex flex-wrap gap-x-5 gap-y-2 text-sm">
                    {SECTIONS
                        .iter()
                        .map(|(route, name)| (route.href(), name.get()))
                        .chain([(Route::Licenses.href(), t("Licenses", "Licences")), (SOURCE.into(), t("Source code", "Code source"))])
                        .map(|(href, name)| view! { <a href=href class="underline-offset-4 hover:underline">{name}</a> })
                        .collect_view()}
                </nav>
            </div>
        </footer>
    }
}

/// Page d'un tableau de bord seul, sans le cadre du site. Le style et le thème viennent du site ou de l'adresse.
pub fn preview(screen: &Screen, lang: Lang) -> String {
    with_lang(lang, || {
        let dashboard =
            rustui_dashboards::DASHBOARDS.iter().find(|d| d.slug == screen.slug).expect("tableau de bord connu");
        let view = match lang {
            Lang::En => dashboard.en,
            Lang::Fr => dashboard.fr,
        };
        let owner = Owner::new_root(None);
        let body = owner.with(|| view().to_html());
        let styles = STYLES.iter().map(|s| format!("\"{}\"", s.slug)).collect::<Vec<_>>().join(",");
        format!(
            r#"<!doctype html>
<html lang="{code}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · RustUI</title>
<link rel="icon" href="{BASE}/favicon.svg" type="image/svg+xml">
<link rel="preload" href="{BASE}/fonts/archivo.woff2" as="font" type="font/woff2" crossorigin>
<script>(()=>{{const q=new URLSearchParams(location.search),g=(p,k)=>{{let v=q.get(p);try{{v??=localStorage.getItem(k)}}catch{{}}return v}};let s=g("style","rustui-style"),t=g("theme","rustui-theme");if(![{styles}].includes(s))s="{DEFAULT_STYLE}";const c=document.documentElement.classList;c.add("style-"+s);if(t?t==="dark":matchMedia("(prefers-color-scheme: dark)").matches)c.add("dark");document.write('<link rel="stylesheet" href="{BASE}/css/'+s+'.css">')}})()</script>
<noscript><link rel="stylesheet" href="{BASE}/css/{DEFAULT_STYLE}.css"></noscript>
<script type="module">import start from "{BASE}/wasm/rustui_dashboards.js"; start();</script>
</head>
<body><div id="app" data-dashboard="{slug}">{body}</div></body>
</html>
"#,
            code = lang.code(),
            title = screen.name.get(),
            slug = screen.slug,
        )
    })
}

/// Bloc de code statique avec son bouton de copie.
#[component]
fn Snippet(
    id: &'static str,
    #[prop(into)] code: String,
    /// Fichier ou contexte où placer ce code.
    #[prop(into)]
    place: String,
) -> impl IntoView {
    let label = format!("{} {place}", t("Code:", "Code :"));
    view! {
        <Frame spacing=FrameSpacing::Sm attr:id=id>
            <FrameHeader class="flex-row items-center justify-between gap-3">
                <FrameTitle class="text-sm font-medium">{place}</FrameTitle>
                <div data-js class="-my-1">
                    <Island name="copy" arg=id />
                </div>
            </FrameHeader>
            <FramePanel class="p-0!">
                <pre class="code scrollbar overflow-x-auto bg-transparent!" tabindex="0" role="region" aria-label=label>
                    <code inner_html=highlight(code.trim()) />
                </pre>
            </FramePanel>
        </Frame>
    }
}

/// Titre d'une page et phrase d'introduction.
#[component]
fn Heading(#[prop(into)] title: String, #[prop(into)] about: String) -> impl IntoView {
    view! {
        <header class="flex flex-col gap-3">
            <h1 class="titre">{title}</h1>
            <p class="text-muted-foreground max-w-[62ch] text-lg leading-relaxed">{about}</p>
        </header>
    }
}

pub fn pages() -> Vec<Page> {
    Lang::ALL.into_iter().flat_map(|lang| with_lang(lang, || pages_in(lang))).collect()
}

fn pages_in(lang: Lang) -> Vec<Page> {
    use Layout::{Sidebar, Wide};
    let page = |route, title: String, description: &str, layout, body: Box<dyn Fn() -> AnyView>| Page {
        route,
        lang,
        title,
        description: description.to_string(),
        current: "",
        body,
        layout,
    };
    let doc = |route, name: &str, description: &str, layout, body: fn() -> AnyView| {
        page(route, format!("{name} · RustUI"), description, layout, Box::new(body))
    };
    let mut pages = vec![
        page(
            Route::Home,
            t("RustUI: dashboards and components for Leptos", "RustUI : tableaux de bord et composants pour Leptos")
                .to_string(),
            t(
                "Five complete dashboards and every MIT component of ReUI and shadcn/ui, in Rust for Leptos, with their code.",
                "Cinq tableaux de bord complets et les composants MIT de ReUI et shadcn/ui, en Rust pour Leptos, avec leur code.",
            ),
            Wide,
            Box::new(home::home),
        ),
        doc(
            Route::Dashboards,
            t("Dashboards", "Tableaux de bord"),
            t(
                "Five working screens, each in a single Rust file.",
                "Cinq écrans qui fonctionnent, chacun dans un seul fichier Rust.",
            ),
            Wide,
            dashboards::index,
        ),
        doc(
            Route::Components,
            t("Components", "Composants"),
            t("Every component, with its examples.", "Tous les composants, avec leurs exemples."),
            Sidebar,
            components::index,
        ),
        doc(
            Route::Installation,
            "Installation",
            t("Add RustUI to a Leptos and Tailwind CSS project.", "Ajouter RustUI à un projet Leptos et Tailwind CSS."),
            Sidebar,
            docs::installation,
        ),
        doc(
            Route::Mcp,
            t("MCP server", "Serveur MCP"),
            t(
                "Connect the RustUI components to a coding assistant.",
                "Brancher les composants RustUI sur un assistant de code.",
            ),
            Sidebar,
            docs::mcp,
        ),
        doc(
            Route::Licenses,
            t("Licenses", "Licences"),
            t("Licenses of the projects RustUI derives from.", "Licences des projets dont dérive RustUI."),
            Sidebar,
            docs::licenses,
        ),
        doc(
            Route::NotFound,
            t("Page not found", "Page introuvable"),
            t("This page does not exist.", "Cette page n'existe pas."),
            Sidebar,
            docs::not_found,
        ),
    ];
    pages.extend(SCREENS.iter().map(|screen| {
        page(
            Route::Dashboard(screen.slug),
            format!("{} · RustUI", screen.name.get()),
            screen.about.get(),
            Wide,
            Box::new(move || dashboards::page(screen)),
        )
    }));
    pages.extend(catalog::categories().map(|c| Page {
        current: c.slug,
        ..page(
            Route::Component(c.slug),
            format!("{} · RustUI", c.name),
            c.about.get(),
            Sidebar,
            Box::new(move || components::page(c)),
        )
    }));
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_milliers_sont_separes() {
        assert_eq!(with_lang(Lang::Fr, || number(496)), "496");
        assert_eq!(with_lang(Lang::Fr, || number(15_872)), "15\u{202f}872");
        assert_eq!(with_lang(Lang::En, || number(15_872)), "15,872");
    }
}
