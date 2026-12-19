//! Page d'accueil.

use super::{Snippet, docs, number};
use crate::Island;
use crate::catalog::{self, FAMILIES};
use crate::chrome::ButtonLink;
use crate::home::sample_code;
use crate::lang::{Route, t};
use leptos::prelude::*;
use rustui::*;

pub fn home() -> AnyView {
    let count = t("{n} component families", "{n} familles de composants")
        .replace("{n}", &catalog::categories().count().to_string());
    let about = t(
        "RustUI is a component library for Leptos: five complete screens to copy, {c} and {e} examples with their code. You write Rust, not JavaScript.",
        "RustUI est une bibliothèque de composants pour Leptos : cinq écrans complets à copier, {c} et {e} exemples avec leur code. Vous écrivez du Rust, pas de JavaScript.",
    )
    .replace("{c}", &count)
    .replace("{e}", &number(super::REGISTRY.examples.len()));
    view! {
        <div class="relative">
            <div aria-hidden="true" class="bg-champ absolute inset-x-0 top-0 h-[calc(100%-28rem)] max-md:h-[calc(100%-30rem)]"></div>
            <div class="cadre relative flex flex-col gap-12 pt-14 pb-20 lg:gap-16 lg:pt-20">
                <section class="dark text-foreground grid gap-x-12 gap-y-9 lg:grid-cols-12 lg:items-start">
                    <h1 class="titre-affiche lg:col-span-7">
                        {t("Finished dashboards in Rust, down to the last button", "Des tableaux de\u{a0}bord finis, en\u{a0}Rust, jusqu'au dernier bouton")}
                    </h1>
                    <div class="flex flex-col gap-7 lg:col-span-5 lg:pt-2">
                        <p class="text-foreground/85 max-w-[54ch] text-lg leading-relaxed text-pretty">{about}</p>
                        <div class="flex flex-wrap gap-3">
                            <ButtonLink
                                href=Route::Dashboards.href()
                                size=ButtonSize::Lg
                                class="bg-ocre! text-encre! hover:bg-ocre-vif! h-12 px-6 text-base"
                            >
                                {t("See the dashboards", "Voir les tableaux de bord")}
                            </ButtonLink>
                            <ButtonLink
                                href=Route::Components.href()
                                size=ButtonSize::Lg
                                variant=ButtonVariant::Outline
                                class="h-12 bg-transparent! px-6 text-base hover:bg-white/10!"
                            >
                                {t("Browse the components", "Parcourir les composants")}
                            </ButtonLink>
                        </div>
                        <div data-js>
                            <Island name="styles" />
                        </div>
                    </div>
                </section>
                <section aria-label=t("Dashboards", "Tableaux de bord")>
                    <Island name="showcase" />
                </section>
            </div>
        </div>
        <section class="cadre grid gap-x-12 gap-y-8 pt-8 pb-12 lg:grid-cols-12">
            <div class="flex flex-col gap-4 lg:col-span-5">
                <h2 class="titre">{t("Or take a single piece", "Ou prenez une seule pièce")}</h2>
                <p class="text-muted-foreground max-w-[52ch] leading-relaxed">
                    {t(
                        "This form runs on the code next to it. Each component takes plain values or signals, and your own classes win over its own.",
                        "Ce formulaire tourne avec le code affiché à côté. Chaque composant accepte des valeurs fixes ou des signaux, et vos classes l'emportent sur les siennes.",
                    )}
                </p>
                <div class="mt-4 w-full max-w-sm rounded-xl border p-6">
                    <Island name="sample" />
                </div>
            </div>
            <div class="min-w-0 lg:col-span-7">
                <Snippet id="sample" place="seats.rs" code=sample_code() />
            </div>
        </section>
        <section class="cadre flex flex-col gap-8 pt-12 pb-24">
            <div class="flex flex-wrap items-baseline justify-between gap-x-8 gap-y-2">
                <h2 class="titre">{count}</h2>
                <a href=Route::Components.href() class="lien font-medium">{t("See what each one looks like", "Voir à quoi chacun ressemble")}</a>
            </div>
            <dl class="border-t">
                {FAMILIES
                    .iter()
                    .map(|family| {
                        view! {
                            <div class="grid gap-x-12 gap-y-2 border-b py-5 lg:grid-cols-12">
                                <dt class="text-lg font-semibold lg:col-span-3">{family.name.get()}</dt>
                                <dd class="flex flex-wrap gap-x-5 gap-y-1.5 text-lg lg:col-span-9">
                                    {family
                                        .categories
                                        .iter()
                                        .map(|c| view! { <a href=catalog::page(c.slug) class="hover:text-bleu underline-offset-4 hover:underline">{c.name}</a> })
                                        .collect_view()}
                                </dd>
                            </div>
                        }
                    })
                    .collect_view()}
            </dl>
        </section>
        <section class="bg-ocre text-encre">
            <div class="cadre grid gap-x-12 gap-y-8 py-20 lg:grid-cols-12 lg:items-center">
                <div class="flex flex-col gap-4 lg:col-span-5">
                    <h2 class="titre">{t("Your coding assistant knows the catalogue", "Votre assistant de code connaît le catalogue")}</h2>
                    <p class="max-w-[52ch] leading-relaxed">
                        {t(
                            "The MCP server ships the whole catalogue, offline. Claude Code, or any MCP client, looks up an example, reads the properties and writes the component into your project.",
                            "Le serveur MCP embarque tout le catalogue, hors connexion. Claude Code, ou tout autre client MCP, y cherche un exemple, lit les propriétés et écrit le composant dans votre projet.",
                        )}
                    </p>
                    <p class="flex flex-wrap gap-x-5 gap-y-1 font-medium">
                        <a href=Route::Mcp.href() class="underline underline-offset-4 hover:decoration-2">
                            {t("Set up the MCP server", "Installer le serveur MCP")}
                        </a>
                        <a href=Route::Installation.href() class="underline underline-offset-4 hover:decoration-2">
                            {t("Install by hand", "Installer à la main")}
                        </a>
                    </p>
                </div>
                <div class="bg-background text-foreground min-w-0 rounded-xl lg:col-span-7">
                    <Snippet id="mcp-home" place=".mcp.json" code=docs::MCP_CONFIG />
                </div>
            </div>
        </section>
    }
    .into_any()
}
