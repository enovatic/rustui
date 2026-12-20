use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb10() -> impl IntoView {
    view! {
        <Frame>
            <FramePanel class="gap-2 px-3! py-2!">
                <Breadcrumb>
                    <BreadcrumbList>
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
            </FramePanel>
        </Frame>
    }
}
