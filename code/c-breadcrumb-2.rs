use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBreadcrumb2() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm)>
                            <BreadcrumbEllipsis attr:aria-hidden="true" />
                            <span class="sr-only">"Toggle menu"</span>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start>
                            <DropdownMenuItem>"Documentation"</DropdownMenuItem>
                            <DropdownMenuItem>"Themes"</DropdownMenuItem>
                            <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
