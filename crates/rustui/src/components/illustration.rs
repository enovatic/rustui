//! Illustrations d'icône : d'après le composant `icon-stack` de ReUI (MIT, Keenthemes Inc).

use crate::cn;
use leptos::prelude::*;

macro_rules! layer {
    ($opacity:literal, $x:literal, $y:literal, $stroke:literal) => {
        concat!(
            r#"<g opacity=""#,
            $opacity,
            r#"" transform="translate("#,
            $x,
            " ",
            $y,
            r#")"><path data-slot="icon-stack-layer" d="M42.2538 2.046C41.4408 1.6325 40.3965 1.6677 39.2612 2.2424L7.9616 18.1934C5.3895 19.5039 3.301 23.1064 3.301 26.2322V64.3226C3.301 66.0677 3.9458 67.2943 4.962 67.8199L1.8363 66.229C0.8201 65.7104 0.1753 64.4771 0.1753 62.732V24.6412C0.1753 21.5085 2.2638 17.913 4.8359 16.6024L36.1355 0.6515C37.2778 0.0698 38.322 0.0416 39.128 0.4551L42.2538 2.046Z" stroke="currentColor" stroke-opacity=""#,
            $stroke,
            r#"" stroke-width="0.5" stroke-linecap="round" stroke-linejoin="round"></path><path data-slot="icon-stack-layer" d="M42.2545 2.0456C43.2707 2.5643 43.9155 3.7979 43.9155 5.543V43.6337C43.9155 46.7665 41.827 50.3616 39.2549 51.6722L7.9554 67.6235C6.813 68.2052 5.7687 68.2331 4.9628 67.8196C3.9465 67.301 3.3018 66.0673 3.3018 64.3222V26.2318C3.3018 23.0991 5.3903 19.5036 7.9624 18.193L39.2619 2.2421C40.4043 1.6604 41.4486 1.6321 42.2545 2.0456Z" stroke="currentColor" stroke-opacity=""#,
            $stroke,
            r#"" stroke-width="0.5" stroke-linecap="round" stroke-linejoin="round"></path></g>"#
        )
    };
}

/// Les trois feuilles et leur ombre.
const LAYERS: &str = concat!(
    r#"<ellipse cx="36" cy="76" rx="30" ry="7" fill="currentColor" fill-opacity="0.055" class="blur-[4px]"></ellipse>"#,
    layer!("0.4", "0", "0", "0.2"),
    layer!("0.6", "13.65", "6.04", "0.2"),
    layer!("0.8", "27.32", "12.08", "0.3"),
);

/// Trois feuilles en perspective, dont la première porte une icône. Les enfants sont décoratifs : ils ne
/// reçoivent pas les clics.
#[component]
pub fn IconStack(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Position de l'icône dans la largeur de l'illustration.
    #[prop(default = "71%")]
    content_x: &'static str,
    /// Position de l'icône dans la hauteur de l'illustration.
    #[prop(default = "58%")]
    content_y: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="icon-stack"
            class=move || {
                cn!(
                    "text-foreground **:data-[slot=icon-stack-layer]:fill-background relative h-20 w-18",
                    class.get().unwrap_or_default()
                )
            }
            style=format!("--icon-stack-content-x:{content_x};--icon-stack-content-y:{content_y}")
        >
            <svg
                aria-hidden="true"
                viewBox="0 0 72 81"
                fill="none"
                class="h-full w-full overflow-visible"
                inner_html=LAYERS
            />
            {children
                .map(|children| {
                    view! {
                        <div
                            data-slot="icon-stack-content"
                            class="text-muted-foreground pointer-events-none absolute top-[var(--icon-stack-content-y)] left-[var(--icon-stack-content-x)] flex -translate-x-1/2 -translate-y-1/2 scale-x-90 -skew-y-26 items-center justify-center"
                        >
                            {children()}
                        </div>
                    }
                })}
        </div>
    }
}
