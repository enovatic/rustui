// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/reui/badge.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.

/// Valeurs de `BadgeVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Default,
    Outline,
    Secondary,
    Info,
    Success,
    Warning,
    Destructive,
    Focus,
    Invert,
    PrimaryLight,
    WarningLight,
    SuccessLight,
    InfoLight,
    DestructiveLight,
    InvertLight,
    FocusLight,
    PrimaryOutline,
    WarningOutline,
    SuccessOutline,
    InfoOutline,
    DestructiveOutline,
    InvertOutline,
    FocusOutline,
}

impl BadgeVariant {
    pub const ALL: &'static [Self] = &[
        Self::Default,
        Self::Outline,
        Self::Secondary,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Destructive,
        Self::Focus,
        Self::Invert,
        Self::PrimaryLight,
        Self::WarningLight,
        Self::SuccessLight,
        Self::InfoLight,
        Self::DestructiveLight,
        Self::InvertLight,
        Self::FocusLight,
        Self::PrimaryOutline,
        Self::WarningOutline,
        Self::SuccessOutline,
        Self::InfoOutline,
        Self::DestructiveOutline,
        Self::InvertOutline,
        Self::FocusOutline,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Destructive => "destructive",
            Self::Focus => "focus",
            Self::Invert => "invert",
            Self::PrimaryLight => "primary-light",
            Self::WarningLight => "warning-light",
            Self::SuccessLight => "success-light",
            Self::InfoLight => "info-light",
            Self::DestructiveLight => "destructive-light",
            Self::InvertLight => "invert-light",
            Self::FocusLight => "focus-light",
            Self::PrimaryOutline => "primary-outline",
            Self::WarningOutline => "warning-outline",
            Self::SuccessOutline => "success-outline",
            Self::InfoOutline => "info-outline",
            Self::DestructiveOutline => "destructive-outline",
            Self::InvertOutline => "invert-outline",
            Self::FocusOutline => "focus-outline",
        }
    }
}

/// Valeurs de `BadgeSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BadgeSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl BadgeSize {
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
            Self::Xl => "xl",
        }
    }
}

/// Valeurs de `BadgeRadius`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BadgeRadius {
    #[default]
    Default,
    Full,
}

impl BadgeRadius {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Full];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Full => "full",
        }
    }
}

/// Classes de base et de variantes (équivalent de `badgeVariants`), avant fusion.
pub fn badge_variants(variant: Option<BadgeVariant>, size: Option<BadgeSize>, radius: Option<BadgeRadius>) -> String {
    let variant = match variant.unwrap_or_default() {
        BadgeVariant::Default => "bg-primary text-primary-foreground",
        BadgeVariant::Outline => "border-border bg-transparent dark:bg-input/32",
        BadgeVariant::Secondary => "bg-secondary text-secondary-foreground",
        BadgeVariant::Info => "bg-info text-white",
        BadgeVariant::Success => "bg-success text-white",
        BadgeVariant::Warning => "bg-warning text-white",
        BadgeVariant::Destructive => "bg-destructive text-white",
        BadgeVariant::Focus => "bg-focus text-focus-foreground",
        BadgeVariant::Invert => "bg-invert text-invert-foreground",
        BadgeVariant::PrimaryLight => {
            "border-primary/10 bg-primary/10 text-primary dark:border-primary/25 dark:bg-primary/15 dark:text-primary"
        }
        BadgeVariant::WarningLight => {
            "border-warning/15 bg-warning/10 text-warning-foreground dark:border-warning/25 dark:bg-warning/15 dark:text-warning"
        }
        BadgeVariant::SuccessLight => {
            "border-success/15 bg-success/10 text-success-foreground dark:border-success/25 dark:bg-success/15 dark:text-success"
        }
        BadgeVariant::InfoLight => {
            "border-info/15 bg-info/10 text-info-foreground dark:border-info/25 dark:bg-info/15 dark:text-info"
        }
        BadgeVariant::DestructiveLight => {
            "border-destructive/15 bg-destructive/10 text-destructive-foreground dark:border-destructive/25 dark:bg-destructive/15 dark:text-destructive"
        }
        BadgeVariant::InvertLight => {
            "border-invert/15 bg-invert/10 text-foreground dark:border-invert/45 dark:bg-invert/35 dark:text-invert-foreground"
        }
        BadgeVariant::FocusLight => {
            "border-focus/15 bg-focus/10 text-focus-foreground dark:border-focus/25 dark:bg-focus/15 dark:text-focus"
        }
        BadgeVariant::PrimaryOutline => "bg-background border-border text-primary dark:bg-input/30",
        BadgeVariant::WarningOutline => "bg-background border-border text-warning-foreground dark:bg-input/30",
        BadgeVariant::SuccessOutline => "bg-background border-border text-success-foreground dark:bg-input/30",
        BadgeVariant::InfoOutline => "bg-background border-border text-info-foreground dark:bg-input/30",
        BadgeVariant::DestructiveOutline => "bg-background border-border text-destructive-foreground dark:bg-input/30",
        BadgeVariant::InvertOutline => "bg-background border-border text-invert-foreground dark:bg-input/30",
        BadgeVariant::FocusOutline => "bg-background border-border text-focus-foreground dark:bg-input/30",
    };
    let size = match size.unwrap_or_default() {
        BadgeSize::Xs => "px-1 py-0.25 text-[0.6rem] leading-none h-4 min-w-4 gap-1",
        BadgeSize::Sm => "px-1 py-0.25 text-[0.625rem] leading-none h-4.5 min-w-4.5 gap-1",
        BadgeSize::Default => "px-1.25 py-0.5 text-xs h-5 min-w-5 gap-1",
        BadgeSize::Lg => "px-1.5 py-0.5 text-xs h-5.5 min-w-5.5 gap-1",
        BadgeSize::Xl => "px-2 py-0.75 text-sm h-6 min-w-6 gap-1.5",
    };
    let radius = match radius.unwrap_or_default() {
        BadgeRadius::Default => {
            "style-vega:rounded-sm style-nova:rounded-sm style-maia:rounded-4xl style-lyra:rounded-none style-mira:rounded-sm style-luma:rounded-4xl style-rhea:rounded-2xl style-sera:rounded-none"
        }
        BadgeRadius::Full => "rounded-full",
    };
    ["relative inline-flex shrink-0 items-center justify-center w-fit border border-transparent font-medium whitespace-nowrap outline-none transition-shadow focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-1 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*=size-])]:size-3", variant, size, radius].join(" ")
}
