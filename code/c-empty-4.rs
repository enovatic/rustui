use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CEmpty4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty class="border">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::FOLDER_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"Nothing to see here"</EmptyTitle>
                    <EmptyDescription>
                        "No posts have been created yet. Get started by"
                        {" "}
                        <a href="#">"creating your first post"</a>
                        "."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button variant=ButtonVariant::Outline>
                        <Icon icon=lucide::PLUS_ICON attr:data-icon="inline-start" />
                        "New Post"
                    </Button>
                </EmptyContent>
            </Empty>
        </div>
    }
}
