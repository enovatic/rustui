//! Les deux langues du site. L'anglais est à la racine, le français sous `/fr/`.

use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
}

/// Texte dans les deux langues.
#[derive(Clone, Copy, Debug)]
pub struct Text {
    pub en: &'static str,
    pub fr: &'static str,
}

impl Text {
    pub fn get(self) -> &'static str {
        t(self.en, self.fr)
    }
}

thread_local! {
    static CURRENT: Cell<Option<Lang>> = const { Cell::new(None) };
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Fr];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
        }
    }
}

/// Langue de la page en cours de génération, ou de celle que le navigateur affiche.
pub fn lang() -> Lang {
    CURRENT.with(|current| match current.get() {
        Some(lang) => lang,
        None => {
            let lang = of_page();
            current.set(Some(lang));
            lang
        }
    })
}

#[cfg(feature = "ssr")]
fn of_page() -> Lang {
    Lang::En
}

#[cfg(not(feature = "ssr"))]
fn of_page() -> Lang {
    use leptos::prelude::document;
    let root = document().document_element();
    if root.and_then(|root| root.get_attribute("lang")).as_deref() == Some("fr") { Lang::Fr } else { Lang::En }
}

/// Exécute `f` dans une langue, puis revient à la précédente.
pub fn with_lang<T>(lang: Lang, f: impl FnOnce() -> T) -> T {
    let before = CURRENT.with(|current| current.replace(Some(lang)));
    let out = f();
    CURRENT.with(|current| current.set(before));
    out
}

/// Texte dans la langue de la page.
pub fn t(en: &'static str, fr: &'static str) -> &'static str {
    match lang() {
        Lang::En => en,
        Lang::Fr => fr,
    }
}

/// Dépôt du code.
pub const SOURCE: &str = "https://github.com/enovatic/rustui";

/// Dossier où le site est publié, sans barre à la fin : vide à la racine d'un domaine, `/rustui` sur GitHub Pages.
pub const BASE: &str = match option_env!("RUSTUI_BASE") {
    Some(base) => base,
    None => "",
};

/// Pages qui existent dans les deux langues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Components,
    Component(&'static str),
    Dashboards,
    Dashboard(&'static str),
    Installation,
    Mcp,
    Licenses,
    NotFound,
}

impl Route {
    /// Adresse dans la langue de la page.
    pub fn href(self) -> String {
        self.path(lang())
    }

    pub fn path(self, lang: Lang) -> String {
        let (en, fr) = match self {
            Route::Home => ("", ""),
            Route::Components | Route::Component(_) => ("components/", "composants/"),
            Route::Dashboards | Route::Dashboard(_) => ("dashboards/", "tableaux-de-bord/"),
            Route::Installation => ("installation/", "installation/"),
            Route::Mcp => ("mcp/", "mcp/"),
            Route::Licenses => ("licenses/", "licences/"),
            Route::NotFound => ("404.html", "404.html"),
        };
        let mut path = match lang {
            Lang::En => format!("{BASE}/{en}"),
            Lang::Fr => format!("{BASE}/fr/{fr}"),
        };
        if let Route::Component(slug) | Route::Dashboard(slug) = self {
            path.push_str(slug);
            path.push('/');
        }
        path
    }
}
