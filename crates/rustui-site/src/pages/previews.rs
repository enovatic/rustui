//! Vignettes des fenêtres et des menus. Une page pré-rendue ne contient que leur bouton : la surface ouverte est donc
//! dessinée ici, avec les classes de style des vrais composants.

use crate::lang::t;
use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

/// Surface ouverte d'une catégorie, ou `None` si l'un de ses exemples suffit.
pub fn preview(slug: &str) -> Option<fn() -> AnyView> {
    let view: fn() -> AnyView = match slug {
        "dialog" => dialog,
        "alert-dialog" => alert_dialog,
        "sheet" => sheet,
        "drawer" => drawer,
        "popover" => popover,
        "hover-card" => hover_card,
        "tooltip" => tooltip,
        "dropdown-menu" => dropdown_menu,
        "context-menu" => context_menu,
        "menubar" => menubar,
        "command" => command,
        "select" => select,
        "combobox" => combobox,
        "navigation-menu" => navigation_menu,
        "sonner" => sonner,
        _ => return None,
    };
    Some(view)
}

/// Bouton qui ouvre la surface, posé au-dessus d'elle.
fn opened_by(label: &'static str, surface: AnyView) -> AnyView {
    view! {
        <div class="flex flex-col items-center gap-1.5">
            <Button variant=ButtonVariant::Outline>{label}</Button>
            {surface}
        </div>
    }
    .into_any()
}

fn dialog() -> AnyView {
    view! {
        <div class="cn-dialog-content w-80 shadow-lg">
            <DialogHeader>
                <p class="cn-dialog-title cn-font-heading">{t("Rename project", "Renommer le projet")}</p>
                <p class="cn-dialog-description">{t("Existing links will redirect.", "Les liens existants seront redirigés.")}</p>
            </DialogHeader>
            <Input attr:value="tessel" />
            <div class="flex justify-end gap-2">
                <Button variant=ButtonVariant::Outline>{t("Cancel", "Annuler")}</Button>
                <Button>{t("Rename", "Renommer")}</Button>
            </div>
        </div>
    }
    .into_any()
}

fn alert_dialog() -> AnyView {
    view! {
        <div class="cn-dialog-content w-80 shadow-lg">
            <div class="flex flex-col gap-2">
                <p class="cn-dialog-title cn-font-heading">{t("Yank version 0.4.0?", "Retirer la version 0.4.0 ?")}</p>
                <p class="cn-dialog-description">{t("New projects will no longer be able to install it.", "Les nouveaux projets ne pourront plus l'installer.")}</p>
            </div>
            <div class="flex justify-end gap-2">
                <Button variant=ButtonVariant::Outline>{t("Cancel", "Annuler")}</Button>
                <Button variant=ButtonVariant::Destructive>{t("Yank", "Retirer")}</Button>
            </div>
        </div>
    }
    .into_any()
}

/// Page estompée derrière un panneau attaché à l'un de ses bords.
fn docked(panel: AnyView) -> AnyView {
    view! {
        <div class="absolute inset-0 overflow-hidden">
            <div class="bg-foreground/10 absolute inset-0"></div>
            {panel}
        </div>
    }
    .into_any()
}

fn sheet() -> AnyView {
    docked(
        view! {
            <div class="bg-popover text-popover-foreground absolute inset-y-0 right-0 flex w-3/5 flex-col gap-4 border-l p-4 text-sm shadow-lg">
                <div class="flex flex-col gap-1">
                    <p class="cn-sheet-title cn-font-heading">{t("Filters", "Filtres")}</p>
                    <p class="cn-sheet-description">{t("12 versions shown", "12 versions affichées")}</p>
                </div>
                <Label class="justify-between">{t("Stable versions", "Versions stables")} <Switch default_checked=true /></Label>
                <Label class="justify-between">{t("Yanked versions", "Versions retirées")} <Switch /></Label>
                <Button class="mt-auto">{t("Apply", "Appliquer")}</Button>
            </div>
        }
        .into_any(),
    )
}

fn drawer() -> AnyView {
    docked(
        view! {
            <div class="cn-drawer-popup absolute inset-x-6 bottom-0 flex flex-col gap-4 border-x p-4 pt-2 shadow-lg" data-swipe-direction="down">
                <div class="bg-muted-foreground/40 mx-auto h-1 w-10 rounded-full"></div>
                <div class="flex flex-col gap-1 text-center">
                    <p class="cn-drawer-title cn-font-heading">{t("Share tessel", "Partager tessel")}</p>
                    <p class="cn-drawer-description">{t("Anyone with the link can read the project.", "Toute personne qui a le lien peut lire le projet.")}</p>
                </div>
                <Button>{t("Copy link", "Copier le lien")}</Button>
            </div>
        }
        .into_any(),
    )
}

