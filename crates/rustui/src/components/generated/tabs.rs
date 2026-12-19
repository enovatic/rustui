// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/tabs.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.

/// Valeurs de `TabsListVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TabsListVariant {
    #[default]
    Default,
    Line,
}

impl TabsListVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Line];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Line => "line",
        }
    }
}

/// Classes de base et de variantes (équivalent de `tabsListVariants`), avant fusion.
pub fn tabs_list_variants(variant: Option<TabsListVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        TabsListVariant::Default => "cn-tabs-list-variant-default bg-muted",
        TabsListVariant::Line => "cn-tabs-list-variant-line gap-1 bg-transparent",
    };
    ["cn-tabs-list group/tabs-list inline-flex w-fit items-center justify-center text-muted-foreground group-data-vertical/tabs:h-fit group-data-vertical/tabs:flex-col", variant].join(" ")
}
