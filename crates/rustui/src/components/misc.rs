use super::{ItemSize, ItemVariant, item_variants};
use crate::icons::{Icon, lucide};
use crate::{As, cn};
use leptos::prelude::*;

/// Apparence d'un panneau de cadre, à passer à la prop `render` d'un autre composant.
pub fn frame_panel_as() -> As {
    As::div().base(Signal::stored(
        "relative overflow-hidden rounded-(--frame-panel-radius) border border-(--frame-panel-border-color) bg-(--frame-panel-bg) bg-clip-padding shadow-xs grow before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--frame-panel-radius)-1px)] before:shadow-black/5 dark:bg-clip-border dark:before:shadow-white/5 px-(--frame-panel-px) py-(--frame-panel-py)".to_string(),
    ))
}

/// Apparence d'un titre de carte, à passer à la prop `render` d'un autre composant.
pub fn card_title_as() -> As {
    As::div().base(Signal::stored("cn-card-title cn-font-heading".to_string()))
}

/// Apparence d'une description de carte, à passer à la prop `render` d'un autre composant.
pub fn card_description_as() -> As {
    As::div().base(Signal::stored("cn-card-description".to_string()))
}

/// Axe d'un composant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

impl Orientation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[component]
pub fn Separator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    #[prop(default = "separator")] data_slot: &'static str,
) -> impl IntoView {
    let axis = move || orientation.get().unwrap_or_default().as_str();
    view! {
        <div
            role="separator"
            aria-orientation=axis
            data-orientation=axis
            data-slot=data_slot
            class=move || {
                cn!(
                    "shrink-0 bg-border data-horizontal:h-px data-horizontal:w-full data-vertical:w-px data-vertical:self-stretch",
                    class.get().unwrap_or_default()
                )
            }
        />
    }
}

#[component]
pub fn ItemSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    view! {
        <Separator
            data_slot="item-separator"
            class=Signal::derive(move || cn!("cn-item-separator", class.get().unwrap_or_default()))
        />
    }
}

#[component]
pub fn Spinner(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    view! {
        <Icon
            icon=lucide::LOADER2_ICON
            decorative=false
            class=Signal::derive(move || cn!("size-4 animate-spin", class.get().unwrap_or_default()))
            attr:data-slot="spinner"
            attr:role="status"
            attr:aria-label="Loading"
        />
    }
}

#[component]
pub fn AspectRatio(
    #[prop(into)] ratio: Signal<f64>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            data-slot="aspect-ratio"
            style=move || format!("--ratio:{}", ratio.get())
            class=move || cn!("relative aspect-(--ratio)", class.get().unwrap_or_default())
        >
            {children.map(|c| c())}
        </div>
    }
}

/// Apparence d'un élément de liste sur lequel on clique, à passer à la prop `render` d'un autre composant.
pub fn item_as(variant: ItemVariant, size: ItemSize) -> As {
    As::button()
        .base(Signal::stored(item_variants(Some(variant), Some(size))))
        .attr("type", "button")
        .attr("data-variant", variant.as_str())
        .attr("data-size", size.as_str())
}
