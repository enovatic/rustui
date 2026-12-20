use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb12() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                        <Icon icon=lucide::HOUSE_ICON class="size-4" />
                        <span class="sr-only">"Home"</span>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Help Center"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Getting Started"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
