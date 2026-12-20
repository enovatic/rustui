use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb14() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList class="sm:gap-1">
                <BreadcrumbItem>
                    <BreadcrumbLink render=button_as(ButtonVariant::Ghost, ButtonSize::Sm) attr:href="#">
                        <Icon icon=lucide::HOUSE_ICON />
                        "Home"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" render=button_as(ButtonVariant::Ghost, ButtonSize::Sm)>
                        <Icon icon=lucide::LAYOUT_GRID_ICON />
                        "Workspace"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Sm>
                            <Icon icon=lucide::SETTINGS_ICON />
                            "Settings"
                        </Button>
                    </BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
