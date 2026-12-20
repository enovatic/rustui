use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb5() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-1.5">
                        <Icon icon=lucide::HOUSE_ICON class="size-4" />
                        "Home"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-1.5">
                        <Icon icon=lucide::LAYOUT_DASHBOARD_ICON class="size-4" />
                        "Components"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage class="flex items-center gap-1.5">
                        <Icon icon=lucide::SETTINGS_ICON class="size-4" />
                        "Settings"
                    </BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
