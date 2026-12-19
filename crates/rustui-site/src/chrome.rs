//! Cadre interactif du site : recherche, style, thème et navigation.

use crate::browser::{self, STYLES};
use crate::catalog::{self, FAMILIES, matches};
use crate::dashboards::SCREENS;
use crate::lang::{Route, t};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use rustui::icons::lucide;
use rustui::*;

const MAX_EXAMPLES: usize = 12;

/// Lien qui a l'apparence d'un bouton, sans en prendre le rôle.
#[component]
pub fn ButtonLink(
    #[prop(into)] href: String,
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(into, optional)] class: String,
    #[prop(optional)] current: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <a
            href=href
            data-slot="button"
            aria-current=current.then_some("page")
            class=tw_merge(&format!("{} {class}", button_variants(Some(variant), Some(size))))
        >
            {children()}
        </a>
    }
}

#[component]
pub fn Toolbar() -> impl IntoView {
    let style = browser::style();
    let dark = browser::dark();
    Effect::new(|_| browser::adopt_preferences());
    let label = {
        let dark = dark.clone();
        move || {
            if dark.get() {
                t("Switch to light theme", "Passer au thème clair")
            } else {
                t("Switch to dark theme", "Passer au thème sombre")
            }
        }
    };
    view! {
        <div class="flex items-center gap-1.5">
            <Search />
            <NativeSelect
                size=NativeSelectSize::Sm
                class="w-24 max-sm:hidden"
                value=Signal::derive(move || Some(style.get()))
                attr:aria-label=t("Visual style of the site", "Style visuel du site")
                on:change=|ev| browser::choose_style(event_target_value(&ev))
            >
                {STYLES.iter().map(|s| view! { <NativeSelectOption value=s.slug>{s.name}</NativeSelectOption> }).collect_view()}
            </NativeSelect>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=label
                on:click=move |_| browser::choose_dark(!browser::dark().get_untracked())
            >
                {move || if dark.get() { view! { <Icon icon=lucide::SUN_ICON /> } } else { view! { <Icon icon=lucide::MOON_ICON /> } }}
            </Button>
        </div>
    }
}

/// Palette de recherche : pages, composants et exemples. S'ouvre aussi avec Ctrl+K et « / ».
#[component]
fn Search() -> impl IntoView {
    let open = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    Effect::new(move |_| {
        let listener = window_event_listener(leptos::ev::keydown, move |ev| {
            let typing = document()
                .active_element()
                .is_some_and(|el| el.matches("input, textarea, select, [contenteditable]").unwrap_or(false));
            let palette =
                ev.key().eq_ignore_ascii_case("k") && (ev.ctrl_key() || ev.meta_key()) && !ev.default_prevented();
            let slash = ev.key() == "/" && !typing && !ev.ctrl_key() && !ev.meta_key() && !ev.alt_key();
            if palette || slash {
                ev.prevent_default();
                open.set(true);
            }
        });
        on_cleanup(move || listener.remove());
    });
    view! {
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Sm
            class="text-foreground/80 min-w-44 justify-start font-normal max-lg:hidden"
            on:click=move |_| open.set(true)
        >
            <Icon icon=lucide::SEARCH_ICON />
            {t("Search", "Chercher")}
            <Kbd class="text-foreground/80 ml-auto bg-white/12!">"Ctrl K"</Kbd>
        </Button>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            class="lg:hidden"
            attr:aria-label=t("Search", "Chercher")
            on:click=move |_| open.set(true)
        >
            <Icon icon=lucide::SEARCH_ICON />
        </Button>
        <CommandDialog
            open=open
            on_open_change=Callback::new(move |now| {
                open.set(now);
                if !now {
                    query.set(String::new());
                }
            })
            class="sm:max-w-xl"
            title=t("Search the site", "Chercher dans le site")
            description=t("Pages, components and examples", "Pages, composants et exemples")
        >
            <Command should_filter=false>
                <CommandInput
                    attr:placeholder=t("A component, an example, a dashboard", "Un composant, un exemple, un tableau de bord")
                    on_value_change=Callback::new(move |text| query.set(text))
                />
                <CommandList class="max-h-[min(26rem,60dvh)]">
                    <CommandEmpty>{move || not_found(&query.get())}</CommandEmpty>
                    {move || results(&query.get())}
                </CommandList>
            </Command>
        </CommandDialog>
    }
}

fn not_found(query: &str) -> String {
    format!("{} « {} »", t("Nothing found for", "Rien pour"), query.trim())
}

/// Ligne de la palette ; la choisir ouvre la page.
fn hit(href: String, text: &'static str, detail: &'static str) -> impl IntoView {
    let go = href.clone();
    view! {
        <CommandItem
            // La coche d'un choix n'a pas de sens ici, et elle prendrait la place du détail.
            class="[&>svg]:hidden"
            value=href
            on_select=Callback::new(move |_| {
                let _ = window().location().set_href(&go);
            })
        >
            <span class="min-w-0 truncate">{text}</span>
            <span class="text-muted-foreground ml-auto shrink-0 pl-4 text-xs">{detail}</span>
        </CommandItem>
    }
}

