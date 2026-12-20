use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb15() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Sm>
            <FramePanel>
                <Breadcrumb>
                    <BreadcrumbList class="gap-3">
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#" class="text-foreground flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://github.com/vercel.png" />
                                    <AvatarFallback>"VC"</AvatarFallback>
                                </Avatar>
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator class="text-muted-foreground/60">"/"</BreadcrumbSeparator>
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#" class="flex items-center gap-3">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://github.com/shadcn.png" class="object-cover" />
                                    <AvatarFallback>"MP"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-foreground leading-tight font-medium">"shadcn"</span>
                                    <span class="text-muted-foreground leading-tight">"ui@shadcn.com"</span>
                                </div>
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator class="text-muted-foreground/60">"/"</BreadcrumbSeparator>
                        <BreadcrumbItem>
                            <BreadcrumbPage class="flex items-center gap-2.5">
                                <span class="flex size-6 items-center justify-center rounded-md bg-sky-100 text-sky-500 dark:bg-sky-500/10 dark:text-sky-400">
                                    <Icon icon=lucide::FILE_TEXT_ICON class="size-3.5" />
                                </span>
                                <div class="flex flex-col">
                                    <span class="text-foreground leading-tight font-medium">"Document"</span>
                                    <span class="text-muted-foreground flex items-center gap-1 leading-tight">
                                        "agents.md"
                                    </span>
                                </div>
                            </BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
            </FramePanel>
        </Frame>
    }
}
