//! Icône de type de fichier : d'après le composant `file-type` de ReUI (MIT, Keenthemes Inc).

mod names;
mod tables;

pub use names::{file_type_extensions, get_file_type, get_file_type_category};

use super::{FileTypeSize, file_type_variants};
use crate::cn;
use leptos::prelude::*;
use names::{Resolved, resolve};

/// Famille d'un format. Elle fixe le dessin et la couleur par défaut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FileTypeCategory {
    Archive,
    Audio,
    Code,
    Design,
    Document,
    Empty,
    Executable,
    Folder,
    Font,
    Image,
    Presentation,
    Spreadsheet,
    Video,
    /// Format inconnu.
    File,
}

impl FileTypeCategory {
    /// Familles acceptées telles quelles par la prop `type`.
    pub const ALL: &'static [Self] = &[
        Self::Archive,
        Self::Audio,
        Self::Code,
        Self::Design,
        Self::Document,
        Self::Empty,
        Self::Executable,
        Self::Folder,
        Self::Font,
        Self::Image,
        Self::Presentation,
        Self::Spreadsheet,
        Self::Video,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Archive => "archive",
            Self::Audio => "audio",
            Self::Code => "code",
            Self::Design => "design",
            Self::Document => "document",
            Self::Empty => "empty",
            Self::Executable => "executable",
            Self::Folder => "folder",
            Self::Font => "font",
            Self::Image => "image",
            Self::Presentation => "presentation",
            Self::Spreadsheet => "spreadsheet",
            Self::Video => "video",
            Self::File => "file",
        }
    }

    fn parse(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|family| family.as_str() == name)
    }

    /// Dessin de 24 unités de côté. Le trait garde 1 px à toutes les tailles.
    const fn glyph(self) -> &'static str {
        match self {
            Self::Document => r#"<path vector-effect="non-scaling-stroke" d="M8 12h8M8 15h5.5M8 18h7"></path>"#,
            Self::Spreadsheet => {
                r#"<rect vector-effect="non-scaling-stroke" x="7.5" y="11" width="9" height="8" rx="1"></rect><path vector-effect="non-scaling-stroke" d="M7.5 14.5h9M11 11v8"></path>"#
            }
            Self::Presentation => {
                r#"<rect vector-effect="non-scaling-stroke" x="7" y="11" width="10" height="5.5" rx="1"></rect><path vector-effect="non-scaling-stroke" d="m9.5 19.5 2.5-3 2.5 3"></path>"#
            }
            Self::Image => {
                r#"<path vector-effect="non-scaling-stroke" d="m7 19.5 3.5-5.5 2.75 3.75 1.25-1.75 2.5 3.5Z"></path><circle vector-effect="non-scaling-stroke" cx="14.25" cy="12" r="1.25"></circle>"#
            }
            Self::Video => r#"<path vector-effect="non-scaling-stroke" d="M9.5 11v8l7-4Z"></path>"#,
            Self::Audio => {
                r#"<path vector-effect="non-scaling-stroke" d="M12.5 18v-7l3 1.5"></path><circle vector-effect="non-scaling-stroke" cx="10.75" cy="18" r="1.75"></circle>"#
            }
            Self::Code => r#"<path vector-effect="non-scaling-stroke" d="m10 12-3 3 3 3m4-6 3 3-3 3"></path>"#,
            Self::Archive => {
                r#"<rect vector-effect="non-scaling-stroke" x="7" y="11" width="10" height="3" rx="0.75"></rect><path vector-effect="non-scaling-stroke" d="M8 14v4.5a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1V14M11 16.5h2"></path>"#
            }
            Self::Design => {
                r#"<circle vector-effect="non-scaling-stroke" cx="10.5" cy="13" r="2.5"></circle><rect vector-effect="non-scaling-stroke" x="12" y="14.5" width="5" height="5" rx="1"></rect>"#
            }
            Self::Executable => {
                r#"<rect vector-effect="non-scaling-stroke" x="7.5" y="10.75" width="3.5" height="3.5" rx="0.75"></rect><rect vector-effect="non-scaling-stroke" x="13" y="10.75" width="3.5" height="3.5" rx="0.75"></rect><rect vector-effect="non-scaling-stroke" x="7.5" y="16.25" width="3.5" height="3.5" rx="0.75"></rect><rect vector-effect="non-scaling-stroke" x="13" y="16.25" width="3.5" height="3.5" rx="0.75"></rect>"#
            }
            Self::Font => r#"<path vector-effect="non-scaling-stroke" d="M8.5 12.5V11h7v1.5M12 11v8m-1.5 0h3"></path>"#,
            Self::Folder => {
                r#"<path vector-effect="non-scaling-stroke" d="M7 12a1 1 0 0 1 1-1h2.25a1 1 0 0 1 .8.4l.9 1.1H16a1 1 0 0 1 1 1V18a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1Z"></path>"#
            }
            Self::Empty | Self::File => "",
        }
    }
}

