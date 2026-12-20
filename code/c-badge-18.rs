use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBadge18() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2.5">
            <Badge size=BadgeSize::Sm>"Small"</Badge>
            <Badge size=BadgeSize::Default>"Default"</Badge>
            <Badge size=BadgeSize::Lg>"Large"</Badge>
        </div>
    }
}
