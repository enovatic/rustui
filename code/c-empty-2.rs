use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="bg-muted">
                <EmptyHeader>
                    <EmptyTitle>"No results found"</EmptyTitle>
                    <EmptyDescription>
                        "No results found for your search. Try adjusting your search terms."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button>"Try again"</Button>
                    <Button variant=ButtonVariant::Link render=As::a().attr("href", "#") class="text-muted-foreground">
                        "Learn more"
                        {" "}
                        <Icon icon=lucide::ARROW_UP_RIGHT_ICON />
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}
