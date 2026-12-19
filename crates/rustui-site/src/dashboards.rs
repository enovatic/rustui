//! Les tableaux de bord prêts à l'emploi : textes et familles de composants employées.

use crate::catalog;
use crate::lang::{BASE, Route, Text, lang, t};
use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

pub struct Screen {
    pub slug: &'static str,
    pub name: Text,
    pub about: Text,
    /// Ce que l'on peut y faire.
    pub actions: &'static [Text],
    /// Familles de composants employées, dans l'ordre du catalogue.
    pub uses: &'static [&'static str],
}

const fn x(en: &'static str, fr: &'static str) -> Text {
    Text { en, fr }
}

pub static SCREENS: &[Screen] = &[
    Screen {
        slug: "sales",
        name: x("Store sales", "Ventes d'une boutique"),
        about: x(
            "Sales compared with the same weekdays last year, orders to ship and stock to reorder.",
            "Les ventes comparées aux mêmes jours de l'an dernier, les commandes à expédier et le stock à renouveler.",
        ),
        actions: &[
            x(
                "Pick a figure to plot it over 7, 30 or 90 days",
                "Choisir un chiffre pour le tracer sur 7, 30 ou 90 jours",
            ),
            x("Search, sort and page through the orders", "Chercher, trier et parcourir les commandes"),
            x("Open an order, mark it as shipped, undo", "Ouvrir une commande, la marquer comme expédiée, annuler"),
        ],
        uses: &[
            "button",
            "toggle-group",
            "input-group",
            "sheet",
            "badge",
            "avatar",
            "card",
            "item",
            "data-grid",
            "chart",
            "tabs",
            "sidebar",
            "sonner",
            "progress",
        ],
    },
    Screen {
        slug: "clinic",
        name: x("Clinic schedule", "Planning d'un cabinet"),
        about: x(
            "A day of appointments, one column per practitioner, with the waiting room and the patients who want to come sooner.",
            "Une journée de rendez-vous, une colonne par praticien, avec la salle d'attente et les patients qui voudraient venir plus tôt.",
        ),
        actions: &[
            x(
                "Move an appointment: a slot already taken is refused",
                "Déplacer un rendez-vous : une place déjà prise est refusée",
            ),
            x(
                "Follow a patient from arrival to the end of the session",
                "Suivre un patient de son arrivée à la fin de la séance",
            ),
            x(
                "Give the first free slot to someone who is waiting for one",
                "Donner la première place libre à qui en attend une",
            ),
        ],
        uses: &[
            "button",
            "input",
            "select",
            "field",
            "dialog",
            "sheet",
            "event-calendar",
            "alert",
            "sonner",
            "progress",
        ],
    },
    Screen {
        slug: "project",
        name: x("Project planning", "Planning de projet"),
        about: x(
            "One list of tasks seen as a schedule and as a board, with the workload of each person.",
            "Une même liste de tâches vue en planning et en tableau, avec la charge de chaque personne.",
        ),
        actions: &[
            x("Move and stretch tasks on the schedule", "Déplacer et étirer les tâches sur le planning"),
            x("Drag cards from one column to another", "Faire passer les cartes d'une colonne à l'autre"),
            x("Select a person to see only their tasks", "Choisir une personne pour ne voir que ses tâches"),
        ],
        uses: &[
            "button", "input", "select", "slider", "field", "dialog", "badge", "avatar", "card", "kanban", "gantt",
            "timeline", "tabs", "progress",
        ],
    },
    Screen {
        slug: "support",
        name: x("Customer support", "Support client"),
        about: x(
            "The queue, the conversation and the customer's file, in three panes that resize.",
            "La file d'attente, la conversation et la fiche du client, dans trois volets redimensionnables.",
        ),
        actions: &[
            x(
                "Reply, insert a saved reply, leave an internal note",
                "Répondre, insérer une réponse type, laisser une note interne",
            ),
            x("Solve a ticket and bring it back", "Clore une demande et la rouvrir"),
            x("On a phone, one pane at a time", "Sur téléphone, un volet à la fois"),
        ],
        uses: &[
            "button",
            "kbd",
            "input-group",
            "select",
            "switch",
            "label",
            "field",
            "dropdown-menu",
            "sheet",
            "badge",
            "avatar",
            "chart",
            "resizable",
            "separator",
            "tabs",
            "sonner",
            "message",
            "message-scroller",
            "bubble",
        ],
    },
    Screen {
        slug: "operations",
        name: x("Service monitoring", "Suivi des services"),
        about: x(
            "Ninety days of availability, live latency, the log and the incident in progress.",
            "Quatre-vingt-dix jours de disponibilité, la latence en direct, le journal et l'incident en cours.",
        ),
        actions: &[
            x("Pause the live readings to look closer", "Suspendre les mesures en direct pour les examiner"),
            x("Filter the log by service and severity", "Filtrer le journal par service et par gravité"),
            x("Follow the incident and act on it", "Suivre l'incident et intervenir"),
        ],
        uses: &["button", "switch", "label", "badge", "card", "table", "chart", "timeline", "sonner"],
    },
    Screen {
        slug: "treasury",
        name: x("Cash flow", "Trésorerie"),
        about: x(
            "Account balances and an eight-week forecast that changes with the invoices you approve.",
            "Les soldes des comptes et une prévision à huit semaines qui dépend des factures validées.",
        ),
        actions: &[
            x("Approve or postpone several invoices at once", "Valider ou reporter plusieurs factures d'un coup"),
            x(
                "See at once whether cash stays above the floor",
                "Voir aussitôt si la trésorerie reste au-dessus du seuil",
            ),
            x("Export the invoices as CSV", "Exporter les factures en CSV"),
        ],
        uses: &["button", "badge", "card", "data-grid", "chart", "sonner", "progress"],
    },
];

