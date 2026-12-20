use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="border">
                <EmptyHeader>
                    <EmptyTitle>"404 — Not Found"</EmptyTitle>
                    <EmptyDescription>
                        "The page you're looking for doesn't exist. Try searching for what you need below."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <InputGroup class="w-3/4">
                        <InputGroupInput attr:placeholder="Try searching for pages…" />
                        <InputGroupAddon>
                            <Icon icon=lucide::CIRCLE_DASHED_ICON />
                        </InputGroupAddon>
                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                            <Kbd>"/"</Kbd>
                        </InputGroupAddon>
                    </InputGroup>
                    <EmptyDescription>
                        "Need help? "
                        <a href="#">"Contact support"</a>
                    </EmptyDescription>
                </EmptyContent>
            </Empty>
        </div>
    }
}
