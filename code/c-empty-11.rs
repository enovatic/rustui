use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-4">
            <Empty class="py-16">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::BOOKMARK_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"No bookmarks"</EmptyTitle>
                    <EmptyDescription>
                        "Items you bookmark will be saved here for quick access."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Browse Items"</Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}
