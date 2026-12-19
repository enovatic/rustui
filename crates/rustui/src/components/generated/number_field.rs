// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/reui/number-field.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.

/// Valeurs de `NumberFieldGroupSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumberFieldGroupSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl NumberFieldGroupSize {
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Default, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Valeurs de `NumberFieldButtonSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumberFieldButtonSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl NumberFieldButtonSize {
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Default, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Valeurs de `NumberFieldInputSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NumberFieldInputSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl NumberFieldInputSize {
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Default, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Classes de base et de variantes (équivalent de `numberFieldGroupVariants`), avant fusion.
pub fn number_field_group_variants(size: Option<NumberFieldGroupSize>) -> String {
    let size = match size.unwrap_or_default() {
        NumberFieldGroupSize::Sm => "h-7 text-sm",
        NumberFieldGroupSize::Default => "h-8 text-sm",
        NumberFieldGroupSize::Lg => "h-9 text-sm",
    };
    ["relative flex w-full justify-between border border-input data-disabled:pointer-events-none data-disabled:opacity-50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive focus-within:has-aria-invalid:border-destructive focus-within:has-aria-invalid:ring-destructive/20 dark:focus-within:has-aria-invalid:ring-destructive/40 style-vega:rounded-md style-nova:rounded-lg style-maia:rounded-4xl style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-3xl style-rhea:rounded-2xl style-sera:rounded-none bg-transparent dark:bg-input/30 transition-colors focus-within:border-ring focus-within:ring-ring/50 focus-within:ring-3", size].join(" ")
}

/// Classes de base et de variantes (équivalent de `numberFieldButtonVariants`), avant fusion.
pub fn number_field_button_variants(size: Option<NumberFieldButtonSize>) -> String {
    let size = match size.unwrap_or_default() {
        NumberFieldButtonSize::Sm => {
            "style-vega:px-2 style-nova:px-1.5 style-maia:px-2 style-lyra:px-1.5 style-mira:px-1.5 style-luma:px-2 style-sera:px-3 style-rhea:px-1.5 style-vega:[&_svg:not([class*='size-'])]:size-3.5 style-nova:[&_svg:not([class*='size-'])]:size-3.5 style-maia:[&_svg:not([class*='size-'])]:size-3.5 style-lyra:[&_svg:not([class*='size-'])]:size-3.5 style-mira:[&_svg:not([class*='size-'])]:size-3 style-luma:[&_svg:not([class*='size-'])]:size-3.5 style-sera:[&_svg:not([class*='size-'])]:size-3.5 style-rhea:[&_svg:not([class*='size-'])]:size-3.5"
        }
        NumberFieldButtonSize::Default => {
            "style-vega:px-2.5 style-nova:px-2 style-maia:px-2.5 style-lyra:px-2 style-mira:px-1.5 style-luma:px-2.5 style-sera:px-3.5 style-rhea:px-2 style-vega:[&_svg:not([class*='size-'])]:size-4 style-nova:[&_svg:not([class*='size-'])]:size-4 style-maia:[&_svg:not([class*='size-'])]:size-4 style-lyra:[&_svg:not([class*='size-'])]:size-4 style-mira:[&_svg:not([class*='size-'])]:size-3.5 style-luma:[&_svg:not([class*='size-'])]:size-4 style-sera:[&_svg:not([class*='size-'])]:size-3.5 style-rhea:[&_svg:not([class*='size-'])]:size-4"
        }
        NumberFieldButtonSize::Lg => {
            "style-vega:px-3 style-nova:px-2.5 style-maia:px-3 style-lyra:px-2.5 style-mira:px-2 style-luma:px-3 style-sera:px-4 style-rhea:px-2.5 style-vega:[&_svg:not([class*='size-'])]:size-4 style-nova:[&_svg:not([class*='size-'])]:size-4 style-maia:[&_svg:not([class*='size-'])]:size-4 style-lyra:[&_svg:not([class*='size-'])]:size-4 style-mira:[&_svg:not([class*='size-'])]:size-3.5 style-luma:[&_svg:not([class*='size-'])]:size-4 style-sera:[&_svg:not([class*='size-'])]:size-3.5 style-rhea:[&_svg:not([class*='size-'])]:size-4"
        }
    };
    ["relative flex shrink-0 cursor-pointer items-center justify-center transition-colors pointer-coarse:after:absolute pointer-coarse:after:size-full pointer-coarse:after:min-h-11 pointer-coarse:after:min-w-11 hover:bg-accent", size].join(" ")
}

/// Classes de base et de variantes (équivalent de `numberFieldInputVariants`), avant fusion.
pub fn number_field_input_variants(size: Option<NumberFieldInputSize>) -> String {
    let size = match size.unwrap_or_default() {
        NumberFieldInputSize::Sm => "px-2 py-0.5",
        NumberFieldInputSize::Default => "px-2.5 py-1",
        NumberFieldInputSize::Lg => "px-2.5 py-1.5",
    };
    ["w-full min-w-0 flex-1 bg-transparent text-center tabular-nums outline-none", size].join(" ")
}