fn results(query: &str) -> impl IntoView + use<> {
    let empty = query.trim().is_empty();
    let sections: Vec<_> = if empty {
        crate::SECTIONS.iter().collect()
    } else {
        crate::SECTIONS.iter().filter(|(_, name)| matches(query, name.get())).collect()
    };
    let screens: Vec<_> =
        SCREENS.iter().filter(|s| empty || matches(query, &format!("{} {}", s.name.get(), s.about.get()))).collect();
    let categories: Vec<_> = catalog::categories()
        .filter(|c| !empty && matches(query, &format!("{} {} {}", c.slug, c.name, c.about.get())))
        .collect();
    let examples: Vec<_> =
        catalog::titles().filter(|e| !empty && matches(query, &format!("{} {}", e.category, e.text))).collect();
    let more = examples.len().saturating_sub(MAX_EXAMPLES);
    view! {
        {(!sections.is_empty())
            .then(|| {
                view! {
                    <CommandGroup heading="Pages">
                        {sections.iter().map(|(route, name)| hit(route.href(), name.get(), "")).collect_view()}
                    </CommandGroup>
                }
            })}
        {(!screens.is_empty())
            .then(|| {
                view! {
                    <CommandGroup heading=t("Dashboards", "Tableaux de bord")>
                        {screens.iter().map(|s| hit(Route::Dashboard(s.slug).href(), s.name.get(), "")).collect_view()}
                    </CommandGroup>
                }
            })}
        {(!categories.is_empty())
            .then(|| {
                view! {
                    <CommandGroup heading=t("Components", "Composants")>
                        {categories.iter().map(|c| hit(catalog::page(c.slug), c.name, "")).collect_view()}
                    </CommandGroup>
                }
            })}
        {(!examples.is_empty())
            .then(|| {
                view! {
                    <CommandGroup heading=t("Examples", "Exemples")>
                        {examples
                            .iter()
                            .take(MAX_EXAMPLES)
                            .map(|e| {
                                let name = catalog::category(e.category).map_or(e.category, |c| c.name);
                                hit(format!("{}#{}", catalog::page(e.category), e.id()), e.text, name)
                            })
                            .collect_view()}
                    </CommandGroup>
                }
            })}
        {(more > 0)
            .then(|| {
                view! {
                    <p class="text-muted-foreground px-3 pt-1 pb-3 text-xs">
                        {format!("{more} {}", t("more examples: add a word to narrow them down.", "exemples de plus : ajoutez un mot pour préciser."))}
                    </p>
                }
            })}
    }
}

/// Menu des petits écrans.
#[component]
pub fn Menu(current: String) -> impl IntoView {
    let open = RwSignal::new(false);
    // Un lien vers un exemple de la page ouverte ne recharge rien : le panneau doit se retirer de lui-même.
    let follow = move |ev: leptos::ev::MouseEvent| {
        let target = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        if target.is_some_and(|el| el.closest("a").ok().flatten().is_some()) {
            open.set(false);
        }
    };
    let style = browser::style();
    let style = Signal::derive(move || Some(style.get()));
    view! {
        <Sheet open=open on_open_change=move |now| open.set(now)>
            <SheetTrigger
                class="lg:hidden"
                render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm)
                attr:aria-label="Menu"
            >
                <Icon icon=lucide::MENU_ICON />
            </SheetTrigger>
            <SheetContent side=Side::Left>
                <SheetHeader class="pb-0">
                    <SheetTitle>"RustUI"</SheetTitle>
                </SheetHeader>
                <div class="scrollbar min-h-0 flex-1 overflow-y-auto overscroll-contain px-4 pb-6" on:click=follow>
                    <ul class="mb-5 flex flex-col">
                        {crate::SECTIONS
                            .iter()
                            .map(|(route, name)| {
                                view! {
                                    <li>
                                        <ButtonLink href=route.href() variant=ButtonVariant::Ghost class="h-11 w-full justify-start text-base">
                                            {name.get()}
                                        </ButtonLink>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <label class="mb-6 flex items-center justify-between gap-4 px-2 sm:hidden">
                        <span class="text-sm font-medium">{t("Visual style", "Style visuel")}</span>
                        <NativeSelect value=style on:change=|ev| browser::choose_style(event_target_value(&ev))>
                            {STYLES
                                .iter()
                                .map(|s| view! { <NativeSelectOption value=s.slug>{s.name}</NativeSelectOption> })
                                .collect_view()}
                        </NativeSelect>
                    </label>
                    <Nav current=current.clone() />
                </div>
            </SheetContent>
        </Sheet>
    }
}

/// Liste des composants, par famille.
#[component]
pub fn Nav(current: String) -> impl IntoView {
    view! {
        <nav aria-label=t("Components", "Composants") class="flex flex-col gap-5">
            {FAMILIES
                .iter()
                .map(|family| {
                    view! {
                        <div>
                            <p class="mb-1 px-2 text-sm font-semibold">{family.name.get()}</p>
                            <ul>{family.categories.iter().map(|c| entry(c.slug, c.name, c.slug == current)).collect_view()}</ul>
                        </div>
                    }
                })
                .collect_view()}
        </nav>
    }
}

fn entry(slug: &'static str, text: &'static str, current: bool) -> impl IntoView {
    view! {
        <li>
            <ButtonLink
                href=catalog::page(slug)
                current=current
                variant=if current { ButtonVariant::Secondary } else { ButtonVariant::Ghost }
                size=ButtonSize::Sm
                class="pointer-coarse:h-10 w-full justify-start font-normal aria-[current=page]:font-medium"
            >
                {text}
            </ButtonLink>
        </li>
    }
}

/// Notifications envoyées par les exemples de la page.
#[component]
pub fn Toasts() -> impl IntoView {
    view! {
        <Toaster
            label="Notifications"
            close_label=t("Close the notification", "Fermer la notification")
        />
    }
}