pub fn screen(slug: &str) -> Option<&'static Screen> {
    SCREENS.iter().find(|screen| screen.slug == slug)
}

/// Page autonome du tableau de bord, sans le cadre du site.
pub fn preview(slug: &str) -> String {
    format!("{BASE}/preview/{}/{slug}/", lang().code())
}

/// Capture du tableau de bord, claire ou sombre selon le thème de la page.
#[component]
pub fn Picture(
    slug: &'static str,
    /// Version étroite, telle qu'un téléphone l'affiche.
    #[prop(optional)]
    phone: bool,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let alt = screen(slug).map(|s| s.name.get()).unwrap_or_default();
    let (form, width, height) = if phone { ("phone", "780", "1360") } else { ("desktop", "1440", "900") };
    let image = move |theme: &str, hidden: &str| {
        view! {
            <img
                src=format!("{BASE}/shots/{}-{slug}-{form}-{theme}.webp", lang().code())
                alt=alt
                width=width
                height=height
                loading="lazy"
                class=tw_merge(&format!("h-auto w-full {hidden} {class}"))
            />
        }
    };
    view! {
        {image("light", "dark:hidden")}
        {image("dark", "hidden dark:block")}
    }
}

/// Familles employées, en liens vers leur page.
#[component]
pub fn Uses(screen: &'static Screen) -> impl IntoView {
    view! {
        <ul class="flex flex-wrap gap-x-4 gap-y-1.5">
            {screen
                .uses
                .iter()
                .filter_map(|slug| catalog::category(slug))
                .map(|c| view! { <li><a href=catalog::page(c.slug) class="lien">{c.name}</a></li> })
                .collect_view()}
        </ul>
    }
}