fn sonner() -> AnyView {
    let surface = "cn-toast bg-popover text-popover-foreground flex w-72 items-start gap-2.5 rounded-(--radius) border p-4 text-[13px] shadow-lg";
    view! {
        <div class="flex flex-col gap-2.5">
            <div class=surface>
                <Icon icon=lucide::CIRCLE_CHECK_ICON class="mt-0.5 size-4 shrink-0" />
                <p class="font-medium">{t("Version 0.4.1 published", "Version 0.4.1 publiée")}</p>
            </div>
            <div class=surface>
                <Icon icon=lucide::OCTAGON_XICON class="mt-0.5 size-4 shrink-0" />
                <div class="flex flex-col gap-0.5">
                    <p class="font-medium">{t("Upload interrupted", "Envoi interrompu")}</p>
                    <p class="text-muted-foreground">{t("The server did not answer within 30 seconds.", "Le serveur n'a pas répondu en 30 secondes.")}</p>
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn popover() -> AnyView {
    opened_by(
        "Dimensions",
        view! {
            <div class="cn-popover-content w-64">
                <PopoverHeader>
                    <p class="cn-popover-title">"Dimensions"</p>
                    <p class="cn-popover-description">{t("In pixels.", "En pixels.")}</p>
                </PopoverHeader>
                <div class="grid grid-cols-2 gap-2">
                    <Input attr:value="1280" />
                    <Input attr:value="720" />
                </div>
            </div>
        }
        .into_any(),
    )
}

fn hover_card() -> AnyView {
    view! {
        <div class="flex flex-col items-center gap-1.5">
            <span class="text-sm font-medium underline underline-offset-4">"@lea.morel"</span>
            <div class="cn-hover-card-content flex gap-3">
                <Avatar>
                    <AvatarFallback>"LM"</AvatarFallback>
                </Avatar>
                <div class="flex flex-col gap-1">
                    <p class="font-medium">"Léa Morel"</p>
                    <p class="text-muted-foreground">{t("Maintains tessel and tessel-macros.", "Maintient tessel et tessel-macros.")}</p>
                </div>
            </div>
        </div>
    }
    .into_any()
}

fn tooltip() -> AnyView {
    view! {
        <div class="flex flex-col items-center gap-2 [zoom:1.2]">
            <div class="cn-tooltip-content bg-foreground text-background w-fit">
                {t("Save", "Enregistrer")} <Kbd attr:data-slot="kbd">"Ctrl S"</Kbd>
            </div>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::SAVE_ICON />
            </Button>
        </div>
    }
    .into_any()
}

enum Row {
    Item(IconData, &'static str, &'static str),
    /// Ligne sous le pointeur.
    Active(IconData, &'static str, &'static str),
    Danger(IconData, &'static str),
    Line,
}

const ITEM: &str = "cn-dropdown-menu-item group/dropdown-menu-item relative flex items-center [&_svg]:shrink-0";

fn menu(class: &'static str, rows: impl IntoIterator<Item = Row>) -> AnyView {
    let row = |row: Row| match row {
        Row::Item(icon, label, keys) => view! {
            <div class=ITEM>
                <Icon icon=icon />
                {label}
                <span class="cn-dropdown-menu-shortcut">{keys}</span>
            </div>
        }
        .into_any(),
        Row::Active(icon, label, keys) => view! {
            <div class=tw_merge(&format!("{ITEM} bg-accent text-accent-foreground"))>
                <Icon icon=icon />
                {label}
                <span class="cn-dropdown-menu-shortcut">{keys}</span>
            </div>
        }
        .into_any(),
        Row::Danger(icon, label) => view! {
            <div class=ITEM data-variant="destructive">
                <Icon icon=icon />
                {label}
            </div>
        }
        .into_any(),
        Row::Line => view! { <div class="cn-dropdown-menu-separator"></div> }.into_any(),
    };
    view! { <div class=tw_merge(&format!("cn-dropdown-menu-content {class}"))>{rows.into_iter().map(row).collect_view()}</div> }.into_any()
}

fn dropdown_menu() -> AnyView {
    opened_by(
        "Actions",
        menu(
            "w-52",
            [
                Row::Active(lucide::PENCIL_ICON, t("Rename", "Renommer"), "F2"),
                Row::Item(lucide::COPY_ICON, t("Duplicate", "Dupliquer"), "Ctrl D"),
                Row::Line,
                Row::Danger(lucide::TRASH2_ICON, t("Delete", "Supprimer")),
            ],
        ),
    )
}

fn context_menu() -> AnyView {
    let rows = [
        Row::Item(lucide::SCISSORS_ICON, t("Cut", "Couper"), "Ctrl X"),
        Row::Active(lucide::COPY_ICON, t("Copy", "Copier"), "Ctrl C"),
        Row::Item(lucide::CLIPBOARD_PASTE_ICON, t("Paste", "Coller"), "Ctrl V"),
    ];
    view! {
        <div class="relative h-36 w-72 rounded-lg border border-dashed">
            <div class="absolute top-6 left-16">{menu("w-48", rows)}</div>
        </div>
    }
    .into_any()
}

fn menubar() -> AnyView {
    let title = "cn-menubar-trigger flex items-center";
    let rows = [
        Row::Item(lucide::FILE_PLUS_ICON, t("New", "Nouveau"), "Ctrl N"),
        Row::Active(lucide::FOLDER_OPEN_ICON, t("Open", "Ouvrir"), "Ctrl O"),
        Row::Line,
        Row::Item(lucide::PRINTER_ICON, t("Print", "Imprimer"), "Ctrl P"),
    ];
    view! {
        <div class="flex flex-col items-start gap-1.5">
            <div class="cn-menubar flex items-center">
                <span class=tw_merge(&format!("{title} bg-muted"))>{t("File", "Fichier")}</span>
                <span class=title>{t("Edit", "Édition")}</span>
                <span class=title>{t("View", "Affichage")}</span>
                <span class=title>{t("Help", "Aide")}</span>
            </div>
            {menu("w-52", rows)}
        </div>
    }
    .into_any()
}

fn command() -> AnyView {
    let item = "cn-command-item flex items-center [&_svg]:shrink-0";
    view! {
        <div class="cn-command flex w-80 flex-col overflow-hidden border shadow-md">
            <div class="text-muted-foreground flex items-center gap-2 border-b px-3 py-2 text-sm">
                <Icon icon=lucide::SEARCH_ICON class="size-4" />
                {t("Search for an action", "Chercher une action")}
            </div>
            <div class="cn-command-group">
                <div class=tw_merge(&format!("{item} bg-muted text-foreground"))>
                    <Icon icon=lucide::SETTINGS_ICON />
                    {t("Open settings", "Ouvrir les réglages")}
                    <span class="cn-command-shortcut">"Ctrl ,"</span>
                </div>
                <div class=item>
                    <Icon icon=lucide::USERS_ICON />
                    {t("Invite a member", "Inviter un membre")}
                </div>
                <div class=item>
                    <Icon icon=lucide::MOON_ICON />
                    {t("Switch to dark theme", "Passer au thème sombre")}
                </div>
            </div>
        </div>
    }
    .into_any()
}

/// Liste de choix ouverte ; `chosen` porte la coche et la surbrillance.
fn choices(chosen: &'static str, all: [&'static str; 3]) -> AnyView {
    let option = |label: &'static str| {
        let on = label == chosen;
        view! {
            <div class=tw_merge(
                if on { "cn-select-item relative flex items-center bg-accent text-accent-foreground" } else { "cn-select-item relative flex items-center" },
            )>
                {label}
                {on.then(|| view! { <Icon icon=lucide::CHECK_ICON class="ml-auto size-4" /> })}
            </div>
        }
    };
    view! { <div class="cn-select-content w-56 p-1">{all.map(option).collect_view()}</div> }.into_any()
}

fn select() -> AnyView {
    view! {
        <div class="flex flex-col gap-1.5">
            <div class="cn-select-trigger flex w-56 items-center justify-between" data-size="default">
                "Stable"
                <Icon icon=lucide::CHEVRON_DOWN_ICON class="text-muted-foreground size-4" />
            </div>
            {choices("Stable", ["Stable", t("Beta", "Bêta"), "Nightly"])}
        </div>
    }
    .into_any()
}

fn combobox() -> AnyView {
    view! {
        <div class="flex flex-col gap-1.5">
            <InputGroup class="w-56">
                <InputGroupInput attr:value="le" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON />
                </InputGroupAddon>
            </InputGroup>
            {choices("Leptos", ["Leptos", "Sledgehammer", "Maple"])}
        </div>
    }
    .into_any()
}

fn navigation_menu() -> AnyView {
    let title = "cn-navigation-menu-trigger group inline-flex items-center justify-center";
    let link = |name: &'static str, about: &'static str| {
        view! {
            <div class="flex flex-col gap-0.5 rounded-md p-2">
                <p class="font-medium">{name}</p>
                <p class="text-muted-foreground">{about}</p>
            </div>
        }
    };
    view! {
        <div class="flex flex-col items-start gap-1.5">
            <div class="flex items-center gap-1">
                <span class=tw_merge(&format!("{title} bg-muted"))>
                    "Guides"
                    <Icon icon=lucide::CHEVRON_DOWN_ICON class="ml-1 size-3 rotate-180" />
                </span>
                <span class=title>{t("Reference", "Référence")}</span>
                <span class=title>{t("Changelog", "Journal")}</span>
            </div>
            <div class="cn-navigation-menu-popup grid w-80 grid-cols-2 gap-1 p-2 text-sm">
                {link(t("Get started", "Démarrer"), t("Create a project", "Créer un projet"))}
                {link(t("Signals", "Signaux"), t("State and effects", "État et effets"))}
                {link(t("Forms", "Formulaires"), t("Input and errors", "Saisie et erreurs"))}
                {link(t("Server rendering", "Rendu serveur"), t("HTML and hydration", "HTML et hydratation"))}
            </div>
        </div>
    }
    .into_any()
}
