// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/input-group.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `InputGroupAddonAlign`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InputGroupAddonAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl InputGroupAddonAlign {
    pub const ALL: &'static [Self] = &[Self::InlineStart, Self::InlineEnd, Self::BlockStart, Self::BlockEnd];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }
}

/// Valeurs de `InputGroupButtonSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InputGroupButtonSize {
    #[default]
    Xs,
    Sm,
    IconXs,
    IconSm,
}

impl InputGroupButtonSize {
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::IconXs, Self::IconSm];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
        }
    }
}

/// Classes de base et de variantes (équivalent de `inputGroupAddonVariants`), avant fusion.
pub fn input_group_addon_variants(align: Option<InputGroupAddonAlign>) -> String {
    let align = match align.unwrap_or_default() {
        InputGroupAddonAlign::InlineStart => "cn-input-group-addon-align-inline-start order-first",
        InputGroupAddonAlign::InlineEnd => "cn-input-group-addon-align-inline-end order-last",
        InputGroupAddonAlign::BlockStart => "cn-input-group-addon-align-block-start order-first w-full justify-start",
        InputGroupAddonAlign::BlockEnd => "cn-input-group-addon-align-block-end order-last w-full justify-start",
    };
    ["cn-input-group-addon flex cursor-text items-center justify-center select-none", align].join(" ")
}

/// Classes de base et de variantes (équivalent de `inputGroupButtonVariants`), avant fusion.
pub fn input_group_button_variants(size: Option<InputGroupButtonSize>) -> String {
    let size = match size.unwrap_or_default() {
        InputGroupButtonSize::Xs => "cn-input-group-button-size-xs",
        InputGroupButtonSize::Sm => "cn-input-group-button-size-sm",
        InputGroupButtonSize::IconXs => "cn-input-group-button-size-icon-xs",
        InputGroupButtonSize::IconSm => "cn-input-group-button-size-icon-sm",
    };
    ["cn-input-group-button flex items-center shadow-none", size].join(" ")
}

#[component]
pub fn InputGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "input-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot role="group" class=move || cn!("group/input-group cn-input-group relative flex w-full min-w-0 items-center outline-none has-[>textarea]:h-auto", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn InputGroupText(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span class=move || cn!("cn-input-group-text flex items-center [&_svg]:pointer-events-none", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}
