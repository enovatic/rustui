// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/button-group.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::As;
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `ButtonGroupOrientation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ButtonGroupOrientation {
    pub const ALL: &'static [Self] = &[Self::Horizontal, Self::Vertical];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Classes de base et de variantes (équivalent de `buttonGroupVariants`), avant fusion.
pub fn button_group_variants(orientation: Option<ButtonGroupOrientation>) -> String {
    let orientation = match orientation.unwrap_or_default() {
        ButtonGroupOrientation::Horizontal => {
            "cn-button-group-orientation-horizontal *:data-slot:rounded-r-none [&>[data-slot]~[data-slot]]:rounded-l-none [&>[data-slot]~[data-slot]]:border-l-0"
        }
        ButtonGroupOrientation::Vertical => {
            "cn-button-group-orientation-vertical flex-col *:data-slot:rounded-b-none [&>[data-slot]~[data-slot]]:rounded-t-none [&>[data-slot]~[data-slot]]:border-t-0"
        }
    };
    ["cn-button-group flex w-fit items-stretch *:focus-visible:relative *:focus-visible:z-10 [&>[data-slot=select-trigger]:not([class*='w-'])]:w-fit [&>input]:flex-1", orientation].join(" ")
}

#[component]
pub fn ButtonGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] orientation: MaybeProp<ButtonGroupOrientation>,
    #[prop(default = "button-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div role="group" data-slot=data_slot data-orientation=move || orientation.get().map(|v| v.as_str()) class=move || cn!(button_group_variants(orientation.get()), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ButtonGroupText(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "button-group-text")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::div)
        .slot(data_slot)
        .class(Signal::derive(move || {
            cn!("cn-button-group-text flex items-center [&_svg]:pointer-events-none", class.get().unwrap_or_default())
        }))
        .attrs([])
        .view(children)
}
