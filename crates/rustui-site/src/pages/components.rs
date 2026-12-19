//! Planche des composants et page de chaque catégorie.

use super::previews::preview;
use super::{Component, Heading, Missing, REGISTRY, Snippet, example_count, number, plural};
use crate::Island;
use crate::catalog::{self, Category, FAMILIES};
use crate::chrome::ButtonLink;
use crate::demo::prerendered;
use crate::lang::{Route, t};
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Propriétés communes à presque tous les composants, expliquées une fois pour toutes.
const SHARED: [&str; 3] = ["class", "children", "data_slot"];

/// Numéro de l'exemple le plus parlant de chaque catégorie, pour la planche.
fn cover(slug: &str) -> String {
    let number = match slug {
        "button" => 14,
        "button-group" => 12,
        "toggle" => 2,
        "toggle-group" => 7,
        "kbd" => 2,
        "input" => 2,
        "input-group" => 13,
        "textarea" => 3,
        "checkbox" => 5,
        "radio-group" => 3,
        "switch" => 2,
        "label" => 5,
        "field" => 2,
        "badge" => 18,
        "avatar" => 21,
        "icon-tile" => 4,
        "card" => 4,
        "item" => 2,
        "separator" => 5,
        "breadcrumb" => 5,
        "alert" => 6,
        "trace" => 19,
        "stepper" => 5,
        "slider" => 6,
        "scroll-area" => 3,
        "rating" => 3,
        "spinner" => 2,
        "empty" => 4,
        "bubble" => 3,
        "marker" => 2,
        _ => 1,
    };
    format!("c-{slug}-{number}")
}

/// Cadrage de la vignette : les petits composants sont agrandis, les grands montrent leur partie haute.
fn framing(slug: &str) -> &'static str {
    match slug {
        "button" | "button-group" | "toggle" | "toggle-group" | "kbd" | "badge" | "breadcrumb" => {
            "flex w-full min-w-0 items-center justify-center [zoom:1.2]"
        }
        "field" | "timeline" | "tabs" | "message" | "bubble" | "stepper" | "trace" | "scrollspy" | "resizable" => {
            "flex w-full min-w-0 items-start justify-center self-start [zoom:0.8]"
        }
        "card" | "aspect-ratio" | "empty" | "frame" | "table" => {
            "flex w-full min-w-0 items-center justify-center [zoom:0.72]"
        }
        "dialog" | "alert-dialog" | "command" | "menubar" | "navigation-menu" => {
            "flex w-full min-w-0 items-center justify-center [zoom:0.85]"
        }
        _ => "flex w-full min-w-0 items-center justify-center",
    }
}

/// Début du nom des composants d'une catégorie.
fn pascal(slug: &str) -> String {
    match slug {
        "input-otp" => return "InputOTP".to_string(),
        "sonner" => return "Toaster".to_string(),
        // Les pièces sont au singulier : `FilterMenu`, `FilterChip`.
        "filters" => return "Filter".to_string(),
        _ => {}
    }
    slug.split('-').map(|word| word[..1].to_uppercase() + &word[1..]).collect()
}

/// Composants d'une catégorie : ceux dont le nom commence par le sien, sans empiéter sur une catégorie plus précise.
pub(super) fn components_of(category: &Category) -> Vec<&'static Component> {
    let prefix = pascal(category.slug);
    let longer: Vec<_> =
        catalog::categories().map(|c| pascal(c.slug)).filter(|p| *p != prefix && p.starts_with(&prefix)).collect();
    REGISTRY
        .components
        .iter()
        .filter(|c| {
            let name = c.name.strip_prefix("Shadcn").unwrap_or(&c.name);
            let is_guest = match category.slug {
                "scroll-area" => name == "ScrollBar",
                "chart" => c.file.contains("/chart/"),
                "sonner" => name.starts_with("Toast"),
                "file-upload" => name == "use_file_upload",
                "emoji-picker" => name == "use_emoji_picker_data",
                "tree" => name == "use_tree",
                "message-scroller" => name.starts_with("use_message_"),
                _ => false,
            };
            is_guest || name.starts_with(&prefix) && !longer.iter().any(|p| name.starts_with(p.as_str()))
        })
        .collect()
}

/// Catégories d'origine sans aucun exemple porté, avec leur nombre d'exemples.
fn upcoming() -> Vec<(&'static str, usize)> {
    let mut list: Vec<(&str, usize)> = Vec::new();
    for m in REGISTRY.missing.iter().filter(|m| catalog::category(&m.category).is_none()) {
        match list.iter_mut().find(|(name, _)| *name == m.category) {
            Some((_, n)) => *n += 1,
            None => list.push((&m.category, 1)),
        }
    }
    list
}

