use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSpinner3() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-4">
            <Badge>
                <Spinner attr:data-icon="inline-start" />
                "Updating"
            </Badge>
            <Badge variant=BadgeVariant::Secondary>
                <Spinner attr:data-icon="inline-start" />
                "Syncing"
            </Badge>
            <Badge variant=BadgeVariant::Outline>
                <Spinner attr:data-icon="inline-start" />
                "Loading"
            </Badge>
            <Badge variant=BadgeVariant::DestructiveLight>
                <Spinner attr:data-icon="inline-start" />
                "Updating"
            </Badge>
            <Badge variant=BadgeVariant::SuccessLight>
                <Spinner attr:data-icon="inline-start" />
                "Syncing"
            </Badge>
            <Badge variant=BadgeVariant::InfoLight>
                <Spinner attr:data-icon="inline-start" />
                "Loading"
            </Badge>
        </div>
    }
}
