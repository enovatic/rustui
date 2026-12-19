// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/button.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.

/// Valeurs de `ButtonVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

impl ButtonVariant {
    pub const ALL: &'static [Self] =
        &[Self::Default, Self::Outline, Self::Secondary, Self::Ghost, Self::Destructive, Self::Link];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
            Self::Link => "link",
        }
    }
}

/// Valeurs de `ButtonSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonSize {
    #[default]
    Default,
    Xs,
    Sm,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl ButtonSize {
    pub const ALL: &'static [Self] =
        &[Self::Default, Self::Xs, Self::Sm, Self::Lg, Self::Icon, Self::IconXs, Self::IconSm, Self::IconLg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Lg => "lg",
            Self::Icon => "icon",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
            Self::IconLg => "icon-lg",
        }
    }
}

/// Classes de base et de variantes (équivalent de `buttonVariants`), avant fusion.
pub fn button_variants(variant: Option<ButtonVariant>, size: Option<ButtonSize>) -> String {
    let variant = match variant.unwrap_or_default() {
        ButtonVariant::Default => "cn-button-variant-default",
        ButtonVariant::Outline => "cn-button-variant-outline",
        ButtonVariant::Secondary => "cn-button-variant-secondary",
        ButtonVariant::Ghost => "cn-button-variant-ghost",
        ButtonVariant::Destructive => "cn-button-variant-destructive",
        ButtonVariant::Link => "cn-button-variant-link",
    };
    let size = match size.unwrap_or_default() {
        ButtonSize::Default => "cn-button-size-default",
        ButtonSize::Xs => "cn-button-size-xs",
        ButtonSize::Sm => "cn-button-size-sm",
        ButtonSize::Lg => "cn-button-size-lg",
        ButtonSize::Icon => "cn-button-size-icon",
        ButtonSize::IconXs => "cn-button-size-icon-xs",
        ButtonSize::IconSm => "cn-button-size-icon-sm",
        ButtonSize::IconLg => "cn-button-size-icon-lg",
    };
    ["cn-button group/button inline-flex shrink-0 items-center justify-center whitespace-nowrap transition-all outline-none select-none disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0", variant, size].join(" ")
}