/// Aspect de la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileTypeVariant {
    #[default]
    Outline,
    Solid,
    Light,
    /// Gris du thème, à la place de la couleur du format.
    Mono,
}

impl FileTypeVariant {
    pub const ALL: &'static [Self] = &[Self::Outline, Self::Solid, Self::Light, Self::Mono];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Outline => "outline",
            Self::Solid => "solid",
            Self::Light => "light",
            Self::Mono => "mono",
        }
    }

    const fn page(self) -> &'static str {
        match self {
            Self::Outline | Self::Mono => "fill-transparent stroke-(color:--file-type-outline)",
            Self::Light => "fill-muted stroke-(color:--file-type-outline)",
            Self::Solid => "fill-[var(--file-type-fill,currentColor)] stroke-[var(--file-type-fill,currentColor)]",
        }
    }

    const fn fold(self) -> &'static str {
        match self {
            Self::Solid => "stroke-white/45",
            _ => "stroke-(color:--file-type-outline)",
        }
    }

    const fn glyph(self) -> &'static str {
        match self {
            Self::Outline | Self::Light => "dark:text-[color-mix(in_oklab,currentColor_70%,white)]",
            Self::Solid => "text-[color:var(--file-type-glyph,var(--file-type-foreground))]",
            Self::Mono => "",
        }
    }

    const fn band(self) -> &'static str {
        match self {
            Self::Solid => {
                "left-1/6 w-2/3 px-[3cqw] text-[length:min(20.5cqw,calc(65.6cqw/(var(--file-type-chars)*0.8)))] @max-[21px]:px-0 @max-[21px]:text-[length:min(32.5cqw,5.8px,calc(66cqw/(var(--file-type-chars)*0.9)))]"
            }
            _ => "bg-current",
        }
    }

    const fn text(self) -> &'static str {
        match self {
            Self::Solid => "max-w-[calc(200cqw/3)] text-[color:var(--file-type-glyph,var(--file-type-foreground))]",
            _ => "text-(color:--file-type-foreground)",
        }
    }
}

const MONO: &str = "text-muted-foreground [--file-type-foreground:var(--background)]";

/// Page, coin replié et dessin. Les deux formes, arrondie et carrée, sont rendues ; le style en montre une.
fn drawing(variant: FileTypeVariant, glyph: &str) -> String {
    const ROUND: &str = "[display:var(--file-type-round,inline)]";
    const SQUARE: &str = "[display:var(--file-type-square,none)]";
    let (page, fold) = (variant.page(), variant.fold());
    let flap = match variant {
        FileTypeVariant::Solid => format!(
            r#"<path d="M13.586 2a2 2 0 0 1 1.414.586l4.414 4.414A2 2 0 0 1 20 8.414V8h-5a1 1 0 0 1-1-1V2Z" class="fill-white/30 stroke-none {ROUND}"></path><path d="M14 2l6 6h-6Z" class="fill-white/30 stroke-none {SQUARE}"></path>"#
        ),
        _ => String::new(),
    };
    let glyph = match glyph {
        "" => String::new(),
        glyph => format!(
            r#"<g data-slot="file-type-glyph" stroke="currentColor" class="{}">{glyph}</g>"#,
            cn!("origin-[12px_15px] scale-75 @max-[21px]:scale-100", variant.glyph())
        ),
    };
    format!(
        r#"<path vector-effect="non-scaling-stroke" d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h7.586a2 2 0 0 1 1.414.586l4.414 4.414A2 2 0 0 1 20 8.414V20a2 2 0 0 1-2 2Z" class="{page} {ROUND}"></path><path vector-effect="non-scaling-stroke" d="M4 22V2h10l6 6v14Z" stroke-linejoin="miter" class="{page} {SQUARE}"></path>{flap}<path vector-effect="non-scaling-stroke" d="M14 2v5a1 1 0 0 0 1 1h5" class="{fold} {ROUND}"></path><path vector-effect="non-scaling-stroke" d="M14 2v6h6" stroke-linejoin="miter" class="{fold} {SQUARE}"></path>{glyph}"#
    )
}

