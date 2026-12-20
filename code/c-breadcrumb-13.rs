use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBreadcrumb13() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator class="flex items-center">
                    <span class="bg-foreground/30 inline-flex h-0.5 w-2 shrink-0 rounded-full" />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator class="flex items-center">
                    <span class="bg-foreground/30 inline-flex h-0.5 w-2 shrink-0 rounded-full" />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
