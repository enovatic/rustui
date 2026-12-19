//! Tableaux de bord prêts à l'emploi. Chaque fichier de `en/` est complet : il se copie tel quel dans un projet
//! qui dépend de `rustui`. Les fichiers de `fr/` en sont tirés par `tools/codegen/dashboards.mjs`.

#[cfg(feature = "csr")]
mod browser;
pub mod en;
pub mod fr;

use leptos::prelude::*;

/// Adresse, puis la page en anglais et en français.
pub struct Dashboard {
    pub slug: &'static str,
    pub en: fn() -> AnyView,
    pub fr: fn() -> AnyView,
}

pub static DASHBOARDS: &[Dashboard] = &[
    Dashboard { slug: "sales", en: || en::sales::Sales().into_any(), fr: || fr::sales::Sales().into_any() },
    Dashboard { slug: "clinic", en: || en::clinic::Clinic().into_any(), fr: || fr::clinic::Clinic().into_any() },
    Dashboard {
        slug: "project",
        en: || en::project::ProjectPlanning().into_any(),
        fr: || fr::project::ProjectPlanning().into_any(),
    },
    Dashboard { slug: "support", en: || en::support::Support().into_any(), fr: || fr::support::Support().into_any() },
    Dashboard {
        slug: "operations",
        en: || en::operations::Operations().into_any(),
        fr: || fr::operations::Operations().into_any(),
    },
    Dashboard {
        slug: "treasury",
        en: || en::treasury::Treasury().into_any(),
        fr: || fr::treasury::Treasury().into_any(),
    },
];

/// Code à copier : adresse, version anglaise, version française.
#[cfg(feature = "ssr")]
pub static SOURCES: &[(&str, &str, &str)] = &[
    ("sales", include_str!("en/sales.rs"), include_str!("fr/sales.rs")),
    ("clinic", include_str!("en/clinic.rs"), include_str!("fr/clinic.rs")),
    ("project", include_str!("en/project.rs"), include_str!("fr/project.rs")),
    ("support", include_str!("en/support.rs"), include_str!("fr/support.rs")),
    ("operations", include_str!("en/operations.rs"), include_str!("fr/operations.rs")),
    ("treasury", include_str!("en/treasury.rs"), include_str!("fr/treasury.rs")),
];
