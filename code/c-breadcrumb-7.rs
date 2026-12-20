use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CBreadcrumb7() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-2">
                        <Avatar class="size-5 rounded-sm">
                            <AvatarImage src="https://github.com/vercel.png" />
                            <AvatarFallback>"VC"</AvatarFallback>
                        </Avatar>
                        "Vercel"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-2">
                        <Avatar class="size-5">
                            <AvatarImage src="https://github.com/shadcn.png" />
                            <AvatarFallback>"CN"</AvatarFallback>
                        </Avatar>
                        "@shadcn"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Projects"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}
