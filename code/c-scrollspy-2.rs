use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CScrollspy2() -> impl IntoView {
    let parent_ref = NodeRef::<leptos::html::Div>::new();
    view! {
        <div class="w-full space-y-5">
            <div class="flex w-full gap-2">
                <Scrollspy offset=50 target=parent_ref class="flex gap-2.5">
                    <Button variant=ButtonVariant::Outline attr:data-scrollspy-anchor="section-6" class="data-[active=true]:bg-primary data-[active=true]:text-primary-foreground">
                        "Section 1"
                    </Button>
                    <Button variant=ButtonVariant::Outline attr:data-scrollspy-anchor="section-7" class="data-[active=true]:bg-primary data-[active=true]:text-primary-foreground">
                        "Section 2"
                    </Button>
                    <Button variant=ButtonVariant::Outline attr:data-scrollspy-anchor="section-8" class="data-[active=true]:bg-primary data-[active=true]:text-primary-foreground">
                        "Section 3"
                    </Button>
                    <Button variant=ButtonVariant::Outline attr:data-scrollspy-anchor="section-9" class="data-[active=true]:bg-primary data-[active=true]:text-primary-foreground">
                        "Section 4"
                    </Button>
                    <Button variant=ButtonVariant::Outline attr:data-scrollspy-anchor="section-10" class="data-[active=true]:bg-primary data-[active=true]:text-primary-foreground">
                        "Section 5"
                    </Button>
                </Scrollspy>
            </div>
            <div class="w-full" node_ref=parent_ref>
                <ScrollArea class="h-[400px] grow">
                    <div class="space-y-8">
                        <div id="section-6" class="space-y-2.5">
                            <h3 class="text-foreground text-base">"Section 1"</h3>
                            <div class="bg-muted rounded-2xl h-[350px]" />
                        </div>
                        <div id="section-7" class="space-y-2.5">
                            <h3 class="text-foreground text-base">"Section 2"</h3>
                            <div class="bg-muted rounded-2xl h-[350px]" />
                        </div>
                        <div id="section-8" class="space-y-2.5">
                            <h3 class="text-foreground text-base">"Section 3"</h3>
                            <div class="bg-muted rounded-2xl h-[350px]" />
                        </div>
                        <div id="section-9" class="space-y-2.5">
                            <h3 class="text-foreground text-base">"Section 4"</h3>
                            <div class="bg-muted rounded-2xl h-[350px]" />
                        </div>
                        <div id="section-10" class="space-y-2.5">
                            <h3 class="text-foreground text-base">"Section 5"</h3>
                            <div class="bg-muted rounded-2xl h-[350px]" />
                        </div>
                    </div>
                </ScrollArea>
            </div>
        </div>
    }
}
