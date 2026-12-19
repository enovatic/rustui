//! Liste des tableaux de bord et page de chacun.

use super::{Heading, Snippet};
use crate::Island;
use crate::dashboards::{Picture, SCREENS, Screen, Uses, preview};
use crate::highlight::highlight;
use crate::lang::{Lang, Route, lang, t};
use leptos::prelude::*;
use rustui::*;
use rustui_dashboards::SOURCES;

/// Code complet du tableau de bord, dans la langue de la page.
pub fn source(slug: &str) -> &'static str {
    let (_, en, fr) = SOURCES.iter().find(|(name, ..)| *name == slug).expect("tableau de bord connu");
    match lang() {
        Lang::En => en,
        Lang::Fr => fr,
    }
}

pub fn index() -> AnyView {
    view! {
        <div class="cadre flex flex-col gap-16 py-12 lg:py-16">
            <Heading
                title=t("Dashboards", "Tableaux de bord")
                about=t(
                    "Five screens that work, each in a single Rust file. Copy one, replace its sample data with yours.",
                    "Cinq écrans qui fonctionnent, chacun dans un seul fichier Rust. Copiez-en un, remplacez ses données d'exemple par les vôtres.",
                )
            />
            <ul class="flex flex-col gap-20">{SCREENS.iter().map(row).collect_view()}</ul>
        </div>
    }
    .into_any()
}

fn row(screen: &'static Screen) -> impl IntoView {
    let href = Route::Dashboard(screen.slug).href();
    view! {
        <li class="grid gap-x-10 gap-y-6 lg:grid-cols-12">
            <a
                href=href.clone()
                tabindex="-1"
                aria-hidden="true"
                class="bg-muted hover:border-bleu block overflow-hidden rounded-xl border transition-colors lg:order-last lg:col-span-8"
            >
                <Picture slug=screen.slug />
            </a>
            <div class="flex flex-col gap-4 lg:col-span-4">
                <h2 class="text-2xl font-semibold tracking-tight">
                    <a href=href class="underline-offset-4 hover:underline">{screen.name.get()}</a>
                </h2>
                <p class="max-w-[52ch] leading-relaxed">{screen.about.get()}</p>
                {actions(screen)}
                <p class="mt-2 flex flex-wrap gap-x-5 gap-y-1">
                    <a href=Route::Dashboard(screen.slug).href() class="lien font-medium">
                        {t("Try it and read the code", "L'essayer et lire le code")}
                    </a>
                    <a href=preview(screen.slug) target="_blank" class="lien font-medium">
                        {t("Full screen", "Plein écran")}
                    </a>
                </p>
            </div>
        </li>
    }
}

fn actions(screen: &'static Screen) -> impl IntoView {
    view! {
        <ul class="text-muted-foreground flex list-disc flex-col gap-1.5 pl-5 leading-relaxed">
            {screen.actions.iter().map(|action| view! { <li>{action.get()}</li> }).collect_view()}
        </ul>
    }
}

