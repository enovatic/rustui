use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb8() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Dashboard"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRONS_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Resources"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRONS_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>"Documentation"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