/// Les écrans, vivants, dans un cadre de la page d'accueil.
#[component]
pub fn Showcase() -> impl IntoView {
    let chosen = RwSignal::new(SCREENS[0].slug.to_string());
    let current = move || screen(&chosen.get()).unwrap_or(&SCREENS[0]);
    view! {
        <div class="flex flex-col gap-5">
            <Tabs value=chosen on_value_change=Callback::new(move |slug| chosen.set(slug)) class="dark text-foreground">
                <TabsList variant=TabsListVariant::Line class="h-auto! max-w-full justify-start gap-x-1 max-md:flex-wrap" attr:aria-label=t("Dashboards", "Tableaux de bord")>
                    {SCREENS
                        .iter()
                        .map(|s| {
                            view! {
                                <TabsTrigger value=s.slug class="text-foreground/75 aria-selected:text-foreground after:bg-ocre! h-9 flex-none px-2.5 text-[0.9375rem]">
                                    {s.name.get()}
                                </TabsTrigger>
                            }
                        })
                        .collect_view()}
                </TabsList>
            </Tabs>
            <div class="bg-background overflow-hidden rounded-xl border shadow-[0_24px_48px_-24px_rgb(0_20_40/0.45)] max-md:hidden">
                <iframe
                    src=move || preview(current().slug)
                    title=move || current().name.get()
                    {..custom_attribute("loading", "lazy")}
                    class="block h-[min(50rem,78dvh)] min-h-136 w-full"
                ></iframe>
            </div>
            <a
                href=move || preview(current().slug)
                class="bg-background block max-h-120 overflow-hidden rounded-xl border md:hidden"
            >
                {move || view! { <Picture slug=current().slug phone=true /> }}
            </a>
            <div class="grid gap-x-12 gap-y-4 pt-3 lg:grid-cols-12">
                <div class="flex flex-col gap-3 lg:col-span-5">
                    <p class="text-lg leading-snug text-pretty">{move || current().about.get()}</p>
                    <p class="flex flex-wrap gap-x-5 gap-y-1">
                        <a href=move || Route::Dashboard(current().slug).href() class="lien font-medium">
                            {t("Read its code", "Lire son code")}
                        </a>
                        <a href=move || preview(current().slug) target="_blank" class="lien font-medium">
                            {t("Open full screen", "Ouvrir en plein écran")}
                        </a>
                    </p>
                </div>
                <div class="flex flex-col gap-2 lg:col-span-7">
                    <p class="font-medium">{t("Components used", "Composants employés")}</p>
                    {move || view! { <Uses screen=current() /> }}
                </div>
            </div>
        </div>
    }
}

/// Largeurs d'essai d'un aperçu : nom, largeur en pixels, icône.
const WIDTHS: [(&str, Text, Option<u32>); 3] = [
    ("desktop", x("Computer", "Ordinateur"), None),
    ("tablet", x("Tablet", "Tablette"), Some(820)),
    ("phone", x("Phone", "Téléphone"), Some(390)),
];

/// Aperçu vivant d'un tableau de bord, à essayer en plusieurs largeurs.
#[component]
pub fn Preview(slug: String) -> impl IntoView {
    let screen = screen(&slug).unwrap_or(&SCREENS[0]);
    let chosen = RwSignal::new("desktop".to_string());
    let width = move || {
        let pixels = WIDTHS.iter().find(|(name, ..)| *name == chosen.get()).and_then(|(.., pixels)| *pixels);
        pixels.map(|pixels| format!("{pixels}px"))
    };
    let icon = |name: &str| match name {
        "desktop" => lucide::MONITOR_ICON,
        "tablet" => lucide::TABLET_ICON,
        _ => lucide::SMARTPHONE_ICON,
    };
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <ToggleGroup
                    variant=ToggleVariant::Outline
                    class="max-md:hidden"
                    attr:aria-label=t("Preview width", "Largeur de l'aperçu")
                    value=Signal::derive(move || Some(vec![chosen.get()]))
                    on_value_change=Callback::new(move |picked: Vec<String>| {
                        if let Some(name) = picked.into_iter().next() {
                            chosen.set(name);
                        }
                    })
                >
                    {WIDTHS
                        .iter()
                        .map(|(name, label, _)| {
                            view! {
                                <ToggleGroupItem value=*name>
                                    <Icon icon=icon(name) />
                                    {label.get()}
                                </ToggleGroupItem>
                            }
                        })
                        .collect_view()}
                </ToggleGroup>
                <a href=preview(screen.slug) target="_blank" class="lien font-medium">
                    {t("Open full screen", "Ouvrir en plein écran")}
                </a>
            </div>
            <div class="bg-muted rounded-xl border max-md:hidden">
                <iframe
                    src=preview(screen.slug)
                    title=screen.name.get()
                    {..custom_attribute("loading", "lazy")}
                    class="bg-background mx-auto block h-[min(54rem,84dvh)] min-h-136 w-full max-w-full rounded-[calc(var(--radius-xl)-1px)] transition-[width] duration-300 ease-out motion-reduce:transition-none"
                    style:width=width
                ></iframe>
            </div>
            <a href=preview(screen.slug) class="block overflow-hidden rounded-xl border md:hidden">
                <Picture slug=screen.slug phone=true />
            </a>
        </div>
    }
}
