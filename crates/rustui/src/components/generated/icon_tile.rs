// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/reui/icon-tile.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.

/// Valeurs de `IconTileVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IconTileVariant {
    #[default]
    Outline,
    Elevated,
    Soft,
    Solid,
    Frame,
}

impl IconTileVariant {
    pub const ALL: &'static [Self] = &[Self::Outline, Self::Elevated, Self::Soft, Self::Solid, Self::Frame];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Outline => "outline",
            Self::Elevated => "elevated",
            Self::Soft => "soft",
            Self::Solid => "solid",
            Self::Frame => "frame",
        }
    }
}

/// Valeurs de `IconTileSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IconTileSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl IconTileSize {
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

/// Valeurs de `IconTileRadius`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IconTileRadius {
    #[default]
    Default,
    Full,
}

impl IconTileRadius {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Full];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Full => "full",
        }
    }
}

/// Classes de base et de variantes (équivalent de `iconTileVariants`), avant fusion.
pub fn icon_tile_variants(
    variant: Option<IconTileVariant>,
    size: Option<IconTileSize>,
    radius: Option<IconTileRadius>,
) -> String {
    let variant = match variant.unwrap_or_default() {
        IconTileVariant::Outline => "border border-border bg-background dark:bg-input/32",
        IconTileVariant::Elevated => {
            "border-2 border-background bg-muted text-accent-foreground shadow-[0_1px_3px_0_rgb(0_0_0/0.14)] dark:border"
        }
        IconTileVariant::Soft => {
            "isolate p-(--icon-tile-inset) text-primary bg-current/10 after:absolute after:-z-10 after:inset-(--icon-tile-inset) after:rounded-[calc(var(--icon-tile-radius,min(var(--radius-md),calc(var(--icon-tile-size)/3)))-var(--icon-tile-inset))] after:border after:border-current/20 after:bg-current/5"
        }
        IconTileVariant::Solid => "bg-primary text-primary-foreground",
        IconTileVariant::Frame => {
            "isolate border border-border bg-muted/50 p-(--icon-tile-inset) after:absolute after:-z-10 after:inset-(--icon-tile-inset) after:rounded-[calc(var(--icon-tile-radius,min(var(--radius-md),calc(var(--icon-tile-size)/3)))-var(--icon-tile-inset))] after:border after:border-border after:bg-card after:shadow-xs"
        }
    };
    let size = match size.unwrap_or_default() {
        IconTileSize::Xs => {
            "[--icon-tile-size:--spacing(6)] [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-inset:--spacing(0.5)]"
        }
        IconTileSize::Sm => {
            "[--icon-tile-size:--spacing(8)] [--icon-tile-icon-size:--spacing(4)] [--icon-tile-inset:--spacing(0.5)]"
        }
        IconTileSize::Default => {
            "[--icon-tile-size:--spacing(10)] [--icon-tile-icon-size:--spacing(4.5)] [--icon-tile-inset:--spacing(0.75)]"
        }
        IconTileSize::Lg => {
            "[--icon-tile-size:--spacing(12)] [--icon-tile-icon-size:--spacing(5.5)] [--icon-tile-inset:--spacing(0.75)]"
        }
        IconTileSize::Xl => {
            "[--icon-tile-size:--spacing(14)] [--icon-tile-icon-size:--spacing(7)] [--icon-tile-inset:--spacing(1)]"
        }
    };
    let radius = match radius.unwrap_or_default() {
        IconTileRadius::Default => {
            "style-vega:[--icon-tile-radius:min(var(--radius-md),calc(var(--icon-tile-size)/3))] style-nova:[--icon-tile-radius:min(var(--radius-md),calc(var(--icon-tile-size)/3))] style-maia:[--icon-tile-radius:min(var(--radius-xl),calc(var(--icon-tile-size)/3))] style-lyra:[--icon-tile-radius:0px] style-mira:[--icon-tile-radius:min(var(--radius-md),calc(var(--icon-tile-size)/3))] style-luma:[--icon-tile-radius:min(var(--radius-xl),calc(var(--icon-tile-size)/4))] style-rhea:[--icon-tile-radius:min(var(--radius-xl),calc(var(--icon-tile-size)/4))] style-sera:[--icon-tile-radius:0px]"
        }
        IconTileRadius::Full => "[--icon-tile-radius:calc(infinity*1px)]",
    };
    ["relative inline-flex shrink-0 items-center justify-center align-middle size-(--icon-tile-size) rounded-[var(--icon-tile-radius,min(var(--radius-md),calc(var(--icon-tile-size)/3)))] [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*=size-])]:size-(--icon-tile-icon-size)", variant, size, radius].join(" ")
}
