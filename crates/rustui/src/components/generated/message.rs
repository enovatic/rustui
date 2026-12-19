// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/message.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `MessageAlign`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageAlign {
    Start,
    End,
}

impl MessageAlign {
    pub const ALL: &'static [Self] = &[Self::Start, Self::End];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

#[component]
pub fn MessageGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "message-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-message-group flex min-w-0 flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn Message(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] align: MaybeProp<MessageAlign>,
    #[prop(default = "message")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-align=move || Some(align.get().unwrap_or(MessageAlign::Start)).map(|v| v.as_str()) class=move || cn!("cn-message group/message relative flex w-full min-w-0 data-[align=end]:flex-row-reverse", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn MessageAvatar(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "message-avatar")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-message-avatar flex w-fit shrink-0 items-center justify-center self-end overflow-hidden rounded-full bg-muted", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn MessageContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "message-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-message-content flex w-full min-w-0 flex-col wrap-break-word", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn MessageHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "message-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-message-header flex max-w-full min-w-0 items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn MessageFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "message-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-message-footer flex max-w-full min-w-0 items-center group-data-[align=end]/message:justify-end", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
