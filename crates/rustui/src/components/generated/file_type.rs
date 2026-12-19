// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/reui/file-type.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.

/// Valeurs de `FileTypeSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileTypeSize {
    Mini,
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
    Xl,
}

impl FileTypeSize {
    pub const ALL: &'static [Self] = &[Self::Mini, Self::Xs, Self::Sm, Self::Default, Self::Lg, Self::Xl];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mini => "mini",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
            Self::Xl => "xl",
        }
    }
}

/// Classes de base et de variantes (équivalent de `fileTypeVariants`), avant fusion.
pub fn file_type_variants(size: Option<FileTypeSize>) -> String {
    let size = match size.unwrap_or_default() {
        FileTypeSize::Mini => "[--file-type-size:--spacing(4.5)]",
        FileTypeSize::Xs => "[--file-type-size:--spacing(6)]",
        FileTypeSize::Sm => "[--file-type-size:--spacing(8)]",
        FileTypeSize::Default => "[--file-type-size:--spacing(10)]",
        FileTypeSize::Lg => "[--file-type-size:--spacing(12)]",
        FileTypeSize::Xl => "[--file-type-size:--spacing(14)]",
    };
    ["@container relative inline-block shrink-0 align-middle leading-none select-none size-(--file-type-size) [--file-type-foreground:white]", size].join(" ")
}
