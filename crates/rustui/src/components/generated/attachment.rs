// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/attachment.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `AttachmentSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentSize {
    Default,
    Sm,
    Xs,
}

impl AttachmentSize {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Sm, Self::Xs];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }
}

/// Valeurs de `AttachmentOrientation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentOrientation {
    Horizontal,
    Vertical,
}

impl AttachmentOrientation {
    pub const ALL: &'static [Self] = &[Self::Horizontal, Self::Vertical];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Valeurs de `AttachmentMediaVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AttachmentMediaVariant {
    #[default]
    Icon,
    Image,
}

impl AttachmentMediaVariant {
    pub const ALL: &'static [Self] = &[Self::Icon, Self::Image];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Icon => "icon",
            Self::Image => "image",
        }
    }
}

/// Valeurs de `AttachmentState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentState {
    Idle,
    Uploading,
    Processing,
    Error,
    Done,
}

impl AttachmentState {
    pub const ALL: &'static [Self] = &[Self::Idle, Self::Uploading, Self::Processing, Self::Error, Self::Done];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Uploading => "uploading",
            Self::Processing => "processing",
            Self::Error => "error",
            Self::Done => "done",
        }
    }
}

/// Classes de base et de variantes (équivalent de `attachmentVariants`), avant fusion.
pub fn attachment_variants(size: Option<AttachmentSize>, orientation: Option<AttachmentOrientation>) -> String {
    let size = match size {
        Some(AttachmentSize::Default) => "cn-attachment-size-default",
        Some(AttachmentSize::Sm) => "cn-attachment-size-sm",
        Some(AttachmentSize::Xs) => "cn-attachment-size-xs",
        None => "",
    };
    let orientation = match orientation {
        Some(AttachmentOrientation::Horizontal) => "cn-attachment-orientation-horizontal items-center",
        Some(AttachmentOrientation::Vertical) => "cn-attachment-orientation-vertical flex-col",
        None => "",
    };
    ["cn-attachment group/attachment relative flex max-w-full min-w-0 shrink-0 flex-wrap border bg-card text-card-foreground transition-colors has-[>a,>button]:hover:bg-muted/50 data-[state=error]:border-destructive/30 data-[state=idle]:border-dashed", size, orientation].join(" ")
}

/// Classes de base et de variantes (équivalent de `attachmentMediaVariants`), avant fusion.
pub fn attachment_media_variants(variant: Option<AttachmentMediaVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        AttachmentMediaVariant::Icon => "cn-attachment-media-variant-icon",
        AttachmentMediaVariant::Image => {
            "cn-attachment-media-variant-image *:[img]:aspect-square *:[img]:w-full *:[img]:object-cover"
        }
    };
    ["cn-attachment-media relative flex aspect-square shrink-0 items-center justify-center overflow-hidden group-data-[state=error]/attachment:bg-destructive/10 group-data-[state=error]/attachment:text-destructive [&_svg]:pointer-events-none", variant].join(" ")
}

#[component]
pub fn Attachment(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] state: MaybeProp<AttachmentState>,
    #[prop(into, optional)] size: MaybeProp<AttachmentSize>,
    #[prop(into, optional)] orientation: MaybeProp<AttachmentOrientation>,
    #[prop(default = "attachment")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-state=move || Some(state.get().unwrap_or(AttachmentState::Done)).map(|v| v.as_str()) data-size=move || Some(size.get().unwrap_or(AttachmentSize::Default)).map(|v| v.as_str()) data-orientation=move || Some(orientation.get().unwrap_or(AttachmentOrientation::Horizontal)).map(|v| v.as_str()) class=move || cn!(attachment_variants(Some(size.get().unwrap_or(AttachmentSize::Default)), Some(orientation.get().unwrap_or(AttachmentOrientation::Horizontal))), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AttachmentMedia(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<AttachmentMediaVariant>,
    #[prop(default = "attachment-media")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-variant=move || Some(variant.get().unwrap_or(AttachmentMediaVariant::Icon)).map(|v| v.as_str()) class=move || cn!(attachment_media_variants(Some(variant.get().unwrap_or(AttachmentMediaVariant::Icon))), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AttachmentContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "attachment-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-attachment-content max-w-full min-w-0 flex-1", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AttachmentTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "attachment-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot class=move || cn!("cn-attachment-title block max-w-full min-w-0 truncate group-data-[state=processing]/attachment:shimmer group-data-[state=uploading]/attachment:shimmer", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn AttachmentDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "attachment-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot class=move || cn!("cn-attachment-description block min-w-0 truncate text-muted-foreground group-data-[state=error]/attachment:text-destructive/80", "max-w-full", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn AttachmentActions(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "attachment-actions")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-attachment-actions flex shrink-0 items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AttachmentGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "attachment-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-attachment-group flex min-w-0 scroll-fade-x snap-x snap-mandatory scrollbar-none overflow-x-auto overscroll-x-contain *:data-[slot=attachment]:flex-none *:data-[slot=attachment]:snap-start", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
