// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/toggle.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.

/// Valeurs de `ToggleVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Outline];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }
}

/// Valeurs de `ToggleSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToggleSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl ToggleSize {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Sm, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

/// Classes de base et de variantes (équivalent de `toggleVariants`), avant fusion.
pub fn toggle_variants(variant: Option<ToggleVariant>, size: Option<ToggleSize>) -> String {
    let variant = match variant.unwrap_or_default() {
        ToggleVariant::Default => "cn-toggle-variant-default",
        ToggleVariant::Outline => "cn-toggle-variant-outline",
    };
    let size = match size.unwrap_or_default() {
        ToggleSize::Default => "cn-toggle-size-default",
        ToggleSize::Sm => "cn-toggle-size-sm",
        ToggleSize::Lg => "cn-toggle-size-lg",
    };
    ["cn-toggle group/toggle inline-flex items-center justify-center whitespace-nowrap outline-none hover:bg-muted focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0", variant, size].join(" ")
}