/// Nom lu par les lecteurs d'écran.
fn spoken_name(resolved: &Resolved, own: Option<String>) -> String {
    // Le nom complet, même quand la bande l'abrège : « DOCKERFILE file », pas « DOCK file ».
    let spelled = resolved.label.as_ref().map(|_| resolved.name.to_uppercase());
    let kind = spelled.as_ref().map_or_else(|| resolved.category.label().to_string(), |name| format!("{name} file"));
    let own = own.filter(|own| {
        let upper = own.to_uppercase();
        !own.is_empty() && Some(&upper) != resolved.label.as_ref() && Some(&upper) != spelled.as_ref()
    });
    own.map_or(kind.clone(), |own| format!("{own}, {kind}"))
}

/// Icône d'un type de fichier, reconnaissable à sa couleur, à son dessin ou à son extension.
#[component]
pub fn FileType(
    /// Extension (`"pdf"`, `".docx"`), famille (`"image"`, `"folder"`) ou `"empty"`. Une extension inconnue
    /// donne un fichier neutre avec son nom. Pour un nom de fichier ou un type MIME, voir [`get_file_type`].
    #[prop(into, optional)]
    r#type: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<FileTypeVariant>,
    /// Taille de la boîte. Une classe `size-*` dans `class` la remplace.
    #[prop(into, optional)]
    size: MaybeProp<FileTypeSize>,
    /// Texte à la place de l'extension. Vide, il n'affiche que la page.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Montre le dessin de la famille au lieu du texte.
    #[prop(into, optional)]
    glyph: MaybeProp<bool>,
    /// Icône posée sur la page, à la place du dessin et du texte.
    #[prop(into, optional)]
    icon: Option<ViewFn>,
    /// Classes de la bande qui porte le texte.
    #[prop(into, optional)]
    label_class: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let resolved = Memo::new(move |_| resolve(&r#type.get().unwrap_or_default()));
    let variant = Signal::derive(move || variant.get().unwrap_or_default());
    let has_icon = icon.is_some();
    let text = Memo::new(move |_| {
        label.get().or_else(|| resolved.with(|r| r.label.clone())).filter(|text: &String| !text.is_empty())
    });
    let show_label = move || text.with(Option::is_some) && !glyph.get().unwrap_or(false) && !has_icon;
    let drawn = move || {
        let glyph = if show_label() || has_icon { "" } else { resolved.with(|r| r.category.glyph()) };
        drawing(variant.get(), glyph)
    };
    view! {
        <span
            role="img"
            aria-label=move || resolved.with(|r| spoken_name(r, label.get()))
            data-slot="file-type"
            data-type=move || resolved.with(|r| r.name.clone())
            data-category=move || resolved.with(|r| r.category.as_str())
            data-variant=move || variant.get().as_str()
            data-size=move || size.get().unwrap_or_default().as_str()
            class=move || {
                let color = match variant.get() {
                    FileTypeVariant::Mono => MONO,
                    _ => resolved.with(|r| r.color),
                };
                cn!(file_type_variants(size.get()), color, class.get().unwrap_or_default())
            }
        >
            <svg
                data-slot="file-type-icon"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
                focusable="false"
                class="absolute inset-0 size-full overflow-visible [stroke-width:var(--file-type-stroke,max(1px,2.5cqw))] [--file-type-outline:var(--file-type-border,color-mix(in_oklab,var(--muted-foreground)_40%,transparent))] @max-[21px]:[--file-type-outline:var(--file-type-border,color-mix(in_oklab,var(--muted-foreground)_65%,transparent))] style-vega:[--file-type-round:inline] style-nova:[--file-type-round:inline] style-maia:[--file-type-round:inline] style-lyra:[--file-type-round:none] style-mira:[--file-type-round:inline] style-luma:[--file-type-round:inline] style-rhea:[--file-type-round:inline] style-sera:[--file-type-round:none] style-vega:[--file-type-square:none] style-nova:[--file-type-square:none] style-maia:[--file-type-square:none] style-lyra:[--file-type-square:inline] style-mira:[--file-type-square:none] style-luma:[--file-type-square:none] style-rhea:[--file-type-square:none] style-sera:[--file-type-square:inline]"
                inner_html=drawn
            />
            {icon
                .map(|icon| {
                    view! {
                        <span
                            data-slot="file-type-custom-icon"
                            aria-hidden="true"
                            class=move || {
                                cn!(
                                    "absolute top-[62.5%] left-1/2 flex size-[37.5cqw] -translate-1/2 items-center justify-center @max-[21px]:size-[50cqw] [&>svg]:size-full",
                                    variant.get().glyph()
                                )
                            }
                        >
                            {icon.run()}
                        </span>
                    }
                })}
            {move || show_label().then(|| view! { <Band text variant class=label_class /> })}
        </span>
    }
}

/// Bande qui porte l'extension. Sa taille se mesure sur la boîte, et le texte rétrécit avec sa longueur.
#[component]
fn Band(text: Memo<Option<String>>, variant: Signal<FileTypeVariant>, class: MaybeProp<String>) -> impl IntoView {
    let chars = move || text.with(|t| t.as_ref().map_or(0, |t| t.encode_utf16().count()));
    view! {
        <span
            data-slot="file-type-label"
            style=move || format!("--file-type-chars:{}", chars())
            class=move || {
                cn!(
                    "absolute top-(--file-type-label-y) left-[5%] flex h-(--file-type-label-h) max-w-[95%] items-center justify-center overflow-hidden rounded-[var(--file-type-radius,var(--file-type-label-radius,10cqw))] px-[var(--file-type-label-px,7cqw)] font-medium whitespace-nowrap",
                    "text-[length:min(24cqw,calc((95cqw-2*var(--file-type-label-px,7cqw))/(var(--file-type-chars)*0.72)))] [--file-type-label-h:35%] [--file-type-label-y:45%]",
                    "supports-[margin:round(1cap,1px)]:mt-[calc(round(nearest,calc(var(--file-type-label-y)+(var(--file-type-label-h)+1cap)/2),1px)-var(--file-type-label-y)-(var(--file-type-label-h)+1cap)/2)]",
                    "@max-[21px]:px-[4cqw] @max-[21px]:text-[length:min(32.5cqw,5.8px,calc(87cqw/(var(--file-type-chars)*0.88)))] @max-[21px]:font-semibold @max-[21px]:[--file-type-label-h:45%] @max-[21px]:[--file-type-label-y:40%]",
                    "style-vega:[--file-type-label-radius:10cqw] style-nova:[--file-type-label-radius:10cqw] style-maia:[--file-type-label-radius:17.5cqw] style-lyra:[--file-type-label-radius:0px] style-mira:[--file-type-label-radius:10cqw] style-luma:[--file-type-label-radius:17.5cqw] style-rhea:[--file-type-label-radius:17.5cqw] style-sera:[--file-type-label-radius:0px]",
                    "style-vega:[--file-type-label-px:7cqw] style-nova:[--file-type-label-px:7cqw] style-maia:[--file-type-label-px:10.5cqw] style-lyra:[--file-type-label-px:7cqw] style-mira:[--file-type-label-px:7cqw] style-luma:[--file-type-label-px:10.5cqw] style-rhea:[--file-type-label-px:10.5cqw] style-sera:[--file-type-label-px:7cqw]",
                    variant.get().band(),
                    class.get().unwrap_or_default()
                )
            }
        >
            <span class=move || {
                cn!(
                    "max-w-[min(95cqw,calc(100%+2*max(0px,var(--file-type-label-px,7cqw)-7cqw)))] shrink-0 truncate py-[0.25em] [text-box:trim-both_cap_alphabetic] @max-[21px]:max-w-full",
                    variant.get().text()
                )
            }>{move || text.get()}</span>
        </span>
    }
}