pub fn page(screen: &'static Screen) -> AnyView {
    let code = source(screen.slug);
    let id = format!("code-{}", screen.slug);
    let lines = t("{n} lines", "{n} lignes").replace("{n}", &code.lines().count().to_string());
    let others = SCREENS.iter().filter(|other| other.slug != screen.slug);
    view! {
        <div class="cadre flex flex-col gap-12 py-10 lg:py-12">
            <div class="flex flex-col gap-6">
                <Breadcrumb>
                    <BreadcrumbList>
                        <BreadcrumbItem>
                            <BreadcrumbLink render=As::a().attr("href", Route::Dashboards.href())>
                                {t("Dashboards", "Tableaux de bord")}
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage>{screen.name.get()}</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
                <Heading title=screen.name.get() about=screen.about.get() />
            </div>
            <Island name="preview" arg=screen.slug />
            <section class="grid gap-x-12 gap-y-8 lg:grid-cols-12">
                <div class="flex min-w-0 flex-col gap-8 lg:col-span-4">
                    <div class="flex flex-col gap-3">
                        <h2 class="text-xl font-semibold tracking-tight">{t("What it does", "Ce qu'il permet")}</h2>
                        {actions(screen)}
                    </div>
                    <div class="flex flex-col gap-3">
                        <h2 class="text-xl font-semibold tracking-tight">{t("Components used", "Composants employés")}</h2>
                        <Uses screen=screen />
                    </div>
                    <div class="flex flex-col gap-3">
                        <h2 class="text-xl font-semibold tracking-tight">{t("Put it in your project", "L'ajouter à votre projet")}</h2>
                        <p class="text-muted-foreground max-w-[52ch] leading-relaxed">
                            {t("Once the library is ", "Une fois la bibliothèque ")}
                            <a href=Route::Installation.href() class="lien">{t("installed", "installée")}</a>
                            {t(", save this file in ", ", enregistrez ce fichier dans ")}
                            <code class="font-mono text-[0.875em]">{format!("src/{}.rs", screen.slug)}</code>
                            {t(" and render its public component. It needs nothing else.", " et affichez son composant public. Rien d'autre n'est nécessaire.")}
                        </p>
                        <Snippet id="usage" place="src/main.rs" code=usage(screen) />
                    </div>
                </div>
                <div class="min-w-0 lg:col-span-8">
                    <Frame spacing=FrameSpacing::Sm attr:id=id>
                        <FrameHeader class="flex-row items-center justify-between gap-3">
                            <FrameTitle class="text-sm font-medium">
                                {format!("{}.rs", screen.slug)}
                                <span class="text-muted-foreground ml-2 font-normal">{lines}</span>
                            </FrameTitle>
                            <div data-js class="-my-1">
                                <Island name="copy" arg=format!("code-{}", screen.slug) />
                            </div>
                        </FrameHeader>
                        <FramePanel class="p-0!">
                            <pre
                                class="code scrollbar max-h-160 overflow-auto bg-transparent!"
                                tabindex="0"
                                role="region"
                                aria-label=t("Code of the dashboard", "Code du tableau de bord")
                            >
                                <code inner_html=highlight(code.trim()) />
                            </pre>
                        </FramePanel>
                    </Frame>
                </div>
            </section>
            <nav aria-label=t("Other dashboards", "Autres tableaux de bord") class="flex flex-wrap items-baseline gap-x-6 gap-y-2 border-t pt-6">
                <span class="font-medium">{t("Other dashboards", "Autres tableaux de bord")}</span>
                {others
                    .map(|other| view! { <a href=Route::Dashboard(other.slug).href() class="lien">{other.name.get()}</a> })
                    .collect_view()}
            </nav>
        </div>
    }
    .into_any()
}

/// Programme minimal qui affiche ce tableau de bord.
fn usage(screen: &Screen) -> String {
    let code = source(screen.slug);
    let name = code.rsplit("\npub fn ").next().and_then(|rest| rest.split('(').next()).unwrap_or_default();
    format!("mod {0};\n\nfn main() {{\n    leptos::mount::mount_to_body({0}::{name});\n}}\n", screen.slug)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use crate::pages::{REGISTRY, components::components_of};

    #[test]
    fn les_familles_employees_sont_celles_du_code() {
        for screen in SCREENS {
            let code = source(screen.slug);
            let used = |name: &str| {
                code.match_indices(&format!("<{name}"))
                    .any(|(i, found)| !code[i + found.len()..].starts_with(|c: char| c.is_alphanumeric()))
            };
            let known = |name: &str| REGISTRY.components.iter().any(|c| c.name == name);
            let found: Vec<_> = catalog::categories()
                .filter(|c| components_of(c).iter().any(|x| known(&x.name) && used(&x.name)))
                .map(|c| c.slug)
                .collect();
            assert_eq!(screen.uses, found, "{}", screen.slug);
        }
    }
}