pub fn index() -> AnyView {
    let about = t(
        "{n} examples to try and copy, in every style. Click a title to open the family.",
        "{n} exemples à essayer et à copier, dans tous les styles. Un clic sur un titre ouvre la famille.",
    )
    .replace("{n}", &number(REGISTRY.examples.len()));
    view! {
        <div class="flex flex-col gap-14">
            <Heading title=t("Components", "Composants") about=about />
            {FAMILIES
                .iter()
                .map(|family| {
                    view! {
                        <section class="flex flex-col gap-5">
                            <h2 class="text-xl font-semibold tracking-tight">{family.name.get()}</h2>
                            <ul class="grid grid-cols-1 gap-x-6 gap-y-8 sm:grid-cols-2 xl:grid-cols-3">
                                {family.categories.iter().map(tile).collect_view()}
                            </ul>
                        </section>
                    }
                })
                .collect_view()}
            <section id="a-porter" class="flex flex-col gap-5">
                <div class="flex flex-col gap-2">
                    <h2 class="text-xl font-semibold tracking-tight">{t("Not ported yet", "Pas encore portés")}</h2>
                    <p class="text-muted-foreground max-w-[62ch] leading-relaxed">
                        {t("These components exist in ReUI, but not here. The number is how many examples remain.", "Ces composants existent dans ReUI, mais pas ici. Le nombre donne les exemples à traduire.")}
                    </p>
                </div>
                <ul class="grid grid-cols-2 gap-x-8 sm:grid-cols-3 xl:grid-cols-4">
                    {upcoming()
                        .into_iter()
                        .map(|(slug, n)| {
                            view! {
                                <li class="text-muted-foreground flex items-baseline justify-between gap-3 border-b py-2 text-sm">
                                    <span lang="en">{slug}</span>
                                    <span>{n}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </section>
        </div>
    }
    .into_any()
}

fn tile(category: &'static Category) -> impl IntoView {
    let class = framing(category.slug);
    let picture = match preview(category.slug) {
        Some(surface) => view! { <div class=class>{surface()}</div> }.into_any(),
        None => view! { <div class=class inner_html=prerendered(&cover(category.slug)) /> }.into_any(),
    };
    view! {
        <li class="group relative flex flex-col gap-3">
            <div
                inert
                aria-hidden="true"
                class="bg-background group-hover:border-foreground/30 relative flex h-52 items-center justify-center overflow-hidden rounded-xl border p-5 transition-colors"
            >
                {picture}
            </div>
            <div>
                <div class="flex items-baseline justify-between gap-3">
                    <h3 class="font-medium">
                        <a
                            href=catalog::page(category.slug)
                            class="underline-offset-4 group-hover:underline after:absolute after:inset-0 after:rounded-xl"
                        >
                            {category.name}
                        </a>
                    </h3>
                    <span class="text-muted-foreground text-sm">
                        {plural(example_count(category.slug), t("example", "exemple"), t("examples", "exemples"))}
                    </span>
                </div>
                <p class="text-muted-foreground mt-1 text-sm leading-relaxed">{category.about.get()}</p>
            </div>
        </li>
    }
}

pub fn page(category: &'static Category) -> AnyView {
    let missing: Vec<_> = REGISTRY.missing.iter().filter(|m| m.category == category.slug).collect();
    let components = components_of(category);
    let names: Vec<_> = components.iter().map(|c| c.name.as_str()).filter(|n| !n.starts_with("Shadcn")).collect();
    let has_twin = names.len() < components.len();
    let family =
        FAMILIES.iter().find(|f| f.categories.iter().any(|c| c.slug == category.slug)).map_or("", |f| f.name.get());
    let to_port = missing.len();
    view! {
        <div class="flex flex-col gap-12">
            <div class="flex flex-col gap-6">
                <Breadcrumb>
                    <BreadcrumbList>
                        <BreadcrumbItem>
                            <BreadcrumbLink render=As::a().attr("href", Route::Components.href())>{t("Components", "Composants")}</BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>{family}</BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage>{category.name}</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
                <Heading title=category.name about=category.about.get() />
                <nav aria-label=t("On this page", "Dans cette page") class="flex flex-wrap items-center gap-x-5 gap-y-2 text-sm">
                    <a href="#exemples" class="lien">{plural(example_count(category.slug), t("example", "exemple"), t("examples", "exemples"))}</a>
                    {(!names.is_empty()).then(|| view! { <a href="#proprietes" class="lien">{t("Properties", "Propriétés")}</a> })}
                    {(to_port > 0).then(|| view! { <a href="#manquants" class="lien">{format!("{to_port} {}", t("to port", "à porter"))}</a> })}
                </nav>
                {(!names.is_empty()).then(|| view! { <Snippet id="import" place="Import" code=import(&names) /> })}
                {has_twin.then(|| twin_note(category))}
            </div>
            <section id=t("examples", "exemples") aria-labelledby="titre-exemples" class="flex flex-col gap-5">
                <h2 id="titre-exemples" class="text-2xl font-semibold tracking-tight">{t("Examples", "Exemples")}</h2>
                <div class="grid grid-flow-dense grid-cols-[minmax(0,1fr)] gap-5 xl:grid-cols-2">
                    {REGISTRY
                        .examples
                        .iter()
                        .filter(|e| e.category == category.slug)
                        .map(|e| {
                            // Les flèches de ce carrousel dépassent de l'image : à mi-largeur, le cadre les couperait.
                            let wide = e.wide || e.id == "c-carousel-8" || category.slug == "sidebar";
                            // Un exemple dont le code est ouvert prend toute la largeur.
                            let class = if wide { "min-w-0 xl:col-span-2" } else { "min-w-0 xl:has-[pre]:col-span-2" };
                            view! { <Island name="demo" arg=e.id.clone() id=e.id.clone() class=class /> }
                        })
                        .collect_view()}
                </div>
            </section>
            {(!components.is_empty()).then(|| properties(&components))}
            {(to_port > 0).then(|| not_ported(&missing))}
            {neighbours(category)}
            <Island name="toasts" class="absolute" />
        </div>
    }
    .into_any()
}

/// Import présenté comme le ferait rustfmt.
fn import(names: &[&str]) -> String {
    const WIDTH: usize = 72;
    let line = names.join(", ");
    if names.len() == 1 {
        return format!("use rustui::{line};");
    }
    if line.len() <= WIDTH {
        return format!("use rustui::{{{line}}};");
    }
    let mut lines = vec![String::new()];
    for name in names {
        if lines.last().is_some_and(|l| l.len() + name.len() > WIDTH) {
            lines.push(String::new());
        }
        if let Some(last) = lines.last_mut() {
            last.push_str(&format!("{name}, "));
        }
    }
    let body: String = lines.iter().map(|l| format!("    {}\n", l.trim_end())).collect();
    format!("use rustui::{{\n{body}}};")
}

/// ReUI et shadcn/ui ont chacun leur version de ce composant.
fn twin_note(category: &Category) -> impl IntoView + use<> {
    let name = pascal(category.slug);
    view! {
        <div class="prose text-muted-foreground">
            <p>
                <code>{name.clone()}</code> {t(" is the ReUI version. The shadcn/ui one is called ", " est la version de ReUI. Celle de shadcn/ui s'appelle ")}
                <code>{format!("Shadcn{name}")}</code> "."
            </p>
        </div>
    }
}

fn properties(components: &[&'static Component]) -> impl IntoView + use<> {
    let (documented, plain): (Vec<&Component>, Vec<&Component>) =
        components.iter().partition(|c| c.props.iter().any(|p| !SHARED.contains(&p.name.as_str())));
    view! {
        <section id="proprietes" aria-labelledby="titre-proprietes" class="flex flex-col gap-5">
            <div class="flex flex-col gap-2">
                <h2 id="titre-proprietes" class="text-2xl font-semibold tracking-tight">{t("Properties", "Propriétés")}</h2>
                <div class="prose text-muted-foreground">
                    <p>
                        {t("All accept ", "Tous acceptent ")} <code>"class"</code> {t(" and HTML attributes written ", " et les attributs HTML sous la forme ")}
                        <code>"attr:nom=…"</code> {t(". The types ", ". Les types ")} <code>"MaybeProp"</code> {t(" and ", " et ")} <code>"Signal"</code>
                        {t(" take a plain value or a signal.", " reçoivent une valeur fixe ou un signal.")}
                    </p>
                </div>
            </div>
            {documented.into_iter().map(property_table).collect_view()}
            {(!plain.is_empty())
                .then(|| {
                    view! {
                        <div class="flex flex-col gap-3">
                            <p>{t("Without properties of their own:", "Sans propriété particulière :")}</p>
                            <ul class="flex flex-wrap gap-2">
                                {plain
                                    .iter()
                                    .map(|c| {
                                        view! { <li class="bg-muted rounded px-1.5 py-0.5 font-mono text-[0.8125rem]">{c.name.as_str()}</li> }
                                    })
                                    .collect_view()}
                            </ul>
                        </div>
                    }
                })}
        </section>
    }
}

fn property_table(component: &'static Component) -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Sm>
            <FrameHeader>
                <FrameTitle>
                    <h3 class="font-mono text-sm">{component.name.as_str()}</h3>
                </FrameTitle>
            </FrameHeader>
            <FramePanel class="overflow-hidden p-0!">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead class="w-48 pl-4">{t("Property", "Propriété")}</TableHead>
                            <TableHead class="pr-4">{t("Type and values", "Type et valeurs")}</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {component
                            .props
                            .iter()
                            .filter(|p| !SHARED.contains(&p.name.as_str()))
                            .map(|p| {
                                let values: Vec<_> = p.values.iter().map(|v| v.rsplit("::").next().unwrap_or(v)).collect();
                                view! {
                                    <TableRow>
                                        <TableCell class="pl-4 align-top font-mono text-[0.8125rem]">{p.name.as_str()}</TableCell>
                                        <TableCell class="pr-4 whitespace-normal">
                                            <code class="font-mono text-[0.8125rem] break-words">
                                                {p.ty.replace("&'static str", "&str")}
                                            </code>
                                            {(!values.is_empty())
                                                .then(|| {
                                                    view! {
                                                        <p class="text-muted-foreground mt-1 max-w-[62ch] text-sm leading-relaxed">
                                                            {values.join(", ")}
                                                        </p>
                                                    }
                                                })}
                                            {(!p.doc.is_empty())
                                                .then(|| {
                                                    view! {
                                                        <p
                                                            class="mt-1 max-w-[62ch] text-sm leading-relaxed"
                                                            inner_html=prose(t(&p.doc_en, &p.doc))
                                                        />
                                                    }
                                                })}
                                        </TableCell>
                                    </TableRow>
                                }
                            })
                            .collect_view()}
                    </TableBody>
                </Table>
            </FramePanel>
        </Frame>
    }
}

/// Commentaire Rust en HTML : le code entre accents graves, les liens vers un type réduits à son nom.
fn prose(doc: &str) -> String {
    let safe = doc.replace('&', "&amp;").replace('<', "&lt;").replace("[`", "`").replace("`]", "`");
    let code = |(i, part): (usize, &str)| if i % 2 == 1 { format!("<code>{part}</code>") } else { part.to_string() };
    safe.split('`').enumerate().map(code).collect()
}

fn not_ported(missing: &[&'static Missing]) -> impl IntoView + use<> {
    view! {
        <section id="manquants" aria-labelledby="titre-manquants" class="flex flex-col gap-4">
            <h2 id="titre-manquants" class="text-2xl font-semibold tracking-tight">{t("To port", "À porter")}</h2>
            <p class="text-muted-foreground max-w-[62ch] leading-relaxed">
                {t("These ReUI examples need a component or logic that does not exist here yet.", "Ces exemples de ReUI demandent un composant ou une logique qui n'existe pas encore ici.")}
            </p>
            <ul lang="en" class="text-muted-foreground grid gap-x-8 text-sm sm:grid-cols-2">
                {missing.iter().map(|m| view! { <li class="border-b py-2">{m.title.trim_end_matches('.')}</li> }).collect_view()}
            </ul>
        </section>
    }
}

fn neighbours(category: &Category) -> impl IntoView + use<> {
    let all: Vec<_> = catalog::categories().collect();
    let here = all.iter().position(|c| c.slug == category.slug).unwrap_or_default();
    let previous = here.checked_sub(1).map(|i| all[i]);
    let next = all.get(here + 1).copied();
    view! {
        <nav aria-label=t("Previous and next component", "Composant précédent et suivant") class="flex justify-between gap-4 border-t pt-6">
            {previous
                .map(|c| {
                    view! {
                        <ButtonLink href=catalog::page(c.slug) variant=ButtonVariant::Outline>
                            <Icon icon=lucide::CHEVRON_LEFT_ICON />
                            {c.name}
                        </ButtonLink>
                    }
                })}
            {next
                .map(|c| {
                    view! {
                        <ButtonLink href=catalog::page(c.slug) variant=ButtonVariant::Outline class="ml-auto">
                            {c.name}
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                        </ButtonLink>
                    }
                })}
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_composant_a_une_seule_page() {
        for component in REGISTRY.components.iter().filter(|c| c.name != "Icon") {
            let homes =
                catalog::categories().filter(|c| components_of(c).iter().any(|x| x.name == component.name)).count();
            assert_eq!(homes, 1, "{}", component.name);
        }
    }

    #[test]
    fn les_commentaires_rust_deviennent_du_html() {
        assert_eq!(
            prose("À donner à [`Content`], si `a < b`."),
            "À donner à <code>Content</code>, si <code>a &lt; b</code>."
        );
    }

    #[test]
    fn chaque_vignette_existe() {
        for c in catalog::categories().filter(|c| preview(c.slug).is_none()) {
            assert!(rustui_examples::EXAMPLES.iter().any(|(id, ..)| *id == cover(c.slug)), "{}", cover(c.slug));
        }
    }
}
