use super::button::Button;
use super::generated::{ButtonSize, ButtonVariant};
use crate::icons::{Icon, lucide};
use crate::{As, cn};
use leptos::prelude::*;

#[component]
pub fn BreadcrumbSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace le chevron par défaut.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <li
            data-slot="breadcrumb-separator"
            role="presentation"
            aria-hidden="true"
            class=move || cn!("cn-breadcrumb-separator", class.get().unwrap_or_default())
        >
            {match children {
                Some(c) => c(),
                None => view! { <Icon icon=lucide::CHEVRON_RIGHT_ICON class="cn-rtl-flip" /> }.into_any(),
            }}
        </li>
    }
}

#[component]
pub fn PaginationLink(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] is_active: MaybeProp<bool>,
    #[prop(into, default = ButtonSize::Icon.into())] size: Signal<ButtonSize>,
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let active = move || is_active.get().unwrap_or(false);
    let link = As::a().attrs([
        ("href", Signal::derive(move || href.get())),
        ("aria-current", Signal::derive(move || active().then(|| "page".to_string()))),
        ("data-active", Signal::derive(move || is_active.get().map(|a| a.to_string()))),
    ]);
    view! {
        <Button
            variant=Signal::derive(move || if active() { ButtonVariant::Outline } else { ButtonVariant::Ghost })
            size=size
            render=link
            data_slot="pagination-link"
            class=Signal::derive(move || cn!("cn-pagination-link", class.get().unwrap_or_default()))
        >
            {children.map(|c| c())}
        </Button>
    }
}

#[component]
pub fn PaginationPrevious(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, default = "Previous".into())] text: Signal<String>,
    #[prop(into, default = "Go to previous page".into())] aria_label: Signal<String>,
    #[prop(into, default = ButtonSize::Default.into())] size: Signal<ButtonSize>,
) -> impl IntoView {
    view! {
        <PaginationLink
            href=href
            size=size
            class=Signal::derive(move || cn!("cn-pagination-previous", class.get().unwrap_or_default()))
            attr:aria-label=move || aria_label.get()
        >
            <Icon icon=lucide::CHEVRON_LEFT_ICON class="cn-rtl-flip" attr:data-icon="inline-start" />
            <span class="cn-pagination-previous-text hidden sm:block">{move || text.get()}</span>
        </PaginationLink>
    }
}

#[component]
pub fn PaginationNext(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] href: MaybeProp<String>,
    #[prop(into, default = "Next".into())] text: Signal<String>,
    #[prop(into, default = "Go to next page".into())] aria_label: Signal<String>,
    #[prop(into, default = ButtonSize::Default.into())] size: Signal<ButtonSize>,
) -> impl IntoView {
    view! {
        <PaginationLink
            href=href
            size=size
            class=Signal::derive(move || cn!("cn-pagination-next", class.get().unwrap_or_default()))
            attr:aria-label=move || aria_label.get()
        >
            <span class="cn-pagination-next-text hidden sm:block">{move || text.get()}</span>
            <Icon icon=lucide::CHEVRON_RIGHT_ICON class="cn-rtl-flip" attr:data-icon="inline-end" />
        </PaginationLink>
    }
}
