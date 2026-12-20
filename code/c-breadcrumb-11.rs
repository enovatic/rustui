use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBreadcrumb11() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-2">
                        "Inbox"
                        <Badge variant=BadgeVariant::DestructiveOutline size=BadgeSize::Sm class="rounded-full">
                            "3"
                        </Badge>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Labels"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Important"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
