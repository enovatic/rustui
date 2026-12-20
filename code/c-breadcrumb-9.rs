use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb9() -> impl IntoView {
    view! {
        <Card class="p-2">
            <CardContent class="px-1 py-0">
                <Breadcrumb>
                    <BreadcrumbList class="gap-1.5 sm:gap-1.5">
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#" class="flex items-center gap-1.5">
                                <Icon icon=lucide::HOUSE_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                                "Home"
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#">"Products"</BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage class="font-semibold">"Checkout"</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
            </CardContent>
        </Card>
    }
}
